use std::path::{Path, PathBuf};

use clap::Parser;
use cleanerd::{
    database::{self, service::Service},
    searcher::get_files,
};

#[derive(clap::Parser)]
struct CliArguments {
    #[command(subcommand)]
    commands: Commands,
}

#[derive(clap::Subcommand)]
enum Commands {
    Scan {
        path_to_scan: PathBuf,
        #[arg(long)]
        get_hidden: bool,
    },
    Obtain,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let args = CliArguments::parse();

    match args.commands {
        Commands::Scan {
            path_to_scan,
            get_hidden,
        } => {
            scan_path(path_to_scan, get_hidden).await?;
        }
        Commands::Obtain => obtain().await?,
    }

    Ok(())
}

async fn obtain() -> anyhow::Result<()> {
    let mut service = Service::new(database::init()?);
    let files = service.find_all()?;
    let files: Vec<&std::ffi::OsStr> = files.iter().map(|i| i.file.path.as_os_str()).collect();

    println!("Obtained files:");
    println!("{:?}", files);

    Ok(())
}

async fn scan_path(path: PathBuf, get_hidden: bool) -> anyhow::Result<()> {
    // Should erase from database all rows that derives from this path

    let connection_task = tokio::task::spawn_blocking(database::init);
    let files = get_files(Path::new(&path), get_hidden);
    log::info!("Files gotten");

    let mut service = Service::new(connection_task.await??);

    let _insertion_task = tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        for i in files {
            service.insert(i)?;
        }
        Ok(())
    });

    Ok(())
}
