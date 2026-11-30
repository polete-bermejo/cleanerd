use std::{ffi::OsString, os::unix::fs::MetadataExt, path::PathBuf};

#[derive(Debug)]
pub struct StoredFileEntry {
    pub id: u64,
    pub file: FileEntry,
}

#[derive(Debug)]
pub struct FileEntry {
    pub path: OsString,
    pub hash: Option<[u8; 32]>,
    pub size: u64,
}

impl From<PathBuf> for FileEntry {
    fn from(value: PathBuf) -> Self {
        let path = value.as_os_str().to_os_string();
        let size = value.metadata().map(|i| i.size()).unwrap_or(0);

        FileEntry { path, hash: None, size }
    }
}

/*
* CREATE TABLE IF NOT EXISTS files (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    path TEXT NOT NULL UNIQUE,
    hash BLOB,
    size INTEGER
  );
*/
