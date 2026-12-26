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
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Entry {
    path: String,
    size: u64,
    dir: bool,
    sha256: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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
pub struct Plans(Mutex<Vec<(std::time::Instant, Plan)>>);
impl Plans {
    fn insert(&self, plan: Plan) -> Result<()> {
        let mut list = self.0.lock().map_err(|_| "internal")?;
        list.retain(|(t, p)| {
            t.elapsed().as_secs() < 300 && p.target.device_id != plan.target.device_id
        });
        if list.len() >= 8 {
            return Err("busy");
        }
        list.push((std::time::Instant::now(), plan));
        Ok(())
    }
    fn take(&self, token: &str, mode: &str, target: Option<&DeviceTarget>) -> Result<Plan> {
        let mut list = self.0.lock().map_err(|_| "internal")?;
        list.retain(|(t, _)| t.elapsed().as_secs() < 300);
        let pos = list
            .iter()
            .position(|(_, p)| p.token == token && p.kind == mode && Some(&p.target) == target)
            .ok_or("stale")?;
        Ok(list.swap_remove(pos).1)
    }
}
#[tauri::command]
pub fn discard_plan(token: String, plans: tauri::State<'_, Plans>) -> Result<()> {
    plans
        .0
        .lock()
        .map_err(|_| "internal")?
        .retain(|(_, p)| p.token != token);
    Ok(())
}
fn selection(folder: &str, selected: &[String]) -> Result<()> {
    if selected.is_empty() || selected.len() > LIMIT {
        return Err("invalid");
    }
    let mut seen = HashSet::new();
    for path in selected {
        validate(path)?;
        if path.rsplit_once('/').map_or("", |v| v.0) != folder || !seen.insert(path.to_lowercase())
        {
            return Err("invalid");
        }
    }
    Ok(())
}

pub(crate) fn validate(rel: &str) -> Result<()> {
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
            || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.chars().count() == 4)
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
// Keep ADB commands linear in validated path bytes. Expanding every prefix
// independently can exceed the Windows command line limit before ADB starts.
fn link_check(path: &str) -> Result<String> {
    if path == ROOT {
        return Ok("echo ok".into());
    }
    let rel = path.strip_prefix("/sdcard/").ok_or("invalid")?;
    validate(rel)?;
    let names = rel.split('/').map(quote).collect::<Vec<_>>().join(" ");
    Ok(format!(
        r#"p=/sdcard; for n in {names}; do p="$p/$n"; [ ! -L "$p" ] || exit 1; done; echo ok"#
    ))
}
fn stat_batch(paths: &[&str]) -> (usize, String) {
    let mut args = String::new();
    let mut count = 0;
    for path in paths.iter().take(32) {
        let q = quote(&format!("/sdcard/{path}"));
        if count > 0 && args.len() + 1 + q.len() > 8192 {
            break;
        }
        if count > 0 {
            args.push(' ');
        }
        args.push_str(&q);
        count += 1;
    }
    (count, args)
}
fn string(p: &Path) -> Result<&str> {
    p.to_str().ok_or("invalid")
}
pub(crate) fn safe_local(base: &Path, rel: &str) -> Result<PathBuf> {
    validate(rel)?;
    let mut p = base.to_owned();
    for name in std::iter::once("").chain(rel.split('/')) {
        if !name.is_empty() {
            p.push(name);
        }
        match p.symlink_metadata() {
            Ok(m) => {
                if (name.is_empty() && !m.is_dir())
                    || m.is_symlink()
                    || !(m.is_dir() || m.is_file())
                {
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
            if std::env::var_os("FOURUTOOLS_TEST_EMULATOR").is_some() {
                let downloads = tempfile::tempdir().map_err(|_| "io")?;
                let dest = downloads.path().join(path);
                write_new(&dest, b"prior contents")?;
                let prior = digest(&dest, &j.cancel)?;
                let token = uuid::Uuid::new_v4().to_string();
                let alt = downloads.path().join(sibling(path, &token)?);
                for policy in ["skipExisting", "keepBoth", "overwrite"] {
                    let mut plan = Plan {
                        token: token.clone(),
                        kind: "pull".into(),
                        target: target.clone(),
                        root: downloads.path().into(),
                        items: vec![Item {
                            local: dest.clone(),
                            entry: entry.clone(),
                            remote: format!("{dir}/{path}"),
                            prior: Some(prior.clone()),
                        }],
                    };
                    let skipped = resolve_conflicts(&mut plan, policy)?;
                    let published = apply(&j, plan)?;
                    if published["count"] != 1 - skipped
                        || digest(&dest, &j.cancel)?
                            != (if policy == "overwrite" {
                                &entry.sha256
                            } else {
                                &prior
                            })
                            .as_str()
                    {
                        return Err("conflict");
                    }
                    if policy == "keepBoth" && digest(&alt, &j.cancel)? != entry.sha256 {
                        return Err("verify");
                    }
                }
                println!("Verified skip, keep-both and overwrite with a real ADB download");
            }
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
    let report: Value =
        serde_json::from_slice(&read_index(base, "backup-report.json")?).map_err(|_| "verify")?;
    if report["verified"] != true {
        return Err("verify");
    }
    let m = verify_contents(base, c)?;
    if report["count"] != m.entries.len() {
        return Err("verify");
    }
    Ok(m)
}
fn read_index(root: &Path, name: &str) -> Result<Vec<u8>> {
    use std::io::Read;
    let path = safe_local(root, name)?;
    let file = crate::tools::open_regular(&path).map_err(|_| "verify")?;
    const MAX: u64 = 16 * 1024 * 1024;
    let meta = file.metadata().map_err(|_| "io")?;
    if !meta.is_file() || meta.len() > MAX {
        return Err("limit");
    }
    let mut bytes = Vec::new();
    file.take(MAX + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "io")?;
    if bytes.len() as u64 > MAX {
        return Err("limit");
    }
    Ok(bytes)
}
fn verify_contents(base: &Path, c: &CancellationToken) -> Result<Manifest> {
    let m: Manifest =
        serde_json::from_slice(&read_index(base, "manifest.json")?).map_err(|_| "verify")?;
    if m.version != 1 || m.entries.is_empty() || m.entries.len() > LIMIT {
        return Err("verify");
    }
    let files = safe_local(base, "files")?;
    let mut seen = HashSet::new();
    for e in &m.entries {
        if c.is_cancelled() {
            return Err("cancelled");
        }
        validate(&e.path)?;
        if !seen.insert(e.path.to_lowercase()) {
            return Err("invalid");
        }
        let p = safe_local(&files, &e.path)?;
        if e.dir {
            if !p.is_dir() || !e.sha256.is_empty() {
                return Err("verify");
            }
        } else if digest(&p, c)? != e.sha256 || fs::metadata(&p).map_err(|_| "io")?.len() != e.size
        {
            return Err("verify");
        }
    }
    if read_index(base, "checksums/SHA256SUMS")? != checksums(&m.entries).as_bytes() {
        return Err("verify");
    }
    let meta: Value =
        serde_json::from_slice(&read_index(base, "metadata/format.json")?).map_err(|_| "verify")?;
    if meta["transport"] != "adb" || meta["version"] != 1 || meta["algorithm"] != "SHA-256" {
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
fn backup_index(
    root: &Path,
    entries: Vec<Entry>,
    c: &CancellationToken,
    precommit: impl FnOnce() -> Result<()>,
) -> Result<()> {
    if c.is_cancelled() {
        return Err("cancelled");
    }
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
    // Never publish the completion marker before rereading every staged file.
    if verify_contents(root, c)?.entries != m.entries {
        return Err("verify");
    }
    let mut marker = tempfile::NamedTempFile::new_in(root).map_err(|_| "io")?;
    serde_json::to_writer(&mut marker, &json!({"verified":true,"count":count}))
        .map_err(|_| "io")?;
    marker.as_file().sync_all().map_err(|_| "io")?;
    precommit()?;
    if c.is_cancelled() {
        return Err("cancelled");
    }
    marker
        .persist_noclobber(root.join("backup-report.json"))
        .map_err(|_| "io")?;
    Ok(())
}
impl Job<'_> {
    fn shell(&self, cmd: &str) -> Result<String> {
        self.text(&["shell", cmd])
    }
    fn guard_path(&self, path: &str) -> Result<()> {
        if self.shell(&link_check(path)?)? != "ok" {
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
        let mut remaining = paths.as_slice();
        while !remaining.is_empty() {
            let (count, args) = stat_batch(remaining);
            let (chunk, rest) = remaining.split_at(count);
            remaining = rest;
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
    if c.is_cancelled() {
        return Err("cancelled");
    }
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

// A suggested sibling is generated by Rust and reproduced from the immutable
// preview token. The renderer can only choose a policy, never a new path.
pub(crate) fn sibling(path: &str, token: &str) -> Result<String> {
    let (parent, file) = path
        .rsplit_once('/')
        .map_or(("", path), |(dir, name)| (&path[..dir.len() + 1], name));
    let cut = file.rfind('.').filter(|i| *i > 0).unwrap_or(file.len());
    let suffix = token
        .get(..8)
        .filter(|s| s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("invalid")?;
    let result = format!("{parent}{}-{suffix}{}", &file[..cut], &file[cut..]);
    validate(&result)?;
    Ok(result)
}
fn resolve_conflicts(plan: &mut Plan, policy: &str) -> Result<usize> {
    let before = plan.items.len();
    let down = plan.kind == "pull";
    if !plan.items.iter().any(|i| i.prior.is_some()) {
        return Ok(0);
    }
    if plan.kind == "backup" {
        return Err("conflict");
    }
    match policy {
        "overwrite" => (),
        "skipExisting" => plan.items.retain(|i| i.prior.is_none()),
        "keepBoth" => {
            let mut used: HashSet<_> = plan
                .items
                .iter()
                .map(|i| i.entry.path.to_lowercase())
                .collect();
            for item in &mut plan.items {
                if item.prior.is_none() {
                    continue;
                }
                let alt = sibling(&item.entry.path, &plan.token)?;
                if !used.insert(alt.to_lowercase()) {
                    return Err("conflict");
                }
                if down {
                    let path = safe_local(&plan.root, &alt)?;
                    if path.try_exists().map_err(|_| "io")? {
                        return Err("conflict");
                    }
                    item.local = path;
                    item.entry.path = alt;
                } else {
                    let base = item
                        .remote
                        .strip_suffix(&item.entry.path)
                        .ok_or("invalid")?;
                    let target = format!("{base}{alt}");
                    validate(target.strip_prefix("/sdcard/").ok_or("invalid")?)?;
                    item.remote = target;
                }
                item.prior = None;
            }
        }
        _ => return Err("conflict"),
    }
    Ok(before - plan.items.len())
}
fn confirmation_examples(plan: &Plan, down: bool) -> Result<String> {
    let mut text = format!("{}\n{}", plan.root.display(), plan.items.len());
    for item in plan.items.iter().take(6) {
        let local = string(&item.local)?;
        let (from, to) = if down {
            (item.remote.as_str(), local)
        } else {
            (local, item.remote.as_str())
        };
        text.push_str(&format!("\n{from} → {to}"));
    }
    if plan.items.len() > 6 {
        text.push_str("\n…");
    }
    Ok(text)
}
fn local_directory(path: &Path) -> Result<()> {
    if path.try_exists().map_err(|_| "io")? && !path.is_dir() {
        return Err("conflict");
    }
    Ok(())
}
fn remote_directory(j: &Job, path: &str) -> Result<()> {
    j.guard_path(path)?;
    let q = quote(path);
    if j.shell(&format!("if [ ! -e {q} ] || [ -d {q} ]; then echo ok; fi"))? != "ok" {
        return Err("conflict");
    }
    Ok(())
}
fn check_download(root: &Path, item: &Item, c: &CancellationToken) -> Result<()> {
    let p = safe_local(root, &item.entry.path)?;
    if item.entry.dir {
        return local_directory(&p);
    }
    if local_hash(&p, c)? != item.prior {
        return Err("conflict");
    }
    Ok(())
}
pub fn workflow(j: &Job) -> Result<Value> {
    let req = &j.request;
    let plans = j.plans;
    if req.kind == "apply" {
        req.confirm()?;
        let mut plan = plans.take(req.field("token")?, req.field("mode")?, req.target.as_ref())?;
        let down = matches!(plan.kind.as_str(), "backup" | "pull");
        let indices: Vec<_> = plan
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| item.prior.as_ref().map(|_| i))
            .collect();
        let policy = if indices.is_empty() {
            ""
        } else {
            req.field("policy")?
        };
        if plan.items.is_empty() {
            return Err("invalid");
        }
        let skipped = resolve_conflicts(&mut plan, policy)?;
        if plan.items.is_empty() {
            j.refresh()?;
            return Ok(json!({"count":0,"skipped":skipped}));
        }
        let mut detail = confirmation_examples(&plan, down)?;
        if !indices.is_empty() {
            let words = crate::catalog(j.db)?;
            detail.push_str(&format!(
                "\n{} × {}",
                words[policy].as_str().ok_or("internal")?,
                indices.len()
            ));
            if policy != "skipExisting" && indices.iter().any(|&i| i >= 6) {
                for &index in indices.iter().take(6) {
                    let item = &plan.items[index];
                    detail.push('\n');
                    detail.push_str(if down {
                        string(&item.local)?
                    } else {
                        &item.remote
                    });
                }
                if indices.len() > 6 {
                    detail.push_str("\n…");
                }
            }
        }
        j.authorize(&plan.kind, "transferWarn", &detail)?;
        // Preflight the entire destination set after the dialog. Still recheck
        // each item at publication to limit races with external writers.
        for item in &plan.items {
            j.check()?;
            if down {
                check_download(&plan.root, item, &j.cancel)?;
            } else if item.entry.dir {
                remote_directory(j, &item.remote)?;
            } else if j.remote_hash(&item.remote)? != item.prior {
                return Err("conflict");
            }
        }
        let mut out = apply(j, plan)?;
        out["skipped"] = json!(skipped);
        return Ok(out);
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
            selection(rel, &selected)?;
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
    let token = uuid::Uuid::new_v4().to_string();
    let total = entries.len();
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
            if down {
                local_directory(&local)?;
            } else {
                remote_directory(j, &device)?;
            }
            None
        } else if down {
            e.sha256 = j.remote_hash(&device)?.ok_or("stale")?;
            local_hash(&local, &j.cancel)?
        } else {
            j.remote_hash(&device)?
        };
        let alternative = prior.as_ref().and_then(|_| sibling(&e.path, &token).ok());
        preview.push(json!({"path":e.path,"size":e.size,"conflict":prior.is_some(),"alternative":alternative,"dir":e.dir}));
        items.push(Item {
            entry: e,
            local,
            remote: device,
            prior,
        });
        j.progress(n + 1, total)
    }
    let value = json!({"token":token,"items":preview,"root":root,"remote":dest,"mode":kind});
    plans.insert(Plan {
        token,
        target: req.target.clone().ok_or("target")?,
        kind: kind.into(),
        items,
        root,
    })?;
    Ok(value)
}
fn verify_staged(path: &Path, entry: &Entry, cancel: &CancellationToken) -> Result<()> {
    let meta = fs::symlink_metadata(path).map_err(|_| "io")?;
    if !meta.is_file() || meta.len() != entry.size || digest(path, cancel)? != entry.sha256 {
        return Err("verify");
    }
    Ok(())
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
                verify_staged(&tmp, &item.entry, &j.cancel)?;
                fs::OpenOptions::new()
                    .write(true)
                    .open(&tmp)
                    .map_err(|_| "io")?
                    .sync_all()
                    .map_err(|e| {
                        if e.kind() == std::io::ErrorKind::StorageFull {
                            "storageFull"
                        } else {
                            "io"
                        }
                    })?;
                j.refresh()?;
                if j.remote_hash(dest)?.as_ref() != Some(&item.entry.sha256) {
                    return Err("verify");
                }
                check_download(&plan.root, item, &j.cancel)?;
                verify_staged(&tmp, &item.entry, &j.cancel)?;
                j.check()?;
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
                if j.remote_hash(&temp)?.is_some() {
                    return Err("conflict");
                }
                j.adb(&["push", string(&p)?, &temp], 1800)?;
                j.refresh()?;
                verify_staged(&p, &item.entry, &j.cancel)?;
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
        backup_index(
            base,
            plan.items.into_iter().map(|i| i.entry).collect(),
            &j.cancel,
            || j.refresh().map(|_| ()),
        )?;
    }
    Ok(json!({"count":total}))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deep_paths_and_stat_commands_respect_argument_budget() {
        let rel = vec!["a'b $HOME;$(unused)".repeat(2); 48].join("/");
        let path = remote(&rel).unwrap();
        let cmd = link_check(&path).unwrap();
        assert!(cmd.len() < 8192);
        assert!(cmd.contains(&quote("a'b $HOME;$(unused)a'b $HOME;$(unused)")));
        assert!(link_check("/sdcard2/other").is_err());
        assert!(link_check("/sdcard/../x").is_err());
        let paths = vec![rel.as_str(); 32];
        let (count, args) = stat_batch(&paths);
        assert!((1..32).contains(&count));
        assert_eq!(args, vec![quote(&path); count].join(" "));
        assert!(args.len() <= 8192);
    }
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
    fn conflict_policies_preserve_sources_and_refuse_substitution() {
        let d = tempfile::tempdir().unwrap();
        let plan = |kind: &str| Plan {
            kind: kind.into(),
            root: d.path().into(),
            token: "0123abcd-test".into(),
            target: DeviceTarget {
                device_id: "session".into(),
                session_generation: 1,
            },
            items: vec![Item {
                local: d.path().join("a.jpg"),
                remote: "/sdcard/DCIM/a.jpg".into(),
                prior: Some("old".into()),
                entry: Entry {
                    dir: false,
                    path: "a.jpg".into(),
                    size: 3,
                    sha256: "hash".into(),
                },
            }],
        };
        let mut pull = plan("pull");
        assert_eq!(resolve_conflicts(&mut pull, "../other"), Err("conflict"));
        resolve_conflicts(&mut pull, "keepBoth").unwrap();
        assert_eq!(pull.items[0].remote, "/sdcard/DCIM/a.jpg");
        assert_eq!(pull.items[0].local, d.path().join("a-0123abcd.jpg"));
        assert!(pull.items[0].prior.is_none());
        let mut restore = plan("restore");
        resolve_conflicts(&mut restore, "keepBoth").unwrap();
        assert_eq!(restore.items[0].remote, "/sdcard/DCIM/a-0123abcd.jpg");
        assert_eq!(restore.items[0].entry.path, "a.jpg");
        assert_eq!(restore.items[0].local, d.path().join("a.jpg"));
        let mut skip = plan("push");
        assert_eq!(resolve_conflicts(&mut skip, "skipExisting"), Ok(1));
        assert!(skip.items.is_empty());
        assert!(!confirmation_examples(&skip, false)
            .unwrap()
            .contains("a.jpg"));
        let mut mixed = plan("restore");
        let mut extra = plan("restore").items.remove(0);
        extra.remote = "/sdcard/Download/other.txt".into();
        extra.local = d.path().join("other.txt");
        extra.entry.path = "other.txt".into();
        extra.prior = None;
        mixed.items.push(extra);
        assert_eq!(resolve_conflicts(&mut mixed, "skipExisting"), Ok(1));
        let detail = confirmation_examples(&mixed, false).unwrap();
        assert!(detail.contains("/sdcard/Download/other.txt") && !detail.contains("a.jpg"));
        let mut replace = plan("push");
        resolve_conflicts(&mut replace, "overwrite").unwrap();
        assert_eq!(replace.items[0].prior.as_deref(), Some("old"));
        fs::write(&pull.items[0].local, b"user").unwrap();
        assert_eq!(
            resolve_conflicts(&mut plan("pull"), "keepBoth"),
            Err("conflict")
        );
        assert_eq!(
            resolve_conflicts(&mut plan("backup"), "skipExisting"),
            Err("conflict")
        );
        assert_eq!(
            sibling("dir/.file", "12345678").unwrap(),
            "dir/.file-12345678"
        );
    }
    #[test]
    fn staged_replacement_after_initial_verification_is_rejected() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("stage");
        let c = CancellationToken::default();
        fs::write(&p, b"good").unwrap();
        let e = Entry {
            dir: false,
            path: "stage".into(),
            size: 4,
            sha256: digest(&p, &c).unwrap(),
        };
        verify_staged(&p, &e, &c).unwrap();
        fs::write(&p, b"evil").unwrap();
        assert_eq!(verify_staged(&p, &e, &c), Err("verify"));
    }
    #[test]
    fn directory_drift_blocks_download_before_any_overwrite() {
        let d = tempfile::tempdir().unwrap();
        let c = CancellationToken::default();
        let prior = d.path().join("prior");
        fs::write(&prior, b"original").unwrap();
        let mut items = Vec::new();
        for (path, dir) in [("prior", false), ("folder", true)] {
            let local = d.path().join(path);
            items.push(Item {
                prior: local_hash(&local, &c).unwrap(),
                local,
                remote: format!("/sdcard/{path}"),
                entry: Entry {
                    dir,
                    path: path.into(),
                    size: 0,
                    sha256: String::new(),
                },
            });
        }
        fs::write(d.path().join("folder"), b"occupied").unwrap();
        assert_eq!(
            items
                .iter()
                .try_for_each(|i| check_download(d.path(), i, &c)),
            Err("conflict")
        );
        assert_eq!(fs::read(prior).unwrap(), b"original");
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
        backup_index(p, entries, &c, || Ok(())).unwrap();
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
    fn selections_and_plans_are_scoped_and_single_use() {
        assert!(selection("Pictures", &["Download/x".into()]).is_err());
        assert!(selection("Pictures", &["Pictures/x/y".into()]).is_err());
        selection("Pictures", &["Pictures/x".into()]).unwrap();
        let plans = Plans::default();
        let target = |id: &str| DeviceTarget {
            device_id: id.into(),
            session_generation: 1,
        };
        for id in ["one", "two"] {
            plans
                .insert(Plan {
                    target: target(id),
                    token: id.into(),
                    kind: "pull".into(),
                    items: vec![],
                    root: PathBuf::new(),
                })
                .unwrap();
        }
        assert!(plans.take("one", "pull", Some(&target("two"))).is_err());
        assert!(plans.take("two", "push", Some(&target("two"))).is_err());
        plans.take("one", "pull", Some(&target("one"))).unwrap();
        assert!(plans.take("one", "pull", Some(&target("one"))).is_err());
        plans.0.lock().unwrap()[0].0 -= std::time::Duration::from_secs(301);
        assert!(plans.take("two", "pull", Some(&target("two"))).is_err());
    }
    #[test]
    fn completion_marker_requires_current_data_and_session() {
        for failure in ["content", "stale", "cancelled"] {
            let d = tempfile::tempdir().unwrap();
            let root = d.path();
            let files = root.join("files");
            fs::create_dir(&files).unwrap();
            let path = files.join("fixture");
            fs::write(&path, b"data").unwrap();
            let mut entries = vec![];
            let c = CancellationToken::default();
            local_entries(&files, "fixture".into(), &mut entries, &c).unwrap();
            if failure == "content" {
                fs::write(&path, b"edit").unwrap();
            }
            let result = backup_index(root, entries, &c, || {
                if failure == "stale" {
                    return Err("stale");
                }
                if failure == "cancelled" {
                    c.cancel();
                }
                Ok(())
            });
            assert_eq!(
                result,
                Err(if failure == "content" {
                    "verify"
                } else {
                    failure
                })
            );
            assert!(!root.join("backup-report.json").exists());
        }
    }
    #[test]
    fn backup_wrapper_does_not_consume_user_depth() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        let rel = vec!["d"; 48].join("/");
        fs::create_dir_all(root.join("files").join(&rel)).unwrap();
        let entry = Entry {
            path: rel,
            dir: true,
            sha256: String::new(),
            size: 0,
        };
        let c = CancellationToken::default();
        backup_index(root, vec![entry.clone()], &c, || Ok(())).unwrap();
        assert_eq!(manifest(root, &c).unwrap().entries, vec![entry]);
    }
    #[cfg(unix)]
    #[test]
    fn rejects_redirected_root() {
        let d = tempfile::tempdir().unwrap();
        let link = d.path().join("link");
        std::os::unix::fs::symlink(d.path(), &link).unwrap();
        assert_eq!(safe_local(&link, "file"), Err("restricted"));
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
