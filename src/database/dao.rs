use std::{
    ffi::OsString,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
};

use rusqlite::Connection;

use crate::database::model::{FileEntry, StoredFileEntry};

pub struct CleanerdFileEntryDao {
    conn: Connection,
}

impl CleanerdFileEntryDao {
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }

    pub fn insert(&mut self, row: &FileEntry) -> rusqlite::Result<usize> {
        let mut stmt = self.conn.prepare_cached(
            "INSERT INTO files (path, hash, size)
            VALUES (?1, ?2, ?3)",
        )?;
        let path = row.path.as_os_str().as_bytes();

        stmt.execute((path, row.hash, row.size))
    }

    pub fn find_all(&mut self) -> rusqlite::Result<Vec<StoredFileEntry>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, path, hash, size FROM files")?;

        let rows = stmt.query_map([], |i| {
            let id: i64 = i.get(0)?;
            let path: PathBuf = PathBuf::from(OsString::from_vec(i.get(1)?));
            let hash: Option<[u8; 32]> = i.get(2)?;
            let size: i64 = i.get(3)?;

            Ok(StoredFileEntry {
                id,
                file: FileEntry { path, hash, size },
            })
        })?;
        rows.collect()
    }
}
