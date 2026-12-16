use rusqlite::Connection;

use crate::StorageError;

pub const LATEST_VERSION: i64 = 1;

const MIGRATIONS: &[&str] = &[
    // v1 — skema awal. Satu pengguna desktop, tanpa tabel users/tokens.
    r#"
    CREATE TABLE services (
        id              TEXT PRIMARY KEY NOT NULL,
        recipe_id       TEXT NOT NULL,
        name            TEXT NOT NULL CHECK (length(trim(name)) > 0),
        team            TEXT,
        sort_order      INTEGER NOT NULL,
        enabled         INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
        settings_json   TEXT NOT NULL DEFAULT '{}',
        created_at      INTEGER NOT NULL,
        updated_at      INTEGER NOT NULL
    );

    CREATE UNIQUE INDEX idx_services_sort_order ON services(sort_order);

    CREATE TABLE workspaces (
        id          TEXT PRIMARY KEY NOT NULL,
        name        TEXT NOT NULL CHECK (length(trim(name)) > 0),
        sort_order  INTEGER NOT NULL
    );

    CREATE UNIQUE INDEX idx_workspaces_sort_order ON workspaces(sort_order);

    CREATE TABLE workspace_services (
        workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
        service_id   TEXT NOT NULL REFERENCES services(id) ON DELETE CASCADE,
        sort_order   INTEGER NOT NULL,
        PRIMARY KEY (workspace_id, service_id)
    );

    CREATE TABLE recipe_installations (
        recipe_id    TEXT PRIMARY KEY NOT NULL,
        version      TEXT NOT NULL,
        source       TEXT NOT NULL,
        checksum     TEXT NOT NULL,
        installed_at INTEGER NOT NULL
    );

    CREATE TABLE settings (
        key         TEXT PRIMARY KEY NOT NULL,
        value_json  TEXT NOT NULL
    );
    "#,
];

pub fn run(conn: &mut Connection) -> Result<(), StorageError> {
    let current: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;

    if current > LATEST_VERSION {
        return Err(StorageError::Sqlite(rusqlite::Error::InvalidQuery));
    }

    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let version = index as i64 + 1;
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", version)?;
        tx.commit()?;
    }

    Ok(())
}
