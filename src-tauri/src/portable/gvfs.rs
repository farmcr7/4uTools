//! Use the GVfs FUSE bridge, never a renderer-supplied path or URI.
use super::*;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
pub(in crate::portable) struct Backend {
    pub(in crate::portable) root: PathBuf,
    mount: u64,
}

fn mount_id(root: &Path, table: &str) -> Result<u64> {
    let mut entries = table
        .lines()
        .filter(|line| line.split_whitespace().nth(4) == root.to_str());
    let line = entries.next().ok_or("portableLost")?;
    if entries.next().is_some() || !line.contains(" - fuse.gvfsd-fuse ") {
        return Err("portableLost");
    }
    line.split_whitespace()
        .next()
        .and_then(|v| v.parse().ok())
        .ok_or("portableLost")
}

fn current(root: &Path) -> Result<u64> {
    mount_id(
        root,
        &fs::read_to_string("/proc/self/mountinfo").map_err(|_| "unsupported")?,
    )
}

fn selected(root: &Path, path: &Path) -> Result<PathBuf> {
    let rel = path.strip_prefix(root).map_err(|_| "restricted")?;
    let (mount, child) = rel
        .to_str()
        .ok_or("invalid")?
        .split_once('/')
        .ok_or("restricted")?;
    if !mount.starts_with("mtp:") || mount.len() == 4 {
        return Err("restricted");
    }
    // Some bridges expose a storage label before the shared-storage path.
    if let Some((_, relative)) = child.split_once('/') {
        crate::files::validate(relative)?;
    }
    let checked = crate::files::safe_local(&root.join(mount), child)?;
    if checked.canonicalize().map_err(|_| "portableLost")? != checked {
        return Err("restricted");
    }
    Ok(checked)
}
impl Backend {
    pub(in crate::portable) fn new() -> Result<Self> {
        let root =
            PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").ok_or("unsupported")?).join("gvfs");
        if !root.is_absolute() || root.canonicalize().map_err(|_| "unsupported")? != root {
            return Err("unsupported");
        }
        let mount = current(&root)?;
        Ok(Self { root, mount })
    }
    pub(in crate::portable) fn mounted(&self) -> Result<()> {
        if current(&self.root)? != self.mount {
            return Err("portableLost");
        }
        Ok(())
    }
    pub(in crate::portable) fn pick(&self, path: &Path) -> Result<(fs::File, String)> {
        self.mounted()?;
        let path = selected(&self.root, path)?;
        let file = crate::tools::open_regular(&path)?;
        let meta = file.metadata().map_err(io_error)?;
        let key = fingerprint(&meta);
        if meta.dev() != fs::metadata(&self.root).map_err(io_error)?.dev()
            || identity(&path)? != key
        {
            return Err("portableLost");
        }
        self.mounted()?;
        Ok((file, key))
    }
    fn path(&self, n: &Node) -> Result<PathBuf> {
        self.mounted()?;
        let p = PathBuf::from(&n.id);
        let rel = p.strip_prefix(&self.root).map_err(|_| "restricted")?;
        let first = rel
            .iter()
            .next()
            .and_then(|v| v.to_str())
            .ok_or("invalid")?;
        if !first.starts_with("mtp:") || p.canonicalize().map_err(|_| "portableLost")? != p {
            return Err("portableLost");
        }
        if format!("{}:{}", self.mount, identity(&p)?) != n.identity {
            return Err("portableLost");
        }
        Ok(p)
    }
}

