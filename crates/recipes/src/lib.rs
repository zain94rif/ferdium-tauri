//! Manifest resep v2: deklaratif, tervalidasi, tanpa eksekusi kode saat parse.

mod badge;
mod catalog;
mod error;
mod manifest;

pub use badge::parse_badge;
pub use catalog::{builtin, find};
pub use error::ManifestError;
pub use manifest::{
    Badge, BadgeStrategy, Inject, Manifest, NotificationSource, Notifications, RecipeSummary,
};
