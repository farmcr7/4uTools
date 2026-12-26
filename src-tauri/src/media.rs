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
fn save(ext: &str, bytes: &[u8]) -> Result<Value> {
    let p = destination(ext)?;
    let mut f = fs::File::create_new(&p).map_err(|_| "io")?;
    f.write_all(bytes)
        .and_then(|_| f.sync_all())
        .map_err(|_| "io")?;
    if fs::read(&p).map_err(|_| "io")? != bytes {
        return Err("verify");
    }
    Ok(json!(p))
}
#[tauri::command]
pub async fn export_report(preview: String) -> Result<Value> {
    if preview.len() > 1048576
        || serde_json::from_str::<Value>(&preview)
            .map_err(|_| "invalid")?
            .get("format")
            != Some(&json!("4uTools/1"))
    {
        return Err("invalid");
    }
    tauri::async_runtime::spawn_blocking(move || save("json", preview.as_bytes()))
        .await
        .map_err(|_| "internal")?
}
pub fn workflow(j: &Job) -> Result<Value> {
    let r = &j.request;
    r.confirm()?;
    if r.kind == "screenshot" {
        j.authorize("screenshot", "privacyWarn", "")?;
        let png = j.adb(&["exec-out", "screencap", "-p"], 30)?;
        if !png.starts_with(b"\x89PNG\r\n\x1a\n") || !png.ends_with(b"IEND\xaeB\x60\x82") {
            return Err("verify");
        }
        j.refresh()?;
        return save("png", &png);
    }
    if r.kind == "logs" {
        j.authorize("logs", "privacyWarn", "")?;
        let logs = j.text(&["logcat", "-d", "-t", "200", "-v", "brief"])?;
        if logs.len() > 256 * 1024 {
            return Err("limit");
        }
        return Ok(json!(logs));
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
        args.push(format!("--record={}", p.to_str().ok_or("invalid")?));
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
    let device = j.refresh()?;
    args.push(format!("--serial={}", device.serial));
    if args
        .iter()
        .any(|a| !help.contains(a.split('=').next().unwrap_or_default()))
    {
        return Err("unsupported");
    }
    let argv = args.into_iter().map(OsString::from).collect();
    if !adb_server::compatible() {
        return Err("server");
    }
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
        let result = run(
            tool.verified(&j.cancel)?,
            argv,
            8 * 3600,
            &j.cancel,
            None,
            Some(adb.verified(&j.cancel)?),
        );
        drop(tx);
        watch.join().map_err(|_| "internal")??;
        result
    });
    result?;
    if let Some(p) = record {
        verify_recording(&p)?;
        return Ok(json!(p));
    }
    Ok(Value::Null)
}
fn verify_recording(p: &std::path::Path) -> Result<()> {
    use std::io::Read;
    let mut file = fs::File::open(p).map_err(|_| "verify")?;
    let mut header = [0; 4096];
    let n = file.read(&mut header).map_err(|_| "verify")?;
    if n < 128
        || !header.starts_with(&[0x1a, 0x45, 0xdf, 0xa3])
        || !header[..n].windows(8).any(|s| s == b"matroska")
        || !header[..n]
            .windows(4)
            .any(|s| s == [0x18, 0x53, 0x80, 0x67])
    {
        return Err("verify");
    }
    Ok(())
}
// The system file manager owns MTP enumeration, conflict UI and transfer results.
// No renderer-provided shell names, URIs or executable paths.
#[tauri::command]
pub fn open_mtp() -> Result<()> {
    #[cfg(windows)]
    let (exe, args) = (
        PathBuf::from(std::env::var_os("SystemRoot").ok_or("missing")?).join("explorer.exe"),
        vec!["shell:MyComputerFolder"],
    );
    #[cfg(target_os = "linux")]
    let (exe, args) = (PathBuf::from("/usr/bin/gio"), vec!["open", "computer:///"]);
    let mut child = std::process::Command::new(exe)
        .args(args)
        .spawn()
        .map_err(|_| "unsupported")?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
#[cfg(test)]
mod tests {
    #[test]
    fn refuses_large_non_video_file() {
        let f = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(f.path(), [0; 8192]).unwrap();
        assert_eq!(super::verify_recording(f.path()), Err("verify"));
    }
}
