use std::process::ExitCode;

use cleanerd::database;

#[tokio::main]
async fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    match database::init() {
        Ok(database_path) => log::info!(
            "Susccesfully connected to database -> {}",
            database_path.to_string_lossy()
        ),
        Err(error) => {
            log::error!("Database init error -> {error}");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
