use serde::{Deserialize, Serialize};

use crate::{DomainError, RecipeId, ServiceId};

pub const MAX_NAME_LEN: usize = 80;

/// Layanan terpasang. `settings` adalah JSON yang divalidasi per resep.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Service {
    pub id: ServiceId,
    pub recipe_id: RecipeId,
    pub name: String,
    pub team: Option<String>,
    pub sort_order: i64,
    pub enabled: bool,
    pub settings: serde_json::Value,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Input pembuatan layanan sebelum diberi ID dan urutan.
#[derive(Debug, Clone, PartialEq)]
pub struct NewService {
    pub recipe_id: RecipeId,
    pub name: String,
    pub team: Option<String>,
    pub settings: serde_json::Value,
}

impl NewService {
    pub fn new(
        recipe_id: RecipeId,
        name: &str,
        team: Option<&str>,
        settings: serde_json::Value,
    ) -> Result<Self, DomainError> {
        Ok(Self {
            recipe_id,
            name: normalize_name(name)?,
            team: normalize_optional(team, DomainError::TeamName)?,
            settings,
        })
    }
}

pub fn normalize_name(name: &str) -> Result<String, DomainError> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_NAME_LEN {
        return Err(DomainError::ServiceName);
    }
    Ok(trimmed.to_owned())
}

pub fn normalize_optional(
    value: Option<&str>,
    error: DomainError,
) -> Result<Option<String>, DomainError> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) if v.chars().count() > MAX_NAME_LEN => Err(error),
        Some(v) => Ok(Some(v.to_owned())),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_name() {
        assert_eq!(normalize_name("  Kerja  ").unwrap(), "Kerja");
    }

    #[test]
    fn rejects_blank_name() {
        assert_eq!(normalize_name("   "), Err(DomainError::ServiceName));
    }

    #[test]
    fn rejects_too_long_name() {
        let long = "a".repeat(MAX_NAME_LEN + 1);
        assert_eq!(normalize_name(&long), Err(DomainError::ServiceName));
    }

    #[test]
    fn empty_team_becomes_none() {
        let service = NewService::new(
            RecipeId::new("whatsapp"),
            "Kerja",
            Some("   "),
            serde_json::json!({}),
        )
        .unwrap();
        assert_eq!(service.team, None);
    }

    #[test]
    fn error_codes_are_stable() {
        assert_eq!(DomainError::ServiceName.code(), "validation.service_name");
        assert_eq!(DomainError::TeamName.code(), "validation.team_name");
    }
}
