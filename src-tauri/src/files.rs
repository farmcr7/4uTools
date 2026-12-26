use crate::{
    device::DeviceTarget, engine::Job, process::CancellationToken, store::Result, tools::digest,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};
const LIMIT: usize = 4096;
const ROOT: &str = "/sdcard";
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
struct Entry {
    path: String,
    size: u64,
    dir: bool,
    sha256: String,
}
#[derive(Serialize, Deserialize)]
struct Manifest {
    version: u32,
    entries: Vec<Entry>,
}
struct Plan {
    token: String,
    target: DeviceTarget,
    kind: String,
    items: Vec<Item>,
    root: PathBuf,
}
struct Item {
    entry: Entry,
    local: PathBuf,
    remote: String,
    prior: Option<String>,
}
#[derive(Default)]
pub struct Plans(Mutex<Option<Plan>>);

fn validate(rel: &str) -> Result<()> {
    if rel.len() > 2048 || rel.split('/').count() > 48 {
        return Err("limit");
    }
    for name in rel.split('/') {
        let stem = name
            .split('.')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        if name.is_empty()
            || name.len() > 255
            || name.ends_with(['.', ' '])
            || name.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
            || name.chars().any(|c| {
                c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            })
            || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4)
        {
            return Err("invalid");
        }
    }
    let lower = rel.to_lowercase();
    if ["android/data", "android/obb"]
        .iter()
        .any(|s| lower == *s || lower.starts_with(&format!("{s}/")))
    {
        return Err("restricted");
    }
    Ok(())
}
fn remote(rel: &str) -> Result<String> {
    if rel.is_empty() {
        return Ok(ROOT.into());
    }
    validate(rel)?;
    Ok(format!("{ROOT}/{rel}"))
}
fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
fn string(p: &Path) -> Result<&str> {
    p.to_str().ok_or("invalid")
}
fn safe_local(base: &Path, rel: &str) -> Result<PathBuf> {
    validate(rel)?;
    let mut p = base.to_owned();
    for name in rel.split('/') {
        p.push(name);
        match p.symlink_metadata() {
            Ok(m) => {
                if m.is_symlink() || !(m.is_dir() || m.is_file()) {
                    return Err("restricted");
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if m.file_attributes() & 0x400 != 0 {
                        return Err("restricted");
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => return Err("io"),
        }
    }
    Ok(p)
}
fn local_hash(p: &Path, c: &CancellationToken) -> Result<Option<String>> {
    if p.try_exists().map_err(|_| "io")? {
        Ok(Some(digest(p, c)?))
    } else {
        Ok(None)
    }
}
/// Opt-in only. Uses one authorized device and an exclusively created disposable directory.
/// Never print serials, inventories, command output or device paths.
#[cfg(test)]
mod hardware {
    use super::*;
    use crate::{
        device::*,
        engine::{Queue, Request},
        store::Store,
        tools::Tool,
    };
    use std::sync::Arc;
    #[test]
    #[ignore = "requires explicit opt-in and one authorized test phone"]
    fn android_roundtrip() {
        let expected = std::env::var("FOURUTOOLS_TEST_ADB_SHA256").expect("verify adb first");
        let adb = Tool::candidate("adb", false).unwrap();
        assert_eq!(adb.hash, expected.to_lowercase());
        let db = Store::open(Path::new(":memory:")).unwrap();
        adb.approve(&db).unwrap();
        let devices = Arc::new(Mutex::new(DeviceRegistry::default()));
        let snap = discover_devices(&devices);
        assert_eq!(snap.devices.len(), 1);
        let d = &snap.devices[0];
        assert_eq!(d.state, DeviceState::Authorized);
        if let Ok(expected) = std::env::var("FOURUTOOLS_TEST_EMULATOR") {
            assert!(expected.starts_with("emulator-") && expected == d.serial);
        }
        let target = DeviceTarget {
            device_id: d.device_id.clone(),
            session_generation: d.session_generation,
        };
        let mut j = Job {
            db: &db,
            queue: &Queue::default(),
            plans: &Plans::default(),
            devices,
            emit: &|_, _| {},
            id: uuid::Uuid::new_v4().to_string(),
            request: Request {
                target: Some(target.clone()),
                confirmed: false,
                kind: "facts".into(),
                data: Value::Null,
            },
            cancel: Default::default(),
        };
        let facts = j.execute().unwrap();
        if std::env::var_os("FOURUTOOLS_TEST_EMULATOR").is_some() {
            if j.text(&["shell", "getprop", "ro.boot.qemu"]).unwrap() != "1" {
                assert_eq!(
                    j.text(&["shell", "getprop", "ro.kernel.qemu"]).unwrap(),
                    "1"
                );
            }
            let png = j.adb(&["exec-out", "screencap", "-p"], 30).unwrap();
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n") && png.ends_with(b"IEND\xaeB\x60\x82"));
            let logs = j
                .text(&["logcat", "-d", "-t", "200", "-v", "brief"])
                .unwrap();
            assert!(!logs.is_empty() && logs.len() <= 256 * 1024);
            println!("Emulator screenshot and bounded logcat received in memory");
        }
        for k in [
            "manufacturer",
            "model",
            "android",
            "api",
            "battery",
            "health",
            "charge",
            "capacity",
            "available",
            "resolution",
            "density",
            "uptime",
        ] {
            assert!(!facts[k].is_null(), "missing {k}")
        }
        println!(
            "Device facts present. Android {}, API {}",
            facts["android"], facts["api"]
        );
        j.request.kind = "packages".into();
        j.id = uuid::Uuid::new_v4().to_string();
        let packages = j.execute().unwrap();
        assert!(packages
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["system"] == true));
        drop(packages);
        println!("Inventory returned system packages");
        let rel = format!("Download/4uTools-test-{}", uuid::Uuid::new_v4());
        let dir = remote(&rel).unwrap();
        j.guard_path(&dir).unwrap();
        j.shell(&format!("mkdir {}", quote(&dir))).unwrap();
        let work = tempfile::tempdir().unwrap();
        let result = (|| -> Result<()> {
            let path = "sample file.txt";
            let local = work.path().join(path);
            write_new(&local, b"4uTools fixture\n")?;
            let mut entries = vec![];
            local_entries(work.path(), path.into(), &mut entries, &j.cancel)?;
            let entry = entries.remove(0);
            let transfer = |kind: &str, root: &Path, name: &str, entry: Entry| -> Result<()> {
                let remote = format!("{dir}/{name}");
                let item = Item {
                    local: root.join(&entry.path),
                    entry,
                    remote,
                    prior: None,
                };
                apply(
                    &j,
                    Plan {
                        token: String::new(),
                        kind: kind.into(),
                        target: target.clone(),
                        items: vec![item],
                        root: root.into(),
                    },
                )?;
                Ok(())
            };
            transfer("push", work.path(), path, entry.clone())?;
            println!("Verified push");
            let rows = j.list(&rel, false)?;
            if rows.len() != 1 || rows[0].size != entry.size {
                return Err("list");
            }
            if j.list(&rel, true)?.len() != 2 {
                return Err("recursive");
            }
            if j.list("", false)?.is_empty() {
                return Err("root");
            }
            println!("Verified root, directory and recursive listing");
            let base = work.path().join("backup");
            let files = base.join("files");
            transfer("backup", &files, path, entry)?;
            let mut m = manifest(&base, &j.cancel)?;
            println!("Verified selective backup and manifest");
            transfer("restore", &files, "restored.txt", m.entries.remove(0))?;
            println!("Verified restore");
            Ok(())
        })();
        for name in ["sample file.txt", "restored.txt"] {
            j.shell(&format!("rm -f {}", quote(&format!("{dir}/{name}"))))
                .unwrap();
        }
        j.shell(&format!("rmdir {}", quote(&dir))).unwrap();
        result.unwrap()
    }
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut file = fs::File::create_new(path).map_err(|_| "io")?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|_| "io")
}
pub fn inspect(j: &Job) -> Result<Value> {
    j.check()?;
    let base = rfd::FileDialog::new().pick_folder().ok_or("cancelled")?;
    let m = manifest(&base, &j.cancel)?;
    j.check()?;
    Ok(json!({"count":m.entries.len(),"items":m.entries}))
}
fn manifest(base: &Path, c: &CancellationToken) -> Result<Manifest> {
    let read = |name: &str| -> Result<Vec<u8>> {
        let p = safe_local(base, name)?;
        if fs::metadata(&p).map_err(|_| "verify")?.len() > 16 * 1024 * 1024 {
            return Err("limit");
        }
        fs::read(p).map_err(|_| "io")
    };
    let report: Value =
        serde_json::from_slice(&read("backup-report.json")?).map_err(|_| "verify")?;
    let m: Manifest = serde_json::from_slice(&read("manifest.json")?).map_err(|_| "verify")?;
    if m.version != 1
        || m.entries.is_empty()
        || m.entries.len() > LIMIT
        || report["verified"] != true
        || report["count"] != m.entries.len()
    {
        return Err("verify");
    }
    let mut seen = HashSet::new();
    for e in &m.entries {
        if c.is_cancelled() {
            return Err("cancelled");
        }
        validate(&e.path)?;
        if !seen.insert(e.path.to_lowercase()) {
            return Err("invalid");
        }
        let p = safe_local(base, &format!("files/{}", e.path))?;
        if e.dir {
            if !p.is_dir() || !e.sha256.is_empty() {
                return Err("verify");
            }
        } else if digest(&p, c)? != e.sha256 || fs::metadata(&p).map_err(|_| "io")?.len() != e.size
        {
            return Err("verify");
        }
    }
    if read("checksums/SHA256SUMS")? != checksums(&m.entries).as_bytes() {
        return Err("verify");
    }
    let meta: Value =
        serde_json::from_slice(&read("metadata/format.json")?).map_err(|_| "verify")?;
    if meta["version"] != 1 || meta["algorithm"] != "SHA-256" {
        return Err("verify");
    }
    Ok(m)
}
fn checksums(entries: &[Entry]) -> String {
    let mut list = String::new();
    for e in entries.iter().filter(|e| !e.dir) {
        list.push_str(&format!("{}  {}\n", e.sha256, e.path))
    }
    list
}
fn backup_index(root: &Path, entries: Vec<Entry>) -> Result<()> {
    for folder in ["metadata", "checksums"] {
        fs::create_dir(root.join(folder)).map_err(|_| "io")?
    }
    write_new(
        &root.join("checksums/SHA256SUMS"),
        checksums(&entries).as_bytes(),
    )?;
    write_new(
        &root.join("metadata/format.json"),
        br#"{"version":1,"transport":"adb","algorithm":"SHA-256"}"#,
    )?;
    let count = entries.len();
    let m = Manifest {
        version: 1,
        entries,
    };
    write_new(
        &root.join("manifest.json"),
        &serde_json::to_vec_pretty(&m).map_err(|_| "io")?,
    )?;
    write_new(
        &root.join("backup-report.json"),
        json!({"verified":true,"count":count})
            .to_string()
            .as_bytes(),
    )
}
impl Job<'_> {
    fn shell(&self, cmd: &str) -> Result<String> {
        self.text(&["shell", cmd])
    }
    fn guard_path(&self, path: &str) -> Result<()> {
        let mut current = ROOT.to_owned();
        let mut check = String::new();
        for name in path
            .strip_prefix(ROOT)
            .ok_or("invalid")?
            .split('/')
            .filter(|s| !s.is_empty())
        {
            current.push('/');
            current.push_str(name);
            check.push_str(&format!("[ ! -L {} ] && ", quote(&current)));
        }
        check.push_str("echo ok");
        if self.shell(&check)? != "ok" {
            return Err("restricted");
        }
        Ok(())
    }
    fn remote_hash(&self, path: &str) -> Result<Option<String>> {
        self.guard_path(path)?;
        let q = quote(path);
        let out=self.shell(&format!("if [ -f {q} ]; then sha256sum < {q}; elif [ ! -e {q} ]; then echo absent; else exit 1; fi"))?;
        if out == "absent" {
            return Ok(None);
        }
        let hash = out.split_whitespace().next().ok_or("verify")?;
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("verify");
        }
        Ok(Some(hash.to_lowercase()))
    }
    fn list(&self, rel: &str, recursive: bool) -> Result<Vec<Entry>> {
        let p = remote(rel)?;
        self.guard_path(&p)?;
        let q = quote(&p);
        let cmd = if recursive {
            format!("find {q} -print0")
        } else {
            format!("find {q}/ -mindepth 1 -maxdepth 1 -print0")
        };
        let data = String::from_utf8(self.adb(&["shell", &cmd], 60)?).map_err(|_| "invalid")?;
        if !data.is_empty() && !data.ends_with('\0') {
            return Err("verify");
        }
        let mut paths = Vec::new();
        for raw in data.split_terminator('\0') {
            let path = raw
                .strip_prefix("/sdcard/")
                .ok_or("invalid")?
                .trim_start_matches('/');
            if !recursive && matches!(path.to_lowercase().as_str(), "android/data" | "android/obb")
            {
                continue;
            }
            validate(path)?;
            let parent = path.rsplit_once('/').map_or("", |v| v.0);
            if if recursive {
                path != rel && !path.starts_with(&format!("{rel}/"))
            } else {
                parent != rel
            } {
                return Err("invalid");
            }
            paths.push(path);
            if paths.len() > LIMIT {
                return Err("limit");
            }
        }
        let mut entries = vec![];
        for chunk in paths.chunks(32) {
            let args = chunk
                .iter()
                .map(|p| quote(&format!("/sdcard/{p}")))
                .collect::<Vec<_>>()
                .join(" ");
            let out = self.shell(&format!("stat -c '%F|%s' {args}"))?;
            if out.lines().count() != chunk.len() {
                return Err("verify");
            }
            for (line, path) in out.lines().zip(chunk) {
                let (typ, size) = line.split_once('|').ok_or("invalid")?;
                let dir = match typ {
                    "directory" => true,
                    "regular file" | "regular empty file" => false,
                    _ => return Err("restricted"),
                };
                entries.push(Entry {
                    path: path.to_string(),
                    size: size.parse().map_err(|_| "invalid")?,
                    dir,
                    sha256: String::new(),
                });
            }
        }
        Ok(entries)
    }
}
fn local_entries(
    base: &Path,
    rel: String,
    items: &mut Vec<Entry>,
    c: &CancellationToken,
) -> Result<()> {
    if items.len() >= LIMIT {
        return Err("limit");
    }
    let p = safe_local(base, &rel)?;
    let m = p.metadata().map_err(|_| "io")?;
    let hash = if m.is_file() {
        digest(&p, c)?
    } else {
        String::new()
    };
    items.push(Entry {
        path: rel.clone(),
        size: m.len(),
        dir: m.is_dir(),
        sha256: hash,
    });
    if m.is_dir() {
        for f in fs::read_dir(p).map_err(|_| "io")? {
            let f = f.map_err(|_| "io")?;
            local_entries(
                base,
                format!("{rel}/{}", string(Path::new(&f.file_name()))?),
                items,
                c,
            )?
        }
    }
    Ok(())
}

