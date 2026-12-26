use crate::{
    engine::Job,
    store::Result,
    tools::{digest, run, Tool},
};
use serde_json::{json, Value};

fn package(s: &str) -> Result<&str> {
    if s.len() > 255
        || !s.split('.').all(|p| {
            p.starts_with(|c: char| c.is_ascii_alphabetic())
                && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
    {
        return Err("invalid");
    }
    Ok(s)
}
fn parse(s: &str, system: bool) -> Vec<Value> {
    s.lines()
        .filter_map(|line| {
            let mut parts = line.strip_prefix("package:")?.split_whitespace();
            let name = package(parts.next()?).ok()?;
            let mut source = None;
            let mut version = None;
            for v in parts {
                if let Some(i) = v.strip_prefix("installer=") {
                    source = Some(i)
                }
                if let Some(n) = v.strip_prefix("versionCode:") {
                    version = Some(n)
                }
            }
            Some(json!({"name":name,"system":system,"version":version,"source":source}))
        })
        .collect()
}
fn inventory(j: &Job, flag: &str) -> Result<Vec<Value>> {
    let s = j.text(&[
        "shell",
        "pm",
        "list",
        "packages",
        "--user",
        "0",
        flag,
        "-i",
        "--show-versioncode",
    ])?;
    if !s.is_empty() && !s.starts_with("package:") {
        return Err("unsupported");
    }
    Ok(parse(&s, flag == "-s"))
}
fn listed(j: &Job, name: &str, flag: &str) -> Result<bool> {
    let out = j.text(&["shell", "pm", "list", "packages", "--user", "0", flag, name])?;
    if !out.lines().all(|l| l.starts_with("package:")) {
        return Err("verify");
    }
    Ok(out
        .lines()
        .any(|l| l.strip_prefix("package:") == Some(name)))
}
fn apk_id(line: &str) -> Result<(&str, &str)> {
    let data = line.strip_prefix("package: name='").ok_or("invalid")?;
    let (name, rest) = data.split_once("' versionCode='").ok_or("invalid")?;
    let version = rest.split_once('\'').ok_or("invalid")?.0;
    version.parse::<u64>().map_err(|_| "invalid")?;
    Ok((package(name)?, version))
}
fn stage_apks(
    sources: &[std::path::PathBuf],
    dir: &std::path::Path,
    c: &crate::process::CancellationToken,
) -> Result<Vec<std::path::PathBuf>> {
    use std::io::{Read, Write};
    let mut buffer = [0; 65536];
    let mut staged = vec![];
    for (i, p) in sources.iter().enumerate() {
        if p.extension().and_then(|v| v.to_str()) != Some("apk") {
            return Err("invalid");
        }
        let mut src = crate::tools::open_regular(p)?;
        let dest = dir.join(format!("split-{i}.apk"));
        let mut out = std::fs::File::create_new(&dest).map_err(|_| "io")?;
        loop {
            if c.is_cancelled() {
                return Err("cancelled");
            }
            let n = src.read(&mut buffer).map_err(|_| "io")?;
            if n == 0 {
                break;
            }
            out.write_all(&buffer[..n]).map_err(|_| "io")?;
        }
        staged.push(dest);
    }
    Ok(staged)
}
fn check_minimum(output: &str, api: u32) -> Result<()> {
    if let Some(min) = output.lines().find_map(|s| {
        s.strip_prefix("sdkVersion:'")
            .and_then(|v| v.strip_suffix('\''))
    }) {
        if min.parse::<u32>().map_err(|_| "unsupported")? > api {
            return Err("apkSdk");
        }
    }
    Ok(())
}
fn install(j: &Job) -> Result<Value> {
    let req = &j.request;
    req.confirm()?;
    let tool = Tool::load(j.db, "aapt2")?;
    let files = rfd::FileDialog::new()
        .add_filter("APK", &["apk"])
        .pick_files()
        .ok_or("cancelled")?;
    if files.is_empty() || files.len() > 64 {
        return Err("limit");
    }
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    let staging = builder.prefix("fourutools-").tempdir().map_err(|_| "io")?;
    let files = stage_apks(&files, staging.path(), &j.cancel)?;
    let api = j
        .text(&["shell", "getprop", "ro.build.version.sdk"])?
        .parse::<u32>()
        .map_err(|_| "unsupported")?;
    let mut expected = None;
    let mut hashes = vec![];
    for p in &files {
        if !p.is_file() || p.extension().and_then(|s| s.to_str()) != Some("apk") {
            return Err("invalid");
        }
        hashes.push(digest(p, &j.cancel)?);
        let output = run(
            tool.verified(&j.cancel)?,
            vec!["dump".into(), "badging".into(), p.as_os_str().into()],
            30,
            &j.cancel,
            None,
            None,
        )?;
        let data = String::from_utf8_lossy(&output);
        check_minimum(&data, api)?;
        let (name, version) = apk_id(data.lines().next().ok_or("invalid")?)?;
        let pair = (name.to_string(), version.to_string());
        if expected.replace(pair.clone()).is_some_and(|v| v != pair) {
            return Err("invalid");
        }
    }
    let (name, version) = expected.ok_or("invalid")?;
    let update = req.flag("update");
    if listed(j, &name, "-s")? || listed(j, &name, "-3")? != update {
        return Err("restricted");
    }
    if update && req.field("name")? != name {
        return Err("target");
    }
    j.authorize(
        if update { "update" } else { "install" },
        "danger",
        &format!("{name} · {version}"),
    )?;
    let mut args = vec![
        if files.len() > 1 {
            "install-multiple"
        } else {
            "install"
        },
        "--user",
        "0",
    ];
    if update {
        args.push("-r")
    } else {
        args.push("-R")
    }
    for (file, h) in files.iter().zip(hashes) {
        if digest(file, &j.cancel)? != h {
            return Err("integrity");
        }
        args.push(file.to_str().ok_or("invalid")?)
    }
    // The target could have changed while the native confirmation was open.
    if listed(j, &name, "-s")? || listed(j, &name, "-3")? != update {
        return Err("restricted");
    }
    j.progress(1, 3);
    let output = j.adb(&args, 300)?;
    if !String::from_utf8_lossy(&output)
        .lines()
        .any(|l| l.trim() == "Success")
    {
        return Err("verify");
    }
    j.progress(2, 3);
    if !inventory(j, "-3")?
        .iter()
        .any(|p| p["name"] == name && p["version"] == version)
    {
        return Err("verify");
    }
    j.progress(3, 3);
    Ok(json!({"name":name,"version":version}))
}
pub fn workflow(j: &Job) -> Result<Value> {
    let r = &j.request;
    match r.kind.as_str() {
        "packages" => {
            let mut items = inventory(j, "-3")?;
            items.extend(inventory(j, "-s")?);
            return Ok(json!(items));
        }
        "install" => return install(j),
        _ => (),
    }
    let name = package(r.field("name")?)?;
    if r.kind == "details" {
        let s = j.text(&["shell", "dumpsys", "package", name])?;
        let field = |k: &str| {
            s.lines()
                .find_map(|l| l.trim().strip_prefix(k))
                .filter(|v| v.len() <= 256)
        };
        return Ok(
            json!({"versionName":field("versionName="),"label":field("nonLocalizedLabel=").or_else(||field("application-label:")),"targetSdk":s.split_whitespace().find_map(|v|v.strip_prefix("targetSdk=")),"disabled":listed(j,name,"-d")?}),
        );
    }
    r.confirm()?;
    if !listed(j, name, "-3")? || listed(j, name, "-s")? {
        return Err("restricted");
    }
    let (cmd, flag, want) = match r.kind.as_str() {
        "uninstall" => ("uninstall", "-3", false),
        "enable" => ("enable", "-e", true),
        "disable" => ("disable-user", "-d", true),
        _ => return Err("invalid"),
    };
    j.authorize(&r.kind, "danger", name)?;
    if !listed(j, name, "-3")? || listed(j, name, "-s")? {
        return Err("restricted");
    }
    let result = j.text(&["shell", "pm", cmd, "--user", "0", name])?;
    if !result.contains(if cmd == "uninstall" {
        "Success"
    } else {
        "new state:"
    }) || listed(j, name, flag)? != want
    {
        return Err("verify");
    }
    Ok(Value::Null)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consent_uses_same_staged_input_even_if_original_changes() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("input.apk");
        std::fs::write(&p, b"sample").unwrap();
        let c = crate::process::CancellationToken::default();
        let staged = stage_apks(std::slice::from_ref(&p), d.path(), &c).unwrap();
        std::fs::write(p, b"replaced").unwrap();
        assert_eq!(std::fs::read(&staged[0]).unwrap(), b"sample");
    }
    #[test]
    fn minimum_sdk_rejects_newer_platform() {
        assert_eq!(check_minimum("package\nsdkVersion:'35'", 34), Err("apkSdk"));
        assert_eq!(check_minimum("sdkVersion:'34'", 34), Ok(()));
        assert_eq!(
            check_minimum("sdkVersion:'preview'", 34),
            Err("unsupported")
        );
    }
    #[test]
    fn inventory_and_apk_identity() {
        let p = parse(
            "package:org.test.app versionCode:14 installer=com.store",
            false,
        );
        assert_eq!(p[0]["version"], "14");
        assert_eq!(
            apk_id("package: name='org.test.app' versionCode='14' versionName='1.4'").unwrap(),
            ("org.test.app", "14")
        );
        for v in ["-s", "a b", "a..b", "x;id", "a/../b"] {
            assert!(package(v).is_err())
        }
    }
}
