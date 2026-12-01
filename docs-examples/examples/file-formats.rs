use configulator::{serde_loader, Configulator, FileOptions};
use docs_examples::file_formats::CommentedJson;
use docs_examples::first_config::AppConfig;

fn main() {
    // docgen:region loaders
    let yaml = FileOptions::<AppConfig> {
        explicit: Some("docs-examples/data/app.yaml".into()),
        ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
    };
    let toml = FileOptions::<AppConfig> {
        explicit: Some("docs-examples/data/app.toml".into()),
        ..FileOptions::new(serde_loader(|s| toml::from_str(s)))
    };
    let json = FileOptions::<AppConfig> {
        explicit: Some("docs-examples/data/app.json".into()),
        ..FileOptions::new(serde_loader(|s| serde_json::from_str(s)))
    };
    let commented = FileOptions::<AppConfig> {
        explicit: Some("docs-examples/data/app-commented.json".into()),
        ..FileOptions::new(Box::new(CommentedJson))
    };
    // docgen:end
    for (format, options) in [
        ("yaml", yaml),
        ("toml", toml),
        ("json", json),
        ("commented json", commented),
    ] {
        let config = Configulator::<AppConfig>::new()
            .with_file(options)
            .load_without_validation()
            .expect("the file loads");
        println!(
            "{format}: {} {}:{}",
            config.log_level, config.http.host, config.http.port
        );
    }
}
