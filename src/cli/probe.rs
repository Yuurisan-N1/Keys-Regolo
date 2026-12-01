use std::path::Path;

use crate::net::proxy;
use crate::support::log::{gap, lg, lr, ly};

pub fn run(proxy_path: &Path) {
    match proxy::read(proxy_path) {
        Ok(list) if list.is_empty() => ly("No proxy lines were found so the run stays direct"),
        Ok(list) => {
            lg(&format!("Proxy lines in proxy.txt number {}", list.len()));
            if let Some(first) = list.first() {
                ly(&format!("Using proxy {}", first.masked()));
            }
        }
        Err(err) => lr(&err.to_string()),
    }
    gap();
}
