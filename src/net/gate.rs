use crate::support::consts::net::ANUBIS_PASS;
use crate::support::consts::net::SSO;

pub fn pass_url() -> String {
    format!("{}{}", SSO, ANUBIS_PASS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_url_targets_sso_host() {
        assert!(pass_url().starts_with("https://sso.regolo.ai/"));
    }
}
