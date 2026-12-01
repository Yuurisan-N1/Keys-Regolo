pub fn clean_text(value: &str, fallback: &str) -> String {
    let mut text = value.to_string();
    for symbol in "[]|#!@$%^&*()-".chars() {
        text = text.replace(symbol, " ");
    }
    let cleaned = text.split_whitespace().collect::<Vec<&str>>().join(" ");
    if cleaned.is_empty() {
        fallback.to_string()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banned_symbols_become_spaces() {
        assert_eq!(clean_text("hello[world]", "none"), "hello world");
    }

    #[test]
    fn empty_input_uses_fallback() {
        assert_eq!(clean_text("###", "fallback value"), "fallback value");
    }
}
