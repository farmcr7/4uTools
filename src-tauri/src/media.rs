use crate::{
    adb_server,
    engine::Job,
    store::Result,
    tools::{run, Tool},
};
use serde_json::{json, Value};
use std::{ffi::OsString, fs, io::Write, path::PathBuf};

fn destination(ext: &str) -> Result<PathBuf> {
    let root = rfd::FileDialog::new().pick_folder().ok_or("cancelled")?;
    Ok(root.join(format!("4uTools-{}.{ext}", uuid::Uuid::new_v4())))
}
fn save(
    p: &std::path::Path,
    bytes: &[u8],
    before_commit: impl FnOnce() -> Result<()>,
) -> Result<Value> {
    use std::io::{Read, Seek};
    let mut tmp =
        tempfile::NamedTempFile::new_in(p.parent().ok_or("invalid")?).map_err(|_| "io")?;
    tmp.write_all(bytes)
        .and_then(|_| tmp.as_file().sync_all())
        .and_then(|_| tmp.rewind())
        .map_err(|_| "io")?;
    let mut check = Vec::new();
    tmp.as_file_mut()
        .take(bytes.len() as u64 + 1)
        .read_to_end(&mut check)
        .map_err(|_| "io")?;
    if check != bytes {
        return Err("verify");
    }
    before_commit()?;
    tmp.persist_noclobber(p).map_err(|_| "io")?;
    Ok(json!(p))
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    format: String,
    server: Option<String>,
    authorization: Option<String>,
    freshness: Option<String>,
    facts: Option<ReportFacts>,
    serial: Option<String>,
    logs: Option<String>,
}
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct ReportFacts {
    manufacturer: Option<String>,
    model: Option<String>,
    product: Option<String>,
    android: Option<String>,
    api: Option<String>,
    build: Option<String>,
    patch: Option<String>,
    abi: Option<String>,
    resolution: Option<String>,
    density: Option<String>,
    battery: Option<i64>,
    charge: Option<i64>,
    health: Option<i64>,
    temperature: Option<f64>,
    capacity: Option<u64>,
    available: Option<u64>,
    uptime: Option<u64>,
}
fn validate_report(preview: &str) -> Result<Report> {
    if preview.len() > 1048576 {
        return Err("limit");
    }
    let report: Report = serde_json::from_str(preview).map_err(|_| "invalid")?;
    if report.format != "4uTools/1"
        || !matches!(
            report.server.as_deref(),
            None | Some("available" | "unavailable" | "conflict" | "invalid_response")
        )
        || !matches!(
            report.freshness.as_deref(),
            None | Some("current" | "last_known")
        )
        || !matches!(
            report.authorization.as_deref(),
            None | Some(
                "authorized"
                    | "unauthorized"
                    | "disconnected"
                    | "offline"
                    | "bootloader"
                    | "unknown"
            )
        )
        || (report.authorization.is_some() && report.freshness.as_deref() != Some("current"))
        || report
            .serial
            .as_deref()
            .is_some_and(|s| !crate::device::valid_serial(s))
        || report.logs.as_ref().is_some_and(|s| s.len() > 256 * 1024)
    {
        return Err("invalid");
    }
    if let Some(facts) = &report.facts {
        let fields = serde_json::to_value(facts).map_err(|_| "invalid")?;
        for value in fields.as_object().ok_or("invalid")?.values() {
            if value
                .as_str()
                .is_some_and(|s| s.len() > 512 || s.chars().any(char::is_control))
            {
                return Err("invalid");
            }
        }
    }
    Ok(report)
}
#[tauri::command]
pub async fn export_report(preview: String, app: tauri::AppHandle) -> Result<Value> {
    use tauri::Manager;
    let report = validate_report(&preview)?;
    tauri::async_runtime::spawn_blocking(move || {
        let db = app.state::<crate::store::Store>();
        let p = destination("json")?;
        let words = crate::catalog(&db)?;
        let mut subject = p.display().to_string();
        for (included, key) in [
            (report.logs.is_some(), "includeLogs"),
            (report.serial.is_some(), "includeId"),
            (report.facts.is_some(), "includeFacts"),
        ] {
            if included {
                subject.push('\n');
                subject.push_str(words[key].as_str().ok_or("internal")?);
            }
        }
        crate::native_confirm(&db, "export", "privacyWarn", &subject)?;
        save(&p, preview.as_bytes(), || Ok(()))
    })
    .await
    .map_err(|_| "internal")?
}
// Conservative line suppression happens before log text reaches IPC. A marker
// may cover useful text. Free-form content still needs manual review.
fn redact_capture(raw: &str, serial: &str) -> String {
    let id = serial.to_ascii_lowercase();
    let mut output = String::new();
    for line in raw.lines() {
        let text = line.to_ascii_lowercase();
        let sensitive = (!id.is_empty() && text.contains(&id))
            || text
                .chars()
                .any(|c| matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
            || text
                .split(|c: char| !c.is_ascii_hexdigit() && c != '-')
                .any(|v| {
                    uuid::Uuid::parse_str(v).is_ok()
                        || (v.len() >= 16 && v.bytes().all(|b| b.is_ascii_hexdigit()))
                })
            || [
                "authorization",
                "account",
                "androidid",
                "device_id",
                "deviceid",
                "advertisingid",
                "user_id",
                "email",
                "phone=",
                "msisdn",
                "iccid",
                "subscriber",
                "cookie",
                "refresh_token",
                "credential",
                "passcode",
                "pairing code",
                "/home/",
                "/users/",
                "\\users\\",
                "/data/",
                "/mnt/",
                "/private/",
                "/tmp/",
                "geo:",
                "tel:",
                "mailto:",
                "latitude",
                "longitude",
                "location=",
                "android.provider.",
                "intent {",
                "extras=",
                "bearer ",
                "token",
                "password",
                "passwd",
                "apikey",
                "api_key",
                "api-key",
                "secret",
                "sessionid",
                "session_id",
                "serial",
                "android_id",
                "imei",
                "imsi",
                "ssid",
                "/storage/",
                "/sdcard/",
                "/data/user/",
                "content://",
                "file://",
                "http://",
                "https://",
                "@",
            ]
            .iter()
            .any(|key| text.contains(key))
            || text
                .split(|c: char| !c.is_ascii_hexdigit() && c != '.' && c != ':')
                .any(|v| {
                    v.parse::<std::net::IpAddr>().is_ok()
                        || v.rsplit_once(':')
                            .is_some_and(|(host, _)| host.parse::<std::net::Ipv4Addr>().is_ok())
                        || v.split(':').count() == 6 && v.split(':').all(|s| s.len() == 2)
                        || (v.len() >= 10 && v.bytes().all(|c| c.is_ascii_digit()))
                });
        if !output.is_empty() {
            output.push('\n');
        }
        if sensitive {
            output.push_str("[…]");
        } else {
            output.push_str(line);
        }
    }
    output
}
pub fn workflow(j: &Job) -> Result<Value> {
    let r = &j.request;
    r.confirm()?;
    if r.kind == "screenshot" {
        j.authorize("screenshot", "privacyWarn", "")?;
        let p = destination("png")?;
        j.refresh()?;
        let png = j.adb(&["exec-out", "screencap", "-p"], 30)?;
        if !png.starts_with(b"\x89PNG\r\n\x1a\n") || !png.ends_with(b"IEND\xaeB\x60\x82") {
            return Err("verify");
        }
        return save(&p, &png, || j.refresh().map(|_| ()));
    }
    if r.kind == "logs" {
        j.authorize("logs", "privacyWarn", "")?;
        let logs = j.text(&["logcat", "-d", "-t", "200", "-v", "brief"])?;
        if logs.len() > 256 * 1024 {
            return Err("limit");
        }
        let filtered = redact_capture(&logs, &j.device()?.serial);
        if filtered.len() > 256 * 1024 {
            return Err("limit");
        }
        return Ok(json!(filtered));
    }
    let api = j
        .text(&["shell", "getprop", "ro.build.version.sdk"])?
        .parse::<u32>()
        .map_err(|_| "unsupported")?;
    if api < 21 || (r.flag("audio") && api < 30) {
        return Err("unsupported");
    }
    let db = j.db;
    let adb = Tool::load(db, "adb")?;
    let tool = Tool::load(db, "scrcpy")?;
    let help = run(
        tool.verified(&j.cancel)?,
        vec!["--help".into()],
        5,
        &j.cancel,
        None,
        None,
    )?;
    let help = String::from_utf8_lossy(&help);
    let mut args = vec![];
    for (key, option, choices) in [
        ("size", "--max-size", &["720", "1080", "1440", "1920"][..]),
        ("fps", "--max-fps", &["24", "30", "60"]),
        ("rate", "--video-bit-rate", &["2M", "4M", "8M", "16M"]),
    ] {
        let v = r.field(key)?;
        if !choices.contains(&v) {
            return Err("invalid");
        }
        args.push(format!("{option}={v}"))
    }
    if r.flag("full") {
        args.push("--fullscreen".into())
    }
    if !r.flag("control") {
        args.push("--no-control".into())
    } else {
        args.push("--no-clipboard-autosync".into())
    }
    match r.data.get("duration").and_then(Value::as_str) {
        Some(v @ ("60" | "300" | "900" | "1800")) => args.push(format!("--time-limit={v}")),
        None | Some("0") => (),
        _ => return Err("invalid"),
    }
    args.push(
        if r.flag("audio") {
            "--require-audio"
        } else {
            "--no-audio"
        }
        .into(),
    );
    let record = if r.flag("record") {
        let p = destination("mkv")?;
        Some(p)
    } else {
        None
    };
    let words = crate::catalog(j.db)?;
    let options = ["control", "audio", "record", "full"]
        .into_iter()
        .filter(|key| r.flag(key))
        .map(|key| words[key].as_str().ok_or("internal"))
        .collect::<Result<Vec<_>>>()?
        .join(" · ");
    j.authorize("mirror", "screenNote", &options)?;
    launch(j, &tool, &adb, &help, args, record, 8 * 3600)
}
fn launch(
    j: &Job,
    tool: &Tool,
    adb: &Tool,
    help: &str,
    mut args: Vec<String>,
    record: Option<PathBuf>,
    limit: u64,
) -> Result<Value> {
    let staged = if let Some(path) = record.as_deref() {
        let tmp = tempfile::Builder::new()
            .prefix(".4utools-")
            .suffix(".mkv")
            .tempfile_in(path.parent().ok_or("invalid")?)
            .map_err(|_| "io")?
            .into_temp_path();
        args.push(format!("--record={}", tmp.to_str().ok_or("invalid")?));
        Some(tmp)
    } else {
        None
    };
    if !supports(help, "--serial") || args.iter().any(|a| !supports(help, a)) {
        return Err("unsupported");
    }
    let exe = tool.verified(&j.cancel)?;
    let server = tool.screen_server()?;
    let bridge = adb.verified(&j.cancel)?;
    if !adb_server::compatible() {
        return Err("server");
    }
    let device = j.refresh()?;
    args.push(format!("--serial={}", device.serial));
    let argv = args.into_iter().map(OsString::from).collect();
    let result = std::thread::scope(|scope| {
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let watch = scope.spawn(move || {
            while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) =
                rx.recv_timeout(std::time::Duration::from_secs(2))
            {
                if j.cancel.is_cancelled() {
                    break;
                }
                if j.refresh().is_err() {
                    j.cancel.cancel();
                    return Err("stale");
                }
            }
            Ok(())
        });
        let result = run(exe, argv, limit, &j.cancel, None, Some((bridge, &server)));
        drop(tx);
        watch.join().map_err(|_| "internal")??;
        result
    });
    result?;
    if let (Some(p), Some(tmp)) = (record, staged) {
        publish_recording(tmp, &p, || j.refresh().map(drop), || j.device().map(drop))?;
        return Ok(json!(p));
    }
    Ok(Value::Null)
}
fn supports(help: &str, arg: &str) -> bool {
    let name = arg.split('=').next().unwrap_or_default();
    help.lines()
        .map(str::trim_start)
        .filter(|l| l.starts_with('-'))
        .any(|line| {
            line.split(|c: char| c.is_whitespace() || matches!(c, '=' | ',' | '['))
                .any(|v| v == name)
        })
}
fn publish_recording(
    tmp: tempfile::TempPath,
    dest: &std::path::Path,
    refresh: impl FnOnce() -> Result<()>,
    check: impl FnOnce() -> Result<()>,
) -> Result<()> {
    refresh()?;
    if tmp
        .symlink_metadata()
        .map_err(|_| "io")?
        .file_type()
        .is_symlink()
    {
        return Err("restricted");
    }
    verify_recording(&mut crate::tools::open_regular(&tmp)?)?;
    fs::OpenOptions::new()
        .write(true)
        .open(&tmp)
        .and_then(|f| f.sync_all())
        .map_err(|_| "io")?;
    check()?;
    tmp.persist_noclobber(dest).map_err(|_| "conflict")?;
    Ok(())
}
pub fn inspect_recording(j: &Job) -> Result<Value> {
    let path = rfd::FileDialog::new()
        .add_filter("Matroska", &["mkv"])
        .pick_file()
        .ok_or("cancelled")?;
    j.check()?;
    use std::io::Seek;
    let mut f = crate::tools::open_regular(&path)?;
    verify_recording(&mut f)?;
    let size = f.metadata().map_err(|_| "io")?.len();
    f.rewind().map_err(|_| "io")?;
    let hash = crate::tools::digest_file(f, &j.cancel)?;
    Ok(json!({"size":size,"sha256":hash}))
}
// Finite EBML sizes only. A streaming or unfinished segment is not a
// finalized recording. Never allocate using an untrusted element length.
fn vint(data: &[u8]) -> Result<(u64, usize)> {
    let first = *data.first().ok_or("verify")?;
    let width = first.leading_zeros() as usize + 1;
    if width > 8 || data.len() < width {
        return Err("verify");
    }
    let mut size = u64::from(first & (0xffu16 >> width) as u8);
    for &b in &data[1..width] {
        size = (size << 8) | u64::from(b);
    }
    if size == (1u64 << (7 * width)) - 1 {
        return Err("verify");
    }
    Ok((size, width))
}
fn verify_recording(file: &mut fs::File) -> Result<()> {
    use std::io::Read;
    let mut header = Vec::new();
    Read::by_ref(file)
        .take(1024 * 1024)
        .read_to_end(&mut header)
        .map_err(|_| "verify")?;
    let n = header.len();
    let len = file.metadata().map_err(|_| "io")?.len();
    let segment = header
        .windows(4)
        .position(|s| s == [0x18, 0x53, 0x80, 0x67])
        .ok_or("verify")?
        + 4;
    let (size, width) = vint(&header[segment..])?;
    if size.checked_add((segment + width) as u64) != Some(len) {
        return Err("verify");
    }
    let start = segment + width;
    if n < 128
        || !header.starts_with(&[0x1a, 0x45, 0xdf, 0xa3])
        || !header[..segment].windows(8).any(|s| s == b"matroska")
    {
        return Err("verify");
    }
    // Walk segment children. SeekHead can contain duplicate tag bytes.
    let mut at = start;
    let mut video = false;
    for _ in 0..1024 {
        let id_len = header.get(at).ok_or("verify")?.leading_zeros() as usize + 1;
        if id_len > 4 {
            return Err("verify");
        }
        let id = header.get(at..at + id_len).ok_or("verify")?;
        at += id_len;
        let (bytes, width) = vint(&header[at..])?;
        at += width;
        let end = at
            .checked_add(usize::try_from(bytes).map_err(|_| "verify")?)
            .ok_or("verify")?;
        if end as u64 > len {
            return Err("verify");
        }
        if id == [0x16, 0x54, 0xae, 0x6b] {
            let tracks = header.get(at..end).ok_or("verify")?;
            video = tracks.windows(3).any(|s| s == [0x83, 0x81, 1]);
        }
        if id == [0x1f, 0x43, 0xb6, 0x75] {
            return if video && bytes >= 5 {
                Ok(())
            } else {
                Err("verify")
            };
        }
        at = end;
    }
    Err("verify")
}
// The system file manager owns MTP enumeration, conflict UI and transfer results.
// No renderer-provided shell names, URIs or executable paths.
#[tauri::command]
pub async fn open_mtp(queue: tauri::State<'_, crate::engine::Queue>) -> Result<()> {
    if queue.provider.occupied() {
        return Err("portablePending");
    }
    #[cfg(windows)]
    {
        let exe =
            PathBuf::from(std::env::var_os("SystemRoot").ok_or("missing")?).join("explorer.exe");
        // Explorer is a persistent system process. Drop the Windows handle immediately.
        std::process::Command::new(exe)
            .arg("shell:MyComputerFolder")
            .spawn()
            .map(drop)
            .map_err(|_| "unsupported")
    }
    #[cfg(target_os = "linux")]
    {
        tauri::async_runtime::spawn_blocking(|| {
            run(
                std::path::Path::new("/usr/bin/gio"),
                vec!["open".into(), "computer:///".into()],
                10,
                &Default::default(),
                None,
                None,
            )
            .map(drop)
        })
        .await
        .map_err(|_| "internal")?
    }
}
#[cfg(test)]
mod tests {
    #[test]
    #[cfg(target_os = "linux")]
    #[ignore = "requires isolated hosted Android emulator and verified upstream screen fixture"]
    fn hosted_screen_adapter() {
        use super::*;
        use crate::{device::*, engine::*, store::Store};
        use std::{
            path::Path,
            sync::{Arc, Mutex},
        };
        let var = |name: &str| std::env::var(name).unwrap();
        assert!(var("QA_RUNNER") == "github-hosted" && var("GITHUB_ACTIONS") == "true");
        let db = Store::open(Path::new(":memory:")).unwrap();
        let devices = Arc::new(Mutex::new(DeviceRegistry::default()));
        let snap = discover_devices(&devices);
        assert!(
            snap.devices.len() == 1
                && snap.devices[0].serial == var("FOURUTOOLS_TEST_EMULATOR")
                && snap.devices[0].serial.starts_with("emulator-")
        );
        let d = &snap.devices[0];
        let j = Job {
            db: &db,
            queue: &Queue::default(),
            plans: &Default::default(),
            emit: &|_, _| {},
            devices,
            id: uuid::Uuid::new_v4().to_string(),
            request: Request {
                kind: "mirror".into(),
                target: Some(DeviceTarget {
                    device_id: d.device_id.clone(),
                    session_generation: d.session_generation,
                }),
                confirmed: true,
                data: Value::Null,
            },
            cancel: Default::default(),
        };
        let approved = |key: &str, hash: &str| {
            let t = Tool::candidate(key, false).unwrap();
            assert!(t.hash == var(hash));
            t.approve(&db).unwrap()
        };
        let adb = approved("adb", "FOURUTOOLS_TEST_ADB_SHA256");
        let tool = approved("scrcpy", "FOURUTOOLS_TEST_SCRCPY_SHA256");
        assert!(
            tool.companions.get("scrcpy-server") == Some(&var("FOURUTOOLS_TEST_SERVER_SHA256"))
        );
        let help = run(
            tool.verified(&j.cancel).unwrap(),
            vec!["--help".into()],
            5,
            &j.cancel,
            None,
            None,
        )
        .unwrap();
        let help = String::from_utf8_lossy(&help);
        assert!(supports(&help, "--no-clipboard-autosync"));
        let path = tool.path.with_file_name("test.mkv");
        assert!(!path.exists());
        let args: Vec<String> = [
            "--max-size=720",
            "--video-bit-rate=2M",
            "--max-fps=24",
            "--no-control",
            "--no-playback",
            "--no-window",
            "--require-audio",
            "--time-limit=6",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        launch(&j, &tool, &adb, &help, args, Some(path), 60).unwrap();
    }
    #[test]
    fn common_secrets_suppressed_before_preview() {
        let lines = [
            "Boot completed",
            "token: test",
            "model fixture-id",
            "a@example.invalid",
            "192.0.2.1:8080",
            "authorization value",
            "/sdcard/demo",
            "00:01:02:03:04:05",
            "https://example.invalid/path",
            "2001:db8::1",
            "12345678901",
            "Account fixture",
            "C:\\Users\\fixture\\private",
            "local /home/demo/report",
            "file /data/data/app",
            "00000000-0000-0000-0000-000000000001",
            "advertisingId=example",
            "0123456789abcdef",
            "text\u{202e}hidden",
            "Frame ready",
        ];
        let out = super::redact_capture(&lines.join("\n"), "FIXTURE-ID");
        assert_eq!(out.lines().count(), lines.len());
        assert_eq!(out.lines().filter(|v| *v == "[…]").count(), lines.len() - 2);
        assert!(out.starts_with("Boot completed") && out.ends_with("Frame ready"));
    }
    #[test]
    fn export_is_allowlisted() {
        use super::validate_report;
        let mut v = serde_json::json!({"format":"4uTools/1","facts":{"api":"34","available":1},"server":"available"});
        assert!(validate_report(&v.to_string()).is_ok());
        assert!(
            validate_report(r#"{"format":"4uTools/1","facts":{"api":"1","api":"2"}}"#).is_err()
        );
        v["facts"]["private"] = serde_json::json!("x");
        assert!(validate_report(&v.to_string()).is_err());
        v["facts"] = serde_json::json!({"api":{"nested":true}});
        assert!(validate_report(&v.to_string()).is_err());
        v["facts"] = serde_json::json!({});
        v["logs"] = serde_json::json!("a".repeat(262145));
        assert!(validate_report(&v.to_string()).is_err());
        assert!(validate_report(r#"{"format":"4uTools/1","extra":0}"#).is_err());
    }
    #[test]
    fn cancelled_export_leaves_no_files_or_overwrites() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("export");
        for issue in ["cancelled", "stale"] {
            assert_eq!(super::save(&p, b"test", || Err(issue)), Err(issue));
            assert_eq!(d.path().read_dir().unwrap().count(), 0);
        }
        super::save(&p, b"old", || Ok(())).unwrap();
        assert!(super::save(&p, b"new", || Ok(())).is_err());
        assert_eq!(std::fs::read(p).unwrap(), b"old");
    }
    #[test]
    fn exact_help_option_required() {
        assert!(!super::supports(
            "  --record-format=fmt\n supports --record",
            "--record=x"
        ));
        assert!(super::supports(" -r, --record=file", "--record=x"));
    }
    #[test]
    fn incomplete_recording_is_never_published() {
        let d = tempfile::tempdir().unwrap();
        let dst = d.path().join("final.mkv");
        let tmp = tempfile::NamedTempFile::new_in(d.path())
            .unwrap()
            .into_temp_path();
        assert_eq!(
            super::publish_recording(tmp, &dst, || Ok(()), || Ok(())),
            Err("verify")
        );
        assert_eq!(d.path().read_dir().unwrap().count(), 0);
    }
    #[test]
    fn recording_changed_during_refresh_is_rechecked() {
        let d = tempfile::tempdir().unwrap();
        let dst = d.path().join("final.mkv");
        let tmp = tempfile::NamedTempFile::new_in(d.path())
            .unwrap()
            .into_temp_path();
        let path = tmp.to_path_buf();
        let mut bytes=b"\x1a\x45\xdf\xa3matroska\x18\x53\x80\x67\x40\xee\x16\x54\xae\x6b\x83\x83\x81\x01\x1f\x43\xb6\x75\x89".to_vec();
        bytes.resize(256, 0);
        std::fs::write(&path, bytes).unwrap();
        super::verify_recording(&mut std::fs::File::open(&path).unwrap()).unwrap();
        assert_eq!(
            super::publish_recording(
                tmp,
                &dst,
                || {
                    std::fs::write(&path, b"replaced").unwrap();
                    Ok(())
                },
                || Ok(())
            ),
            Err("verify")
        );
        assert!(!dst.exists());
    }
    #[test]
    fn truncated_finalized_recording_rejected() {
        let mut bytes=b"\x1a\x45\xdf\xa3matroska\x18\x53\x80\x67\x40\xee\x16\x54\xae\x6b\x83\x83\x81\x01\x1f\x43\xb6\x75\x89".to_vec();
        bytes.resize(255, 0);
        let tmp = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(tmp.path(), bytes).unwrap();
        assert_eq!(
            super::verify_recording(&mut tmp.reopen().unwrap()),
            Err("verify")
        );
    }
    #[test]
    fn invalid_or_streaming_recording_sizes_rejected() {
        for data in [&[][..], &[0], &[255], &[0x40], &[0x7f, 0xff]] {
            assert_eq!(super::vint(data), Err("verify"));
        }
        assert_eq!(super::vint(&[0x40, 0xee]), Ok((238, 2)));
    }
    #[test]
    fn refuses_large_non_video_file() {
        let f = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(f.path(), [0; 8192]).unwrap();
        assert_eq!(
            super::verify_recording(&mut f.reopen().unwrap()),
            Err("verify")
        );
    }
}
