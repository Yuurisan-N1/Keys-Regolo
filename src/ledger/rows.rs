use std::path::Path;

use crate::support::error::{AppError, AppResult};

#[derive(Debug, Clone)]
pub struct Line {
    pub email: String,
    pub password: Option<String>,
}

pub fn read_lines(path: &Path) -> AppResult<Vec<Line>> {
    let text = std::fs::read_to_string(path)
        .map_err(|err| AppError::config(format!("data.txt could not be read: {}", err)))?;
    let mut out = Vec::new();
    for raw in text.lines() {
        let row = raw.trim();
        if row.is_empty() || row.starts_with('#') {
            continue;
        }
        let mut parts = row.split('|');
        let email = parts.next().unwrap_or_default().trim().to_string();
        if email.is_empty() {
            continue;
        }
        let password = parts
            .next()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        out.push(Line { email, password });
    }
    Ok(out)
}

pub fn fill_passwords(path: &Path, generated: &dyn Fn() -> String) -> AppResult<usize> {
    let text = std::fs::read_to_string(path)
        .map_err(|err| AppError::config(format!("data.txt could not be read: {}", err)))?;
    let mut rows: Vec<String> = text.lines().map(|row| row.to_string()).collect();
    let mut filled = 0usize;
    for row in rows.iter_mut() {
        let trimmed = row.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split('|');
        let email = parts.next().unwrap_or_default().trim().to_string();
        if email.is_empty() {
            continue;
        }
        let current = parts.next().map(|value| value.trim().to_string());
        if current.as_deref().unwrap_or_default().is_empty() {
            *row = format!("{}|{}", email, generated());
            filled += 1;
        }
    }
    if filled > 0 {
        let mut out = rows.join("\n");
        out.push('\n');
        std::fs::write(path, out)
            .map_err(|err| AppError::storage(format!("data.txt could not be written: {}", err)))?;
    }
    Ok(filled)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!("rf_rows_{}", name));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn comment_lines_survive_password_fill() {
        let path = temp("comment.txt");
        std::fs::write(&path, "# note\nuser@example.com\n").unwrap();
        let count = fill_passwords(&path, &|| String::from("made-up")).unwrap();
        assert_eq!(count, 1);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("# note"));
        assert!(text.contains("user@example.com|made-up"));
    }

    #[test]
    fn optional_password_is_parsed() {
        let path = temp("parse.txt");
        std::fs::write(&path, "user@example.com\nother@example.com|secret\n").unwrap();
        let lines = read_lines(&path).unwrap();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].password.is_none());
        assert_eq!(lines[1].password.as_deref(), Some("secret"));
    }
}
