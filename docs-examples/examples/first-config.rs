use configulator::{
    serde_loader, CLIFlagOptions, Configulator, ConfigulatorError, EnvironmentVariableOptions,
    FileOptions,
};
use docs_examples::first_config::AppConfig;

fn main() {
    // docgen:region load
    let result = Configulator::<AppConfig>::new()
        .with_file(FileOptions {
            paths: vec!["config.yaml".into()],
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "_".into(),
        })
        .with_cli_flags(CLIFlagOptions {
            separator: ".".into(),
        })
        .load_without_validation();
    // docgen:end
    let config = match result {
        Ok(config) => config,
        Err(ConfigulatorError::CLIError(e)) => e.exit(),
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };
    print!("{}", config.print_config());
}
