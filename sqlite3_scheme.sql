CREATE TABLE IF NOT EXISTS files (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    path TEXT NOT NULL UNIQUE,
    hash BLOB,
    size INTEGER
);

## #[derive(Debug)]
## pub struct File {
##     pub id: u128,
##     pub path: String,
##     pub hash: Option<[u8; 32]>,
##     pub size: u64,
## }