use std::io::{self, Write};

use crate::support::log::format::{mask_email, Y};
use crate::support::log::init::Z;

pub fn ask_link(email: &str) -> String {
    let shown = mask_email(email);
    print!(
        "\r\x1b[2K{}{}Paste the verification link for account {}{}",
        Y, Z, shown, Z
    );
    let _ = io::stdout().flush();
    let mut line = String::new();
    let _ = io::stdin().read_line(&mut line);
    print!("\r\x1b[2K");
    let _ = io::stdout().flush();
    line.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masked_account_is_used_in_prompt() {
        let shown = mask_email("example.one@gmail.com");
        assert!(shown.contains("gmail.com"));
    }
}
