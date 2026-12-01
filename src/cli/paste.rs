use std::io::{self, Write};

use crate::support::log::emit;
use crate::support::log::format::{mask_email, G, Y};
use crate::support::log::init::Z;

pub fn ask_link(email: &str) -> String {
    let shown = mask_email(email);
    print!("{}Paste the verification link for {}: {}", Y, shown, Z);
    let _ = io::stdout().flush();
    let mut line = String::new();
    let _ = io::stdin().read_line(&mut line);
    line.trim().to_string()
}

pub fn mask_link(_link: &str) -> String {
    "*".repeat(15)
}

pub fn show_link(link: &str) {
    let stars = mask_link(link);
    let message = format!("Verification link for this account is {}", stars);
    emit(G, &message);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masked_account_is_used_in_prompt() {
        let shown = mask_email("example.one@gmail.com");
        assert!(shown.contains("gmail.com"));
    }

    #[test]
    fn link_is_masked_into_stars() {
        let masked = mask_link("https://sso.regolo.ai/verify?token=abc");
        assert!(masked.chars().all(|c| c == '*'));
        assert!(masked.len() >= 15);
    }
}
