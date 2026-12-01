mod claim;
mod cli;
mod enroll;
mod identity;
mod ledger;
mod net;
mod support;
mod vault;

#[tokio::main]
async fn main() {
    tokio::spawn(async {
        let _ = tokio::signal::ctrl_c().await;
        crate::support::log::format::clear_status();
        crate::support::log::lr("Script stopped by user");
        std::process::exit(0);
    });

    cli::dispatch::run().await;
}
