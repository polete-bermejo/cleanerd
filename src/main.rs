use std::path::PathBuf;

use clap::Parser;
use cleanerd::database::{self, service::Service};

#[derive(Debug, clap::Parser)]
struct CliArguments {
    #[arg(long)]
    paths: Option<Vec<PathBuf>>,

    #[arg(long)]
    scan: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let args = CliArguments::parse();

    let connection_task = tokio::task::spawn_blocking(database::init);

    let mut service = Service::new(connection_task.await??);

    Ok(())
}
