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

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ObservationFreshness {
    Current,
    LastKnown,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub device_id: String,
    pub serial: String,
    pub session_generation: u64,
    pub state: DeviceState,
    pub freshness: ObservationFreshness,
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
    InvalidResponse,
    Unavailable,
    Conflict,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DiscoveryObservation {
    Fresh,
    TimedOut,
    Unavailable,
    Conflict,
    InvalidResponse,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSnapshot {
    pub adb_server: AdbServerState,
    pub observation: DiscoveryObservation,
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
            if !present.contains(&existing.device_id) {
                existing.freshness = ObservationFreshness::Current;
                existing.state = DeviceState::Disconnected;
            }
        }

        for mut device in found {
            let generation = match self.sessions.get(&device.device_id) {
                Some(existing)
                    if existing.state != DeviceState::Disconnected
                        && existing.freshness == ObservationFreshness::Current
                        && existing.transport_id == device.transport_id =>
                {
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

    pub fn preserve_last_known(&mut self) -> Vec<Device> {
        for device in self.sessions.values_mut() {
            device.freshness = ObservationFreshness::LastKnown;
        }
        self.sessions.values().cloned().collect()
    }

    pub fn resolve(&self, target: &DeviceTarget) -> Result<Device, AppError> {
        let Some(device) = self.sessions.get(&target.device_id) else {
            return Err(AppError::new(ErrorCode::DeviceTargetStale));
        };
        if device.session_generation != target.session_generation
            || device.freshness != ObservationFreshness::Current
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
    snapshot_from_observation(registry, discover_device_list(), adb.is_some(), adb_version)
}

fn snapshot_from_observation(
    registry: &Arc<Mutex<DeviceRegistry>>,
    observation: Result<String, ServerError>,
    adb_executable_found: bool,
    adb_version: Option<String>,
) -> DeviceSnapshot {
    let Ok(mut registry) = registry.lock() else {
        return DeviceSnapshot {
            adb_server: AdbServerState::Unavailable,
            observation: DiscoveryObservation::Unavailable,
            adb_executable_found,
            adb_version,
            devices: Vec::new(),
            error: Some(AppError::new(ErrorCode::InternalError)),
        };
    };
    let result = observation.and_then(|output| parse_devices(&output));
    let (adb_server, observation, devices, error) = match result {
        Ok(found) => (
            AdbServerState::Available,
            DiscoveryObservation::Fresh,
            registry.reconcile(found),
            None,
        ),
        Err(failure) => {
            let (server, observation, code) = match failure {
                ServerError::Unavailable => (
                    AdbServerState::Unavailable,
                    DiscoveryObservation::Unavailable,
                    ErrorCode::AdbServerUnavailable,
                ),
                ServerError::TimedOut => (
                    AdbServerState::Unavailable,
                    DiscoveryObservation::TimedOut,
                    ErrorCode::AdbExecutionTimedOut,
                ),
                ServerError::Conflict => (
                    AdbServerState::Conflict,
                    DiscoveryObservation::Conflict,
                    ErrorCode::AdbServerConflict,
                ),
                ServerError::Protocol | ServerError::ResponseTooLarge => (
                    AdbServerState::InvalidResponse,
                    DiscoveryObservation::InvalidResponse,
                    ErrorCode::AdbProtocolError,
                ),
            };
            (
                server,
                observation,
                registry.preserve_last_known(),
                Some(AppError::new(code)),
            )
        }
    };
    DeviceSnapshot {
        adb_server,
        observation,
        adb_executable_found,
        adb_version,
        devices,
        error,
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

#[cfg(test)]
fn target_for(device: &Device) -> DeviceTarget {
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

fn parse_devices(output: &str) -> Result<Vec<Device>, ServerError> {
    // Reject the whole observation if even one row is ambiguous. Dropping rows
    // would turn invalid data into evidence that a known device disappeared.
    let mut devices = BTreeMap::new();
    for line in output.lines() {
        let device = parse_device_line(line).ok_or(ServerError::Protocol)?;
        if devices.insert(device.device_id.clone(), device).is_some() {
            return Err(ServerError::Protocol);
        }
    }
    Ok(devices.into_values().collect())
}

fn parse_device_line(line: &str) -> Option<Device> {
    if line.chars().any(|c| c.is_control() && c != '\t') {
        return None;
    }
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
        "unknown" | "connecting" | "authorizing" | "rescue" | "detached" => DeviceState::Unknown,
        "no" if fields.next() == Some("permissions") => DeviceState::Unknown,
        _ => return None,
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
            transport_id = Some(value.parse::<u64>().ok()?.to_string());
        }
    }

    Some(Device {
        device_id: format!("adb:{serial}"),
        serial: serial.to_owned(),
        session_generation: 0,
        state,
        freshness: ObservationFreshness::Current,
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

    fn registry_with_authorized_device() -> Arc<Mutex<DeviceRegistry>> {
        let registry = Arc::new(Mutex::new(DeviceRegistry::default()));
        registry.lock().expect("lock registry").reconcile(
            parse_devices("serial-A device model:Pixel product:pixel transport_id:5\n").unwrap(),
        );
        registry
    }

    fn assert_failed_observation_preserves_last_known(error: ServerError) {
        let registry = registry_with_authorized_device();
        let previous = registry.lock().expect("lock registry").sessions["adb:serial-A"].clone();
        let snapshot = snapshot_from_observation(&registry, Err(error), true, None);
        let device = snapshot.devices.first().expect("preserved device");
        assert_eq!(device.serial, previous.serial);
        assert_eq!(device.model, previous.model);
        assert_eq!(device.state, DeviceState::Authorized);
        assert_eq!(device.session_generation, previous.session_generation);
        assert_eq!(device.freshness, ObservationFreshness::LastKnown);
        assert_eq!(
            snapshot.observation,
            match error {
                ServerError::Unavailable => DiscoveryObservation::Unavailable,
                ServerError::TimedOut => DiscoveryObservation::TimedOut,
                ServerError::Conflict => DiscoveryObservation::Conflict,
                ServerError::Protocol | ServerError::ResponseTooLarge =>
                    DiscoveryObservation::InvalidResponse,
            }
        );
        assert_eq!(
            registry
                .lock()
                .expect("lock registry")
                .resolve(&target_for(device))
                .expect_err("last-known target is unsafe")
                .code,
            ErrorCode::DeviceTargetStale
        );
    }

    #[test]
    fn parses_device_states_and_rejects_invalid_serials() {
        let devices = parse_devices(concat!(
            "serial-A device product:prod model:Pixel_8 transport_id:3\n",
            "serial-B unauthorized usb:1-1\n",
            "serial-C offline\n",
            "serial-D bootloader\n",
        ))
        .unwrap();
        assert!(parse_devices("bad;serial device\n").is_err());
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
            .reconcile(parse_devices("serial-A device model:Pixel\n").unwrap())
            .remove(0);
        let disconnected = registry.reconcile(parse_devices("").unwrap()).remove(0);
        let reconnected = registry
            .reconcile(parse_devices("serial-A device model:Pixel\n").unwrap())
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
            .reconcile(parse_devices("serial-A device model:Pixel\n").unwrap())
            .remove(0);
        let refreshed = registry
            .reconcile(parse_devices("serial-A device model:Pixel\n").unwrap())
            .remove(0);
        assert_eq!(first.session_generation, refreshed.session_generation);
    }

    #[test]
    fn unavailable_server_preserves_last_known_devices_and_invalidates_targets() {
        assert_failed_observation_preserves_last_known(ServerError::Unavailable);
    }

    #[test]
    fn conflicting_server_preserves_last_known_devices_and_invalidates_targets() {
        assert_failed_observation_preserves_last_known(ServerError::Conflict);
    }

    #[test]
    fn protocol_failure_preserves_last_known_devices_and_invalidates_targets() {
        assert_failed_observation_preserves_last_known(ServerError::Protocol);
        assert_failed_observation_preserves_last_known(ServerError::ResponseTooLarge);
    }

    #[test]
    fn successful_empty_observation_marks_previously_seen_devices_disconnected() {
        let registry = registry_with_authorized_device();
        let previous = registry.lock().expect("lock registry").sessions["adb:serial-A"].clone();
        let snapshot = snapshot_from_observation(&registry, Ok(String::new()), true, None);
        let device = snapshot
            .devices
            .first()
            .expect("disconnected device remains listed");
        assert_eq!(snapshot.observation, DiscoveryObservation::Fresh);
        assert_eq!(device.state, DeviceState::Disconnected);
        assert_eq!(device.freshness, ObservationFreshness::Current);
        assert_eq!(device.model, previous.model);
        assert!(registry
            .lock()
            .expect("lock registry")
            .resolve(&target_for(&previous))
            .is_err());
    }

    #[test]
    fn recovery_after_failed_observation_uses_a_new_generation() {
        let registry = registry_with_authorized_device();
        let previous = registry.lock().expect("lock registry").sessions["adb:serial-A"].clone();
        let failed =
            snapshot_from_observation(&registry, Err(ServerError::Unavailable), true, None);
        let recovered = snapshot_from_observation(
            &registry,
            Ok("serial-A\tdevice model:Pixel product:pixel transport_id:5\n".to_owned()),
            true,
            None,
        );
        let last_known = failed.devices.first().expect("last known device");
        let current = recovered.devices.first().expect("current device");
        assert_eq!(last_known.session_generation, previous.session_generation);
        assert_eq!(current.freshness, ObservationFreshness::Current);
        assert!(current.session_generation > last_known.session_generation);
        assert!(inspect_device(&registry, target_for(current)).is_ok());
        assert!(inspect_device(&registry, target_for(last_known)).is_err());
        assert!(registry
            .lock()
            .expect("lock registry")
            .resolve(&target_for(&previous))
            .is_err());
    }

    #[test]
    fn timeout_preserves_last_known_devices() {
        assert_failed_observation_preserves_last_known(ServerError::TimedOut);
    }

    #[test]
    fn invalid_or_partial_lists_cannot_disconnect_devices() {
        let registry = registry_with_authorized_device();
        for response in [
            "garbage",
            "\n",
            "bad;serial device\n",
            "a\tdevice\nbroken",
            "b\tdevice\nb\toffline\n",
        ] {
            let snapshot =
                snapshot_from_observation(&registry, Ok(response.to_owned()), true, None);
            assert_eq!(snapshot.observation, DiscoveryObservation::InvalidResponse);
            assert_eq!(snapshot.devices.len(), 1);
            assert_eq!(snapshot.devices[0].state, DeviceState::Authorized);
            assert_eq!(
                snapshot.devices[0].freshness,
                ObservationFreshness::LastKnown
            );
        }
    }

    #[test]
    fn changed_transport_invalidates_only_that_target() {
        let mut registry = DeviceRegistry::default();
        let old = registry
            .reconcile(parse_devices("a device transport_id:1\nb device transport_id:2").unwrap());
        registry
            .reconcile(parse_devices("a device transport_id:3\nb device transport_id:2").unwrap());
        assert!(registry.resolve(&target_for(&old[0])).is_err());
        assert!(registry.resolve(&target_for(&old[1])).is_ok());
    }
}
