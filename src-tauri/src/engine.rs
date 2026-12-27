use crate::{
    adb_server,
    device::*,
    process::CancellationToken,
    store::{Result, Store},
    tools::{self, Tool},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    ffi::OsString,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Default)]
pub struct Queue {
    pending: Mutex<VecDeque<(String, CancellationToken)>>,
    pub(crate) provider: Arc<crate::portable::Slot>,
}
impl Queue {
    pub fn cancel(&self, id: &str) -> Result<()> {
        let q = self.pending.lock().map_err(|_| "internal")?;
        let (_, token) = q.iter().find(|e| e.0 == id).ok_or("invalid")?;
        token.cancel();
        Ok(())
    }
    pub fn idle<T>(&self, f: impl FnOnce() -> Result<T>) -> Result<T> {
        let mut q = self.pending.lock().map_err(|_| "internal")?;
        if self.provider.occupied() {
            return Err("portablePending");
        }
        if !q.is_empty() {
            return Err("busy");
        }
        // Reserve the first slot while checking tools, without locking IPC.
        q.push_back((String::new(), CancellationToken::default()));
        let _lease = Lease(self, String::new());
        drop(q);
        f()
    }
    pub fn cancel_before_close(&self) -> bool {
        let Ok(q) = self.pending.lock() else {
            return false;
        };
        for (_, c) in q.iter() {
            c.cancel();
        }
        !q.is_empty() || self.provider.occupied()
    }
    fn enter(&self, id: &str, c: &CancellationToken) -> Result<Lease<'_>> {
        let mut q = self.pending.lock().map_err(|_| "internal")?;
        if q.len() >= 32 || q.iter().any(|e| e.0 == id) {
            return Err("busy");
        }
        q.push_back((id.to_string(), c.clone()));
        Ok(Lease(self, id.into()))
    }
}
struct Lease<'a>(&'a Queue, String);
impl Lease<'_> {
    fn wait(&self, c: &CancellationToken) -> Result<()> {
        loop {
            if c.is_cancelled() {
                return Err("cancelled");
            }
            if self
                .0
                .pending
                .lock()
                .map_err(|_| "internal")?
                .front()
                .is_some_and(|e| e.0 == self.1)
            {
                if self.0.provider.occupied() {
                    return Err("portablePending");
                }
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
impl Drop for Lease<'_> {
    fn drop(&mut self) {
        if let Ok(mut q) = self.0.pending.lock() {
            q.retain(|e| e.0 != self.1)
        }
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    pub kind: String,
    pub target: Option<DeviceTarget>,
    #[serde(default)]
    pub confirmed: bool,
    #[serde(default)]
    pub data: Value,
}
impl Request {
    pub fn field(&self, k: &str) -> Result<&str> {
        self.data[k].as_str().ok_or("invalid")
    }
    pub fn flag(&self, k: &str) -> bool {
        self.data[k] == true
    }
    pub fn confirm(&self) -> Result<()> {
        if !self.confirmed {
            Err("confirm")
        } else {
            Ok(())
        }
    }
}
pub struct Job<'a> {
    pub db: &'a Store,
    pub queue: &'a Queue,
    pub plans: &'a crate::files::Plans,
    pub emit: &'a (dyn Fn(&str, Value) + Sync),
    pub id: String,
    pub request: Request,
    pub cancel: CancellationToken,
    pub devices: Arc<Mutex<DeviceRegistry>>,
}
impl Job<'_> {
    pub fn authorize(&self, action: &str, warning: &str, subject: &str) -> Result<()> {
        let d = self.refresh()?;
        let description = format!(
            "{} · {}\n{}",
            d.model.unwrap_or_default(),
            d.serial,
            subject
        );
        crate::native_confirm(self.db, action, warning, &description)?;
        self.refresh()?;
        Ok(())
    }
    pub fn progress(&self, done: usize, total: usize) {
        (self.emit)("progress", json!({"id":self.id,"done":done,"total":total}));
    }
    pub fn check(&self) -> Result<()> {
        if self.cancel.is_cancelled() {
            return Err("cancelled");
        }
        Ok(())
    }
    pub fn device(&self) -> Result<Device> {
        self.check()?;
        let t = self.request.target.as_ref().ok_or("target")?;
        let d = inspect_device(&self.devices, t.clone()).map_err(|_| "stale")?;
        if d.state != DeviceState::Authorized {
            return Err("target");
        }
        Ok(d)
    }
    pub fn refresh(&self) -> Result<Device> {
        self.check()?;
        discover_devices(&self.devices);
        self.device()
    }
    pub fn adb(&self, args: &[&str], seconds: u64) -> Result<Vec<u8>> {
        let adb = Tool::load(self.db, "adb")?;
        let path = adb.verified(&self.cancel)?;
        if !adb_server::compatible() {
            return Err("server");
        }
        let d = self.refresh()?;
        // Serial is resolved from the immutable generation. Transport IDs also
        // distinguish a reconnect of the same serial during a queued batch.
        let mut argv: Vec<OsString> = if let Some(id) = d.transport_id {
            vec!["-t".into(), id.into()]
        } else {
            vec!["-s".into(), d.serial.into()]
        };
        argv.extend(args.iter().map(OsString::from));
        tools::run(path, argv, seconds, &self.cancel, None, None)
    }
    pub fn text(&self, args: &[&str]) -> Result<String> {
        String::from_utf8(self.adb(args, 30)?)
            .map(|s| s.trim_end().to_owned())
            .map_err(|_| "invalid")
    }
    fn perform(&self, journal: crate::portable::Journal) -> Result<Value> {
        let k = self.request.kind.as_str();
        if matches!(
            k,
            "portableBrowse" | "portableGet" | "portablePut" | "portableFolder" | "portableImport"
        ) {
            return crate::portable::execute(self, journal);
        }
        if k == "inspectRecording" {
            return crate::media::inspect_recording(self);
        }
        if k == "inspectBackup" {
            return crate::files::inspect(self);
        }
        if matches!(k, "pair" | "connect" | "disconnect") {
            return crate::android::wireless(self);
        }
        self.refresh()?;
        let value = match k {
            "facts" => crate::android::facts(self),
            "packages" | "details" | "enable" | "disable" | "uninstall" | "install" => {
                crate::apps::workflow(self)
            }
            "logs" | "screenshot" | "mirror" => crate::media::workflow(self),
            "plan" | "browse" | "apply" => crate::files::workflow(self),
            _ => Err("invalid"),
        }?;
        Ok(value)
    }
    pub fn execute(&self) -> Result<Value> {
        let db = self.db;
        let q = self.queue;
        let lease = q.enter(&self.id, &self.cancel)?;
        let kind = self.request.kind.as_str();
        if !matches!(
            kind,
            "plan"
                | "portableImport"
                | "portableBrowse"
                | "portableGet"
                | "portablePut"
                | "portableFolder"
                | "inspectRecording"
                | "inspectBackup"
                | "browse"
                | "apply"
                | "packages"
                | "details"
                | "enable"
                | "disable"
                | "uninstall"
                | "install"
                | "logs"
                | "screenshot"
                | "mirror"
                | "facts"
                | "pair"
                | "connect"
                | "disconnect"
        ) {
            return Err("invalid");
        }
        let update = |status: &str, issue: Option<&str>, count: Option<i64>| -> Result<()> {
            let label = if kind == "apply"
                && matches!(
                    self.request.field("mode"),
                    Ok("backup" | "restore" | "pull" | "push" | "folder")
                ) {
                self.request.field("mode")?
            } else {
                kind
            };
            if kind == "apply"
                && status == "completed"
                && !matches!(label, "backup" | "restore" | "pull" | "push" | "folder")
            {
                return Err("invalid");
            }
            db.job(&self.id, label, status, issue, count)?;
            (self.emit)("job", json!({"id":self.id,"status":status}));
            Ok(())
        };
        let journal = crate::portable::Journal::default();
        update("queued", None, None)?;
        let result = lease.wait(&self.cancel).and_then(|_| {
            update("running", None, None)?;
            let value = self.perform(journal.clone())?;
            finish(kind, value, || {
                update("verifying", None, None)?;
                self.refresh().map(drop)
            })
        });
        if let Err(issue) = result.as_ref() {
            if let Some(count) = journal.partial_count() {
                update("portablePartial", Some(*issue), Some(count))?;
                return Err(if *issue == "portablePending" {
                    "portablePending"
                } else {
                    "portablePartial"
                });
            }
        }
        update(
            match result {
                Ok(_) => "completed",
                Err("cancelled") => "cancelled",
                Err("stale" | "server" | "timeout" | "portablePending") => "interrupted",
                Err(_) => "failed",
            },
            result.as_ref().err().copied(),
            result.as_ref().ok().and_then(|v| v.get("count")?.as_i64()),
        )?;
        result
    }
}
// A file published after its final guard must remain visible to the caller
// even if a disconnect or cancellation arrives immediately afterwards.
fn finish(kind: &str, value: Value, verify: impl FnOnce() -> Result<()>) -> Result<Value> {
    let published = matches!(kind, "screenshot" | "mirror") && value.is_string();
    if !published
        && !matches!(
            kind,
            "apply"
                | "portableImport"
                | "portableBrowse"
                | "portableGet"
                | "portablePut"
                | "portableFolder"
                | "inspectRecording"
                | "inspectBackup"
                | "pair"
                | "connect"
                | "disconnect"
        )
    {
        verify()?;
    }
    Ok(value)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_disconnect_cannot_hide_published_results() {
        for error in ["cancelled", "stale"] {
            for kind in ["screenshot", "mirror"] {
                assert_eq!(
                    finish(kind, json!("saved"), || Err(error)),
                    Ok(json!("saved"))
                );
            }
            assert_eq!(
                finish("apply", json!({"count":1}), || Err(error)),
                Ok(json!({"count":1}))
            );
            for kind in ["mirror", "facts", "logs"] {
                assert_eq!(finish(kind, Value::Null, || Err(error)), Err(error));
            }
        }
    }
    #[test]
    fn close_cancels_waiters_during_maintenance_without_locking_ipc() {
        let q = Queue::default();
        let c = CancellationToken::default();
        q.idle(|| {
            let _waiting = q.enter("waiting", &c)?;
            assert!(q.cancel_before_close());
            assert!(c.is_cancelled());
            assert_eq!(q.idle(|| Ok(())), Err("busy"));
            Ok(())
        })
        .unwrap();
        assert!(!q.cancel_before_close());
    }
    #[test]
    fn queue_locks_cancels_and_releases() {
        let q = Queue::default();
        let a = CancellationToken::default();
        let b = CancellationToken::default();
        let first = q.enter("a", &a).unwrap();
        first.wait(&a).unwrap();
        assert_eq!(q.idle(|| Ok(())), Err("busy"));
        let second = q.enter("b", &b).unwrap();
        q.cancel("b").unwrap();
        assert_eq!(second.wait(&b), Err("cancelled"));
        drop(second);
        drop(first);
        q.idle(|| Ok(())).unwrap();
    }
}
