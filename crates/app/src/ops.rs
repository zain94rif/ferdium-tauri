//! Operasi layanan yang tidak bergantung pada Tauri.
//!
//! Command hanya memetakan input/error; logika di sini bisa diuji headless.

use ferdium_domain::{DomainError, NewService, RecipeId, Service, ServiceId};
use ferdium_storage::{Database, StorageError};
use ferdium_webviews::{WebviewError, WebviewHost};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OpsError {
    #[error("resep '{0}' tidak ada di katalog")]
    UnknownRecipe(String),

    #[error(transparent)]
    Domain(#[from] DomainError),

    #[error(transparent)]
    Storage(#[from] StorageError),

    #[error(transparent)]
    Recipe(#[from] ferdium_recipes::ManifestError),

    #[error(transparent)]
    Webview(#[from] WebviewError),
}

impl OpsError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownRecipe(_) => "validation.recipe_unknown",
            Self::Domain(error) => error.code(),
            Self::Storage(error) => error.code(),
            Self::Recipe(error) => error.code(),
            Self::Webview(error) => error.code(),
        }
    }
}

pub fn create_service(
    db: &mut Database,
    host: &mut dyn WebviewHost,
    recipe_id: &str,
    name: &str,
    team: Option<&str>,
    now_ms: i64,
) -> Result<Service, OpsError> {
    if ferdium_recipes::find(recipe_id)?.is_none() {
        return Err(OpsError::UnknownRecipe(recipe_id.to_owned()));
    }

    let new = NewService::new(RecipeId::new(recipe_id), name, team, serde_json::json!({}))?;
    let service = db.create_service(new, now_ms)?;

    if let Err(error) = host.ensure(&service) {
        let _ = db.delete_service(&service.id);
        return Err(OpsError::Webview(error));
    }

    Ok(service)
}

pub fn delete_service(
    db: &mut Database,
    host: &mut dyn WebviewHost,
    id: &ServiceId,
) -> Result<(), OpsError> {
    db.delete_service(id)?;
    host.remove(id);
    Ok(())
}

pub fn reorder_services(db: &mut Database, ids: &[ServiceId], now_ms: i64) -> Result<(), OpsError> {
    db.reorder_services(ids, now_ms)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferdium_webviews::RecordingHost;

    fn database() -> Database {
        let mut db = Database::open_in_memory().unwrap();
        db.migrate().unwrap();
        db
    }

    #[test]
    fn creates_service_and_notifies_host() {
        let mut db = database();
        let mut host = RecordingHost::new();

        let service =
            create_service(&mut db, &mut host, "whatsapp", "Kerja", Some("Support"), 10).unwrap();

        assert_eq!(service.name, "Kerja");
        assert_eq!(service.team.as_deref(), Some("Support"));
        assert_eq!(db.list_services().unwrap().len(), 1);
        assert_eq!(host.created(), std::slice::from_ref(&service.id));
    }

    #[test]
    fn rejects_unknown_recipe_before_writing() {
        let mut db = database();
        let mut host = RecordingHost::new();

        let error = create_service(&mut db, &mut host, "tidak-ada", "X", None, 1).unwrap_err();
        assert_eq!(error.code(), "validation.recipe_unknown");
        assert!(db.list_services().unwrap().is_empty());
    }

    #[test]
    fn rolls_back_when_webview_fails() {
        let mut db = database();
        let mut host = RecordingHost::failing();
        let error = create_service(&mut db, &mut host, "whatsapp", "X", None, 1).unwrap_err();
        assert_eq!(error.code(), "webview.create");
        assert!(db.list_services().unwrap().is_empty());
    }

    #[test]
    fn deletes_service_and_host_entry() {
        let mut db = database();
        let mut host = RecordingHost::new();
        let service = create_service(&mut db, &mut host, "slack", "Kerja", None, 1).unwrap();

        delete_service(&mut db, &mut host, &service.id).unwrap();

        assert!(db.list_services().unwrap().is_empty());
        assert_eq!(host.removed(), std::slice::from_ref(&service.id));
    }
}
