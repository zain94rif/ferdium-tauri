use crate::{Manifest, ManifestError};

const BUILTIN: &[(&str, &str)] = &[
    ("whatsapp", include_str!("../catalog/whatsapp.toml")),
    ("slack", include_str!("../catalog/slack.toml")),
    ("telegram", include_str!("../catalog/telegram.toml")),
    ("gmail", include_str!("../catalog/gmail.toml")),
];

/// Katalog bawaan. Gagal parse berarti bug build, bukan input pengguna.
pub fn builtin() -> Result<Vec<Manifest>, ManifestError> {
    BUILTIN
        .iter()
        .map(|(_, raw)| Manifest::parse(raw))
        .collect()
}

pub fn find(id: &str) -> Result<Option<Manifest>, ManifestError> {
    for (candidate, raw) in BUILTIN {
        if *candidate == id {
            return Manifest::parse(raw).map(Some);
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_catalog_is_valid() {
        let recipes = builtin().unwrap();
        assert_eq!(recipes.len(), 4);
        assert!(recipes.iter().any(|r| r.id == "whatsapp"));
    }

    #[test]
    fn unknown_recipe_returns_none() {
        assert!(find("tidak-ada").unwrap().is_none());
    }
}
