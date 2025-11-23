mod db;
mod docker;
mod model;
mod runner;

use anyhow::Result;
use runner::run_agent;
use tracing_subscriber::{fmt, EnvFilter, prelude::*};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    let fmt_layer = fmt::layer();
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::registry().with(filter).with(fmt_layer).init();

    tracing::info!("starting deployment-agent");

    run_agent().await
}