pub(in crate::portable) fn local_only(path: &Path) -> Result<()> {
    let runtime =
        PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").ok_or("unsupported")?).join("gvfs");
    let actual = path.canonicalize().map_err(io_error)?;
    if actual.starts_with(&runtime) || runtime.starts_with(&actual) {
        Err("restricted")
    } else {
        Ok(())
    }
}
fn identity(p: &Path) -> Result<String> {
    let m = p.symlink_metadata().map_err(|_| "portableLost")?;
    if m.is_symlink() || !(m.is_dir() || m.is_file()) {
        return Err("restricted");
    }
    Ok(fingerprint(&m))
}
fn fingerprint(m: &fs::Metadata) -> String {
    if m.is_file() {
        format!(
            "{}:{}:{}:{}:{}",
            m.dev(),
            m.ino(),
            m.len(),
            m.mtime(),
            m.mtime_nsec()
        )
    } else {
        format!("{}:{}", m.dev(), m.ino())
    }
}
impl Provider for Backend {
    fn list(&mut self, parent: Option<&Node>, flow: &Flow) -> Result<Vec<Node>> {
        self.mounted()?;
        let path = match parent {
            Some(n) => self.path(n)?,
            None => self.root.clone(),
        };
        let mut nodes = vec![];
        for e in fs::read_dir(path).map_err(|_| "portableLost")? {
            flow.check()?;
            let e = e.map_err(io_error)?;
            let name = e.file_name().into_string().map_err(|_| "invalid")?;
            let p = e.path();
            let meta = p.symlink_metadata().map_err(io_error)?;
            if parent.is_none() && (!name.starts_with("mtp:") || !meta.is_dir()) {
                continue;
            }
            let kind = match parent {
                None => Kind::Device,
                Some(n) if n.kind == Kind::Device && meta.is_dir() => Kind::Storage,
                _ if meta.is_dir() => Kind::Folder,
                _ if meta.is_file() => Kind::File,
                _ => return Err("restricted"),
            };
            let identity = format!("{}:{}", self.mount, identity(&p)?);
            let id = p.to_str().ok_or("invalid")?.to_owned();
            let name = if parent.is_none() {
                format!("MTP · {:x}", meta.ino())
            } else {
                name
            };
            nodes.push(Node {
                identity,
                id,
                name,
                kind,
                size: if meta.is_file() { meta.len() } else { 0 },
                write: matches!(kind, Kind::Storage | Kind::Folder)
                    && !meta.permissions().readonly(),
            });
            if nodes.len() > LIMIT {
                return Err("limit");
            }
        }
        self.mounted()?;
        Ok(nodes)
    }
    fn read(&mut self, n: &Node) -> Result<Box<dyn Read>> {
        Ok(Box::new(crate::tools::open_regular(&self.path(n)?)?))
    }
    fn mkdir(&mut self, parent: &Node, name: &str, flow: &Flow) -> Result<String> {
        component(name)?;
        let path = self.path(parent)?.join(name);
        flow.check()?;
        fs::create_dir(&path).map_err(io_error)?;
        Ok(path.to_str().ok_or("invalid")?.into())
    }
    fn put(
        &mut self,
        parent: &Node,
        name: &str,
        src: &mut fs::File,
        size: u64,
        flow: &Flow,
    ) -> Result<(String, Vec<u8>)> {
        component(name)?;
        let path = self.path(parent)?.join(name);
        flow.check()?;
        let mut f = fs::File::create_new(&path).map_err(io_error)?;
        let hash = flow.copy(src, &mut f, size)?;
        flow.check()?;
        f.flush().map_err(io_error)?;
        flow.check()?;
        f.sync_all().map_err(io_error)?;
        flow.check()?;
        drop(f);
        Ok((path.to_str().ok_or("invalid")?.into(), hash))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_and_picker_require_an_unambiguous_live_mount() {
        let root = Path::new("/run/user/1/gvfs");
        let line = "12 3 0:4 / /run/user/1/gvfs rw - fuse.gvfsd-fuse gvfs rw";
        assert_eq!(mount_id(root, line), Ok(12));
        assert_eq!(mount_id(root, &line.replacen("12", "34", 1)), Ok(34));
        for bad in [
            "".into(),
            line.replace("gvfsd-fuse", "other"),
            format!("{line}\n{line}"),
            line.replace("gvfs rw", "gvfs2 rw"),
        ] {
            assert_eq!(mount_id(root, &bad), Err("portableLost"));
        }
    }
    #[test]
    fn picker_rejects_links_non_mtp_and_storage_prefixed_private_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let store = root.join("mtp:phone/Internal");
        fs::create_dir_all(&store).unwrap();
        let file = store.join("photo");
        fs::write(&file, b"a").unwrap();
        assert_eq!(selected(&root, &file), Ok(file.clone()));
        std::os::unix::fs::symlink(&file, store.join("alias")).unwrap();
        for path in [
            store.join("alias"),
            store.join("Android/data/x"),
            root.join("mtp:phone/Android/obb/x"),
            root.join("other/photo"),
        ] {
            assert_eq!(selected(&root, &path), Err("restricted"));
        }
    }
}
