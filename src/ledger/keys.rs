use std::path::Path;

use crate::support::error::{AppError, AppResult};

pub fn append(path: &Path, key: &str) -> AppResult<()> {
    let mut text = match std::fs::read_to_string(path) {
        Ok(existing) => existing,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => {
            return Err(AppError::storage(format!(
                "apikey.txt could not be read: {}",
                err
            )))
        }
    };
    if text.lines().any(|row| row.trim() == key.trim()) {
        return Ok(());
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(key.trim());
    text.push('\n');
    std::fs::write(path, text)
        .map_err(|err| AppError::storage(format!("apikey.txt could not be written: {}", err)))
}

pub fn read(path: &Path) -> AppResult<Vec<String>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(AppError::storage(format!(
                "apikey.txt could not be read: {}",
                err
            )))
        }
    };
    Ok(text
        .lines()
        .map(|row| row.trim().to_string())
        .filter(|row| !row.is_empty())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> std::path::PathBuf {
        let mut path = std::env::temp_dir();
        path.push("rf_keys.txt");
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn duplicate_keys_are_not_written() {
        let path = temp();
        append(&path, "sk-placeholder").unwrap();
        append(&path, "sk-placeholder").unwrap();
        assert_eq!(read(&path).unwrap().len(), 1);
    }
}
