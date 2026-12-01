use std::collections::HashMap;

use clap::{Arg, Command};
use configulator::{
    serde_loader, CLIFlagOptions, Configulator, ConfigulatorError, EnvironmentVariableOptions,
    FileOptions,
};
use docs_examples::conflicts::{OutOfRange, Ranged, TwoPorts, Verbose};
use docs_examples::first_config::AppConfig;
use docs_examples::required::Service;
use docs_examples::validate::Limits;

fn yaml<C: configulator::HasShadow>() -> FileOptions<C>
where
    C::Shadow: serde::de::DeserializeOwned,
{
    FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
}

fn explicit(path: &str) -> FileOptions<AppConfig> {
    FileOptions {
        explicit: Some(path.into()),
        ..yaml()
    }
}

fn env(prefix: &str) -> EnvironmentVariableOptions {
    EnvironmentVariableOptions {
        prefix: prefix.into(),
        separator: "_".into(),
    }
}

fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn flags() -> CLIFlagOptions {
    CLIFlagOptions {
        separator: ".".into(),
    }
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

fn shown<C: std::fmt::Debug>(result: Result<C, ConfigulatorError>) -> String {
    match result {
        Ok(config) => format!("loaded {config:?}"),
        Err(e) => e.to_string(),
    }
}

// docgen:region handle
fn handle(result: Result<AppConfig, ConfigulatorError>) -> String {
    match result {
        Ok(config) => format!("loaded {config:?}"),
        Err(ConfigulatorError::CLIError(e)) => {
            format!("clap kind {:?}, exit code {}", e.kind(), e.exit_code())
        }
        Err(ConfigulatorError::ParseError {
            path,
            source,
            value,
            message,
        }) => format!("path={path} source={source} value={value} message={message}"),
        Err(ConfigulatorError::Required { path }) => format!("required path={path}"),
        Err(e) => format!("other: {e}"),
    }
}
// docgen:end

// docgen:region downcast
fn describe_validation(result: Result<Ranged, ConfigulatorError>) -> String {
    match result {
        Err(ConfigulatorError::ValidationError(cause)) => {
            match cause.downcast_ref::<OutOfRange>() {
                Some(range) => format!("value={} max={}", range.value, range.max),
                None => format!("other validation error: {cause}"),
            }
        }
        Err(e) => format!("other: {e}"),
        Ok(config) => format!("loaded {config:?}"),
    }
}
// docgen:end

fn main() {
    let case = std::env::args().nth(1).unwrap_or_default();
    let message = match case.as_str() {
        "no-file-found" => shown(
            Configulator::<AppConfig>::new()
                .with_file(FileOptions {
                    paths: vec!["config.yaml".into(), "/etc/example/config.yaml".into()],
                    error_if_not_found: true,
                    ..yaml()
                })
                .load_without_validation(),
        ),
        "search-path-unreadable" => shown(
            Configulator::<AppConfig>::new()
                .with_file(FileOptions {
                    paths: vec!["docs-examples/data".into()],
                    ..yaml()
                })
                .load_without_validation(),
        ),
        "decode" => shown(
            Configulator::<AppConfig>::new()
                .with_file(explicit("docs-examples/data/wrong-type.yaml"))
                .load_without_validation(),
        ),
        "unknown-key" => shown(
            Configulator::<AppConfig>::new()
                .with_file(explicit("docs-examples/data/unknown-key.yaml"))
                .load_without_validation(),
        ),
        "explicit-file" => shown(
            Configulator::<AppConfig>::new()
                .with_file(explicit("missing.yaml"))
                .load_without_validation(),
        ),
        "parse-env" => shown(
            Configulator::<AppConfig>::new()
                .with_environment_variables(env("MYAPP_"))
                .with_env_vars(vars(&[("MYAPP_HTTP_PORT", "eighty")]))
                .load_without_validation(),
        ),
        "parse-flag" => shown(
            Configulator::<AppConfig>::new()
                .with_cli_flags(flags())
                .with_cli_args(args(&["--http.port", "eighty"]))
                .load_without_validation(),
        ),
        "bad-env-options" => shown(
            Configulator::<AppConfig>::new()
                .with_environment_variables(env("myapp_"))
                .with_env_vars(vars(&[]))
                .load_without_validation(),
        ),
        "required" => shown(
            Configulator::<Service>::new()
                .with_environment_variables(env("MYAPP_"))
                .with_env_vars(vars(&[("MYAPP_NAME", "billing")]))
                .load_without_validation(),
        ),
        "validation" => shown(
            Configulator::<Limits>::new()
                .with_environment_variables(env("MYAPP_"))
                .with_env_vars(vars(&[("MYAPP_MIN", "10")]))
                .load(),
        ),
        "unknown-flag" => shown(
            Configulator::<AppConfig>::new()
                .with_cli_flags(flags())
                .with_cli_args(args(&["--http.prot", "9000"]))
                .load_without_validation(),
        ),
        "flag-conflict" => shown(
            Configulator::<TwoPorts>::new()
                .with_cli_flags(flags())
                .with_cli_args(vec![])
                .load_without_validation(),
        ),
        "shorthand-conflict" => shown(
            Configulator::<Verbose>::new()
                .with_cli_command(Command::new("app").arg(Arg::new("version").short('v')))
                .with_cli_flags(flags())
                .with_cli_args(vec![])
                .load_without_validation(),
        ),
        "handle-parse" => handle(
            Configulator::<AppConfig>::new()
                .with_environment_variables(env("MYAPP_"))
                .with_env_vars(vars(&[("MYAPP_HTTP_PORT", "eighty")]))
                .load_without_validation(),
        ),
        "handle-help" => handle(
            Configulator::<AppConfig>::new()
                .with_cli_flags(flags())
                .with_cli_args(args(&["--help"]))
                .load_without_validation(),
        ),
        "handle-usage" => handle(
            Configulator::<AppConfig>::new()
                .with_cli_flags(flags())
                .with_cli_args(args(&["--http.prot", "9000"]))
                .load_without_validation(),
        ),
        "downcast" => describe_validation(
            Configulator::<Ranged>::new()
                .with_environment_variables(env("MYAPP_"))
                .with_env_vars(vars(&[("MYAPP_WORKERS", "100")]))
                .load(),
        ),
        other => {
            eprintln!("unknown case {other:?}");
            std::process::exit(2);
        }
    };
    println!("{message}");
}
