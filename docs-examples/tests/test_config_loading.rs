use std::collections::HashMap;

use configulator::{ConfigulatorError, Layer};
use docs_examples::test_config::{configure, ServerConfig};

fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

// docgen:region defaults
#[test]
fn defaults() {
    let config = configure(vec![]).defaults().unwrap();
    assert_eq!(config.log_level, "info");
    assert_eq!(config.http.port, 8080);
    assert_eq!(config.db.url, "");
}
// docgen:end

// docgen:region layers
#[test]
fn env_overrides_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.yaml");
    std::fs::write(&path, "log-level: debug\nhttp:\n  port: 9090\n").unwrap();

    let config = configure(vec![path])
        .with_env_vars(vars(&[
            ("MYAPP_HTTP_PORT", "9001"),
            ("MYAPP_DB_URL", "postgres://bob@db.example.com/app"),
        ]))
        .with_cli_args(vec![])
        .load()
        .unwrap();

    assert_eq!(config.log_level, "debug");
    assert_eq!(config.http.port, 9001);
}
// docgen:end

// docgen:region flags
#[test]
fn flag_overrides_env() {
    let config = configure(vec![])
        .with_env_vars(vars(&[("MYAPP_HTTP_PORT", "9001"), ("MYAPP_DB_URL", "x")]))
        .with_cli_args(args(&["-p", "7000"]))
        .load()
        .unwrap();
    assert_eq!(config.http.port, 7000);
}
// docgen:end

// docgen:region origins
#[test]
fn report_names_the_origin_of_each_value() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.yaml");
    std::fs::write(&path, "log-level: warn\n").unwrap();

    let (_, report) = configure(vec![path.clone()])
        .with_env_vars(vars(&[("MYAPP_DB_URL", "x"), ("MYAPP_HTTP_PORT", "9001")]))
        .with_cli_args(args(&["--http.host", "example.com"]))
        .load_with_report()
        .unwrap();

    assert_eq!(report.origin("http.port").unwrap().layer, Layer::Env);
    assert_eq!(
        report.origin("http.port").unwrap().detail,
        "MYAPP_HTTP_PORT"
    );
    assert_eq!(report.origin("http.host").unwrap().layer, Layer::Cli);
    assert_eq!(report.origin("log-level").unwrap().layer, Layer::File);
    assert_eq!(report.origin("db.url").unwrap().layer, Layer::Env);
    assert_eq!(report.file(), Some(path.to_str().unwrap()));
}
// docgen:end

// docgen:region errors
#[test]
fn required_is_a_typed_error() {
    let err = configure(vec![])
        .with_env_vars(vars(&[]))
        .with_cli_args(vec![])
        .load()
        .unwrap_err();
    assert!(matches!(err, ConfigulatorError::Required { ref path } if path == "db.url"));
}

#[test]
fn bad_port_is_a_parse_error() {
    let err = configure(vec![])
        .with_env_vars(vars(&[("MYAPP_HTTP_PORT", "http"), ("MYAPP_DB_URL", "x")]))
        .with_cli_args(vec![])
        .load()
        .unwrap_err();
    match err {
        ConfigulatorError::ParseError {
            path,
            source,
            value,
            ..
        } => {
            assert_eq!(path, "http.port");
            assert_eq!(source, "MYAPP_HTTP_PORT");
            assert_eq!(value, "http");
        }
        other => panic!("want a ParseError, got {other}"),
    }
}

#[test]
fn validation_error_holds_the_cause() {
    let err = configure(vec![])
        .with_env_vars(vars(&[("MYAPP_LOG_LEVEL", "loud"), ("MYAPP_DB_URL", "x")]))
        .with_cli_args(vec![])
        .load()
        .unwrap_err();
    assert!(matches!(err, ConfigulatorError::ValidationError(_)));
    assert_eq!(
        err.to_string(),
        "validation error: invalid log level \"loud\""
    );
}
// docgen:end

#[test]
fn defaults_skip_the_required_check() {
    let config: ServerConfig = configure(vec![]).defaults().unwrap();
    assert_eq!(config.db.url, "");
}

// docgen:region missing-explicit
#[test]
fn explicit_file_must_exist() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("absent.yaml");
    let err = configure(vec![])
        .with_file(configulator::FileOptions {
            explicit: Some(missing),
            ..configulator::FileOptions::new(configulator::serde_loader(|s| {
                serde_yaml_ng::from_str(s)
            }))
        })
        .with_env_vars(vars(&[("MYAPP_DB_URL", "x")]))
        .with_cli_args(vec![])
        .load()
        .unwrap_err();
    assert!(matches!(err, ConfigulatorError::ExplicitFileError { .. }));
}
// docgen:end
