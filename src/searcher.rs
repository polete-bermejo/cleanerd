use std::path::Path;

use rayon::iter::{ParallelBridge, ParallelIterator};

use crate::database::model::FileEntry;

pub fn get_files(folder: &Path, show_hidden: bool) -> Vec<FileEntry> {
    if !show_hidden && is_hidden(folder) {
        return vec![];
    }

    let Ok(entries) = folder.read_dir() else {
        return vec![FileEntry::from(folder.to_path_buf())];
    };

    entries
        .par_bridge()
        .flatten()
        .map(|i| get_files(&i.path(), show_hidden))
        .flatten()
        .collect()
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with('.'))
}
