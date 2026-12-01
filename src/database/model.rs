use std::{os::unix::fs::MetadataExt, path::PathBuf};

#[derive(Debug)]
pub struct StoredFileEntry {
    pub id: i64,
    pub file: FileEntry,
}

#[derive(Debug)]
pub struct FileEntry {
    pub path: PathBuf,
    pub hash: Option<[u8; 32]>,
    pub size: i64,
}

impl From<PathBuf> for FileEntry {
    fn from(value: PathBuf) -> Self {
        let path = value;
        let size = path
            .metadata()
            .map(|i| i.size().try_into().unwrap_or_default())
            .unwrap_or_default();

        FileEntry {
            path,
            hash: None,
            size,
        }
    }
}

/*
* CREATE TABLE IF NOT EXISTS files (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    path BLOB NOT NULL UNIQUE,
    hash BLOB,
    size INTEGER NOT NULL
  );
*/