pub fn workflow(j: &Job) -> Result<Value> {
    let req = &j.request;
    let plans = j.plans;
    if req.kind == "apply" {
        req.confirm()?;
        let plan = plans
            .0
            .lock()
            .map_err(|_| "internal")?
            .take()
            .ok_or("stale")?;
        if req.field("mode")? != plan.kind
            || req.field("token")? != plan.token
            || req.target.as_ref() != Some(&plan.target)
        {
            return Err("stale");
        }
        if plan.items.iter().any(|i| i.prior.is_some()) && !req.flag("overwrite") {
            return Err("conflict");
        }
        if plan.items.iter().any(|i| i.prior.is_some()) {
            let count = plan.items.iter().filter(|i| i.prior.is_some()).count();
            j.authorize(
                "overwrite",
                "transferWarn",
                &format!(
                    "{}\n{}\n{}",
                    plan.root.display(),
                    plan.items.first().ok_or("invalid")?.remote,
                    count
                ),
            )?;
        }
        return apply(j, plan);
    }
    let rel = req.field("path")?;
    let dest = remote(rel)?;
    if req.kind == "browse" {
        return Ok(json!(j.list(rel, false)?));
    }
    let kind = req.field("mode")?;
    let mut entries = vec![];
    let mut dialog = rfd::FileDialog::new();
    if matches!(kind, "backup" | "restore") {
        if let Some(dir) = j.db.get("backup")? {
            dialog = dialog.set_directory(dir)
        }
    }
    let mut root = match kind {
        "pull" | "backup" => {
            let selected: Vec<String> =
                serde_json::from_value(req.data["selected"].clone()).map_err(|_| "invalid")?;
            if selected.is_empty() || selected.len() > LIMIT {
                return Err("invalid");
            }
            let base = dialog.pick_folder().ok_or("cancelled")?;
            for path in selected {
                validate(&path)?;
                entries.extend(j.list(&path, true)?);
                if entries.len() > LIMIT {
                    return Err("limit");
                }
            }
            if kind == "backup" {
                base.join(format!("4uTools-{}", j.id))
            } else {
                base
            }
        }
        "push" | "folder" => {
            let picked = if kind == "folder" {
                vec![dialog.pick_folder().ok_or("cancelled")?]
            } else {
                dialog.pick_files().ok_or("cancelled")?
            };
            let base = picked
                .first()
                .and_then(|p| p.parent())
                .ok_or("invalid")?
                .to_owned();
            for p in picked {
                if p.parent() != Some(&base) {
                    return Err("invalid");
                }
                local_entries(
                    &base,
                    string(Path::new(p.file_name().ok_or("invalid")?))?.to_owned(),
                    &mut entries,
                    &j.cancel,
                )?;
            }
            base
        }
        "restore" => {
            let base = dialog.pick_folder().ok_or("cancelled")?;
            entries = manifest(&base, &j.cancel)?.entries;
            base.join("files")
        }
        _ => return Err("invalid"),
    };
    if entries.is_empty() {
        return Err("invalid");
    }
    if kind == "backup" {
        root = root.join("files")
    }
    let down = matches!(kind, "backup" | "pull");
    let mut items = Vec::new();
    let mut seen = HashSet::new();
    let mut preview = vec![];
    for (n, mut e) in entries.into_iter().enumerate() {
        if !seen.insert(e.path.to_lowercase()) {
            return Err("invalid");
        }
        let local = safe_local(&root, &e.path)?;
        let device = if down {
            remote(&e.path)?
        } else {
            remote(format!("{rel}/{}", e.path).trim_start_matches('/'))?
        };
        let prior = if e.dir {
            None
        } else if down {
            e.sha256 = j.remote_hash(&device)?.ok_or("stale")?;
            local_hash(&local, &j.cancel)?
        } else {
            j.remote_hash(&device)?
        };
        preview.push(json!({"path":e.path,"size":e.size,"conflict":prior.is_some(),"dir":e.dir}));
        items.push(Item {
            entry: e,
            local,
            remote: device,
            prior,
        });
        j.progress(n + 1, 0)
    }
    let token = uuid::Uuid::new_v4().to_string();
    let value = json!({"token":token,"items":preview,"root":root,"remote":dest,"mode":kind});
    *plans.0.lock().map_err(|_| "internal")? = Some(Plan {
        token,
        target: req.target.clone().ok_or("target")?,
        kind: kind.into(),
        items,
        root,
    });
    Ok(value)
}
fn apply(j: &Job, plan: Plan) -> Result<Value> {
    let down = matches!(plan.kind.as_str(), "backup" | "pull");
    let base = plan.root.parent().unwrap_or(&plan.root);
    if plan.kind == "backup" {
        fs::create_dir(base).map_err(|_| "conflict")?;
        fs::create_dir(&plan.root).map_err(|_| "io")?;
    }
    let total = plan.items.len();
    for (i, item) in plan.items.iter().enumerate() {
        j.refresh()?;
        j.progress(i, total);
        let p = safe_local(&plan.root, &item.entry.path)?;
        let dest = &item.remote;
        j.guard_path(dest)?;
        if down {
            let dir = if item.entry.dir {
                &p
            } else {
                p.parent().ok_or("invalid")?
            };
            fs::create_dir_all(dir).map_err(|_| "io")?;
            if !item.entry.dir {
                // adb pull may unlink and recreate the destination. Close the original
                // handle and verify the resulting path, never the old inode.
                let tmp = tempfile::NamedTempFile::new_in(dir)
                    .map_err(|_| "io")?
                    .into_temp_path();
                j.adb(&["pull", dest, string(&tmp)?], 1800)?;
                if digest(&tmp, &j.cancel)? != item.entry.sha256
                    || fs::metadata(&tmp).map_err(|_| "io")?.len() != item.entry.size
                {
                    return Err("verify");
                }
                j.refresh()?;
                if local_hash(&p, &j.cancel)? != item.prior {
                    return Err("conflict");
                }
                fs::OpenOptions::new()
                    .write(true)
                    .open(&tmp)
                    .map_err(|_| "io")?
                    .sync_all()
                    .map_err(|_| "io")?;
                if item.prior.is_some() {
                    tmp.persist(&p)
                } else {
                    tmp.persist_noclobber(&p)
                }
                .map_err(|_| "io")?;
                if digest(&p, &j.cancel)? != item.entry.sha256 {
                    return Err("verify");
                }
            }
        } else {
            let dir = if item.entry.dir {
                dest.as_str()
            } else {
                dest.rsplit_once('/').ok_or("invalid")?.0
            };
            j.shell(&format!("mkdir -p {}", quote(dir)))?;
            if !item.entry.dir {
                let temp = format!("{dir}/.4utools-{}.part", uuid::Uuid::new_v4());
                if digest(&item.local, &j.cancel)? != item.entry.sha256 {
                    return Err("verify");
                }
                j.adb(&["push", string(&p)?, &temp], 1800)?;
                if j.remote_hash(&temp)?.as_ref() != Some(&item.entry.sha256) {
                    return Err("verify");
                }
                if j.remote_hash(dest)? != item.prior {
                    return Err("conflict");
                }
                let flag = if item.prior.is_none() { "-n" } else { "-f" };
                j.shell(&format!(
                    "mv {flag} {} {} && [ ! -e {} ]",
                    quote(&temp),
                    quote(dest),
                    quote(&temp)
                ))?;
                if j.remote_hash(dest)?.as_ref() != Some(&item.entry.sha256) {
                    return Err("verify");
                }
            }
        }
        j.progress(i + 1, total);
    }
    j.refresh()?;
    if plan.kind == "backup" {
        backup_index(base, plan.items.into_iter().map(|i| i.entry).collect())?;
    }
    Ok(json!({"count":total}))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_escape_and_private_storage() {
        for s in [
            "../x",
            "a/../../x",
            "/etc",
            "x\\y",
            "a:ads",
            "con.txt",
            "Android/Data/a",
            "Android/obb",
            "a//b",
            "a\nb",
        ] {
            assert!(validate(s).is_err(), "{s}")
        }
        assert_eq!(quote("a'b"), "'a'\\''b'");
        assert!(validate("صور/صورة 1.jpg").is_ok())
    }
    #[test]
    fn incomplete_corrupt_and_modified_backups_fail() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        let c = CancellationToken::default();
        let files = p.join("files");
        fs::create_dir(&files).unwrap();
        fs::write(files.join("sample"), b"data").unwrap();
        let mut entries = vec![];
        local_entries(&files, "sample".into(), &mut entries, &c).unwrap();
        assert!(manifest(p, &c).is_err());
        backup_index(p, entries).unwrap();
        assert_eq!(manifest(p, &c).unwrap().entries.len(), 1);
        let sums = p.join("checksums/SHA256SUMS");
        let original = fs::read(&sums).unwrap();
        fs::write(&sums, b"corrupt").unwrap();
        assert!(manifest(p, &c).is_err());
        fs::write(&sums, original).unwrap();
        fs::write(files.join("sample"), b"edit").unwrap();
        assert!(manifest(p, &c).is_err());
    }
    #[test]
    fn cannot_clobber_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("existing");
        write_new(&path, b"a").unwrap();
        assert!(write_new(&path, b"b").is_err());
        assert_eq!(fs::read(path).unwrap(), b"a");
    }
}
