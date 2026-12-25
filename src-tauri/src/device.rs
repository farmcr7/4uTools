use crate::{
    adb_server::{discover_device_list, ServerError},
    errors::{AppError, ErrorCode},
    process::{successful_exit, CancellationToken, ProcessRequest, ProcessRunner},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env,
    ffi::OsString,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

const VERSION_TIMEOUT: Duration = Duration::from_secs(2);
const TOOL_OUTPUT_LIMIT: usize = 4096;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeviceState {
    Authorized,
    Unauthorized,
    Offline,
    Bootloader,
    Disconnected,
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub device_id: String,
    pub serial: String,
    pub session_generation: u64,
    pub state: DeviceState,
    pub model: Option<String>,
    pub product: Option<String>,
    pub transport_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceTarget {
    pub device_id: String,
    pub session_generation: u64,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AdbServerState {
    Available,
    Unavailable,
    Conflict,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSnapshot {
    pub adb_server: AdbServerState,
    pub adb_executable_found: bool,
    pub adb_version: Option<String>,
    pub devices: Vec<Device>,
    pub error: Option<AppError>,
}

#[derive(Debug, Default)]
pub struct DeviceRegistry {
    sessions: BTreeMap<String, Device>,
    next_generation: u64,
}

impl DeviceRegistry {
    pub fn reconcile(&mut self, found: Vec<Device>) -> Vec<Device> {
        let present: std::collections::BTreeSet<String> = found
            .iter()
            .map(|device| device.device_id.clone())
            .collect();
        for existing in self.sessions.values_mut() {
            if !present.contains(&existing.device_id) && existing.state != DeviceState::Disconnected
            {
                existing.state = DeviceState::Disconnected;
            }
        }

        for mut device in found {
            let generation = match self.sessions.get(&device.device_id) {
                Some(existing) if existing.state != DeviceState::Disconnected => {
                    existing.session_generation
                }
                Some(existing) => existing.session_generation.saturating_add(1),
                None => {
                    self.next_generation = self.next_generation.saturating_add(1).max(1);
                    self.next_generation
                }
            };
            device.session_generation = generation;
            self.sessions.insert(device.device_id.clone(), device);
        }

        self.sessions.values().cloned().collect()
    }

    pub fn resolve(&self, target: &DeviceTarget) -> Result<Device, AppError> {
        let Some(device) = self.sessions.get(&target.device_id) else {
            return Err(AppError::new(ErrorCode::DeviceTargetStale));
        };
        if device.session_generation != target.session_generation
            || device.state == DeviceState::Disconnected
        {
            return Err(AppError::new(ErrorCode::DeviceTargetStale));
        }
        Ok(device.clone())
    }
}

pub fn discover_devices(registry: &Arc<Mutex<DeviceRegistry>>) -> DeviceSnapshot {
    let adb = find_adb();
    let adb_version = adb.as_ref().and_then(read_adb_version);
    match discover_device_list() {
        Ok(output) => {
            let found = parse_devices(&output);
            let devices = match registry.lock() {
                Ok(mut registry) => registry.reconcile(found),
                Err(_) => {
                    return DeviceSnapshot {
                        adb_server: AdbServerState::Available,
                        adb_executable_found: adb.is_some(),
                        adb_version,
                        devices: Vec::new(),
                        error: Some(AppError::new(ErrorCode::InternalError)),
                    }
                }
            };
            DeviceSnapshot {
                adb_server: AdbServerState::Available,
                adb_executable_found: adb.is_some(),
                adb_version,
                devices,
                error: None,
            }
        }
        Err(ServerError::Unavailable) => DeviceSnapshot {
            adb_server: AdbServerState::Unavailable,
            adb_executable_found: adb.is_some(),
            adb_version,
            devices: registry.lock().map(|mut registry| registry.reconcile(Vec::new())).unwrap_or_default(),
            error: Some(AppError::new(ErrorCode::AdbServerUnavailable)),
        },
        Err(ServerError::Conflict | ServerError::Protocol) => DeviceSnapshot {
            adb_server: AdbServerState::Conflict,
            adb_executable_found: adb.is_some(),
            adb_version,
            devices: registry.lock().map(|mut registry| registry.reconcile(Vec::new())).unwrap_or_default(),
            error: Some(AppError::with_safe_detail(
                ErrorCode::AdbServerConflict,
                "The default local ADB port is occupied by a service that did not return a valid ADB response.",
            )),
        },
        Err(ServerError::ResponseTooLarge) => DeviceSnapshot {
            adb_server: AdbServerState::Conflict,
            adb_executable_found: adb.is_some(),
            adb_version,
            devices: registry.lock().map(|mut registry| registry.reconcile(Vec::new())).unwrap_or_default(),
            error: Some(AppError::new(ErrorCode::AdbProtocolError)),
        },
    }
}

pub fn inspect_device(
    registry: &Arc<Mutex<DeviceRegistry>>,
    target: DeviceTarget,
) -> Result<Device, AppError> {
    registry
        .lock()
        .map_err(|_| AppError::new(ErrorCode::InternalError))?
        .resolve(&target)
}

pub fn target_for(device: &Device) -> DeviceTarget {
    DeviceTarget {
        device_id: device.device_id.clone(),
        session_generation: device.session_generation,
    }
}

fn read_adb_version(adb: &PathBuf) -> Option<String> {
    let request = ProcessRequest {
        executable: adb.clone(),
        args: vec![OsString::from("version")],
        env: Vec::new(),
        timeout: VERSION_TIMEOUT,
        stdout_limit: TOOL_OUTPUT_LIMIT,
        stderr_limit: TOOL_OUTPUT_LIMIT,
    };
    let result = ProcessRunner
        .run(request, &CancellationToken::default())
        .ok()?;
    if !successful_exit(&result) || result.stdout.truncated {
        return None;
    }
    let stdout = String::from_utf8_lossy(&result.stdout.bytes);
    Some(stdout.lines().take(2).collect::<Vec<_>>().join(" · "))
}

fn find_adb() -> Option<PathBuf> {
    if let Some(configured) = env::var_os("FOURUTOOLS_ADB_PATH") {
        let path = PathBuf::from(configured);
        return path.is_file().then_some(path);
    }

    let executable = if cfg!(windows) { "adb.exe" } else { "adb" };
    if let Ok(current_exe) = env::current_exe() {
        for candidate in [
            current_exe
                .parent()
                .map(|parent| parent.join("resources").join(executable)),
            current_exe.parent().map(|parent| parent.join(executable)),
        ]
        .into_iter()
        .flatten()
        {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    env::split_paths(&env::var_os("PATH")?)
        .map(|directory| directory.join(executable))
        .find(|path| path.is_file())
}

fn parse_devices(output: &str) -> Vec<Device> {
    output.lines().filter_map(parse_device_line).collect()
}

fn parse_device_line(line: &str) -> Option<Device> {
    let mut fields = line.split_whitespace();
    let serial = fields.next()?;
    if !valid_serial(serial) {
        return None;
    }
    let state = match fields.next()? {
        "device" => DeviceState::Authorized,
        "unauthorized" => DeviceState::Unauthorized,
        "offline" => DeviceState::Offline,
        "bootloader" => DeviceState::Bootloader,
        "recovery" | "sideload" => DeviceState::Bootloader,
        _ => DeviceState::Unknown,
    };
    let mut model = None;
    let mut product = None;
    let mut transport_id = None;
    for field in fields {
        if let Some(value) = field.strip_prefix("model:") {
            model = bounded_attribute(value);
        } else if let Some(value) = field.strip_prefix("product:") {
            product = bounded_attribute(value);
        } else if let Some(value) = field.strip_prefix("transport_id:") {
            transport_id = bounded_attribute(value);
        }
    }

    Some(Device {
        device_id: format!("adb:{serial}"),
        serial: serial.to_owned(),
        session_generation: 0,
        state,
        model,
        product,
        transport_id,
    })
}

fn valid_serial(serial: &str) -> bool {
    !serial.is_empty()
        && serial.len() <= 256
        && serial
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._:-[]%".contains(&byte))
}

fn bounded_attribute(value: &str) -> Option<String> {
    if value.is_empty() || value.len() > 256 || value.chars().any(char::is_control) {
        None
    } else {
        Some(value.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_device_states_and_ignores_invalid_serials() {
        let devices = parse_devices(concat!(
            "serial-A device product:prod model:Pixel_8 transport_id:3\n",
            "serial-B unauthorized usb:1-1\n",
            "serial-C offline\n",
            "serial-D bootloader\n",
            "bad;serial device\n"
        ));
        assert_eq!(devices.len(), 4);
        assert_eq!(devices[0].state, DeviceState::Authorized);
        assert_eq!(devices[1].state, DeviceState::Unauthorized);
        assert_eq!(devices[2].state, DeviceState::Offline);
        assert_eq!(devices[3].state, DeviceState::Bootloader);
        assert_eq!(devices[0].model.as_deref(), Some("Pixel_8"));
    }

    #[test]
    fn disconnect_and_reconnect_increments_session_generation() {
        let mut registry = DeviceRegistry::default();
        let first = registry
            .reconcile(parse_devices("serial-A device model:Pixel\n"))
            .remove(0);
        let disconnected = registry.reconcile(Vec::new()).remove(0);
        let reconnected = registry
            .reconcile(parse_devices("serial-A device model:Pixel\n"))
            .remove(0);
        assert_eq!(disconnected.state, DeviceState::Disconnected);
        assert!(reconnected.session_generation > first.session_generation);
        assert_eq!(
            registry
                .resolve(&target_for(&first))
                .expect_err("old target must be stale")
                .code,
            ErrorCode::DeviceTargetStale
        );
        assert_eq!(
            registry
                .resolve(&target_for(&reconnected))
                .expect("current target resolves")
                .serial,
            "serial-A"
        );
    }

    #[test]
    fn ordinary_refresh_keeps_the_current_session_generation() {
        let mut registry = DeviceRegistry::default();
        let first = registry
            .reconcile(parse_devices("serial-A device model:Pixel\n"))
            .remove(0);
        let refreshed = registry
            .reconcile(parse_devices("serial-A device model:Pixel\n"))
            .remove(0);
        assert_eq!(first.session_generation, refreshed.session_generation);
    }
}
