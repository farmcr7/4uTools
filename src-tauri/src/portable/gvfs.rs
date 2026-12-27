//! Use the GVfs FUSE bridge, never a renderer-supplied path or URI.
use super::*;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
pub(super) struct Backend {
    root: PathBuf,
}
impl Backend {
    pub(super) fn new() -> Result<Self> {
        let root =
            PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").ok_or("unsupported")?).join("gvfs");
        if !root.is_absolute() || root.canonicalize().map_err(|_| "unsupported")? != root {
            return Err("unsupported");
        }
        Ok(Self { root })
    }
    fn mounted(&self) -> Result<()> {
        let mounts = fs::read_to_string("/proc/self/mountinfo").map_err(|_| "unsupported")?;
        if !mounts.lines().any(|line| {
            line.contains(" - fuse.gvfsd-fuse ")
                && line.split_whitespace().nth(4) == self.root.to_str()
        }) {
            return Err("portableLost");
        }
        Ok(())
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
        if identity(&p)? != n.identity {
            return Err("portableLost");
        }
        Ok(p)
    }
}

pub(super) fn local_only(path: &Path) -> Result<()> {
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
    Ok(format!(
        "{}:{}:{}",
        m.dev(),
        m.ino(),
        if m.is_file() { m.mtime() } else { 0 }
    ))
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
            let identity = identity(&p)?;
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
