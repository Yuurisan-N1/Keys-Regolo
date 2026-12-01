use std::time::Duration;

use reqwest::header::{
    HeaderMap, HeaderValue, ACCEPT, ACCEPT_ENCODING, ACCEPT_LANGUAGE, ORIGIN, REFERER,
};
use reqwest::{Client, Proxy, Response};

use crate::challenge::anubis::{self, Challenge};
use crate::identity::profile::Profile;
use crate::net::proxy::Proxy as EgressProxy;
use crate::support::consts::net::SSO;
use crate::support::error::{AppError, AppResult};

pub struct Browser {
    pub client: Client,
    pub profile: Profile,
}

impl Browser {
    pub fn build(proxy: Option<&EgressProxy>, profile: &Profile) -> AppResult<Self> {
        let mut builder = Client::builder()
            .cookie_store(true)
            .timeout(Duration::from_secs(60))
            .user_agent(&profile.agent);
        if let Some(entry) = proxy {
            let proxy = Proxy::all(&entry.url)
                .map_err(|err| AppError::network(format!("proxy could not be parsed: {}", err)))?;
            builder = builder.proxy(proxy);
        }
        let client = builder
            .build()
            .map_err(|err| AppError::network(format!("http client could not be built: {}", err)))?;
        Ok(Self {
            client,
            profile: profile.clone(),
        })
    }

    pub fn headers(&self, referer: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        let put = |map: &mut HeaderMap, name, value: &str| {
            if let Ok(parsed) = HeaderValue::from_str(value) {
                map.insert(name, parsed);
            }
        };
        put(
            &mut headers,
            ACCEPT,
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
        );
        put(&mut headers, ACCEPT_LANGUAGE, &self.profile.locale);
        put(&mut headers, ACCEPT_ENCODING, "gzip, deflate, br");
        put(&mut headers, ORIGIN, SSO);
        put(&mut headers, REFERER, referer);
        headers
    }

    pub async fn get_page(&self, url: &str) -> AppResult<Response> {
        self.client
            .get(url)
            .headers(self.headers(url))
            .send()
            .await
            .map_err(|err| AppError::network(format!("page could not be fetched: {}", err)))
    }

    pub async fn clear_anubis(&self, body: &str, redir: &str) -> AppResult<String> {
        let mut current = body.to_string();
        for _ in 0..8 {
            let Some(challenge) = Challenge::parse(&current, redir) else {
                return Ok(current);
            };
            let (nonce, digest) = anubis::solve(&challenge.random_data, challenge.difficulty);
            let response = self
                .client
                .get(crate::net::gate::pass_url())
                .query(&[
                    ("id", challenge.id.as_str()),
                    ("response", digest.as_str()),
                    ("nonce", &nonce.to_string()),
                    ("redir", redir),
                    ("elapsedTime", "10015"),
                ])
                .headers(self.headers(redir))
                .send()
                .await
                .map_err(|err| AppError::network(format!("challenge was not accepted: {}", err)))?;
            current = response.text().await.map_err(|err| {
                AppError::protocol(format!("challenge reply could not be read: {}", err))
            })?;
        }
        Ok(current)
    }
}
