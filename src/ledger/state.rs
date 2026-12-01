use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::identity::profile::Profile;
use crate::support::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub password: String,
    pub apikey: Option<String>,
    pub created_at: String,
    pub status: String,
    pub device: Profile,
}

pub type State = BTreeMap<String, Record>;

pub fn load(path: &Path) -> AppResult<State> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(err) => {
            return Err(AppError::storage(format!(
                "session.json could not be read: {}",
                err
            )))
        }
    };
    if text.trim().is_empty() {
        return Ok(BTreeMap::new());
    }
    serde_json::from_str(&text).map_err(|_| AppError::storage("session.json is not valid json"))
}

pub fn save(path: &Path, state: &State) -> AppResult<()> {
    let text = serde_json::to_string_pretty(state)
        .map_err(|_| AppError::storage("session.json could not be built"))?;
    std::fs::write(path, format!("{}\n", text))
        .map_err(|err| AppError::storage(format!("session.json could not be written: {}", err)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_is_an_empty_state() {
        let mut path = std::env::temp_dir();
        path.push("rf_state_empty.json");
        let _ = std::fs::remove_file(&path);
        std::fs::write(&path, "").unwrap();
        assert!(load(&path).unwrap().is_empty());
    }
}
