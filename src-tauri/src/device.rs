use serde::Serialize;
use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub state: DeviceState,
    pub model: Option<String>,
    pub product: Option<String>,
    pub transport_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceState {
    Authorized,
    Unauthorized,
    Offline,
    Bootloader,
    Unknown(String),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSnapshot {
    pub adb_available: bool,
    pub adb_version: Option<String>,
    pub devices: Vec<Device>,
    pub message: Option<String>,
}

pub fn discover_devices() -> Result<DeviceSnapshot, String> {
    let Some(adb) = find_adb() else {
        return Ok(DeviceSnapshot {
            adb_available: false,
            adb_version: None,
            devices: Vec::new(),
            message: Some("Android Platform Tools (adb) were not found. Configure a verified adb path or install the official Platform Tools.".into()),
        });
    };

    let version = run_adb(&adb, [OsString::from("version")])
        .ok()
        .and_then(|output| output.lines().next().map(str::to_owned));

    // `adb devices` may start the local ADB server through the official client.
    // It does not kill or replace an existing server; server conflict handling
    // remains an explicit follow-up before connection-management features.
    let output = run_adb(&adb, [OsString::from("devices"), OsString::from("-l")])
        .map_err(|error| format!("Could not query ADB devices: {error}"))?;
    let devices = parse_devices(&output);

    Ok(DeviceSnapshot {
        adb_available: true,
        adb_version: version,
        devices,
        message: None,
    })
}

fn find_adb() -> Option<PathBuf> {
    if let Some(configured) = env::var_os("FOURUTOOLS_ADB_PATH") {
        let path = PathBuf::from(configured);
        if path.is_file() {
            return Some(path);
        }
        return None;
    }

    let name = if cfg!(windows) { "adb.exe" } else { "adb" };
    if let Ok(exe) = env::current_exe() {
        for candidate in [
            exe.parent().map(|p| p.join("resources").join(name)),
            exe.parent().map(|p| p.join(name)),
        ]
        .into_iter()
        .flatten()
        {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    env::split_paths(&env::var_os("PATH")?).map(|dir| dir.join(name)).find(|p| p.is_file())
}

fn run_adb<I>(adb: &Path, args: I) -> Result<String, String>
where
    I: IntoIterator<Item = OsString>,
{
    let output = Command::new(adb)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| error.to_string())?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(redact_line(stderr.lines().next().unwrap_or("ADB command failed")));
    }

    if output.stdout.len() > 1024 * 1024 {
        return Err("ADB returned more than the 1 MiB discovery output limit".into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn redact_line(line: &str) -> String {
    line.chars().take(240).collect()
}

fn parse_devices(output: &str) -> Vec<Device> {
    output
        .lines()
        .skip_while(|line| !line.trim().starts_with("List of devices attached"))
        .skip(1)
        .filter_map(parse_device_line)
        .collect()
}

fn parse_device_line(line: &str) -> Option<Device> {
    let mut parts = line.split_whitespace();
    let id = parts.next()?;
    if id == "*" {
        return None;
    }
    let raw_state = parts.next()?;
    let state = match raw_state {
        "device" => DeviceState::Authorized,
        "unauthorized" => DeviceState::Unauthorized,
        "offline" => DeviceState::Offline,
        "bootloader" => DeviceState::Bootloader,
        other => DeviceState::Unknown(other.to_owned()),
    };

    let mut model = None;
    let mut product = None;
    let mut transport_id = None;
    for field in parts {
        if let Some(value) = field.strip_prefix("model:") {
            model = Some(value.to_owned());
        } else if let Some(value) = field.strip_prefix("product:") {
            product = Some(value.to_owned());
        } else if let Some(value) = field.strip_prefix("transport_id:") {
            transport_id = Some(value.to_owned());
        }
    }

    Some(Device { id: id.to_owned(), state, model, product, transport_id })
}

