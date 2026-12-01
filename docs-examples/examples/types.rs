use configulator::{serde_loader, Configulator, FileOptions};
use docs_examples::types::Everything;

fn main() {
    let config = Configulator::<Everything>::new()
        .with_file(FileOptions {
            explicit: Some("docs-examples/data/everything.yaml".into()),
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .load_without_validation()
        .expect("the example config loads");
    print!("{}", config.print_config());
}
