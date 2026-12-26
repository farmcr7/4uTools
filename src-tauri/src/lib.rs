mod adb_server;
mod device;
mod errors;
mod process;

use device::{
    discover_devices, inspect_device as inspect_registered_device, Device, DeviceRegistry,
    DeviceSnapshot, DeviceTarget,
};
use errors::{AppError, ErrorCode};
use std::sync::{Arc, Mutex};
use tauri::State;

#[derive(Default)]
struct AppState {
    devices: Arc<Mutex<DeviceRegistry>>,
}

#[tauri::command]
async fn list_devices(state: State<'_, AppState>) -> Result<DeviceSnapshot, AppError> {
    let registry = Arc::clone(&state.devices);
    tauri::async_runtime::spawn_blocking(move || discover_devices(&registry))
        .await
        .map_err(|_| AppError::new(ErrorCode::InternalError))
}

#[tauri::command]
fn inspect_device(target: DeviceTarget, state: State<'_, AppState>) -> Result<Device, AppError> {
    inspect_registered_device(&state.devices, target)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![list_devices, inspect_device])
        .run(tauri::generate_context!())
        .expect("4uTools desktop runtime failed");
}
