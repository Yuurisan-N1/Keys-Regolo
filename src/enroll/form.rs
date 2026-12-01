use crate::challenge::altcha::Altcha;

#[derive(Debug, Clone)]
pub struct RegisterForm {
    pub action: String,
    pub altcha: Altcha,
}

impl RegisterForm {
    pub fn parse(body: &str) -> Option<Self> {
        if !body.contains("kc-register-form") {
            return None;
        }
        let form_start = body.find("<form id=\"kc-register-form\"")?;
        let form_end = body[form_start..].find("</form>")? + form_start;
        let form = &body[form_start..form_end];
        let action = extract_attr(form, "action")?;
        let altcha = Altcha::from_html(form)?;
        Some(Self { action, altcha })
    }
}

pub fn extract_attr(fragment: &str, name: &str) -> Option<String> {
    let needle = format!("{}=\"", name);
    let start = fragment.find(&needle)? + needle.len();
    let end = fragment[start..].find('"')? + start;
    Some(fragment[start..end].replace("&amp;", "&"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_ampersands_are_decoded() {
        let html = "<form id=\"kc-register-form\" action=\"https://a.test?x=1&amp;y=2\"></form>";
        assert!(extract_attr(html, "action").unwrap().contains("&y=2"));
    }
}
