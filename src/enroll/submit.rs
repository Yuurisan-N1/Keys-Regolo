use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct RegisterBody<'a> {
    pub email: &'a str,
    pub birthdate: &'a str,
    pub altcha: &'a str,
    pub submit: &'a str,
}

pub fn birthdate() -> &'static str {
    "2000-01-27"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn birthdate_is_a_fixed_placeholder() {
        assert_eq!(birthdate(), "2000-01-27");
    }
}
