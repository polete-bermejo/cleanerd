use rusqlite::Connection;

use crate::database::{
    dao::CleanerdFileEntryDao,
    model::{FileEntry, StoredFileEntry},
};

pub struct Service {
    dao: CleanerdFileEntryDao,
}

impl Service {
    pub fn new(conn: Connection) -> Self {
        Self {
            dao: CleanerdFileEntryDao::new(conn),
        }
    }

    pub fn insert(&mut self, file: FileEntry) -> anyhow::Result<usize> {
        Ok(self.dao.insert(&file)?)
    }

    pub fn find_all(&mut self) -> anyhow::Result<Vec<StoredFileEntry>> {
        Ok(self.dao.find_all()?)
    }
}
