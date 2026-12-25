mod device;

use device::{discover_devices, DeviceSnapshot};

#[tauri::command]
async fn list_devices() -> Result<DeviceSnapshot, String> {
    tauri::async_runtime::spawn_blocking(discover_devices)
        .await
        .map_err(|error| format!("Device discovery task failed: {error}"))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![list_devices])
        .run(tauri::generate_context!())
        .expect("4uTools desktop runtime failed");
}
