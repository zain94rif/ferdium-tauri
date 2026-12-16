use std::sync::{Mutex, MutexGuard};

use ferdium_notify::NotificationHub;
use ferdium_storage::Database;
use ferdium_webviews::RecordingHost;

use crate::commands::ApiError;

/// State global aplikasi. Setiap akses data lewat mutex ini.
pub struct AppState {
    pub db: Mutex<Database>,
    pub hub: Mutex<NotificationHub>,
    pub host: Mutex<RecordingHost>,
}

impl AppState {
    pub fn new(db: Database) -> Self {
        let dnd = matches!(
            db.get_setting("dnd").ok().flatten(),
            Some(serde_json::Value::Bool(true))
        );
        let mut hub = NotificationHub::new(2_000);
        hub.set_dnd(dnd);

        Self {
            db: Mutex::new(db),
            hub: Mutex::new(hub),
            host: Mutex::new(RecordingHost::new()),
        }
    }
}

pub fn lock<'a, T>(mutex: &'a Mutex<T>, name: &str) -> Result<MutexGuard<'a, T>, ApiError> {
    mutex
        .lock()
        .map_err(|_| ApiError::new("internal.lock", format!("lock {name} rusak")))
}
