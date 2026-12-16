use ferdium_domain::{DomainError, Service, ServiceId};
use ferdium_notify::Decision;
use ferdium_recipes::{ManifestError, RecipeSummary};
use ferdium_storage::StorageError;
use ferdium_webviews::WebviewError;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::ops::{self, OpsError};
use crate::state::{lock, AppState};

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl ApiError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

impl From<DomainError> for ApiError {
    fn from(error: DomainError) -> Self {
        Self::new(error.code(), error.to_string())
    }
}

impl From<StorageError> for ApiError {
    fn from(error: StorageError) -> Self {
        Self::new(error.code(), error.to_string())
    }
}

impl From<ManifestError> for ApiError {
    fn from(error: ManifestError) -> Self {
        Self::new(error.code(), error.to_string())
    }
}

impl From<WebviewError> for ApiError {
    fn from(error: WebviewError) -> Self {
        Self::new(error.code(), error.to_string())
    }
}

impl From<OpsError> for ApiError {
    fn from(error: OpsError) -> Self {
        Self::new(error.code(), error.to_string())
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateServiceInput {
    pub recipe_id: String,
    pub name: String,
    #[serde(default)]
    pub team: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSettings {
    pub dnd_enabled: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NotificationOutcome {
    Delivered,
    SuppressedDnd,
    Duplicate,
}

#[tauri::command]
pub fn list_recipes() -> Result<Vec<RecipeSummary>, ApiError> {
    Ok(ferdium_recipes::builtin()?
        .into_iter()
        .map(|recipe| recipe.summary())
        .collect())
}

#[tauri::command]
pub fn list_services(state: State<'_, AppState>) -> Result<Vec<Service>, ApiError> {
    let db = lock(&state.db, "db")?;
    Ok(db.list_services()?)
}

#[tauri::command]
pub fn create_service(
    state: State<'_, AppState>,
    input: CreateServiceInput,
) -> Result<Service, ApiError> {
    let mut db = lock(&state.db, "db")?;
    let mut host = lock(&state.host, "host")?;
    Ok(ops::create_service(
        &mut db,
        &mut *host,
        &input.recipe_id,
        &input.name,
        input.team.as_deref(),
        now_ms(),
    )?)
}

#[tauri::command]
pub fn delete_service(state: State<'_, AppState>, id: String) -> Result<(), ApiError> {
    let id = ServiceId::new(id);
    let mut db = lock(&state.db, "db")?;
    let mut host = lock(&state.host, "host")?;
    Ok(ops::delete_service(&mut db, &mut *host, &id)?)
}

#[tauri::command]
pub fn reorder_services(state: State<'_, AppState>, ids: Vec<String>) -> Result<(), ApiError> {
    let ids: Vec<ServiceId> = ids.into_iter().map(ServiceId::new).collect();
    let mut db = lock(&state.db, "db")?;
    Ok(ops::reorder_services(&mut db, &ids, now_ms())?)
}

#[tauri::command]
pub fn focus_service(state: State<'_, AppState>, id: String) -> Result<(), ApiError> {
    use ferdium_webviews::WebviewHost;
    lock(&state.host, "host")?.focus(&ServiceId::new(id));
    Ok(())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<RuntimeSettings, ApiError> {
    let db = lock(&state.db, "db")?;
    let dnd_enabled = matches!(db.get_setting("dnd")?, Some(serde_json::Value::Bool(true)));
    Ok(RuntimeSettings { dnd_enabled })
}

#[tauri::command]
pub fn set_dnd(state: State<'_, AppState>, enabled: bool) -> Result<RuntimeSettings, ApiError> {
    {
        let mut db = lock(&state.db, "db")?;
        db.set_setting("dnd", &serde_json::json!(enabled))?;
    }
    lock(&state.hub, "hub")?.set_dnd(enabled);
    Ok(RuntimeSettings {
        dnd_enabled: enabled,
    })
}

#[tauri::command]
pub fn preview_notification(
    state: State<'_, AppState>,
    service_id: String,
    title: String,
) -> Result<NotificationOutcome, ApiError> {
    let mut hub = lock(&state.hub, "hub")?;
    let decision = hub.submit(&ferdium_notify::Notification {
        service_id,
        title,
        body: String::new(),
        tag: None,
        at_ms: now_ms(),
    });

    Ok(match decision {
        Decision::Deliver => NotificationOutcome::Delivered,
        Decision::SuppressedDnd => NotificationOutcome::SuppressedDnd,
        Decision::Duplicate => NotificationOutcome::Duplicate,
    })
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}
