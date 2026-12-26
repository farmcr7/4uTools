use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::{path::Path, sync::Mutex};
pub type Result<T> = std::result::Result<T, &'static str>;
pub const DB: &str = "database";
pub struct Store(Mutex<Connection>);
impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let mut c = Connection::open(path).map_err(|_| DB)?;
        let health: String = c
            .query_row("PRAGMA quick_check(1)", [], |r| r.get(0))
            .map_err(|_| DB)?;
        if health != "ok" {
            return Err(DB);
        }
        let t = c.transaction().map_err(|_| DB)?;
        let version = t
            .query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))
            .map_err(|_| DB)?;
        if version > 2 {
            return Err(DB);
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
            "UPDATE jobs SET status='interrupted' WHERE status IN ('queued','running','verifying')",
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
