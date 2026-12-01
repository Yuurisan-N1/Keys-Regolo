use crate::support::consts::app::APIKEY_FILE;
use crate::support::log::format::unit_word;
use std::path::Path;

use crate::ledger::{keys, rows};
use crate::support::log::{gap, lg, lr, ly};

pub fn run(data: &Path, root: &Path) {
    let lines = match rows::read_lines(data) {
        Ok(lines) => lines,
        Err(err) => {
            lr(&err.to_string());
            return;
        }
    };
    if lines.is_empty() {
        lr("File data.txt is empty and holds no account lines");
        gap();
        return;
    }
    let missing = lines.iter().filter(|line| line.password.is_none()).count();
    let stored = keys::read(&root.join(APIKEY_FILE))
        .map(|k| k.len())
        .unwrap_or(0);
    lg(&format!("Stored keys in apikey.txt number {}", stored));
    lg(&format!(
        "Account {} in data.txt were found",
        unit_word(lines.len(), "line")
    ));
    lg(&format!(
        "Account lines without a password number {}",
        missing
    ));
    for (index, line) in lines.iter().take(10).enumerate() {
        if line.password.is_some() {
            ly(&format!("Account {} already carries a password", index + 1));
        } else {
            ly(&format!("Account {} still needs a password", index + 1));
        }
    }
    if lines.len() > 10 {
        ly(&format!(
            "Account lines not listed here number {}",
            lines.len() - 10
        ));
    }
    gap();
}
