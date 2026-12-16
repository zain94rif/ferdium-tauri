use thiserror::Error;

/// Kesalahan aturan bisnis. Kode stabil dipakai oleh UI dan test.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("nama layanan tidak valid")]
    ServiceName,

    #[error("nama tim tidak valid")]
    TeamName,

    #[error("nama workspace tidak valid")]
    WorkspaceName,
}

impl DomainError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::ServiceName => "validation.service_name",
            Self::TeamName => "validation.team_name",
            Self::WorkspaceName => "validation.workspace_name",
        }
    }
}
