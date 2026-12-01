pub const G: &str = "\x1b[1;32m";
pub const Y: &str = "\x1b[1;33m";
pub const R: &str = "\x1b[1;31m";
pub const RESET: &str = "\x1b[0m";

fn emit(color: &str, message: &str) {
    println!("{}{}{}", color, message, RESET);
}

pub fn lg(message: &str) {
    emit(G, message);
}
pub fn ly(message: &str) {
    emit(Y, message);
}
pub fn lr(message: &str) {
    emit(R, message);
}
pub fn gap() {
    println!();
}

pub fn mask_email(email: &str) -> String {
    let Some((left, right)) = email.split_once('@') else {
        return String::from("hidden");
    };
    let keep: String = left.chars().take(2).collect();
    format!("{}*****@{}", keep, right)
}

pub fn mask_key(key: &str) -> String {
    if key.len() <= 10 {
        return String::from("hidden-key");
    }
    let head: String = key.chars().take(5).collect();
    let tail: String = key
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<char>>()
        .into_iter()
        .rev()
        .collect();
    format!("{}*****{}", head, tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_mask_keeps_domain_and_hides_local_part() {
        let masked = mask_email("example.one@gmail.com");
        assert!(masked.contains("gmail.com"));
        assert!(!masked.contains("example"));
    }

    #[test]
    fn key_mask_keeps_edges_only() {
        let masked = mask_key("token_placeholder_with_edges");
        assert!(masked.starts_with("toke"));
        assert!(!masked.contains("klmnop"));
    }

    #[test]
    fn short_input_is_hidden_entirely() {
        assert_eq!(mask_key("short"), "hidden-key");
    }
}
