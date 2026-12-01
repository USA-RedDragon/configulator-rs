use std::collections::HashMap;

use configulator::{
    serde_loader, CLIFlagOptions, Configulator, ConfigulatorError, EnvironmentVariableOptions,
    FileOptions,
};
use docs_examples::start_config::StartConfig;
use docs_examples::start_required::StartRequired;

fn file<C: configulator::HasShadow>(path: &str, explicit: bool) -> FileOptions<C>
where
    C::Shadow: serde::de::DeserializeOwned,
{
    let loader = serde_loader(|s| serde_yaml_ng::from_str(s));
    if explicit {
        FileOptions {
            explicit: Some(path.into()),
            ..FileOptions::new(loader)
        }
    } else {
        FileOptions {
            paths: vec![path.into()],
            ..FileOptions::new(loader)
        }
    }
}

fn main() {
    let case = std::env::args().nth(1).unwrap_or_default();
    let env: HashMap<String, String> = match case.as_str() {
        "env" | "flag" | "report" => {
            HashMap::from([("MYAPP_LOG_LEVEL".to_string(), "warn".to_string())])
        }
        _ => HashMap::new(),
    };
    let args: Vec<String> = match case.as_str() {
        "flag" | "report" => vec!["--log-level".into(), "error".into()],
        "help" => vec!["--help".into()],
        _ => vec![],
    };

    if case == "required" {
        let result = Configulator::<StartRequired>::new()
            .with_environment_variables(EnvironmentVariableOptions {
                prefix: "MYAPP_".into(),
                separator: "_".into(),
            })
            .with_env_vars(env)
            .load_with_report();
        match result {
            Ok((config, _)) => print!("{}", config.print_config()),
            Err(e) => println!("error: {e}"),
        }
        return;
    }

    // docgen:region load
    let result = Configulator::<StartConfig>::new()
        .with_file(match case.as_str() {
            "defaults" => file("docs-examples/missing.yaml", false),
            "missing" => file("docs-examples/missing.yaml", true),
            _ => file("docs-examples/first-config.yaml", false),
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
        .load_with_report();
    // docgen:end

    // docgen:region handle
    let (config, report) = match result {
        Ok(loaded) => loaded,
        Err(ConfigulatorError::CLIError(e)) => e.exit(),
        Err(e) => {
            println!("error: {e}");
            return;
        }
    };
    // docgen:end
    // docgen:region print
    print!("{}", config.print_config());
    // docgen:end
    if case == "report" {
        // docgen:region origin
        for path in report.paths() {
            if let Some(origin) = report.origin(path) {
                println!("{path}: {} ({})", origin.layer, origin.detail);
            }
        }
        // docgen:end
    }
}
