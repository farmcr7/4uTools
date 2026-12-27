//! Single job, one MTA, no COM object crosses a task boundary.
use super::*;
use windows::{
    core::{Interface, HSTRING, PWSTR},
    Win32::{Devices::PortableDevices::*, System::Com::*},
};
const LOST: &str = "portableLost";
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: constructed only after successful CoInitializeEx on this thread.
        unsafe { CoUninitialize() }
    }
}

pub(super) fn local_only(path: &Path) -> Result<()> {
    if path.is_absolute() {
        Ok(())
    } else {
        Err("restricted")
    }
}
pub(super) struct Backend {
    session: Option<(String, IPortableDevice, bool)>,
    _apt: Apartment,
}
fn owned(p: PWSTR) -> Result<String> {
    if p.is_null() {
        return Err(LOST);
    }
    // SAFETY: WPD returns a NUL-terminated COM allocation owned by the caller.
    unsafe {
        let s = p.to_string();
        CoTaskMemFree(Some(p.as_ptr().cast()));
        s.map_err(|_| "invalid")
    }
}
fn err(e: windows::core::Error) -> &'static str {
    match e.code().0 as u32 {
        0x80070005 => "restricted",
        0x80070070 | 0x80030070 | 0x80070027 => "storageFull",
        0x80070050 | 0x800700b7 => "conflict",
        _ => LOST,
    }
}
impl Backend {
    pub(super) fn new() -> Result<Self> {
        // SAFETY: worker stays on the same thread for the entire synchronous job.
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED)
                .ok()
                .map_err(err)?;
        }
        Ok(Self {
            session: None,
            _apt: Apartment,
        })
    }
    fn devices(&self, flow: &Flow) -> Result<Vec<Node>> {
        // SAFETY: GetDevices receives its reported capacity. Every non-null slot
        // is consumed even if the device list changed during enumeration.
        unsafe {
            let m: IPortableDeviceManager =
                CoCreateInstance(&PortableDeviceManager, None, CLSCTX_INPROC_SERVER)
                    .map_err(err)?;
            flow.check()?;
            m.RefreshDeviceList().map_err(err)?;
            flow.check()?;
            let mut n = 0;
            m.GetDevices(std::ptr::null_mut(), &mut n).map_err(err)?;
            if n > 128 {
                return Err("limit");
            }
            if n == 0 {
                return Ok(vec![]);
            }
            flow.check()?;
            let mut slots = vec![PWSTR::null(); n as usize];
            let r = m.GetDevices(slots.as_mut_ptr(), &mut n);
            let ids: Vec<_> = slots
                .into_iter()
                .filter(|s| !s.is_null())
                .map(owned)
                .collect();
            r.map_err(err)?;
            if ids.len() != n as usize {
                return Err(LOST);
            }
            let mut nodes = Vec::new();
            for id in ids {
                flow.check()?;
                let id = id?;
                let mut length = 0;
                let key = HSTRING::from(&id);
                let mut name = "WPD".to_string();
                if m.GetDeviceDescription(&key, PWSTR::null(), &mut length)
                    .is_ok()
                    && (2..=128).contains(&length)
                {
                    flow.check()?;
                    let mut buf = vec![0u16; length as usize];
                    if m.GetDeviceDescription(&key, PWSTR(buf.as_mut_ptr()), &mut length)
                        .is_ok()
                    {
                        if let Ok(value) =
                            String::from_utf16(buf.split(|&v| v == 0).next().unwrap_or_default())
                        {
                            if component(&value).is_ok() {
                                name = value;
                            }
                        }
                    }
                }
                nodes.push(Node {
                    identity: id.clone(),
                    id,
                    name,
                    kind: Kind::Device,
                    size: 0,
                    write: false,
                });
            }
            nodes.sort_by(|a, b| a.id.cmp(&b.id));
            for (i, n) in nodes.iter_mut().enumerate() {
                n.name = format!("{} · {}", n.name, i + 1);
            }
            Ok(nodes)
        }
    }
    fn connect(&mut self, root: &Node, flow: &Flow) -> Result<()> {
        if let Some((id, _, _)) = &self.session {
            return if id == &root.id { Ok(()) } else { Err(LOST) };
        }
        // SAFETY: all interfaces and property buffers remain owned in this MTA.
        unsafe {
            for writable in [true, false] {
                flow.check()?;
                let d: IPortableDevice =
                    CoCreateInstance(&PortableDeviceFTM, None, CLSCTX_INPROC_SERVER)
                        .map_err(err)?;
                let client: IPortableDeviceValues =
                    CoCreateInstance(&PortableDeviceValues, None, CLSCTX_INPROC_SERVER)
                        .map_err(err)?;
                client
                    .SetStringValue(&WPD_CLIENT_NAME, &HSTRING::from("4uTools"))
                    .map_err(err)?;
                client
                    .SetUnsignedIntegerValue(
                        &WPD_CLIENT_DESIRED_ACCESS,
                        if writable { 0xc0000000 } else { 0x80000000 },
                    )
                    .map_err(err)?;
                flow.check()?;
                if d.Open(&HSTRING::from(&root.id), &client).is_ok() {
                    self.session = Some((root.id.clone(), d, writable));
                    return Ok(());
                }
            }
        }
        Err(LOST)
    }
    fn content(&self) -> Result<IPortableDeviceContent> {
        // SAFETY: active session is retained until all streams and content objects drop.
        unsafe { self.session.as_ref().ok_or(LOST)?.1.Content().map_err(err) }
    }
    fn values(parent: &Node, name: &str, folder: bool) -> Result<IPortableDeviceValues> {
        component(name)?;
        if !parent.write {
            return Err("restricted");
        }
        // SAFETY: WPD copies string and GUID values before returning.
        unsafe {
            let v: IPortableDeviceValues =
                CoCreateInstance(&PortableDeviceValues, None, CLSCTX_INPROC_SERVER).map_err(err)?;
            v.SetStringValue(&WPD_OBJECT_PARENT_ID, &HSTRING::from(&parent.id))
                .map_err(err)?;
            v.SetStringValue(&WPD_OBJECT_NAME, &HSTRING::from(name))
                .map_err(err)?;
            v.SetStringValue(&WPD_OBJECT_ORIGINAL_FILE_NAME, &HSTRING::from(name))
                .map_err(err)?;
            let (kind, format) = if folder {
                (WPD_CONTENT_TYPE_FOLDER, WPD_OBJECT_FORMAT_PROPERTIES_ONLY)
            } else {
                (WPD_CONTENT_TYPE_GENERIC_FILE, WPD_OBJECT_FORMAT_UNSPECIFIED)
            };
            v.SetGuidValue(&WPD_OBJECT_CONTENT_TYPE, &kind)
                .map_err(err)?;
            v.SetGuidValue(&WPD_OBJECT_FORMAT, &format).map_err(err)?;
            Ok(v)
        }
    }
}
struct Stream(IStream);
impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let mut n = 0;
        let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        // SAFETY: the live buffer covers len bytes. S_FALSE is a short read.
        unsafe { self.0.Read(buf.as_mut_ptr().cast(), len, Some(&mut n)) }
            .ok()
            .map_err(|_| std::io::Error::other("stream"))?;
        if n > len {
            return Err(std::io::Error::other("size"));
        }
        Ok(n as usize)
    }
}
impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let mut n = 0;
        let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        // SAFETY: the input lives through this synchronous write.
        unsafe { self.0.Write(buf.as_ptr().cast(), len, Some(&mut n)) }
            .ok()
            .map_err(|e| {
                if err(e) == "storageFull" {
                    std::io::ErrorKind::StorageFull.into()
                } else {
                    std::io::Error::other("stream")
                }
            })?;
        if n > len {
            return Err(std::io::Error::other("size"));
        }
        Ok(n as usize)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Provider for Backend {
    fn list(&mut self, parent: Option<&Node>, flow: &Flow) -> Result<Vec<Node>> {
        let Some(parent) = parent else {
            return self.devices(flow);
        };
        let root = parent.kind == Kind::Device;
        if root {
            self.connect(parent, flow)?;
        }
        flow.check()?;
        let pid = if root { "DEVICE" } else { &parent.id };
        let content = self.content()?;
        // SAFETY: synchronous enumeration uses an owned one-slot out parameter.
        // WPD strings are released in owned(). No property bag leaves this call.
        unsafe {
            let props = content.Properties().map_err(err)?;
            let en = content
                .EnumObjects(0, &HSTRING::from(pid), None)
                .map_err(err)?;
            let mut nodes = vec![];
            for _ in 0..=LIMIT {
                flow.check()?;
                let mut fetched = 0;
                let mut ids = [PWSTR::null()];
                let hr = en.Next(&mut ids, &mut fetched);
                let id = (!ids[0].is_null()).then(|| owned(ids[0]));
                hr.ok().map_err(err)?;
                if fetched == 0 {
                    return Ok(nodes);
                }
                if fetched != 1 {
                    return Err(LOST);
                }
                let id = id.ok_or(LOST)??;
                flow.check()?;
                let v = props.GetValues(&HSTRING::from(&id), None).map_err(err)?;
                let content_type = v.GetGuidValue(&WPD_OBJECT_CONTENT_TYPE).map_err(err)?;
                let kind = if root {
                    if v.GetGuidValue(&WPD_FUNCTIONAL_OBJECT_CATEGORY).ok()
                        != Some(WPD_FUNCTIONAL_CATEGORY_STORAGE)
                    {
                        continue;
                    }
                    Kind::Storage
                } else if content_type == WPD_CONTENT_TYPE_FOLDER {
                    Kind::Folder
                } else if content_type == WPD_CONTENT_TYPE_FUNCTIONAL_OBJECT {
                    continue;
                } else {
                    Kind::File
                };
                let name = owned(
                    v.GetStringValue(&WPD_OBJECT_ORIGINAL_FILE_NAME)
                        .or_else(|_| v.GetStringValue(&WPD_OBJECT_NAME))
                        .map_err(err)?,
                )?;
                if owned(v.GetStringValue(&WPD_OBJECT_PARENT_ID).map_err(err)?)? != pid {
                    return Err(LOST);
                }
                let identity = owned(
                    v.GetStringValue(&WPD_OBJECT_PERSISTENT_UNIQUE_ID)
                        .map_err(err)?,
                )?;
                let size = if kind == Kind::File {
                    v.GetUnsignedLargeIntegerValue(&WPD_OBJECT_SIZE)
                        .map_err(err)?
                } else {
                    0
                };
                let write = if root {
                    self.session.as_ref().is_some_and(|s| s.2)
                        && v.GetUnsignedIntegerValue(&WPD_STORAGE_ACCESS_CAPABILITY)
                            .ok()
                            == Some(WPD_STORAGE_ACCESS_CAPABILITY_READWRITE.0 as u32)
                } else {
                    parent.write && kind == Kind::Folder
                };
                nodes.push(Node {
                    id,
                    identity,
                    name,
                    kind,
                    size,
                    write,
                });
            }
            Err("limit")
        }
    }
    fn read(&mut self, n: &Node) -> Result<Box<dyn Read>> {
        let mut s = None;
        let mut opt = 0;
        // SAFETY: output stream is retained in this job until transfer completes.
        unsafe {
            self.content()?
                .Transfer()
                .map_err(err)?
                .GetStream(
                    &HSTRING::from(&n.id),
                    &WPD_RESOURCE_DEFAULT,
                    0,
                    &mut opt,
                    &mut s,
                )
                .map_err(err)?;
        }
        Ok(Box::new(Stream(s.ok_or(LOST)?)))
    }
    fn mkdir(&mut self, parent: &Node, name: &str, flow: &Flow) -> Result<String> {
        let mut id = PWSTR::null();
        let v = Self::values(parent, name, true)?;
        // SAFETY: the returned identifier is released exactly once.
        unsafe {
            let content = self.content()?;
            flow.check()?;
            content
                .CreateObjectWithPropertiesOnly(&v, &mut id)
                .map_err(err)?;
        }
        owned(id)
    }
    fn put(
        &mut self,
        parent: &Node,
        name: &str,
        src: &mut fs::File,
        size: u64,
        flow: &Flow,
    ) -> Result<(String, Vec<u8>)> {
        let v = Self::values(parent, name, false)?;
        // SAFETY: no cookie requested. A failed transfer attempts Revert before
        // release. Only an explicit Commit plus object ID allows readback.
        unsafe {
            v.SetUnsignedLargeIntegerValue(&WPD_OBJECT_SIZE, size)
                .map_err(err)?;
            let mut stream = None;
            let mut opt = 0;
            let content = self.content()?;
            flow.check()?;
            content
                .CreateObjectWithPropertiesAndData(&v, &mut stream, &mut opt, std::ptr::null_mut())
                .map_err(err)?;
            let mut stream = Stream(stream.ok_or(LOST)?);
            let prepared = (|| {
                let data: IPortableDeviceDataStream = stream.0.cast().map_err(err)?;
                let hash = flow.copy(src, &mut stream, size)?;
                flow.check()?;
                Ok((data, hash))
            })();
            let (data, hash) = match prepared {
                Ok(pair) => pair,
                Err(e) => {
                    let _ = stream.0.Revert();
                    return Err(e);
                }
            };
            stream.0.Commit(STGC_DEFAULT).map_err(err)?;
            flow.check()?;
            Ok((owned(data.GetObjectID().map_err(err)?)?, hash))
        }
    }
}
