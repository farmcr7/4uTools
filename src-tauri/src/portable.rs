//! OS-visible portable devices are independent of ADB authorizations.
mod supervisor;
mod tree;
use crate::store::Result;
use supervisor::Task;
pub(crate) use supervisor::{execute, Journal, Slot};
#[tauri::command]
pub async fn portable_count(app: tauri::AppHandle) -> Result<usize> {
    observe(app, |_, _| count()).await
}
#[tauri::command]
pub async fn portable_roots(app: tauri::AppHandle) -> Result<Value> {
    observe(app, tree::roots).await
}
async fn observe<T: Send + 'static>(
    app: tauri::AppHandle,
    read: fn(&CancellationToken, std::time::Instant) -> Result<T>,
) -> Result<T> {
    use std::time::{Duration, Instant};
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || {
        let queue = app.state::<crate::engine::Queue>();
        queue.idle(|| {
            let token = CancellationToken::default();
            let worker = token.clone();
            let until = Instant::now() + Duration::from_secs(15);
            supervisor::supervise(
                &queue.provider,
                &token,
                until,
                move || read(&worker, until),
                || {},
            )
        })
    })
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

#[cfg(test)]
mod workspace_checks {
    use super::*;
    use crate::{
        device::{discover_devices, DeviceRegistry, DeviceState, DeviceTarget},
        engine::{Queue, Request},
        files::Plans,
        store::Store,
        tools::Tool,
    };
    use std::sync::{Arc, Mutex};

    // Opt-in read paths only. Use an ephemeral store, never the application
    // profile. Do not print names, serials, paths or package inventory.
    fn read(
        db: &Store,
        registry: &Arc<Mutex<DeviceRegistry>>,
        target: Option<DeviceTarget>,
        kind: &str,
        data: Value,
    ) -> Result<Value> {
        assert!(matches!(
            kind,
            "portableBrowse" | "facts" | "browse" | "packages"
        ));
        Job {
            db,
            queue: &Queue::default(),
            plans: &Plans::default(),
            devices: registry.clone(),
            emit: &|_, _| {},
            id: uuid::Uuid::new_v4().to_string(),
            request: Request {
                kind: kind.into(),
                target,
                data,
                confirmed: false,
            },
            cancel: Default::default(),
        }
        .execute()
    }
    #[test]
    #[ignore = "read-only, one authorized Android and explicitly pinned SDK adb"]
    fn workspace_adb_readonly() -> Result<()> {
        let expected = std::env::var("FOURUTOOLS_TEST_ADB_SHA256").map_err(|_| "missing")?;
        let adb = Tool::candidate("adb", false)?;
        assert!(adb.hash == expected.to_lowercase());
        let db = Store::open(Path::new(":memory:"))?;
        let registry = Arc::new(Mutex::new(DeviceRegistry::default()));
        let snap = discover_devices(&registry);
        assert_eq!(snap.devices.len(), 1);
        let d = &snap.devices[0];
        assert!(d.state == DeviceState::Authorized);
        let run = |kind, data| {
            read(
                &db,
                &registry,
                Some(DeviceTarget {
                    device_id: d.device_id.clone(),
                    session_generation: d.session_generation,
                }),
                kind,
                data,
            )
        };
        assert!(matches!(run("packages", Value::Null), Err("missing")));
        adb.approve(&db)?;
        Tool::load(&db, "adb")?.verified(&Default::default())?;
        let facts = run("facts", Value::Null)?;
        assert!(facts["model"].is_string() && facts["api"].is_string());
        println!(
            "Facts returned. Pixel 5 Android 14 API 34 match {}",
            facts["model"] == "Pixel 5" && facts["android"] == "14" && facts["api"] == "34"
        );
        let inventory = run("packages", Value::Null)?;
        let packages = inventory.as_array().ok_or("invalid")?;
        assert!(
            !packages.is_empty()
                && packages
                    .iter()
                    .all(|r| r["name"].is_string() && r["system"].is_boolean())
        );
        println!("Package inventory rows {}", packages.len());
        let list = run("browse", json!({"path":""}))?;
        println!(
            "Shared root rows {}",
            list.as_array().ok_or("invalid")?.len()
        );
        Ok(())
    }
    #[test]
    #[ignore = "read-only metadata from exactly one portable device and one storage"]
    fn workspace_portable_readonly() -> Result<()> {
        let db = Store::open(Path::new(":memory:"))?;
        let registry = Arc::new(Mutex::new(DeviceRegistry::default()));
        let cancel = CancellationToken::default();
        let worker = cancel.clone();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(15);
        let mut list = supervisor::supervise(
            &Arc::new(Slot::default()),
            &cancel,
            until,
            move || tree::roots(&worker, until),
            || {},
        )?;
        let mut keys = Vec::new();
        for level in ["devices", "storage", "entries"] {
            let rows = list["rows"].as_array().ok_or("invalid")?;
            println!("Portable {level} count {}", rows.len());
            if level == "entries" {
                break;
            }
            if rows.len() != 1 || rows[0]["dir"] != true {
                return Err("target");
            }
            keys.push(rows[0]["key"].as_str().ok_or("invalid")?.to_owned());
            list = read(&db, &registry, None, "portableBrowse", json!({"keys":keys}))?;
        }
        Ok(())
    }
}
use crate::{engine::Job, process::CancellationToken};
use serde_json::{json, Value};
use std::path::Path;

