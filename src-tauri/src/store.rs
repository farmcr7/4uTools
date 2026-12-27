use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::{path::Path, sync::Mutex};
pub type Result<T> = std::result::Result<T, &'static str>;
pub const DB: &str = "database";
pub struct Store(Mutex<Connection>);
fn semver(v: &str) -> Result<[u32; 3]> {
    let mut parts = v.split('.');
    let mut n = [0; 3];
    for value in &mut n {
        *value = parts.next().ok_or(DB)?.parse().map_err(|_| DB)?;
    }
    if parts.next().is_some() {
        return Err(DB);
    }
    Ok(n)
}
fn preserve(c: &Connection, path: &Path, version: u32) -> Result<()> {
    let base = path.parent().ok_or(DB)?;
    let tmp = tempfile::Builder::new()
        .prefix(".migration-")
        .tempfile_in(base)
        .map_err(|_| DB)?
        .into_temp_path();
    c.execute("VACUUM INTO ?1", [tmp.to_str().ok_or(DB)?])
        .map_err(|_| DB)?;
    {
        let copy = Connection::open_with_flags(&tmp, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|_| DB)?;
        if copy
            .query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))
            .map_err(|_| DB)?
            != version
            || copy
                .query_row("PRAGMA integrity_check(1)", [], |r| r.get::<_, String>(0))
                .map_err(|_| DB)?
                != "ok"
        {
            return Err(DB);
        }
    }
    std::fs::OpenOptions::new()
        .write(true)
        .open(&tmp)
        .and_then(|f| f.sync_all())
        .map_err(|_| DB)?;
    tmp.persist_noclobber(base.join(format!("pre-v3-{}.sqlite3", uuid::Uuid::new_v4())))
        .map_err(|_| DB)?;
    Ok(())
}
impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let mut c = Connection::open(path).map_err(|_| DB)?;
        let health: String = c
            .query_row("PRAGMA quick_check(1)", [], |r| r.get(0))
            .map_err(|_| DB)?;
        if health != "ok" {
            return Err(DB);
        }
        let version = c
            .query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))
            .map_err(|_| DB)?;
        if version > 3 {
            return Err(DB);
        }
        if matches!(version, 1 | 2) {
            preserve(&c, path, version)?;
        }
        let t = c.transaction().map_err(|_| DB)?;
        let current = env!("CARGO_PKG_VERSION");
        if version == 3 {
            let prior = t
                .query_row(
                    "SELECT value FROM settings WHERE key='appVersion'",
                    [],
                    |r| r.get::<_, String>(0),
                )
                .map_err(|_| DB)?;
            if semver(&prior)? > semver(current)? {
                return Err(DB);
            }
        }
        if version == 0 {
            t.execute_batch("CREATE TABLE settings(key TEXT PRIMARY KEY,value TEXT NOT NULL);
                CREATE TABLE jobs(id TEXT PRIMARY KEY,kind TEXT NOT NULL,status TEXT NOT NULL,created INTEGER DEFAULT(unixepoch()));
                CREATE TABLE evidence(manufacturer TEXT,model TEXT,android TEXT,transport TEXT,capability TEXT,environment TEXT,level TEXT CHECK(level IN ('verified','compatible','experimental','unsupported','unknown')),notes TEXT);
                PRAGMA user_version=1;").map_err(|_|DB)?;
        }
        if version < 2 {
            t.execute_batch(include_str!("v2.sql")).map_err(|_| DB)?;
        }
        t.execute(
            "INSERT OR REPLACE INTO settings VALUES('appVersion',?1)",
            [current],
        )
        .map_err(|_| DB)?;
        t.execute_batch("PRAGMA user_version=3;").map_err(|_| DB)?;
        t.execute(
            "UPDATE jobs SET
              issue=CASE WHEN status IN ('running','verifying') AND kind IN
                ('portableImport','portablePut','portableGet','portableFolder')
                THEN 'portablePartial' ELSE issue END,
              status='interrupted' WHERE status IN ('queued','running','verifying')",
            [],
        )
        .map_err(|_| DB)?;
        t.commit().map_err(|_| DB)?;
        Ok(Self(Mutex::new(c)))
    }
    pub fn get(&self, key: &str) -> Result<Option<String>> {
        self.0
            .lock()
            .map_err(|_| DB)?
            .query_row("SELECT value FROM settings WHERE key=?", [key], |r| {
                r.get(0)
            })
            .optional()
            .map_err(|_| DB)
    }
    pub fn set(&self, key: &str, value: &str) -> Result<()> {
        self.0
            .lock()
            .map_err(|_| DB)?
            .execute("INSERT OR REPLACE INTO settings VALUES(?,?)", [key, value])
            .map_err(|_| DB)?;
        Ok(())
    }
    pub fn forget(&self, name: &str) -> Result<()> {
        self.0
            .lock()
            .map_err(|_| DB)?
            .execute("DELETE FROM settings WHERE key=?", [name])
            .map_err(|_| DB)?;
        Ok(())
    }
    pub fn job(
        &self,
        id: &str,
        kind: &str,
        status: &str,
        issue: Option<&str>,
        count: Option<i64>,
    ) -> Result<()> {
        self.0.lock().map_err(|_|DB)?.execute(
            "INSERT INTO jobs(id,kind,status,issue,item_count) VALUES(?,?,?,?,?)
            ON CONFLICT(id) DO UPDATE SET status=excluded.status,issue=excluded.issue,item_count=excluded.item_count",
            params![id,kind,status,issue,count]).map_err(|_|DB)?;
        Ok(())
    }
    pub fn evidence(&self) -> Result<Value> {
        let c = self.0.lock().map_err(|_| DB)?;
        let mut stmt=c.prepare("SELECT manufacturer,model,android,transport,capability,environment,level FROM evidence ORDER BY rowid").map_err(|_|DB)?;
        let rows=stmt.query_map([],|r| Ok(json!({
       "manufacturer":r.get::<_,String>(0)?,"model":r.get::<_,String>(1)?,"android":r.get::<_,String>(2)?,
       "transport":r.get::<_,String>(3)?,"capability":r.get::<_,String>(4)?,"environment":r.get::<_,String>(5)?,"level":r.get::<_,String>(6)?
       }))).map_err(|_|DB)?;
        Ok(Value::Array(
            rows.collect::<rusqlite::Result<_>>().map_err(|_| DB)?,
        ))
    }
    pub fn history(&self, backups: bool) -> Result<Value> {
        let c = self.0.lock().map_err(|_| DB)?;
        let mut stmt = c
            .prepare("SELECT id,kind,status,created,issue,item_count FROM jobs WHERE ?=0 OR kind IN ('backup','restore') ORDER BY rowid DESC LIMIT 100")
            .map_err(|_| DB)?;
        let rows=stmt.query_map([backups],|r|Ok(json!({"id":r.get::<_,String>(0)?,"kind":r.get::<_,String>(1)?,"status":r.get::<_,String>(2)?,"created":r.get::<_,i64>(3)?,"issue":r.get::<_,Option<String>>(4)?,"count":r.get::<_,Option<i64>>(5)?}))).map_err(|_|DB)?;
        Ok(Value::Array(
            rows.collect::<rusqlite::Result<_>>().map_err(|_| DB)?,
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration_keeps_v1_settings_and_backup_jobs() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("v1.db");
        Connection::open(&p).unwrap().execute_batch("
        CREATE TABLE settings(key TEXT PRIMARY KEY,value TEXT NOT NULL);
        CREATE TABLE jobs(id TEXT PRIMARY KEY,kind TEXT NOT NULL,status TEXT NOT NULL,created INTEGER DEFAULT(unixepoch()));
        CREATE TABLE evidence(manufacturer TEXT,model TEXT,android TEXT,transport TEXT,capability TEXT,environment TEXT,level TEXT,notes TEXT);
        INSERT INTO settings VALUES('locale','ar');
        INSERT INTO jobs(id,kind,status) VALUES('legacy','backup','completed');
        PRAGMA user_version=1;").unwrap();
        let s = Store::open(&p).unwrap();
        assert_eq!(s.get("locale").unwrap().as_deref(), Some("ar"));
        let h = s.history(true).unwrap();
        assert_eq!(h[0]["id"], "legacy");
        assert!(h[0]["count"].is_null());
        s.job("new", "restore", "failed", Some("verify"), None)
            .unwrap();
        assert_eq!(s.history(true).unwrap()[0]["issue"], "verify");
    }
    #[test]
    fn recovered_transfer_warns_of_uncertain_writes_without_replay() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("test.db");
        {
            let db = Store::open(&path).unwrap();
            db.job("a", "portableFolder", "running", None, None)
                .unwrap();
            db.job("b", "portableGet", "queued", None, None).unwrap();
            db.job("c", "portableBrowse", "running", None, None)
                .unwrap();
            db.job(
                "d",
                "portablePut",
                "portablePartial",
                Some("storageFull"),
                Some(1),
            )
            .unwrap();
        }
        let db = Store::open(&path).unwrap();
        let h = db.history(false).unwrap();
        assert_eq!(h[0]["issue"], "storageFull");
        assert_eq!(h[0]["count"], 1);
        assert!(h[1]["issue"].is_null() && h[2]["issue"].is_null());
        assert_eq!(h[3]["status"], "interrupted");
        assert_eq!(h[3]["issue"], "portablePartial");
    }
    #[test]
    fn crash_recovery_keeps_settings_and_terminal_results() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("test.db");
        {
            let s = Store::open(&p).unwrap();
            s.set("theme", "light").unwrap();
            s.job("a", "backup", "running", None, None).unwrap();
            s.job("b", "pull", "completed", None, Some(3)).unwrap();
        }
        let s = Store::open(&p).unwrap();
        assert_eq!(s.get("theme").unwrap().unwrap(), "light");
        let h = s.history(false).unwrap();
        assert_eq!(s.history(true).unwrap().as_array().unwrap().len(), 1);
        assert_eq!(h[0]["count"], 3);
        assert_eq!(s.evidence().unwrap().as_array().unwrap().len(), 4);
        assert_eq!(h[0]["status"], "completed");
        assert_eq!(h[1]["status"], "interrupted");
    }
    #[test]
    fn refuses_corrupt_metadata_without_recreating_it() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("corrupt.db");
        std::fs::write(&p, b"corrupt fixture").unwrap();
        assert!(Store::open(&p).is_err());
        assert_eq!(std::fs::read(p).unwrap(), b"corrupt fixture");
    }
    #[test]
    fn migration_snapshot_retains_old_state_and_blocks_downgrade() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("metadata.sqlite3");
        let s = Store::open(&p).unwrap();
        s.set("theme", "light").unwrap();
        drop(s);
        Connection::open(&p)
            .unwrap()
            .execute_batch("DELETE FROM settings WHERE key='appVersion'; PRAGMA user_version=2")
            .unwrap();
        let migrated = Store::open(&p).unwrap();
        let backup = dir
            .path()
            .read_dir()
            .unwrap()
            .flatten()
            .find(|e| e.file_name().to_string_lossy().starts_with("pre-v3-"))
            .unwrap();
        let old = Connection::open(backup.path()).unwrap();
        assert_eq!(
            old.query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            old.query_row("SELECT value FROM settings WHERE key='theme'", [], |r| {
                r.get::<_, String>(0)
            })
            .unwrap(),
            "light"
        );
        migrated.set("appVersion", "99.0.0").unwrap();
        drop(migrated);
        assert!(Store::open(&p).is_err());
    }
    #[test]
    fn refuses_newer_schema() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("new.db");
        Connection::open(&p)
            .unwrap()
            .execute_batch("pragma user_version=99")
            .unwrap();
        assert!(Store::open(&p).is_err());
    }
}
