use std::path::Path;

use cleanerd::searcher::get_files;

#[test]
fn vel_test() {
    get_files(Path::new("."), false);
}
