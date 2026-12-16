use std::collections::HashSet;

use ferdium_domain::{NewService, RecipeId, Service, ServiceId};
use rusqlite::{params, Row};
use uuid::Uuid;

use crate::{Database, StorageError};

const COLUMNS: &str =
    "id, recipe_id, name, team, sort_order, enabled, settings_json, created_at, updated_at";

impl Database {
    pub fn list_services(&self) -> Result<Vec<Service>, StorageError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COLUMNS} FROM services ORDER BY sort_order ASC"
        ))?;
        let rows = stmt.query_map([], map_service)?;
        let mut services = Vec::new();
        for row in rows {
            services.push(row?);
        }
        Ok(services)
    }

    pub fn create_service(
        &mut self,
        new: NewService,
        now_ms: i64,
    ) -> Result<Service, StorageError> {
        let tx = self.conn.transaction()?;
        let sort_order: i64 = tx.query_row(
            "SELECT COALESCE(MAX(sort_order) + 1, 0) FROM services",
            [],
            |row| row.get(0),
        )?;

        let id = ServiceId::new(Uuid::new_v4().to_string());
        let settings_json = serde_json::to_string(&new.settings)?;

        tx.execute(
            "INSERT INTO services \
             (id, recipe_id, name, team, sort_order, enabled, settings_json, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?7, ?7)",
            params![
                id.as_str(),
                new.recipe_id.as_str(),
                new.name,
                new.team,
                sort_order,
                settings_json,
                now_ms,
            ],
        )?;
        tx.commit()?;

        Ok(Service {
            id,
            recipe_id: new.recipe_id,
            name: new.name,
            team: new.team,
            sort_order,
            enabled: true,
            settings: new.settings,
            created_at: now_ms,
            updated_at: now_ms,
        })
    }

    pub fn delete_service(&mut self, id: &ServiceId) -> Result<(), StorageError> {
        let changed = self
            .conn
            .execute("DELETE FROM services WHERE id = ?1", params![id.as_str()])?;
        if changed == 0 {
            return Err(StorageError::ServiceNotFound);
        }
        Ok(())
    }

    /// Urutan baru harus memuat tepat semua layanan yang ada, tanpa duplikat.
    pub fn reorder_services(&mut self, ids: &[ServiceId], now_ms: i64) -> Result<(), StorageError> {
        let unique: HashSet<&str> = ids.iter().map(ServiceId::as_str).collect();
        if unique.len() != ids.len() {
            return Err(StorageError::InvalidOrder);
        }

        let tx = self.conn.transaction()?;
        let count: i64 = tx.query_row("SELECT count(*) FROM services", [], |row| row.get(0))?;
        if count != ids.len() as i64 {
            return Err(StorageError::InvalidOrder);
        }

        // Dua fase agar unique index pada sort_order tidak bentrok saat menukar posisi.
        let offset = count + 1_000_000;
        tx.execute(
            "UPDATE services SET sort_order = sort_order + ?1",
            params![offset],
        )?;

        for (index, id) in ids.iter().enumerate() {
            let changed = tx.execute(
                "UPDATE services SET sort_order = ?1, updated_at = ?2 WHERE id = ?3",
                params![index as i64, now_ms, id.as_str()],
            )?;
            if changed == 0 {
                return Err(StorageError::ServiceNotFound);
            }
        }

        tx.commit()?;
        Ok(())
    }
}

fn map_service(row: &Row<'_>) -> rusqlite::Result<Service> {
    let settings_raw: String = row.get(6)?;
    let settings = serde_json::from_str(&settings_raw).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(6, rusqlite::types::Type::Text, Box::new(error))
    })?;

    Ok(Service {
        id: ServiceId::new(row.get::<_, String>(0)?),
        recipe_id: RecipeId::new(row.get::<_, String>(1)?),
        name: row.get(2)?,
        team: row.get(3)?,
        sort_order: row.get(4)?,
        enabled: row.get::<_, i64>(5)? != 0,
        settings,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_service(name: &str) -> NewService {
        NewService::new(
            RecipeId::new("whatsapp"),
            name,
            Some("Tim"),
            serde_json::json!({ "notifications": true }),
        )
        .unwrap()
    }

    #[test]
    fn creates_lists_and_deletes() {
        let mut db = Database::open_in_memory().unwrap();
        db.migrate().unwrap();

        let first = db.create_service(new_service("Kerja"), 1_000).unwrap();
        let second = db.create_service(new_service("Pribadi"), 1_001).unwrap();
        assert_eq!(first.sort_order, 0);
        assert_eq!(second.sort_order, 1);

        let services = db.list_services().unwrap();
        assert_eq!(services.len(), 2);
        assert_eq!(services[0].name, "Kerja");

        db.delete_service(&first.id).unwrap();
        assert_eq!(db.list_services().unwrap().len(), 1);
    }

    #[test]
    fn deleting_unknown_service_reports_not_found() {
        let mut db = Database::open_in_memory().unwrap();
        db.migrate().unwrap();
        let error = db.delete_service(&ServiceId::new("missing")).unwrap_err();
        assert_eq!(error.code(), "storage.not_found");
    }

    #[test]
    fn reorders_services() {
        let mut db = Database::open_in_memory().unwrap();
        db.migrate().unwrap();

        let a = db.create_service(new_service("A"), 1).unwrap();
        let b = db.create_service(new_service("B"), 2).unwrap();
        let c = db.create_service(new_service("C"), 3).unwrap();

        db.reorder_services(&[c.id.clone(), a.id.clone(), b.id.clone()], 4)
            .unwrap();

        let services = db.list_services().unwrap();
        let names: Vec<_> = services.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["C", "A", "B"]);
        assert_eq!(services[0].sort_order, 0);
        assert_eq!(services[2].sort_order, 2);
    }

    #[test]
    fn rejects_incomplete_order() {
        let mut db = Database::open_in_memory().unwrap();
        db.migrate().unwrap();
        let a = db.create_service(new_service("A"), 1).unwrap();
        db.create_service(new_service("B"), 2).unwrap();

        let error = db.reorder_services(&[a.id], 3).unwrap_err();
        assert_eq!(error.code(), "storage.invalid_order");
    }

    #[test]
    fn rejects_duplicate_order_ids() {
        let mut db = Database::open_in_memory().unwrap();
        db.migrate().unwrap();
        let a = db.create_service(new_service("A"), 1).unwrap();

        let error = db
            .reorder_services(&[a.id.clone(), a.id.clone()], 2)
            .unwrap_err();
        assert_eq!(error.code(), "storage.invalid_order");
    }

    #[test]
    fn persists_across_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sqlite3");

        {
            let mut db = Database::open(&path).unwrap();
            db.migrate().unwrap();
            db.create_service(new_service("Persisten"), 10).unwrap();
        }

        {
            let db = Database::open(&path).unwrap();
            let services = db.list_services().unwrap();
            assert_eq!(services.len(), 1);
            assert_eq!(services[0].name, "Persisten");
        }
    }
}
