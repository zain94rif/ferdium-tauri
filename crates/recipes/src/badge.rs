use regex::Regex;

use crate::{BadgeStrategy, Manifest};

/// Hitung badge dari judul/DOM. Nilai selalu di-clamp ke batas manifest.
pub fn parse_badge(manifest: &Manifest, title: &str, dom_count: Option<u32>) -> u32 {
    let value = match manifest.badge.strategy {
        BadgeStrategy::None => dom_count.unwrap_or(0),
        BadgeStrategy::DomSelector => dom_count.unwrap_or(0),
        BadgeStrategy::TitleRegex => {
            let Some(pattern) = manifest.badge.pattern.as_deref() else {
                return 0;
            };
            let Ok(regex) = Regex::new(pattern) else {
                return 0;
            };
            regex
                .captures(title)
                .and_then(|caps| caps.get(1))
                .and_then(|m| m.as_str().parse::<u32>().ok())
                .unwrap_or(0)
        }
    };

    value.min(manifest.max_badge())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(pattern: &str) -> Manifest {
        Manifest::parse(&format!(
            r#"
id = "test"
name = "Test"
version = "1.0.0"
service_url = "https://example.com"

[badge]
strategy = "title_regex"
pattern = '{pattern}'
"#
        ))
        .unwrap()
    }

    #[test]
    fn parses_title_regex() {
        assert_eq!(
            parse_badge(&manifest(r"\((\d+)\)"), "(3) WhatsApp", None),
            3
        );
        assert_eq!(parse_badge(&manifest(r"\((\d+)\)"), "WhatsApp", None), 0);
    }

    #[test]
    fn clamps_to_9999() {
        assert_eq!(
            parse_badge(&manifest(r"\((\d+)\)"), "(99999) Overflow", None),
            9999
        );
    }

    #[test]
    fn uses_dom_count_for_dom_strategy() {
        let m = Manifest::parse(
            r#"
id = "test"
name = "Test"
version = "1.0.0"
service_url = "https://example.com"

[badge]
strategy = "dom_selector"
"#,
        )
        .unwrap();
        assert_eq!(parse_badge(&m, "anything", Some(7)), 7);
    }
}
