use configulator::{serde_loader, CLIFlagOptions, Configulator, ConfigulatorError, FileOptions};
use docs_examples::load_file::FileService;

fn main() {
    // docgen:region load
    let mut file = FileOptions {
        paths: vec!["config.yaml".into(), "docs-examples/data/app.yaml".into()],
        ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
    };
    if let Ok(path) = std::env::var("MYAPP_CONFIG") {
        file.explicit = Some(path.into());
    }
    let result = Configulator::<FileService>::new()
        .with_file(file)
        .with_cli_flags(CLIFlagOptions {
            separator: ".".into(),
        })
        .load_with_report();
    // docgen:end
    match result {
        Ok((config, report)) => {
            print!("{}", config.print_config());
            println!("file: {}", report.file().unwrap_or("none"));
        }
        Err(ConfigulatorError::CLIError(e)) => e.exit(),
        Err(e) => println!("error: {e}"),
    }
}
