use thiserror::Error;

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("manifest tidak valid: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("id resep tidak valid")]
    Id,

    #[error("nama resep kosong")]
    Name,

    #[error("versi resep kosong")]
    Version,

    #[error("service_url harus https")]
    Url,

    #[error("pola badge wajib untuk strategi title_regex")]
    BadgePatternMissing,

    #[error("pola badge bukan regex valid: {0}")]
    BadgePatternInvalid(String),

    #[error("terlalu banyak berkas inject (maksimal 3 js)")]
    TooManyScripts,
}

impl ManifestError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Toml(_) => "recipe.toml",
            Self::Id => "recipe.id",
            Self::Name => "recipe.name",
            Self::Version => "recipe.version",
            Self::Url => "recipe.url",
            Self::BadgePatternMissing => "recipe.badge_pattern",
            Self::BadgePatternInvalid(_) => "recipe.badge_regex",
            Self::TooManyScripts => "recipe.inject_limit",
        }
    }
}
