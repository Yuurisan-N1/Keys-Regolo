use serde::Deserialize;
use std::path::Path;

use crate::support::error::{AppError, AppResult};

#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    #[serde(default = "default_sleep")]
    pub sleep_seconds: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub settings: Settings,
}

fn default_sleep() -> u64 {
    3600
}

impl Config {
    pub fn load(path: &Path) -> AppResult<Self> {
        let text = std::fs::read_to_string(path)
            .map_err(|err| AppError::config(format!("config.json could not be read: {}", err)))?;
        serde_json::from_str(&text)
            .map_err(|err| AppError::config(format!("config.json is not valid: {}", err)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_sleep_is_one_hour() {
        assert_eq!(default_sleep(), 3600);
    }
}
