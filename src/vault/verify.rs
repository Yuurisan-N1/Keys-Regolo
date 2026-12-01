use crate::net::client::Browser;
use crate::support::consts::net::{API, USER_INFO};
use crate::support::error::{AppError, AppResult};

pub async fn check(browser: &Browser, header_name: &str, key: &str) -> AppResult<bool> {
    let url = format!("{}{}", API, USER_INFO);
    let mut request = browser.client.get(&url);
    request = request.header(header_name, key);
    let response = request
        .send()
        .await
        .map_err(|err| AppError::network(format!("key could not be verified: {}", err)))?;
    Ok(response.status().is_success())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_info_endpoint_is_on_api_host() {
        let url = format!("{}{}", API, USER_INFO);
        assert!(url.starts_with("https://api.regolo.ai/"));
    }
}
