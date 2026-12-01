use std::collections::BTreeMap;

pub struct PasswordForm {
    pub action: String,
    pub hidden: BTreeMap<String, String>,
}

impl PasswordForm {
    pub fn parse(body: &str) -> Option<Self> {
        if !body.contains("kc-passwd-update-form") {
            return None;
        }
        let start = body.find("<form id=\"kc-passwd-update-form\"")?;
        let end = body[start..].find("</form>")? + start;
        let form = &body[start..end];
        let action = crate::enroll::form::extract_attr(form, "action")?;
        let mut hidden = BTreeMap::new();
        let mut offset = 0usize;
        while let Some(found) = form[offset..].find("<input") {
            let pos = offset + found;
            let tail = &form[pos..];
            let close = tail.find('>')?;
            let tag = &tail[..close];
            if let Some(name) = crate::enroll::form::extract_attr(tag, "name") {
                if let Some(value) = crate::enroll::form::extract_attr(tag, "value") {
                    if tag.contains("type=\"hidden\"") {
                        hidden.insert(name, value);
                    }
                }
            }
            offset = pos + close + 1;
        }
        Some(Self { action, hidden })
    }
}

pub fn body(form: &PasswordForm, password: &str) -> BTreeMap<String, String> {
    let mut data = form.hidden.clone();
    data.insert(String::from("password-new"), password.to_string());
    data.insert(String::from("password-confirm"), password.to_string());
    data.insert(String::from("submit"), String::from("Save"));
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_form_returns_none() {
        assert!(PasswordForm::parse("<html></html>").is_none());
    }

    #[test]
    fn body_carries_both_password_fields() {
        let form = PasswordForm {
            action: String::from("a"),
            hidden: BTreeMap::new(),
        };
        let data = body(&form, "secret");
        assert_eq!(data.get("password-new").unwrap(), "secret");
        assert_eq!(data.get("password-confirm").unwrap(), "secret");
    }
}
