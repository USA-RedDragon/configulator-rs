use std::collections::HashMap;

use clap::Command;
use configulator::{CLIFlagOptions, Configulator, EnvironmentVariableOptions};
use docs_examples::naming::{Names, ReservedH, ReservedV};

fn flags() -> CLIFlagOptions {
    CLIFlagOptions {
        separator: ".".into(),
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("help-shorthand") => println!(
            "{}",
            Configulator::<ReservedH>::new()
                .with_cli_flags(flags())
                .with_cli_args(vec![])
                .load_without_validation()
                .unwrap_err()
        ),
        Some("version-shorthand") => println!(
            "{}",
            Configulator::<ReservedV>::new()
                .with_cli_command(Command::new("app").version("1.0.0"))
                .with_cli_flags(flags())
                .with_cli_args(vec![])
                .load_without_validation()
                .unwrap_err()
        ),
        _ => {
            // docgen:region load
            let (_, report) = Configulator::<Names>::new()
                .with_environment_variables(EnvironmentVariableOptions {
                    prefix: "MYAPP_".into(),
                    separator: "_".into(),
                })
                .with_env_vars(HashMap::from([
                    ("MYAPP_MAX_CONNS".to_string(), "20".to_string()),
                    (
                        "MYAPP_CACHE_SERVER_ADDR".to_string(),
                        "cache.example.com:6379".to_string(),
                    ),
                ]))
                .with_cli_flags(flags())
                .with_cli_args(vec!["-p".into(), "9000".into()])
                .load_with_report()
                .expect("the config loads");
            // docgen:end
            for path in report.paths() {
                let origin = report.origin(path).expect("a recorded path has an origin");
                println!("{path}: {}", origin.detail);
            }
        }
    }
}
