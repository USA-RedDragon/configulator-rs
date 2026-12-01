use std::collections::HashMap;

use configulator::{
    serde_loader, CLIFlagOptions, Configulator, ConfigulatorError, EnvironmentVariableOptions,
    FileOptions,
};
use docs_examples::required_app::RequiredApp;

fn main() {
    let scenario = std::env::args().nth(1).unwrap_or_default();
    let mut env: HashMap<String, String> = HashMap::new();
    let mut args: Vec<String> = Vec::new();
    let mut file = "docs-examples/data/required-region.yaml";
    let mut validate = true;
    match scenario.as_str() {
        "db-set" => {
            env.insert(
                "MYAPP_DB_URL".into(),
                "postgres://db.example.com/app".into(),
            );
        }
        "cache-ttl" => {
            env.insert("MYAPP_DB_URL".into(), "x".into());
            args.push("--cache.ttl=1m".into());
        }
        "cache-full" => {
            env.insert("MYAPP_DB_URL".into(), "x".into());
            env.insert("MYAPP_CACHE_ADDR".into(), "cache.example.com:6379".into());
            args.push("--cache.ttl=1m".into());
        }
        "empty" => {
            env.insert("MYAPP_DB_URL".into(), "x".into());
            env.insert("MYAPP_REGION".into(), String::new());
        }
        "servers" => {
            env.insert("MYAPP_DB_URL".into(), "x".into());
            file = "docs-examples/data/required-servers.yaml";
        }
        "no-validation" => {
            validate = false;
        }
        _ => {}
    }
    // docgen:region run
    let loader = Configulator::<RequiredApp>::new()
        .with_file(FileOptions {
            explicit: Some(file.into()),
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
        .with_cli_args(args);
    let loaded = if validate {
        loader.load()
    } else {
        loader.load_without_validation()
    };
    match loaded {
        Ok(cfg) => print!("{}", cfg.print_config()),
        Err(e) => {
            if let ConfigulatorError::Required { path } = &e {
                println!("missing setting: {path}");
            }
            println!("{e}");
        }
    }
    // docgen:end
}
