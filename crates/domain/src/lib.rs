//! Tipe dan aturan domain Ferdium Tauri.
//!
//! Crate ini sengaja tidak bergantung pada Tauri, SQLite, atau UI.

pub mod error;
pub mod ids;
pub mod service;
pub mod workspace;

pub use error::DomainError;
pub use ids::{RecipeId, ServiceId, WorkspaceId};
pub use service::{NewService, Service};
pub use workspace::{NewWorkspace, Workspace};
