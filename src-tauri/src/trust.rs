//! Local integrity evidence. A valid OS signature is not a vendor allowlist.
use crate::{process::CancellationToken, store::Result, tools::digest};
use std::{collections::BTreeMap, path::Path};
pub type Companions = BTreeMap<String, String>;
pub fn companions(exe: &Path, tool: &str, c: &CancellationToken) -> Result<Companions> {
    let dir = exe.parent().ok_or("invalid")?;
    let mut out = Companions::new();
    // Windows resolves adjacent libraries at launch. Record the whole local
    // DLL set to detect additions as well as a changed or removed file.
    if cfg!(windows) {
        for e in std::fs::read_dir(dir).map_err(|_| "io")? {
            let path = e.map_err(|_| "io")?.path();
            if !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("dll"))
            {
                continue;
            }
            if out.len() >= 128 {
                return Err("limit");
            }
            let key = path.file_name().and_then(|v| v.to_str()).ok_or("invalid")?;
            out.insert(key.to_owned(), digest(&path, c)?);
        }
    }
    if tool == "scrcpy" {
        for name in ["scrcpy-server", "scrcpy-server.jar"] {
            let p = dir.join(name);
            if p.try_exists().map_err(|_| "io")? {
                out.insert(name.into(), digest(&p, c)?);
            }
        }
    }
    Ok(out)
}

#[cfg(windows)]
pub fn authenticode(exe: &Path) -> Option<bool> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Security::WinTrust::*;
    let path: Vec<_> = exe.as_os_str().encode_wide().chain([0]).collect();
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: path.as_ptr(),
        ..Default::default()
    };
    let mut data = WINTRUST_DATA {
        cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: path, file and the matching WTD_CHOICE_FILE union remain live
    // for the synchronous call. No retained state, network or interactive UI.
    let status = unsafe {
        WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            std::ptr::from_mut(&mut data).cast(),
        )
    };
    Some(status == 0)
}
#[cfg(not(windows))]
pub fn authenticode(_: &Path) -> Option<bool> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changes_in_server_or_companion_set_are_detected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("scrcpy");
        let server = dir.path().join("scrcpy-server");
        let c = CancellationToken::default();
        let before = companions(&path, "scrcpy", &c).unwrap();
        std::fs::write(&server, b"one").unwrap();
        let original = companions(&path, "scrcpy", &c).unwrap();
        assert_ne!(before, original);
        std::fs::write(&server, b"two").unwrap();
        assert_ne!(original, companions(&path, "scrcpy", &c).unwrap());
    }
}
