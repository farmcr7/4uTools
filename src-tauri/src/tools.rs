use crate::{
    process::*,
    store::{Result, Store},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    env,
    ffi::OsString,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};
pub const NAMES: [&str; 4] = ["adb", "fastboot", "scrcpy", "aapt2"];
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct Tool {
    pub name: String,
    pub path: PathBuf,
    pub hash: String,
    pub version: String,
    #[serde(default)]
    pub companions: crate::trust::Companions,
    #[serde(default)]
    pub signed: Option<bool>,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub license: String,
}
fn filename(name: &str) -> String {
    format!("{name}{}", env::consts::EXE_SUFFIX)
}
pub fn detect(name: &str) -> Option<PathBuf> {
    if !NAMES.contains(&name) {
        return None;
    }
    let exe = filename(name);
    let mut paths = Vec::new();
    if let Some(p) = env::var_os(format!("FOURUTOOLS_{}_PATH", name.to_uppercase())) {
        paths.push(PathBuf::from(p))
    }
    if let Ok(p) = env::current_exe() {
        if let Some(dir) = p.parent() {
            paths.extend([dir.join("resources").join(&exe), dir.join(&exe)])
        }
    }
    let mut roots = Vec::new();
    #[cfg(windows)]
    roots.push(PathBuf::from(r"C:\Android\Sdk"));
    for key in ["ANDROID_HOME", "ANDROID_SDK_ROOT", "LOCALAPPDATA"] {
        if let Some(p) = env::var_os(key) {
            let mut root = PathBuf::from(p);
            if key == "LOCALAPPDATA" {
                root.push("Android/Sdk")
            }
            roots.push(root);
        }
    }
    for root in roots.into_iter().rev() {
        if name == "aapt2" {
            if let Ok(versions) = std::fs::read_dir(root.join("build-tools")) {
                let mut dirs = versions
                    .flatten()
                    .map(|d| d.path().join(&exe))
                    .collect::<Vec<_>>();
                dirs.sort();
                paths.extend(dirs.into_iter().rev());
            }
        } else {
            paths.push(root.join("platform-tools").join(&exe));
        }
    }
    paths.extend(env::split_paths(&env::var_os("PATH").unwrap_or_default()).map(|d| d.join(&exe)));
    paths.into_iter().find(|p| p.is_absolute() && p.is_file())
}
pub fn digest(path: &Path, c: &CancellationToken) -> Result<String> {
    let mut f = std::fs::File::open(path).map_err(|_| "io")?;
    if !f.metadata().map_err(|_| "io")?.is_file() {
        return Err("invalid");
    }
    let mut h = Sha256::new();
    let mut buf = [0; 65536];
    loop {
        if c.is_cancelled() {
            return Err("cancelled");
        }
        let n = f.read(&mut buf).map_err(|_| "io")?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
pub fn run(
    path: &Path,
    args: Vec<OsString>,
    seconds: u64,
    c: &CancellationToken,
    input: Option<&[u8]>,
    adb: Option<&Path>,
) -> Result<Vec<u8>> {
    let req = ProcessRequest {
        executable: path.to_owned(),
        args,
        timeout: Duration::from_secs(seconds),
        stdout_limit: 16 * 1024 * 1024,
        stderr_limit: 32768,
        env: adb
            .map(|p| vec![("ADB".into(), p.as_os_str().into())])
            .unwrap_or_default(),
    };
    let o = if input.is_some() {
        ProcessRunner.run_input(req, c, input)
    } else {
        ProcessRunner.run(req, c)
    }
    .map_err(|e| match e.kind {
        ProcessFailureKind::ExecutableMissing => "missing",
        ProcessFailureKind::PermissionDenied => "restricted",
        _ => "execution",
    })?;
    if o.termination == ProcessTermination::Cancelled {
        return Err("cancelled");
    }
    if o.termination == ProcessTermination::TimedOut {
        return Err("timeout");
    }
    if !successful_exit(&o) {
        return Err("execution");
    }
    if o.stdout.truncated {
        return Err("limit");
    }
    let mut bytes = o.stdout.bytes;
    if bytes.is_empty() && !o.stderr.truncated && path.file_stem().is_some_and(|s| s == "fastboot")
    {
        bytes = o.stderr.bytes
    }
    Ok(bytes)
}
impl Tool {
    pub fn summary(&self) -> String {
        if self.companions.is_empty() {
            return String::new();
        }
        let mut h = Sha256::new();
        for (k, v) in &self.companions {
            h.update(k.as_bytes());
            h.update([0]);
            h.update(v.as_bytes());
        }
        let digest: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        format!("{} · SHA-256 {digest}", self.companions.len())
    }

    pub fn candidate(name: &str, custom: bool) -> Result<Self> {
        if !NAMES.contains(&name) {
            return Err("invalid");
        }
        let p = if custom {
            rfd::FileDialog::new().pick_file().ok_or("cancelled")?
        } else {
            detect(name).ok_or("missing")?
        };
        if p.file_name() != Some(filename(name).as_ref()) || !p.is_absolute() || !p.is_file() {
            return Err("invalid");
        }
        Ok(Self {
            name: name.into(),
            hash: digest(&p, &Default::default())?,
            companions: crate::trust::companions(&p, name, &Default::default())?,
            signed: crate::trust::authenticode(&p),
            source: match name {
                "scrcpy" => "https://github.com/Genymobile/scrcpy",
                "aapt2" => "https://developer.android.com/tools/aapt2",
                _ => "https://developer.android.com/tools/releases/platform-tools",
            }
            .into(),
            license: if name == "scrcpy" {
                "Apache-2.0"
            } else {
                "Android SDK"
            }
            .into(),
            path: p,
            version: String::new(),
        })
    }
    pub fn load(db: &Store, name: &str) -> Result<Self> {
        let t: Self =
            serde_json::from_str(&db.get(name)?.ok_or("missing")?).map_err(|_| "database")?;
        if t.name != name || !NAMES.contains(&name) {
            return Err("integrity");
        }
        Ok(t)
    }
    pub fn verified(&self, c: &CancellationToken) -> Result<&Path> {
        if self.source.is_empty()
            || self.hash != digest(&self.path, c)?
            || self.companions != crate::trust::companions(&self.path, &self.name, c)?
            || self.signed != crate::trust::authenticode(&self.path)
        {
            return Err("integrity");
        }
        Ok(&self.path)
    }
    pub fn approve(mut self, db: &Store) -> Result<Self> {
        let c = CancellationToken::default();
        let flag = if self.name == "adb" || self.name == "aapt2" {
            "version"
        } else {
            "--version"
        };
        let data = run(self.verified(&c)?, vec![flag.into()], 5, &c, None, None)?;
        let output = String::from_utf8_lossy(&data);
        let line = output.lines().next().ok_or("version")?;
        let ok = match self.name.as_str() {
            "adb" => line == "Android Debug Bridge version 1.0.41",
            "aapt2" => line.starts_with("Android Asset Packaging Tool (aapt) 2"),
            "fastboot" => line.starts_with("fastboot version "),
            "scrcpy" => {
                line.starts_with("scrcpy 3.")
                    || line.starts_with("scrcpy 4.")
                    || line.starts_with("scrcpy 5.")
            }
            _ => false,
        };
        if !ok {
            return Err("version");
        }
        self.version = output
            .lines()
            .take(if self.name == "adb" { 2 } else { 1 })
            .collect::<Vec<_>>()
            .join(" · ")
            .chars()
            .take(180)
            .collect();
        db.set(
            &self.name,
            &serde_json::to_string(&self).map_err(|_| "database")?,
        )?;
        Ok(self)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changed_binary_rejected() {
        let f = tempfile::NamedTempFile::new().unwrap();
        let c = CancellationToken::default();
        let t = Tool {
            name: "adb".into(),
            path: f.path().into(),
            companions: Default::default(),
            signed: None,
            source: "test".into(),
            license: String::new(),
            hash: digest(f.path(), &c).unwrap(),
            version: String::new(),
        };
        std::fs::write(f.path(), b"changed").unwrap();
        assert_eq!(t.verified(&c), Err("integrity"));
        assert!(detect("../adb").is_none());
    }
}
