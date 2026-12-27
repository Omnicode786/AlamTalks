//! Public release numbering, with a canonical version for package tooling.
pub const DISPLAY: &str = env!("ALAMTALK_DISPLAY_VERSION");

/// Accept the release series with or without its two-digit display padding.
pub fn canonical(value: &str) -> Option<String> {
    let patch = value.strip_prefix("0.0.")?;
    if patch.is_empty() || !patch.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some(format!("0.0.{}", patch.parse::<u64>().ok()?))
}

pub fn display(value: &str) -> String {
    canonical(value)
        .and_then(|value| value.strip_prefix("0.0.")?.parse::<u64>().ok())
        .map_or_else(|| value.to_owned(), |patch| format!("0.0.{patch:02}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_numbers_increment_numerically_and_keep_display_padding() {
        for (canonical_version, shown) in [
            ("0.0.1", "0.0.01"),
            ("0.0.2", "0.0.02"),
            ("0.0.9", "0.0.09"),
            ("0.0.10", "0.0.10"),
            ("0.0.100", "0.0.100"),
        ] {
            assert_eq!(display(canonical_version), shown);
            assert_eq!(canonical(shown).as_deref(), Some(canonical_version));
        }
        assert_eq!(DISPLAY, display(env!("CARGO_PKG_VERSION")));
        for invalid in ["0.0.", "0.0.-1", "0.0.1/path", "0.0.1?token", "0.0.١"] {
            assert!(canonical(invalid).is_none());
        }
    }
}
