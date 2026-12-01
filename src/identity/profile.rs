use rand::RngExt;
use serde::{Deserialize, Serialize};

use crate::identity::imprint;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub agent: String,
    pub fingerprint: String,
    pub locale: String,
    pub zone: String,
    pub viewport: String,
    pub platform: String,
}

const FAMILIES: &[&str] = &[
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/126.0 Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_5) AppleWebKit/605.1.15 Safari/605.1.15",
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/125.0 Safari/537.36",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Edg/126.0 Safari/537.36",
];

impl Profile {
    pub fn fresh(country: &str) -> Self {
        let mut rng = rand::rng();
        let agent = FAMILIES[rng.random_range(0..FAMILIES.len())].to_string();
        let (locale, zone) = match country {
            "jp" => ("ja-JP", "Asia/Tokyo"),
            "kr" => ("ko-KR", "Asia/Seoul"),
            "de" => ("de-DE", "Europe/Berlin"),
            "fr" => ("fr-FR", "Europe/Paris"),
            "gb" => ("en-GB", "Europe/London"),
            _ => ("en-US", "America/New_York"),
        };
        let viewport = match rng.random_range(0..4) {
            0 => "1280 by 720",
            1 => "1366 by 768",
            2 => "1920 by 1080",
            _ => "1440 by 900",
        };
        let platform = if agent.contains("Windows") {
            "Windows"
        } else if agent.contains("Macintosh") {
            "macOS"
        } else {
            "Linux"
        };
        Self {
            agent,
            fingerprint: imprint::fingerprint(),
            locale: locale.into(),
            zone: zone.into(),
            viewport: viewport.into(),
            platform: platform.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forty_profiles_have_many_agents() {
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..40 {
            seen.insert(Profile::fresh("us").agent);
        }
        assert!(seen.len() > 1);
    }

    #[test]
    fn fingerprints_are_distinct() {
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..40 {
            seen.insert(Profile::fresh("us").fingerprint);
        }
        assert!(seen.len() > 35);
    }

    #[test]
    fn locale_follows_country() {
        assert_eq!(Profile::fresh("jp").locale, "ja-JP");
    }
}
