use std::collections::HashMap;

use configulator::{
    serde_loader, CLIFlagOptions, Configulator, EnvironmentVariableOptions, FileOptions,
};
use docs_examples::subcommands::ToolConfig;

fn main() {
    // docgen:region load
    let (config, report) = Configulator::<ToolConfig>::new()
        .with_file(FileOptions {
            explicit: Some("docs-examples/data/tool.yaml".into()),
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "_".into(),
        })
        .with_env_vars(HashMap::from([(
            "MYAPP_DB_URL".to_string(),
            "sqlite://env.db".to_string(),
        )]))
        .with_cli_flags(CLIFlagOptions {
            separator: ".".into(),
        })
        .with_cli_args(vec!["--port".into(), "9001".into()])
        .load_with_report()
        .expect("the config loads");
    // docgen:end
    println!("config file: {}", report.file().unwrap_or("none"));
    for path in report.paths() {
        if let Some(origin) = report.origin(path) {
            println!(
                "{path} = {} ({}: {})",
                value(&config, path),
                origin.layer,
                origin.detail
            );
        }
    }
}

fn value(config: &ToolConfig, path: &str) -> String {
    match path {
        "port" => config.port.to_string(),
        "db.url" => config.db.url.clone(),
        other => other.to_string(),
    }
}
