//! Binary Tauri Ferdium.
//!
//! `app` hanya merangkai command, state, dan storage. Logika bisnis ada di
//! crate domain/storage/recipes/notify/webviews.

mod commands;
mod ops;
mod state;

pub use state::AppState;

use ferdium_storage::Database;
use tauri::Manager;

pub fn run() {
    init_tracing();

    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;

            let mut db = Database::open(dir.join("ferdium.sqlite3"))?;
            db.migrate()?;
            let _ = app.manage(AppState::new(db));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_recipes,
            commands::list_services,
            commands::create_service,
            commands::delete_service,
            commands::reorder_services,
            commands::focus_service,
            commands::get_settings,
            commands::set_dnd,
            commands::preview_notification,
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Ferdium");
}

fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}
