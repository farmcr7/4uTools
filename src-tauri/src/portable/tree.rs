//! Device-local capabilities. No ADB identifier, URI, COM pointer or host
//! path is ever accepted as a renderer-provided portable target.
use super::*;
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs,
    io::{Read, Write},
    sync::OnceLock,
    time::Instant,
};
use uuid::Uuid;
const LIMIT: usize = 4096;
const DEPTH: usize = 32;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Device,
    Storage,
    Folder,
    File,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Node {
    // Private lookup key and provider-specific identity.
    id: String,
    identity: String,
    name: String,
    kind: Kind,
    size: u64,
    write: bool,
}
impl Node {
    fn key(&self, parent: &str) -> String {
        static SECRET: OnceLock<Uuid> = OnceLock::new();
        let mut hash = Sha256::new();
        hash.update(SECRET.get_or_init(Uuid::new_v4).as_bytes());
        hash.update(format!("{parent:?}{self:?}"));
        hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }
}
struct Flow<'a> {
    cancel: &'a CancellationToken,
    journal: Journal,
    until: Instant,
    progress: &'a dyn Fn(usize, usize),
}
impl Flow<'_> {
    fn check(&self) -> Result<()> {
        if self.cancel.is_cancelled() {
            Err("cancelled")
        } else if Instant::now() >= self.until {
            Err("timeout")
        } else {
            Ok(())
        }
    }
    fn copy(&self, mut src: impl Read, mut dst: impl Write, size: u64) -> Result<Vec<u8>> {
        let mut total = 0u64;
        let mut h = Sha256::new();
        let mut buf = [0; 65536];
        let mut next = 0;
        loop {
            self.check()?;
            let n = src.read(&mut buf).map_err(|_| "portableLost")?;
            self.check()?;
            if n == 0 {
                break;
            }
            total = total.checked_add(n as u64).ok_or("limit")?;
            if total > size {
                return Err("verify");
            }
            // A short native write must not start another write after cancellation.
            let mut pending = &buf[..n];
            while !pending.is_empty() {
                self.check()?;
                let written = match dst.write(pending) {
                    Ok(0) => return Err("io"),
                    Ok(bytes) => bytes,
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(io_error(e)),
                };
                self.check()?;
                pending = pending.get(written..).ok_or("io")?;
            }
            h.update(&buf[..n]);
            if total >= next || total == size {
                (self.progress)(total as usize, size as usize);
                next = total.saturating_add(1048576);
            }
        }
        self.check()?;
        if total != size {
            return Err("verify");
        }
        Ok(h.finalize().to_vec())
    }
}
pub(super) fn io_error(e: std::io::Error) -> &'static str {
    match e.kind() {
        std::io::ErrorKind::AlreadyExists => "conflict",
        std::io::ErrorKind::StorageFull => "storageFull",
        std::io::ErrorKind::PermissionDenied => "restricted",
        _ => "io",
    }
}
trait Provider {
    fn list(&mut self, parent: Option<&Node>, flow: &Flow) -> Result<Vec<Node>>;
    fn read(&mut self, node: &Node) -> Result<Box<dyn Read>>;
    fn mkdir(&mut self, parent: &Node, name: &str, flow: &Flow) -> Result<String>;
    fn put(
        &mut self,
        parent: &Node,
        name: &str,
        src: &mut fs::File,
        size: u64,
        flow: &Flow,
    ) -> Result<(String, Vec<u8>)>;
}
#[cfg(windows)]
#[path = "wpd.rs"]
mod native;
#[cfg(target_os = "linux")]
#[path = "gvfs.rs"]
pub(super) mod native;
fn component(name: &str) -> Result<()> {
    if name.contains('/') {
        return Err("invalid");
    }
    crate::files::validate(name)
}
fn children(p: &mut dyn Provider, parent: Option<&Node>, flow: &Flow) -> Result<Vec<Node>> {
    flow.check()?;
    let items = p.list(parent, flow)?;
    flow.check()?;
    if items.len() > LIMIT {
        return Err("limit");
    }
    let mut ids = HashSet::new();
    for n in &items {
        if n.id.is_empty() || n.identity.is_empty() || !ids.insert(&n.id) {
            return Err("verify");
        }
        component(&n.name)?;
    }
    Ok(items)
}
fn route(
    p: &mut dyn Provider,
    keys: &[String],
    flow: &Flow,
) -> Result<(Option<Node>, String, String)> {
    if keys.len() > DEPTH {
        return Err("limit");
    }
    let mut parent = None;
    let mut key = String::new();
    let mut names = vec![];
    for target in keys {
        if target.len() != 64 {
            return Err("invalid");
        }
        let next = children(p, parent.as_ref(), flow)?
            .into_iter()
            .find(|n| n.key(&key) == *target)
            .ok_or("portableLost")?;
        names.push(next.name.clone());
        if names.len() > 2 {
            crate::files::validate(&names[2..].join("/"))?;
        }
        key = target.clone();
        parent = Some(next);
    }
    Ok((parent, key, names.join("/")))
}
fn fresh(p: &mut dyn Provider, parent: &Node, item: &Node, flow: &Flow) -> Result<()> {
    if children(p, Some(parent), flow)?.contains(item) {
        Ok(())
    } else {
        Err("portableLost")
    }
}
fn created(
    p: &mut dyn Provider,
    parent: &Node,
    id: &str,
    name: &str,
    kind: Kind,
    size: u64,
    flow: &Flow,
) -> Result<Node> {
    let found = children(p, Some(parent), flow)?;
    let mut matching = found
        .into_iter()
        .filter(|n| n.name.eq_ignore_ascii_case(name));
    let obj = matching.next().ok_or("verify")?;
    if matching.next().is_some()
        || obj.id != id
        || obj.name != name
        || obj.kind != kind
        || obj.size != size
    {
        return Err("verify");
    }
    Ok(obj)
}
fn consume(left: &mut usize, depth: usize, flow: &Flow) -> Result<()> {
    flow.check()?;
    if *left == 0 || depth > DEPTH {
        return Err("limit");
    }
    *left -= 1;
    Ok(())
}
// Keep only private, bounded verification material for this worker. A provider
// can reuse a persistent ID after editing a file without changing its size.
struct Checked {
    parent: Node,
    node: Node,
    rel: String,
    expected: Expected,
}
enum Expected {
    File(Vec<u8>),
    Folder(Vec<String>),
}
struct Batch<'a, 'b> {
    checked: Vec<Checked>,
    provider: &'a mut dyn Provider,
    flow: &'a Flow<'b>,
    left: usize,
}
impl Batch<'_, '_> {
    fn remember(&mut self, parent: &Node, node: &Node, rel: &str, expected: Expected) {
        if matches!(expected, Expected::File(_)) {
            self.flow.journal.verified();
        }
        self.checked.push(Checked {
            parent: parent.clone(),
            node: node.clone(),
            rel: rel.to_owned(),
            expected,
        });
    }
    fn verify_tree(&mut self, base: &Path) -> Result<()> {
        for checked in &self.checked {
            self.flow.check()?;
            let node = &checked.node;
            let path = crate::files::safe_local(base, &checked.rel)?;
            fresh(self.provider, &checked.parent, node, self.flow)?;
            match &checked.expected {
                Expected::File(hash) => {
                    if self
                        .flow
                        .copy(self.provider.read(node)?, std::io::sink(), node.size)?
                        != *hash
                        || self.flow.copy(
                            crate::tools::open_regular(&crate::files::safe_local(
                                base,
                                &checked.rel,
                            )?)?,
                            std::io::sink(),
                            node.size,
                        )? != *hash
                    {
                        return Err("verify");
                    }
                }
                Expected::Folder(names) => {
                    let mut current: Vec<_> = children(self.provider, Some(node), self.flow)?
                        .into_iter()
                        .map(|c| c.name)
                        .collect();
                    current.sort();
                    if current != *names || local_children(&path, self.flow)? != *names {
                        return Err("conflict");
                    }
                }
            }
        }
        self.flow.check()
    }
    fn download(
        &mut self,
        parent: &Node,
        n: &Node,
        dest: &Path,
        rel: &str,
        depth: usize,
    ) -> Result<()> {
        consume(&mut self.left, depth, self.flow)?;
        let path = crate::files::safe_local(dest, rel)?;
        fresh(self.provider, parent, n, self.flow)?;
        match n.kind {
            Kind::Folder => {
                let entries = children(self.provider, Some(n), self.flow)?;
                let mut names = HashSet::new();
                for child in &entries {
                    if !names.insert(child.name.to_lowercase()) {
                        return Err("conflict");
                    }
                    // A keep-both name changes only the destination. Enforce the
                    // storage-relative source policy before creating anything.
                    if parent.kind == Kind::Storage {
                        crate::files::validate(&format!("{}/{}", n.name, child.name))?;
                    }
                    crate::files::validate(&format!("{rel}/{}", child.name))?;
                }
                self.flow.check()?;
                if path.try_exists().map_err(io_error)? {
                    return Err("conflict");
                }
                self.flow.journal.writing();
                self.flow.check()?;
                fs::create_dir(&path).map_err(io_error)?;
                self.flow.check()?;
                for child in &entries {
                    self.download(n, child, dest, &format!("{rel}/{}", child.name), depth + 1)?;
                }
                let now = children(self.provider, Some(n), self.flow)?;
                if now.len() != entries.len() || !now.iter().all(|node| entries.contains(node)) {
                    return Err("portableLost");
                }
                fresh(self.provider, parent, n, self.flow)?;
                let mut expected: Vec<_> = entries.into_iter().map(|e| e.name).collect();
                expected.sort();
                self.remember(parent, n, rel, Expected::Folder(expected));
                Ok(())
            }
            Kind::File => {
                use std::io::Seek;
                let mut staged = tempfile::NamedTempFile::new_in(path.parent().ok_or("invalid")?)
                    .map_err(io_error)?;
                let h = self
                    .flow
                    .copy(self.provider.read(n)?, &mut staged, n.size)?;
                staged.as_file().sync_all().map_err(io_error)?;
                self.flow.check()?;
                staged.rewind().map_err(io_error)?;
                if self.flow.copy(&mut staged, std::io::sink(), n.size)? != h {
                    return Err("verify");
                }
                fresh(self.provider, parent, n, self.flow)?;
                // Same-size edits can keep their WPD identity or GVFS timestamp.
                if self
                    .flow
                    .copy(self.provider.read(n)?, std::io::sink(), n.size)?
                    != h
                {
                    return Err("verify");
                }
                fresh(self.provider, parent, n, self.flow)?;
                if crate::files::safe_local(dest, rel)? != path {
                    return Err("restricted");
                }
                self.flow.check()?;
                self.flow.journal.writing();
                self.flow.check()?;
                staged
                    .persist_noclobber(&path)
                    .map_err(|e| io_error(e.error))?;
                if crate::files::safe_local(dest, rel)? != path
                    || self.flow.copy(
                        crate::tools::open_regular(&path)?,
                        std::io::sink(),
                        n.size,
                    )? != h
                {
                    return Err("verify");
                }
                fresh(self.provider, parent, n, self.flow)?;
                self.remember(parent, n, rel, Expected::File(h));
                Ok(())
            }
            _ => Err("unsupported"),
        }
    }
    fn upload(&mut self, parent: &Node, base: &Path, rel: &str, depth: usize) -> Result<()> {
        consume(&mut self.left, depth, self.flow)?;
        if !parent.write {
            return Err("restricted");
        }
        let path = crate::files::safe_local(base, rel)?;
        let name = rel.rsplit('/').next().ok_or("invalid")?;
        if children(self.provider, Some(parent), self.flow)?
            .iter()
            .any(|n| n.name.to_lowercase() == name.to_lowercase())
        {
            return Err("conflict");
        }
        if path.is_dir() {
            self.flow.journal.writing();
            self.flow.check()?;
            let id = self.provider.mkdir(parent, name, self.flow)?;
            let dir = created(self.provider, parent, &id, name, Kind::Folder, 0, self.flow)?;
            let list = local_children(&path, self.flow)?;
            for sub in &list {
                self.upload(&dir, base, &format!("{rel}/{sub}"), depth + 1)?;
            }
            if list != local_children(&path, self.flow)? {
                return Err("conflict");
            }
            fresh(self.provider, parent, &dir, self.flow)?;
            self.remember(parent, &dir, rel, Expected::Folder(list));
            Ok(())
        } else {
            let mut input = crate::tools::open_regular(&path)?;
            let size = input.metadata().map_err(io_error)?.len();
            self.flow.journal.writing();
            self.flow.check()?;
            let (id, hash) = self
                .provider
                .put(parent, name, &mut input, size, self.flow)?;
            let node = created(
                self.provider,
                parent,
                &id,
                name,
                Kind::File,
                size,
                self.flow,
            )?;
            let readback = self
                .flow
                .copy(self.provider.read(&node)?, std::io::sink(), size)?;
            if hash != readback
                || hash
                    != self.flow.copy(
                        crate::tools::open_regular(&crate::files::safe_local(base, rel)?)?,
                        std::io::sink(),
                        size,
                    )?
            {
                return Err("verify");
            }
            fresh(self.provider, parent, &node, self.flow)?;
            self.remember(parent, &node, rel, Expected::File(hash));
            Ok(())
        }
    }
}
fn local_children(dir: &Path, flow: &Flow) -> Result<Vec<String>> {
    let mut names = vec![];
    for entry in fs::read_dir(dir).map_err(io_error)? {
        flow.check()?;
        let name = entry
            .map_err(io_error)?
            .file_name()
            .into_string()
            .map_err(|_| "invalid")?;
        component(&name)?;
        names.push(name);
        if names.len() > LIMIT {
            return Err("limit");
        }
    }
    names.sort();
    Ok(names)
}
fn page(p: &mut dyn Provider, selected: Option<&Node>, key: &str, flow: &Flow) -> Result<Value> {
    if selected.is_some_and(|n| n.kind == Kind::File) {
        return Err("invalid");
    }
    let list = children(p, selected, flow)?;
    let rows: Vec<_> = list
        .iter()
        .map(|n| {
            json!({
                "key":n.key(key),"name":n.name,"dir":n.kind!=Kind::File,
                "size":n.size,"copy":matches!(n.kind,Kind::Folder|Kind::File)
            })
        })
        .collect();
    Ok(json!({"rows":rows,"write":selected.is_some_and(|n|n.write)}))
}

