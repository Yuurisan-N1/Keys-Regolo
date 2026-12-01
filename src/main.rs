mod cli;
mod identity;
mod vault;

mod challenge;
mod claim;
mod enroll;
mod ledger;
mod net;
mod support;

#[tokio::main]
async fn main() {
    cli::dispatch::run().await;
}
