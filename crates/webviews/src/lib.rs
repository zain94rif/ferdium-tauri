//! Batas tunggal untuk operasi webview.
//!
//! Implementasi nyata (Tauri) menyusul di Phase 2. Sampai saat itu,
//! `RecordingHost` dipakai agar command dan test tetap berjalan tanpa GUI.

use ferdium_domain::{Service, ServiceId};

#[derive(Debug, thiserror::Error)]
pub enum WebviewError {
    #[error("webview gagal dibuat: {0}")]
    Create(String),
}

impl WebviewError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Create(_) => "webview.create",
        }
    }
}

pub trait WebviewHost {
    fn ensure(&mut self, service: &Service) -> Result<(), WebviewError>;
    fn remove(&mut self, id: &ServiceId);
    fn focus(&mut self, id: &ServiceId);
}

/// Host palsu yang mencatat operasi. Tidak memuat halaman apa pun.
#[derive(Debug, Default)]
pub struct RecordingHost {
    created: Vec<ServiceId>,
    removed: Vec<ServiceId>,
    focused: Option<ServiceId>,
    fail_for: Option<ServiceId>,
    fail_all: bool,
}

impl RecordingHost {
    pub fn new() -> Self {
        Self::default()
    }

    /// Simulasikan kegagalan pembuatan untuk satu layanan.
    pub fn failing_for(id: ServiceId) -> Self {
        Self {
            fail_for: Some(id),
            ..Self::default()
        }
    }

    /// Simulasikan kegagalan pembuatan untuk semua layanan.
    pub fn failing() -> Self {
        Self {
            fail_all: true,
            ..Self::default()
        }
    }

    pub fn created(&self) -> &[ServiceId] {
        &self.created
    }

    pub fn removed(&self) -> &[ServiceId] {
        &self.removed
    }

    pub fn focused(&self) -> Option<&ServiceId> {
        self.focused.as_ref()
    }
}

impl WebviewHost for RecordingHost {
    fn ensure(&mut self, service: &Service) -> Result<(), WebviewError> {
        if self.fail_all || self.fail_for.as_ref() == Some(&service.id) {
            return Err(WebviewError::Create("disimulasikan".into()));
        }
        if !self.created.contains(&service.id) {
            self.created.push(service.id.clone());
        }
        Ok(())
    }

    fn remove(&mut self, id: &ServiceId) {
        self.created.retain(|candidate| candidate != id);
        self.removed.push(id.clone());
    }

    fn focus(&mut self, id: &ServiceId) {
        self.focused = Some(id.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferdium_domain::{NewService, RecipeId};

    fn service() -> Service {
        let new = NewService::new(
            RecipeId::new("whatsapp"),
            "Kerja",
            None,
            serde_json::json!({}),
        )
        .unwrap();
        Service {
            id: ServiceId::new("svc-1"),
            recipe_id: new.recipe_id,
            name: new.name,
            team: new.team,
            sort_order: 0,
            enabled: true,
            settings: new.settings,
            created_at: 1,
            updated_at: 1,
        }
    }

    #[test]
    fn records_lifecycle() {
        let mut host = RecordingHost::new();
        let service = service();

        host.ensure(&service).unwrap();
        host.focus(&service.id);
        host.remove(&service.id);

        assert_eq!(host.created().len(), 0);
        assert_eq!(host.removed(), std::slice::from_ref(&service.id));
        assert_eq!(host.focused(), Some(&service.id));
    }

    #[test]
    fn simulated_failure_is_reported() {
        let service = service();
        let mut host = RecordingHost::failing_for(service.id.clone());
        let error = host.ensure(&service).unwrap_err();
        assert_eq!(error.code(), "webview.create");
    }
}
