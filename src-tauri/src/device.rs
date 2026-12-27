use crate::{
    adb_server::{discover_device_list, ServerError},
    errors::{AppError, ErrorCode},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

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
    pub usb: bool,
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
                        && existing.state == device.state
                        && existing.product == device.product
                        && existing.model == device.model
                        && existing.usb == device.usb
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
    static OBSERVE: Mutex<()> = Mutex::new(());
    let _guard = OBSERVE.lock().unwrap_or_else(|e| e.into_inner());
    snapshot_from_observation(
        registry,
        discover_device_list(),
        crate::tools::detect("adb").is_some(),
        None,
    )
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

fn parse_devices(output: &str) -> Result<Vec<Device>, ServerError> {
    // Reject the whole observation if even one row is ambiguous. Dropping rows
    // would turn invalid data into evidence that a known device disappeared.
    let mut devices = BTreeMap::new();
    let mut transports = std::collections::BTreeSet::new();
    for line in output.lines() {
        let device = parse_device_line(line).ok_or(ServerError::Protocol)?;
        if let Some(id) = &device.transport_id {
            if !transports.insert(id.clone()) {
                return Err(ServerError::Protocol);
            }
        }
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
        "recovery" | "sideload" => DeviceState::Unknown,
        "unknown" | "connecting" | "authorizing" | "rescue" | "detached" => DeviceState::Unknown,
        "no" if fields.next() == Some("permissions") => DeviceState::Unknown,
        _ => return None,
    };
    let mut model = None;
    let mut product = None;
    let mut transport_id = None;
    let mut usb = false;
    for field in fields {
        if field.starts_with("usb:") {
            usb = true;
        } else if let Some(value) = field.strip_prefix("model:") {
            if model.is_some() {
                return None;
            }
            model = Some(bounded_attribute(value)?);
        } else if let Some(value) = field.strip_prefix("product:") {
            if product.is_some() {
                return None;
            }
            product = Some(bounded_attribute(value)?);
        } else if let Some(value) = field.strip_prefix("transport_id:") {
            if transport_id.is_some() || !value.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            transport_id = Some(value.parse::<std::num::NonZeroU64>().ok()?.to_string());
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
        usb,
    })
}

pub(crate) fn valid_serial(serial: &str) -> bool {
    !serial.is_empty()
        && !serial.starts_with('-')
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
    fn rejects_ambiguous_transport_routes_and_marks_previous_devices_stale() {
        for list in [
            "a device transport_id:5\nb device transport_id:05",
            "a device transport_id:1 transport_id:2",
            "a device transport_id:0",
            "a device transport_id:+5",
            "-d device transport_id:1",
        ] {
            let registry = registry_with_authorized_device();
            let snap = snapshot_from_observation(&registry, Ok(list.to_owned()), true, None);
            assert_eq!(snap.observation, DiscoveryObservation::InvalidResponse);
            assert_eq!(snap.devices.len(), 1);
            let d = &snap.devices[0];
            assert_eq!(d.freshness, ObservationFreshness::LastKnown);
            assert!(registry.lock().unwrap().resolve(&target_for(d)).is_err());
        }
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
    fn authorization_loss_permanently_invalidates_previous_selection() {
        let mut registry = DeviceRegistry::default();
        let d = registry
            .reconcile(parse_devices("a device transport_id:5").unwrap())
            .remove(0);
        let target = target_for(&d);
        registry.reconcile(parse_devices("a unauthorized transport_id:5").unwrap());
        registry.reconcile(parse_devices("a device transport_id:5").unwrap());
        assert!(registry.resolve(&target).is_err());
    }
    #[test]
    fn changed_identity_retires_authorization() {
        let mut r = DeviceRegistry::default();
        for (i, (m, p)) in [("A", "X"), ("B", "X"), ("B", "Y")].into_iter().enumerate() {
            let found = parse_devices(&format!(
                "fixture device model:{m} product:{p} transport_id:1\n"
            ))
            .unwrap();
            assert_eq!(r.reconcile(found)[0].session_generation, i as u64 + 1);
        }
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
    fn identical_models_over_usb_and_wireless_never_exchange_targets() {
        let mut r = DeviceRegistry::default();
        let wireless = "192.0.2.1:5555 device model:Fixture transport_id:2";
        let both = format!("usb-demo device usb:1 model:Fixture transport_id:1\n{wireless}");
        let snapshot = r.reconcile(parse_devices(&both).unwrap());
        let usb = target_for(snapshot.iter().find(|d| d.usb).unwrap());
        let wifi = target_for(snapshot.iter().find(|d| !d.usb).unwrap());
        r.reconcile(parse_devices(wireless).unwrap());
        assert!(r.resolve(&usb).is_err());
        assert!(r.resolve(&wifi).is_ok());
        r.reconcile(parse_devices(&both).unwrap());
        assert!(r.resolve(&usb).is_err());
        assert!(r.resolve(&wifi).is_ok());
        r.preserve_last_known();
        assert!(r.resolve(&wifi).is_err());
        r.reconcile(parse_devices(&both).unwrap());
        assert!(r.resolve(&wifi).is_err());
        for malformed in ["a device model:A model:B", "a device product: product:B"] {
            assert!(parse_devices(malformed).is_err());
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
