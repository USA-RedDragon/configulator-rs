use std::path::PathBuf;

use configulator::{Configulator, FileOptions};
use docs_examples::file_formats::loader_for;
use docs_examples::first_config::AppConfig;

fn main() {
    for arg in std::env::args().skip(1) {
        let path = PathBuf::from(&arg);
        // docgen:region load
        let options = FileOptions::<AppConfig> {
            explicit: Some(path.clone()),
            ..FileOptions::new(loader_for(&path))
        };
        let result = Configulator::<AppConfig>::new()
            .with_file(options)
            .load_without_validation();
        // docgen:end
        match result {
            Ok(config) => println!("{arg}: log-level = {}", config.log_level),
            Err(e) => println!("{e}"),
        }
    }
}
