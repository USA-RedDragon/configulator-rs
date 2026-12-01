use configulator::{serde_loader, Configulator, FileOptions};
use docs_examples::load_file::FileService;

fn main() {
    let mut paths: Vec<String> = std::env::args().skip(1).collect();
    let require = paths.first().is_some_and(|p| p == "--require");
    if require {
        paths.remove(0);
    }
    // docgen:region search
    let file = FileOptions {
        paths: paths.iter().map(Into::into).collect(),
        error_if_not_found: require,
        ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
    };
    let result = Configulator::<FileService>::new()
        .with_file(file)
        .load_with_report();
    // docgen:end
    match result {
        Ok((config, report)) => {
            print!("{}", config.print_config());
            match report.file() {
                Some(path) => println!("file: {path}"),
                None => println!("file: none"),
            }
        }
        Err(e) => println!("error: {e}"),
    }
}
