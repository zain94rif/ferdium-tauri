use rusqlite::params;
use serde_json::Value;

use crate::{Database, StorageError};

impl Database {
    pub fn get_setting(&self, key: &str) -> Result<Option<Value>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT value_json FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        match rows.next()? {
            Some(row) => {
                let raw: String = row.get(0)?;
                Ok(Some(serde_json::from_str(&raw)?))
            }
            None => Ok(None),
        }
    }

    pub fn set_setting(&mut self, key: &str, value: &Value) -> Result<(), StorageError> {
        let raw = serde_json::to_string(value)?;
        self.conn.execute(
            "INSERT INTO settings (key, value_json) VALUES (?1, ?2) \
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![key, raw],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_setting() {
        let mut db = Database::open_in_memory().unwrap();
        db.migrate().unwrap();

        assert_eq!(db.get_setting("dnd").unwrap(), None);
        db.set_setting("dnd", &serde_json::json!(true)).unwrap();
        assert_eq!(
            db.get_setting("dnd").unwrap(),
            Some(serde_json::json!(true))
        );
        db.set_setting("dnd", &serde_json::json!(false)).unwrap();
        assert_eq!(
            db.get_setting("dnd").unwrap(),
            Some(serde_json::json!(false))
        );
    }
}
