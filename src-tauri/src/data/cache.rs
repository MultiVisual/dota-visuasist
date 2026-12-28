use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use rusqlite::{params, Connection, ErrorCode, OptionalExtension};

use super::error::DataError;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub body: Vec<u8>,
    /// Unix seconds.
    pub fetched_at: u64,
}

/// How long after a failed refresh the stale copy is served without retrying.
const RETRY_AFTER: Duration = Duration::from_secs(60);

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS cache (
    key TEXT PRIMARY KEY,
    body BLOB NOT NULL,
    fetched_at INTEGER NOT NULL
)";

pub struct Cache {
    conn: Mutex<Connection>,
    /// Last failed refresh per key: when, and why. Lives only for this session.
    failures: Mutex<HashMap<String, (Instant, &'static str)>>,
}

impl Cache {
    /// A damaged database file is deleted and created again; it only holds downloads.
    pub fn open(path: &Path) -> Result<Self, DataError> {
        let connect = || Connection::open(path).and_then(Self::init);
        match connect() {
            Err(e)
                if matches!(
                    e.sqlite_error_code(),
                    Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)
                ) =>
            {
                std::fs::remove_file(path).map_err(|e| DataError::Storage(e.to_string()))?;
                Ok(connect()?)
            }
            other => Ok(other?),
        }
    }

    /// Used by tests, and as the fallback when the cache file cannot be opened.
    pub fn in_memory() -> Result<Self, DataError> {
        Ok(Connection::open_in_memory().and_then(Self::init)?)
    }

    fn init(conn: Connection) -> rusqlite::Result<Self> {
        conn.execute_batch(SCHEMA)?;
        Ok(Self {
            conn: Mutex::new(conn),
            failures: Mutex::default(),
        })
    }

    pub fn recent_failure(&self, key: &str) -> Option<&'static str> {
        let failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        failures
            .get(key)
            .filter(|(at, _)| at.elapsed() < RETRY_AFTER)
            .map(|&(_, kind)| kind)
    }

    pub fn set_failure(&self, key: &str, failure: Option<&'static str>) {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        match failure {
            Some(kind) => failures.insert(key.to_string(), (Instant::now(), kind)),
            None => failures.remove(key),
        };
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, DataError> {
        self.conn
            .lock()
            .map_err(|_| DataError::Storage("cache lock poisoned".into()))
    }

    pub fn get(&self, key: &str) -> Result<Option<Entry>, DataError> {
        let entry = self
            .lock()?
            .query_row(
                "SELECT body, fetched_at FROM cache WHERE key = ?1",
                params![key],
                |row| {
                    Ok(Entry {
                        body: row.get(0)?,
                        fetched_at: row.get::<_, i64>(1)?.max(0) as u64,
                    })
                },
            )
            .optional()?;
        Ok(entry)
    }

    pub fn put(&self, key: &str, body: &[u8], fetched_at: u64) -> Result<(), DataError> {
        self.lock()?.execute(
            "INSERT OR REPLACE INTO cache (key, body, fetched_at) VALUES (?1, ?2, ?3)",
            params![key, body, fetched_at as i64],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recreates_a_damaged_file() {
        let path = std::env::temp_dir().join(format!("dda-damaged-{}.sqlite", std::process::id()));
        std::fs::write(&path, [b'x'; 4096]).expect("write");
        let cache = Cache::open(&path).expect("open");
        cache.put("k", b"v", 1).expect("put");
        drop(cache);
        let reopened = Cache::open(&path).expect("reopen");
        assert!(reopened.get("k").expect("get").is_some());
        drop(reopened);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn stores_and_overwrites() {
        let cache = Cache::in_memory().expect("cache");
        assert_eq!(cache.get("k").expect("get"), None);
        cache.put("k", b"one", 1).expect("put");
        cache.put("k", b"two", 2).expect("put");
        let entry = cache.get("k").expect("get").expect("entry");
        assert_eq!((entry.body.as_slice(), entry.fetched_at), (&b"two"[..], 2));
    }
}
