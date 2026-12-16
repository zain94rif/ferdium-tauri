use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("kesalahan database: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("kesalahan JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("layanan tidak ditemukan")]
    ServiceNotFound,

    #[error("daftar urutan tidak cocok dengan layanan yang ada")]
    InvalidOrder,
}

impl StorageError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Sqlite(_) | Self::Json(_) => "storage.internal",
            Self::ServiceNotFound => "storage.not_found",
            Self::InvalidOrder => "storage.invalid_order",
        }
    }
}
