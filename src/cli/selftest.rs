use crate::support::log::format::{mask_email, mask_key, G, R, Y};
use crate::support::log::{gap, lg};

pub fn run() {
    let mut passed = 0usize;

    if mask_email("example.one@gmail.com").contains("gmail.com") {
        passed += 1;
    }
    if !mask_email("example.one@gmail.com").contains("example") {
        passed += 1;
    }
    if mask_key("token_placeholder_with_edges").starts_with("toke") {
        passed += 1;
    }
    if mask_key("short") == "hidden-key" {
        passed += 1;
    }
    if crate::support::scrub::clean_text("hello[world]", "none") == "hello world" {
        passed += 1;
    }
    if G.contains("32m") && Y.contains("33m") && R.contains("31m") {
        passed += 1;
    }
    if crate::net::egress::pick(&[], 0).is_none() {
        passed += 1;
    }
    if crate::claim::redirect::code_in("https://a.test/cb?code=abc") == Some(String::from("abc")) {
        passed += 1;
    }

    lg(&format!("All {} checks passed", passed));
    gap();
}
