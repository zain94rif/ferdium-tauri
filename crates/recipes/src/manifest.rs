use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::ManifestError;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub service_url: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub user_agent: Option<String>,
    #[serde(default)]
    pub notifications: Notifications,
    #[serde(default)]
    pub badge: Badge,
    #[serde(default)]
    pub inject: Inject,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Notifications {
    #[serde(default)]
    pub source: NotificationSource,
    #[serde(default = "default_true")]
    pub sound: bool,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            source: NotificationSource::default(),
            sound: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationSource {
    #[default]
    WebNotification,
    TitleRegex,
    DomSelector,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Badge {
    #[serde(default)]
    pub strategy: BadgeStrategy,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub max: Option<u32>,
}

impl Default for Badge {
    fn default() -> Self {
        Self {
            strategy: BadgeStrategy::None,
            pattern: None,
            max: Some(9999),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BadgeStrategy {
    #[default]
    None,
    TitleRegex,
    DomSelector,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Inject {
    #[serde(default)]
    pub css: Vec<String>,
    #[serde(default)]
    pub js: Vec<String>,
}

/// Ringkasan untuk UI. Field memakai camelCase.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipeSummary {
    pub id: String,
    pub name: String,
    pub version: String,
    pub service_url: String,
    pub icon: Option<String>,
    pub has_sound: bool,
}

impl Manifest {
    pub fn parse(raw: &str) -> Result<Self, ManifestError> {
        let manifest: Self = toml::from_str(raw)?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn validate(&self) -> Result<(), ManifestError> {
        if !valid_id(&self.id) {
            return Err(ManifestError::Id);
        }
        if self.name.trim().is_empty() {
            return Err(ManifestError::Name);
        }
        if self.version.trim().is_empty() {
            return Err(ManifestError::Version);
        }
        if !self.service_url.starts_with("https://") {
            return Err(ManifestError::Url);
        }
        if self.inject.js.len() > 3 {
            return Err(ManifestError::TooManyScripts);
        }
        if matches!(self.badge.strategy, BadgeStrategy::TitleRegex) {
            let pattern = self
                .badge
                .pattern
                .as_deref()
                .ok_or(ManifestError::BadgePatternMissing)?;
            Regex::new(pattern)
                .map_err(|error| ManifestError::BadgePatternInvalid(error.to_string()))?;
        }
        Ok(())
    }

    pub fn summary(&self) -> RecipeSummary {
        RecipeSummary {
            id: self.id.clone(),
            name: self.name.clone(),
            version: self.version.clone(),
            service_url: self.service_url.clone(),
            icon: self.icon.clone(),
            has_sound: self.notifications.sound,
        }
    }

    pub fn max_badge(&self) -> u32 {
        self.badge.max.unwrap_or(9999)
    }
}

fn valid_id(id: &str) -> bool {
    let len = id.len();
    (2..=64).contains(&len)
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn default_true() -> bool {
    true
}
