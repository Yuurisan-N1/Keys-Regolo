use std::path::PathBuf;
use std::sync::atomic::AtomicU64;

static CYCLE: AtomicU64 = AtomicU64::new(0);

fn reason() -> String {
    String::from("The configuration file could not be loaded for this run")
}

use crate::cli::{accounts, enroll, probe, selftest};
use crate::support::banner::print_banner;
use crate::support::cfg::schema::Config;
use crate::support::consts::app::{APIKEY_FILE, CONFIG_FILE, DATA_FILE, PROXY_FILE, STATE_FILE};
use crate::support::log::arm;
use crate::support::log::{gap, lr, ly};

pub async fn run() {
    arm();
    print_banner();

    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let config = match Config::load(&root.join(CONFIG_FILE)) {
        Ok(config) => config,
        Err(_) => {
            lr(&reason());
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
            CYCLE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let number = CYCLE.load(std::sync::atomic::Ordering::SeqCst);
            ly(&format!("Starting automation cycle number {}", number));
            accounts::run_once(&data, &proxy, &state, &apikey).await;
            let seconds = config.settings.sleep_seconds;
            crate::support::log::format::countdown(seconds, "Next cycle starts in").await;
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
