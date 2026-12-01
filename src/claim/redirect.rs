use regex::Regex;

pub fn javascript_target(body: &str) -> Option<String> {
    let replace =
        Regex::new(r#"history\.replaceState\([^;]{0,600}?["'](https?://[^"']+|/[^"']*)["']\s*\)"#)
            .ok()?;
    if let Some(caps) = replace.captures(body) {
        return caps.get(1).map(|m| unescape(m.as_str()));
    }
    let assign = Regex::new(r#"window\.location(?:\.href)?\s*=\s*["']([^"']+)["']"#).ok()?;
    assign
        .captures(body)
        .and_then(|caps| caps.get(1))
        .map(|m| unescape(m.as_str()))
}

pub fn code_in(url: &str) -> Option<String> {
    let pattern = Regex::new(r"[?&]code=([^&]+)").ok()?;
    pattern
        .captures(url)
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().to_string())
}

pub fn token_in(url: &str) -> Option<String> {
    let pattern = Regex::new(r"[?&]token=([^&]+)").ok()?;
    pattern
        .captures(url)
        .and_then(|caps| caps.get(1))
        .map(|m| unescape(m.as_str()))
}

fn unescape(value: &str) -> String {
    value.replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_extracted_from_query() {
        assert_eq!(
            code_in("https://a.test/cb?code=abc&state=x").unwrap(),
            "abc"
        );
    }

    #[test]
    fn token_is_extracted_from_query() {
        assert_eq!(
            token_in("https://a.test/fin?token=jwt.value").unwrap(),
            "jwt.value"
        );
    }
}
