//! OS-visible portable devices are independent of ADB authorizations.
use crate::store::Result;
#[tauri::command]
pub async fn portable_count() -> Result<usize> {
    tauri::async_runtime::spawn_blocking(count)
        .await
        .map_err(|_| "internal")?
}
#[cfg(windows)]
fn count() -> Result<usize> {
    use windows::Win32::{
        Devices::PortableDevices::{IPortableDeviceManager, PortableDeviceManager},
        System::Com::*,
    };
    // SAFETY: this worker owns one balanced COM initialization. The interface
    // is dropped on this thread before uninitialization. A null array requests
    // only a count, so no PnP IDs cross IPC or require COM allocator cleanup.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .map_err(|_| "unsupported")?;
        let result = (|| {
            let manager: IPortableDeviceManager =
                CoCreateInstance(&PortableDeviceManager, None, CLSCTX_INPROC_SERVER)
                    .map_err(|_| "unsupported")?;
            manager.RefreshDeviceList().map_err(|_| "unsupported")?;
            let mut n = 0;
            manager
                .GetDevices(std::ptr::null_mut(), &mut n)
                .map_err(|_| "unsupported")?;
            Ok(n as usize)
        })();
        CoUninitialize();
        result
    }
}
#[cfg(target_os = "linux")]
fn count() -> Result<usize> {
    let dir = std::path::PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").ok_or("unsupported")?)
        .join("gvfs");
    let mounts = std::fs::read_dir(dir).map_err(|_| "unsupported")?;
    Ok(mounts
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("mtp:"))
        .count())
}
#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "requires desktop session and attached portable device"]
    fn portable_attached() {
        assert!(super::count().unwrap() > 0)
    }
}
