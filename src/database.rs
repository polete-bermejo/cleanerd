use anyhow::{Result, anyhow};
use rusqlite::Connection;
use thiserror::Error;

pub mod entities;

const DATABASE_FILE: &str = "cleanerd.db";

pub fn init() -> Result<Connection> {
    let Some(config_folder) = dirs::data_dir().map(|i| i.join(env!("CARGO_CRATE_NAME"))) else {
        return Err(anyhow!(DatabaseError::ConfigPath));
    };
    std::fs::create_dir_all(&config_folder)?;
    let database_path = config_folder.join(DATABASE_FILE);
    let conn = Connection::open(&database_path)?;
    let query = "CREATE TABLE IF NOT EXISTS files (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        path TEXT NOT NULL UNIQUE,
        hash BLOB,
        size INTEGER
    );";
    conn.execute_batch(query)?;
    log::info!("Connection to database done correctly");
    Ok(conn)
}

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("Couldn't get config path")]
    ConfigPath,
}
