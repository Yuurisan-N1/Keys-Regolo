use std::path::PathBuf;

use crate::cli::{accounts, enroll, probe, selftest};
use crate::support::banner::print_banner;
use crate::support::cfg::schema::Config;
use crate::support::consts::app::{APIKEY_FILE, CONFIG_FILE, DATA_FILE, PROXY_FILE, STATE_FILE};
use crate::support::log::arm;
use crate::support::log::{gap, lr};

pub async fn run() {
    arm();
    print_banner();

    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let config = match Config::load(&root.join(CONFIG_FILE)) {
        Ok(config) => config,
        Err(err) => {
            lr(&err.to_string());
            return;
        }
    };

    let data = root.join(DATA_FILE);
    let proxy = root.join(PROXY_FILE);
    let state = root.join(STATE_FILE);
    let apikey = root.join(APIKEY_FILE);

    let command = std::env::args().nth(1).unwrap_or_default();
    match command.as_str() {
        "" | "run" | "once" => accounts::run_once(&data, &proxy, &state, &apikey).await,
        "loop" => loop {
            accounts::run_once(&data, &proxy, &state, &apikey).await;
            let seconds = config.settings.sleep_seconds;
            crate::support::log::status(&format!("Next cycle starts in {} seconds", seconds));
            tokio::time::sleep(std::time::Duration::from_secs(seconds)).await;
        },
        "enroll" => enroll::run(&data, &root),
        "probe" => probe::run(&proxy),
        "selftest" => selftest::run(),
        other => {
            lr(&format!(
                "The mode name {} is not one this bot knows",
                other
            ));
            gap();
            lr("Use run, loop, enroll, probe or selftest");
        }
    }
}
