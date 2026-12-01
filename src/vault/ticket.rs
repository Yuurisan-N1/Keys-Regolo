use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Ticket {
    pub key: String,
    pub header_name: String,
}

impl Ticket {
    pub fn from_jwt(token: &str) -> Option<Self> {
        let middle = token.split('.').nth(1)?;
        let padded = format!("{}{}", middle, "=".repeat((4 - middle.len() % 4) % 4));
        let bytes = URL_SAFE_NO_PAD.decode(padded).ok()?;
        let payload: Value = serde_json::from_slice(&bytes).ok()?;
        let key = payload.get("key")?.as_str()?.to_string();
        let header_name = payload
            .get("auth_header_name")
            .and_then(Value::as_str)
            .unwrap_or("Authorization")
            .to_string();
        Some(Self { key, header_name })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_token_returns_none() {
        assert!(Ticket::from_jwt("not-a-token").is_none());
    }
}