// The renderer never supplies a shell namespace object, source path or destination.
fn import_stream(
    mut source: impl std::io::Read,
    expected: u64,
    dest: &Path,
    c: &CancellationToken,
    journal: &Journal,
    progress: impl Fn(usize, usize),
    recheck: impl FnOnce(&[u8]) -> Result<()>,
) -> Result<()> {
    use sha2::{Digest, Sha256};
    use std::io::{Read, Seek, Write};
    let root = dest.parent().ok_or("invalid")?;
    if dest.try_exists().map_err(|_| "io")? {
        return Err("conflict");
    }
    let mut temp = tempfile::NamedTempFile::new_in(root).map_err(tree::io_error)?;
    let mut hash = Sha256::new();
    let mut size = 0u64;
    let mut block = [0; 65536];
    let mut next = 0;
    loop {
        if c.is_cancelled() {
            return Err("cancelled");
        }
        let n = source.read(&mut block).map_err(|_| "io")?;
        if c.is_cancelled() {
            return Err("cancelled");
        }
        if n == 0 {
            break;
        }
        size = size.checked_add(n as u64).ok_or("limit")?;
        if size > expected {
            return Err("verify");
        }
        temp.write_all(&block[..n]).map_err(tree::io_error)?;
        hash.update(&block[..n]);
        if size >= next || size == expected {
            progress(size as usize, expected as usize);
            next = size.saturating_add(1024 * 1024);
        }
    }
    if size != expected {
        return Err("verify");
    }
    temp.as_file()
        .sync_all()
        .and_then(|_| temp.rewind())
        .map_err(tree::io_error)?;
    let mut check = Sha256::new();
    loop {
        if c.is_cancelled() {
            return Err("cancelled");
        }
        let n = temp.read(&mut block).map_err(|_| "io")?;
        if n == 0 {
            break;
        }
        check.update(&block[..n]);
    }
    let expected_hash = hash.finalize();
    if expected_hash != check.finalize() {
        return Err("verify");
    }
    if c.is_cancelled() {
        return Err("cancelled");
    }
    let name = dest.file_name().and_then(|n| n.to_str()).ok_or("invalid")?;
    if crate::files::safe_local(root, name)? != dest {
        return Err("restricted");
    }
    recheck(&expected_hash)?;
    if c.is_cancelled() {
        return Err("cancelled");
    }
    if crate::files::safe_local(root, name)? != dest {
        return Err("restricted");
    }
    journal.writing();
    temp.persist_noclobber(dest)
        .map_err(|e| tree::io_error(e.error))?;
    let actual = crate::files::safe_local(root, name)?;
    let mut published = crate::tools::open_regular(&actual)?;
    let mut hash = Sha256::new();
    loop {
        if c.is_cancelled() {
            return Err("cancelled");
        }
        let n = published.read(&mut block).map_err(tree::io_error)?;
        if n == 0 {
            break;
        }
        hash.update(&block[..n]);
    }
    if hash.finalize() != expected_hash {
        return Err("verify");
    }
    journal.verified();
    Ok(())
}
fn receive(
    j: &Task,
    name: &str,
    size: u64,
    input: impl std::io::Read,
    recheck: impl FnOnce(&[u8]) -> Result<()>,
) -> Result<Value> {
    j.check()?;
    crate::files::validate(name)?;
    if name.contains('/') {
        return Err("invalid");
    }
    let folder = rfd::FileDialog::new().pick_folder().ok_or("cancelled")?;
    j.check()?;
    #[cfg(target_os = "linux")]
    tree::native::local_only(&folder)?;
    let dest = crate::files::safe_local(&folder, name)?;
    j.check()?;
    crate::confirm_with(
        &j.words,
        "portableImport",
        "portableWarn",
        &format!("{}\n{} B", dest.display(), size),
    )?;
    j.check()?;
    import_stream(
        input,
        size,
        &dest,
        &j.cancel,
        &j.journal,
        |done, total| j.progress(done, total),
        recheck,
    )?;
    Ok(json!({"count":1,"destination":dest}))
}
#[cfg(target_os = "linux")]
fn import(j: &Task) -> Result<Value> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let provider = tree::native::Backend::new()?;
    if mounted(&provider.root)? == 0 {
        return Err("unsupported");
    }
    j.check()?;
    let path = rfd::FileDialog::new()
        .set_directory(&provider.root)
        .pick_file()
        .ok_or("cancelled")?;
    j.check()?;
    let (file, key) = provider.pick(&path)?;
    let name = path.file_name().and_then(|n| n.to_str()).ok_or("invalid")?;
    let size = file.metadata().map_err(tree::io_error)?.len();
    receive(j, name, size, file, |expected| {
        j.check()?;
        let (mut current, identity) = provider.pick(&path)?;
        if identity != key {
            return Err("portableLost");
        }
        let mut buf = [0; 65536];
        let mut hash = Sha256::new();
        let mut left = size;
        loop {
            j.check()?;
            let n = current.read(&mut buf).map_err(|_| "portableLost")?;
            if n == 0 {
                break;
            }
            left = left.checked_sub(n as u64).ok_or("verify")?;
            hash.update(&buf[..n]);
        }
        if left != 0 || &hash.finalize()[..] != expected {
            return Err("verify");
        }
        provider.mounted()
    })
}
#[cfg(windows)]
fn import(j: &Task) -> Result<Value> {
    use windows::Win32::{
        System::{Com::*, SystemServices::*},
        UI::Shell::*,
    };
    struct Stream(IStream);
    impl std::io::Read for Stream {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let mut n = 0;
            let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
            // SAFETY: the live IStream and writable slice remain in this STA for the call.
            unsafe { self.0.Read(buf.as_mut_ptr().cast(), len, Some(&mut n)) }
                .ok()
                .map_err(|_| std::io::Error::other("stream"))?;
            if n > len {
                return Err(std::io::Error::other("size"));
            }
            Ok(n as usize)
        }
    }
    // SAFETY: every COM object dies on this thread before the balanced uninitialize.
    // The chosen virtual item is bound once. We never re-open by display name.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|_| "unsupported")?;
        let result = (|| {
            let picker: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
                    .map_err(|_| "unsupported")?;
            picker
                .SetOptions(
                    FOS_FILEMUSTEXIST
                        | FOS_DONTADDTORECENT
                        | FOS_NOCHANGEDIR
                        | FOS_SUPPORTSTREAMABLEITEMS
                        | FOS_NODEREFERENCELINKS,
                )
                .map_err(|_| "unsupported")?;
            j.check()?;
            picker.Show(None).map_err(|e| {
                if e.code().0 as u32 == 0x800704c7 {
                    "cancelled"
                } else {
                    "unsupported"
                }
            })?;
            j.check()?;
            let item = picker.GetResult().map_err(|_| "unsupported")?;
            let attrs = item
                .GetAttributes(SFGAO_FILESYSTEM | SFGAO_FOLDER | SFGAO_STREAM)
                .map_err(|_| "unsupported")?;
            if attrs != SFGAO_STREAM {
                return Err("unsupported");
            }
            let raw = item
                .GetDisplayName(SIGDN_PARENTRELATIVEEDITING)
                .map_err(|_| "unsupported")?;
            if raw.is_null() {
                return Err("invalid");
            }
            let name = raw.to_string();
            CoTaskMemFree(Some(raw.as_ptr().cast()));
            j.check()?;
            let stream: IStream = item
                .BindToHandler(None, &BHID_Stream)
                .map_err(|_| "unsupported")?;
            j.check()?;
            let mut info = STATSTG::default();
            stream
                .Stat(&mut info, STATFLAG_NONAME)
                .map_err(|_| "unsupported")?;
            receive(
                j,
                &name.map_err(|_| "invalid")?,
                info.cbSize,
                Stream(stream),
                |_| Ok(()), // Shell streams can be single-use. Only local bytes are reread.
            )
        })();
        CoUninitialize();
        result
    }
}
#[cfg(test)]
mod import_tests {
    use super::*;
    #[test]
    fn short_overlong_cancelled_and_conflicting_imports_do_not_publish() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("sample");
        let copy = |n, c: &CancellationToken| {
            import_stream(
                &b"data"[..],
                n,
                &p,
                c,
                &Journal::default(),
                |_, _| {},
                |_| Ok(()),
            )
        };
        let c = CancellationToken::default();
        for n in [3, 5] {
            assert_eq!(copy(n, &c), Err("verify"));
        }
        assert_eq!(
            import_stream(
                &b"data"[..],
                4,
                &p,
                &c,
                &Journal::default(),
                |_, _| c.cancel(),
                |_| Ok(())
            ),
            Err("cancelled")
        );
        for issue in ["portableLost", "verify"] {
            assert_eq!(
                import_stream(
                    &b"data"[..],
                    4,
                    &p,
                    &CancellationToken::default(),
                    &Journal::default(),
                    |_, _| {},
                    |_| Err(issue)
                ),
                Err(issue)
            );
        }
        assert_eq!(d.path().read_dir().unwrap().count(), 0);
        let fresh = CancellationToken::default();
        copy(4, &fresh).unwrap();
        assert_eq!(copy(4, &fresh), Err("conflict"));
        assert_eq!(std::fs::read(p).unwrap(), b"data");
    }
}
#[cfg(target_os = "linux")]
fn count() -> Result<usize> {
    let provider = tree::native::Backend::new()?;
    let count = mounted(&provider.root)?;
    provider.mounted()?;
    Ok(count)
}
#[cfg(any(test, target_os = "linux"))]
fn mounted(dir: &std::path::Path) -> Result<usize> {
    let mut count = 0;
    for entry in std::fs::read_dir(dir).map_err(|_| "unsupported")? {
        let entry = entry.map_err(|_| "io")?;
        if entry.file_name().to_string_lossy().starts_with("mtp:")
            && entry.file_type().map_err(|_| "io")?.is_dir()
        {
            count += 1;
        }
    }
    Ok(count)
}
#[cfg(test)]
mod tests {
    #[test]
    fn missing_mount_directory_is_not_an_empty_list() {
        let d = tempfile::tempdir().unwrap();
        assert!(super::mounted(&d.path().join("missing")).is_err());
        assert_eq!(super::mounted(d.path()), Ok(0));
        #[cfg(unix)]
        {
            std::fs::write(d.path().join("mtp:file"), b"").unwrap();
            std::fs::create_dir(d.path().join("mtp:folder")).unwrap();
            std::os::unix::fs::symlink(d.path(), d.path().join("mtp:link")).unwrap();
            assert_eq!(super::mounted(d.path()), Ok(1));
        }
    }
    #[test]
    #[ignore = "requires desktop session and attached portable device"]
    fn portable_attached() {
        assert!(super::count().unwrap() > 0)
    }
}
