use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::{path::Path, sync::Mutex};
pub type Result<T> = std::result::Result<T, &'static str>;
pub const DB: &str = "database";
pub struct Store(Mutex<Connection>);
impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let mut c = Connection::open(path).map_err(|_| DB)?;
        let t = c.transaction().map_err(|_| DB)?;
        match t.query_row("pragma user_version",[],|r|r.get::<_,u32>(0)).map_err(|_|DB)?{
 0=>t.execute_batch("CREATE TABLE settings(key TEXT PRIMARY KEY,value TEXT NOT NULL);
 CREATE TABLE jobs(id TEXT PRIMARY KEY,kind TEXT NOT NULL,status TEXT NOT NULL,created INTEGER DEFAULT(unixepoch()));
 CREATE TABLE evidence(manufacturer TEXT,model TEXT,android TEXT,transport TEXT,capability TEXT,environment TEXT,level TEXT CHECK(level IN ('verified','compatible','experimental','unsupported','unknown')),notes TEXT);
 PRAGMA user_version=1;").map_err(|_|DB)?,
 1=>(),_=>return Err(DB)}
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
    pub fn job(&self, id: &str, kind: &str, status: &str) -> Result<()> {
        self.0.lock().map_err(|_|DB)?.execute("INSERT INTO jobs(id,kind,status) VALUES(?,?,?) ON CONFLICT(id) DO UPDATE SET status=excluded.status",params![id,kind,status]).map_err(|_|DB)?;
        Ok(())
    }
    pub fn history(&self) -> Result<Value> {
        let c = self.0.lock().map_err(|_| DB)?;
        let mut stmt = c
            .prepare("SELECT id,kind,status,created FROM jobs ORDER BY rowid DESC LIMIT 100")
            .map_err(|_| DB)?;
        let rows=stmt.query_map([],|r|Ok(json!({"id":r.get::<_,String>(0)?,"kind":r.get::<_,String>(1)?,"status":r.get::<_,String>(2)?,"created":r.get::<_,i64>(3)?}))).map_err(|_|DB)?;
        Ok(Value::Array(
            rows.collect::<rusqlite::Result<_>>().map_err(|_| DB)?,
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crash_recovery_keeps_settings_and_terminal_results() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("test.db");
        {
            let s = Store::open(&p).unwrap();
            s.set("theme", "light").unwrap();
            s.job("a", "backup", "running").unwrap();
            s.job("b", "pull", "completed").unwrap();
        }
        let s = Store::open(&p).unwrap();
        assert_eq!(s.get("theme").unwrap().unwrap(), "light");
        let h = s.history().unwrap();
        assert_eq!(h[0]["status"], "completed");
        assert_eq!(h[1]["status"], "interrupted");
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