// Passive hotplug observation uses opaque keys only. It neither opens a device
// nor creates a durable Activity row on every tick.
pub(super) fn roots(cancel: &CancellationToken, until: Instant) -> Result<Value> {
    let flow = Flow {
        cancel,
        until,
        journal: Journal::default(),
        progress: &|_, _| {},
    };
    page(&mut native::Backend::new()?, None, "", &flow)
}
pub(super) fn workflow(j: &Task) -> Result<Value> {
    let flow = Flow {
        cancel: &j.cancel,
        until: j.until,
        journal: j.journal.clone(),
        progress: &|a, b| j.progress(a, b),
    };
    let keys: Vec<String> =
        serde_json::from_value(j.request.data["keys"].clone()).map_err(|_| "invalid")?;
    let mut p = native::Backend::new()?;
    let (selected, key, label) = route(&mut p, &keys, &flow)?;
    let action = j.request.kind.as_str();
    if action == "portableBrowse" {
        return page(&mut p, selected.as_ref(), &key, &flow);
    }
    j.request.confirm()?;
    let chosen = selected.ok_or("invalid")?;
    let mut batch = Batch {
        provider: &mut p,
        flow: &flow,
        checked: Vec::new(),
        left: LIMIT,
    };
    let destination = if action == "portableGet" {
        if keys.len() < 3 || !matches!(chosen.kind, Kind::Folder | Kind::File) {
            return Err("restricted");
        }
        let local = rfd::FileDialog::new().pick_folder().ok_or("cancelled")?;
        flow.check()?;
        native::local_only(&local)?;
        let mut name = chosen.name.clone();
        let path = crate::files::safe_local(&local, &name)?;
        if path.try_exists().map_err(io_error)? {
            if !j.request.flag("keepBoth") {
                return Err("conflict");
            }
            name = crate::files::sibling(&name, &Uuid::new_v4().to_string())?;
        }
        let dest = crate::files::safe_local(&local, &name)?;
        flow.check()?;
        crate::confirm_with(
            &j.words,
            action,
            "portableTreeWarn",
            &format!("{label}\n{}", dest.display()),
        )?;
        let (parent, _, _) = route(batch.provider, &keys[..keys.len() - 1], &flow)?;
        batch.download(&parent.ok_or("invalid")?, &chosen, &local, &name, 1)?;
        if chosen.kind == Kind::Folder {
            batch.verify_tree(&local)?;
        }
        dest.to_str().ok_or("invalid")?.to_owned()
    } else {
        if !chosen.write || keys.len() < 2 {
            return Err("restricted");
        }
        let picker = rfd::FileDialog::new();
        let local = match action {
            "portablePut" => picker.pick_file(),
            "portableFolder" => picker.pick_folder(),
            _ => return Err("invalid"),
        }
        .ok_or("cancelled")?;
        flow.check()?;
        native::local_only(&local)?;
        let base = local.parent().ok_or("invalid")?;
        let name = local
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("invalid")?;
        component(name)?;
        let private = format!("4uTools-{}", Uuid::new_v4());
        flow.check()?;
        crate::confirm_with(
            &j.words,
            action,
            "portableTreeWarn",
            &format!("{}\n{label}/{private}/{name}", local.display()),
        )?;
        route(batch.provider, &keys, &flow)?;
        let checked = crate::files::safe_local(base, name)?;
        if checked.is_dir() != (action == "portableFolder") {
            return Err("invalid");
        }
        flow.journal.writing();
        flow.check()?;
        let id = batch.provider.mkdir(&chosen, &private, &flow)?;
        let dir = created(
            batch.provider,
            &chosen,
            &id,
            &private,
            Kind::Folder,
            0,
            &flow,
        )?;
        batch.upload(&dir, base, name, 1)?;
        if action == "portableFolder" {
            batch.verify_tree(base)?;
        }
        fresh(batch.provider, &chosen, &dir, &flow)?;
        format!("{label}/{private}/{name}")
    };
    route(batch.provider, &keys, &flow)?;
    flow.check()?;
    Ok(json!({"count":LIMIT-batch.left,"destination":destination}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeMap, time::Duration};
    #[derive(Default)]
    struct Fake {
        objects: BTreeMap<String, (Node, Vec<u8>)>,
        lost: bool,
        corrupt: bool,
        short: bool,
        fail_on: Option<String>,
    }
    impl Fake {
        fn add(&mut self, path: &str, kind: Kind, bytes: &[u8]) -> Node {
            let n = Node {
                id: path.into(),
                identity: Uuid::new_v4().to_string(),
                name: path.rsplit('/').next().unwrap().into(),
                size: bytes.len() as u64,
                kind,
                write: kind != Kind::File,
            };
            self.objects
                .insert(path.into(), (n.clone(), bytes.to_vec()));
            n
        }
    }
    impl Provider for Fake {
        fn list(&mut self, parent: Option<&Node>, _: &Flow) -> Result<Vec<Node>> {
            if self.lost {
                return Err("portableLost");
            }
            Ok(self
                .objects
                .values()
                .filter(|(n, _)| {
                    n.id.rsplit_once('/').map(|v| v.0) == parent.map(|p| p.id.as_str())
                })
                .map(|(n, _)| n.clone())
                .collect())
        }
        fn read(&mut self, n: &Node) -> Result<Box<dyn Read>> {
            if self.fail_on.as_deref() == Some(n.id.as_str()) {
                return Err("portableLost");
            }
            let mut b = self.objects.get(&n.id).ok_or("portableLost")?.1.clone();
            if self.short {
                b.pop();
            }
            if self.corrupt && !b.is_empty() {
                b[0] ^= 1;
            }
            Ok(Box::new(std::io::Cursor::new(b)))
        }
        fn mkdir(&mut self, p: &Node, name: &str, _: &Flow) -> Result<String> {
            Ok(self.add(&format!("{}/{name}", p.id), Kind::Folder, &[]).id)
        }
        fn put(
            &mut self,
            p: &Node,
            name: &str,
            src: &mut fs::File,
            size: u64,
            f: &Flow,
        ) -> Result<(String, Vec<u8>)> {
            if self.fail_on.as_deref() == Some(name) {
                self.add(&format!("{}/{name}", p.id), Kind::File, b"x");
                return Err("storageFull");
            }
            let mut b = vec![];
            let hash = f.copy(src, &mut b, size)?;
            Ok((
                self.add(&format!("{}/{name}", p.id), Kind::File, &b).id,
                hash,
            ))
        }
    }
    fn flow(c: &CancellationToken) -> Flow<'_> {
        Flow {
            journal: Journal::default(),
            cancel: c,
            progress: &|_, _| {},
            until: Instant::now() + Duration::from_secs(5),
        }
    }
    #[cfg(windows)]
    #[test]
    #[ignore = "read-only WPD enumeration in an interactive Windows profile"]
    fn enumerate_wpd_without_logging_identifiers() {
        let c = CancellationToken::default();
        let mut p = native::Backend::new().expect("COM apartment");
        let roots = children(&mut p, None, &flow(&c)).expect("WPD discovery");
        assert!(roots.iter().all(|n| n.kind == Kind::Device));
        println!("WPD device count {}", roots.len());
    }
    #[test]
    fn device_storage_and_contents_are_separate_observations() {
        let mut p = Fake::default();
        let c = CancellationToken::default();
        let f = flow(&c);
        let dev = p.add("phone", Kind::Device, &[]);
        let roots = page(&mut p, None, "", &f).unwrap();
        let key = roots["rows"][0]["key"].as_str().unwrap();
        assert_eq!(key, dev.key(""));
        assert_eq!(roots["rows"][0]["copy"], false);
        assert_eq!(
            page(&mut p, Some(&dev), key, &f).unwrap()["rows"],
            json!([])
        );
        let store = p.add("phone/storage", Kind::Storage, &[]);
        let stores = page(&mut p, Some(&dev), key, &f).unwrap();
        let storage_key = stores["rows"][0]["key"].as_str().unwrap();
        assert_eq!(storage_key, store.key(key));
        assert_eq!(stores["rows"][0]["copy"], false);
        p.add("phone/storage/photo", Kind::File, b"data");
        let files = page(&mut p, Some(&store), storage_key, &f).unwrap();
        assert_eq!(files["rows"][0]["size"], 4);
        assert_eq!(files["rows"][0]["copy"], true);
        p.lost = true;
        assert_eq!(
            page(&mut p, Some(&store), storage_key, &f),
            Err("portableLost")
        );
    }
    #[test]
    fn opaque_selection_rejects_replaced_or_missing_device() {
        let mut p = Fake::default();
        let c = CancellationToken::default();
        let f = flow(&c);
        let dev = p.add("one", Kind::Device, &[]);
        let key = vec![dev.key("")];
        assert!(route(&mut p, &key, &f).is_ok());
        p.add("one", Kind::Device, &[]);
        assert_eq!(route(&mut p, &key, &f), Err("portableLost"));
        p.lost = true;
        assert_eq!(children(&mut p, None, &f), Err("portableLost"));
        assert!(component("../x").is_err());
    }
    #[test]
    fn keep_both_cannot_rename_away_restricted_source_paths() {
        for child in ["Data", "obb"] {
            let mut p = Fake::default();
            let store = p.add("store", Kind::Storage, &[]);
            let android = p.add("store/Android", Kind::Folder, &[]);
            p.add(&format!("store/Android/{child}"), Kind::Folder, &[]);
            let dest = tempfile::tempdir().unwrap();
            fs::create_dir(dest.path().join("Android")).unwrap();
            let token = CancellationToken::default();
            let f = flow(&token);
            let result = Batch {
                provider: &mut p,
                flow: &f,
                checked: Vec::new(),
                left: LIMIT,
            }
            .download(&store, &android, dest.path(), "Android-copy", 1);
            assert_eq!(result, Err("restricted"));
            assert_eq!(f.journal.partial_count(), None);
            assert!(!dest.path().join("Android-copy").exists());
            assert!(dest.path().join("Android").is_dir());
        }
    }
    #[test]
    fn folder_roundtrip_conflicts_short_stream_and_corrupt_readback() {
        let mut p = Fake::default();
        let c = CancellationToken::default();
        let f = flow(&c);
        let storage = p.add("store", Kind::Storage, &[]);
        let local = tempfile::tempdir().unwrap();
        let dest = tempfile::tempdir().unwrap();
        fs::create_dir(local.path().join("folder")).unwrap();
        fs::write(local.path().join("folder/ملف"), b"data").unwrap();
        let upload = |p: &mut Fake| {
            Batch {
                provider: p,
                flow: &f,
                checked: Vec::new(),
                left: LIMIT,
            }
            .upload(&storage, local.path(), "folder", 1)
        };
        upload(&mut p).unwrap();
        assert_eq!(upload(&mut p), Err("conflict"));
        let folder = p.objects["store/folder"].0.clone();
        let download = |p: &mut Fake, rel: &str| {
            Batch {
                provider: p,
                flow: &f,
                checked: Vec::new(),
                left: LIMIT,
            }
            .download(&storage, &folder, dest.path(), rel, 1)
        };
        download(&mut p, "copy").unwrap();
        assert_eq!(fs::read(dest.path().join("copy/ملف")).unwrap(), b"data");
        assert_eq!(download(&mut p, "copy"), Err("conflict"));
        p.short = true;
        assert_eq!(download(&mut p, "partial"), Err("verify"));
        assert!(!dest.path().join("partial/ملف").exists());
        p.short = false;
        p.corrupt = true;
        fs::write(local.path().join("new"), b"data").unwrap();
        assert_eq!(
            Batch {
                provider: &mut p,
                flow: &f,
                checked: Vec::new(),
                left: LIMIT
            }
            .upload(&storage, local.path(), "new", 1),
            Err("verify")
        );
    }
    #[test]
    fn cancellation_during_a_native_call_stops_the_next_write() {
        struct Short(CancellationToken, usize);
        impl Write for Short {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                self.1 += 1;
                self.0.cancel();
                Ok(1)
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        struct ReadCancel(CancellationToken);
        impl Read for ReadCancel {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                buf[0] = 1;
                self.0.cancel();
                Ok(1)
            }
        }
        let c = CancellationToken::default();
        let mut output = Short(c.clone(), 0);
        assert_eq!(
            flow(&c).copy(&b"data"[..], &mut output, 4),
            Err("cancelled")
        );
        assert_eq!(output.1, 1);
        let c = CancellationToken::default();
        let mut b = vec![];
        assert_eq!(
            flow(&c).copy(ReadCancel(c.clone()), &mut b, 1),
            Err("cancelled")
        );
        assert!(b.is_empty());
    }
    #[test]
    fn recursive_disconnect_preserves_verified_prefix_and_unrelated_data() {
        let mut p = Fake::default();
        let storage = p.add("store", Kind::Storage, &[]);
        let folder = p.add("store/source", Kind::Folder, &[]);
        p.add("store/source/a", Kind::File, b"good");
        p.add("store/source/b", Kind::File, b"lost");
        p.fail_on = Some("store/source/b".into());
        let c = CancellationToken::default();
        let f = flow(&c);
        let dest = tempfile::tempdir().unwrap();
        fs::write(dest.path().join("other"), b"unrelated").unwrap();
        let mut b = Batch {
            provider: &mut p,
            flow: &f,
            left: LIMIT,
            checked: vec![],
        };
        assert_eq!(
            b.download(&storage, &folder, dest.path(), "out", 1),
            Err("portableLost")
        );
        assert_eq!(f.journal.partial_count(), Some(1));
        assert_eq!(fs::read(dest.path().join("out/a")).unwrap(), b"good");
        assert_eq!(fs::read_dir(dest.path().join("out")).unwrap().count(), 1);
        assert_eq!(fs::read(dest.path().join("other")).unwrap(), b"unrelated");
    }
    #[test]
    fn upload_storage_failure_retains_uncertain_object_and_forbids_replacement() {
        let mut p = Fake::default();
        let storage = p.add("store", Kind::Storage, &[]);
        let c = CancellationToken::default();
        let f = flow(&c);
        let local = tempfile::tempdir().unwrap();
        fs::create_dir(local.path().join("out")).unwrap();
        for name in ["a", "b"] {
            fs::write(local.path().join("out").join(name), b"data").unwrap();
        }
        p.fail_on = Some("b".into());
        let mut b = Batch {
            provider: &mut p,
            flow: &f,
            left: LIMIT,
            checked: vec![],
        };
        assert_eq!(
            b.upload(&storage, local.path(), "out", 1),
            Err("storageFull")
        );
        assert_eq!(f.journal.partial_count(), Some(1));
        assert_eq!(b.upload(&storage, local.path(), "out", 1), Err("conflict"));
        assert_eq!(p.objects["store/out/b"].1, b"x");
        assert_eq!(p.objects["store/out/a"].1, b"data");
        assert_eq!(
            io_error(std::io::ErrorKind::StorageFull.into()),
            "storageFull"
        );
    }
    #[test]
    fn final_tree_pass_detects_earlier_same_size_mutation_on_either_side() {
        let mut p = Fake::default();
        let storage = p.add("store", Kind::Storage, &[]);
        let c = CancellationToken::default();
        let f = flow(&c);
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("out")).unwrap();
        let path = dir.path().join("out/a");
        fs::write(&path, b"data").unwrap();
        let mut batch = Batch {
            provider: &mut p,
            flow: &f,
            left: LIMIT,
            checked: vec![],
        };
        batch.upload(&storage, dir.path(), "out", 1).unwrap();
        batch.verify_tree(dir.path()).unwrap();
        fs::write(&path, b"edit").unwrap();
        assert_eq!(batch.verify_tree(dir.path()), Err("verify"));
        fs::write(&path, b"data").unwrap();
        let checked = batch.checked;
        p.objects.get_mut("store/out/a").unwrap().1 = b"edit".to_vec();
        let mut batch = Batch {
            provider: &mut p,
            flow: &f,
            left: LIMIT,
            checked,
        };
        assert_eq!(batch.verify_tree(dir.path()), Err("verify"));
    }
    #[test]
    fn stop_after_last_chunk_and_refuse_expired_provider() {
        let c = CancellationToken::default();
        let mut f = flow(&c);
        f.until = Instant::now();
        assert_eq!(f.copy(&b"data"[..], std::io::sink(), 4), Err("timeout"));
        let cancel = |_, _| c.cancel();
        let f = Flow {
            progress: &cancel,
            ..flow(&c)
        };
        assert_eq!(f.copy(&b"data"[..], std::io::sink(), 4), Err("cancelled"));
    }
}
