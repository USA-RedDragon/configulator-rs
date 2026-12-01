use std::collections::HashMap;

use configulator::{
    serde_loader, CLIFlagOptions, Configulator, ConfigulatorError, EnvironmentVariableOptions,
    FileOptions,
};
use docs_examples::secrets_app::SecretsApp;

fn main() {
    let scenario = std::env::args().nth(1).unwrap_or_default();
    let mut env = HashMap::from([
        ("MYAPP_DB_PASSWORD".to_string(), "hunter2".to_string()),
        ("MYAPP_API_PIN".to_string(), "1234".to_string()),
    ]);
    let mut args: Vec<String> = Vec::new();
    match scenario.as_str() {
        "bad-pin" => {
            env.insert("MYAPP_API_PIN".into(), "12x4".into());
        }
        "bad-flag" => {
            args.push("--api.pin=12x4".into());
        }
        "help" => {
            args.push("--help".into());
        }
        _ => {}
    }
    // docgen:region run
    let loaded = Configulator::<SecretsApp>::new()
        .with_cli_command(clap::Command::new("myapp"))
        .with_file(FileOptions {
            explicit: Some("docs-examples/data/secrets-nodes.yaml".into()),
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "_".into(),
        })
        .with_cli_flags(CLIFlagOptions {
            separator: ".".into(),
        })
        .with_env_vars(env)
        .with_cli_args(args)
        .load_without_validation();
    match loaded {
        Ok(cfg) => {
            print!("{}", cfg.print_config());
            println!("key length: {}", cfg.api.key.len());
        }
        Err(ConfigulatorError::CLIError(e)) => print!("{e}"),
        Err(e) => println!("{e}"),
    }
    // docgen:end
}
