use std::collections::HashMap;

use configulator::ConfigulatorError;
use docs_examples::migrate::{config_path, configure, Labels};

fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn data(name: &str) -> String {
    format!("{}/data/{name}", env!("CARGO_MANIFEST_DIR"))
}

// docgen:region every-old-name
#[test]
fn every_old_env_name_still_works() {
    let old_names = vars(&[
        ("MYAPP_LOG_LEVEL", "warn"),
        ("MYAPP_HTTP__HOST", "example.com"),
        ("MYAPP_HTTP__PORT", "9001"),
        ("MYAPP_WORKERS", "2"),
        ("MYAPP_METRICS", "0"),
        ("MYAPP_DATABASE_URL", "postgres://bob@db.example.com/app"),
    ]);
    let config = configure(None)
        .with_env_vars(old_names)
        .with_cli_args(vec![])
        .load_without_validation()
        .unwrap();

    assert_eq!(config.log_level, "warn");
    assert_eq!(config.http.host, "example.com");
    assert_eq!(config.http.port, 9001);
    assert_eq!(config.workers, 2);
    assert!(!config.metrics);
    assert_eq!(config.dsn, "postgres://bob@db.example.com/app");
}
// docgen:end

// docgen:region old-file
#[test]
fn the_old_config_file_still_loads() {
    let config = configure(Some(data("migrate.yaml")))
        .with_env_vars(vars(&[]))
        .with_cli_args(vec![])
        .load_without_validation()
        .unwrap();
    assert_eq!(config.log_level, "debug");
    assert_eq!(config.http.host, "example.com");
    assert_eq!(config.http.port, 9090);
}
// docgen:end

// docgen:region path-variable
#[test]
fn the_path_variable_picks_the_file() {
    let env = vars(&[("MYAPP_CONFIG", &data("migrate.yaml"))]);
    let path = config_path(|name| env.get(name).cloned());
    let config = configure(path)
        .with_env_vars(env)
        .with_cli_args(vec![])
        .load_without_validation()
        .unwrap();
    assert_eq!(config.http.port, 9090);
}

#[test]
fn a_missing_file_named_by_the_variable_fails() {
    let env = vars(&[("MYAPP_CONFIG", "absent.yaml")]);
    let path = config_path(|name| env.get(name).cloned());
    let err = configure(path)
        .with_env_vars(env)
        .with_cli_args(vec![])
        .load_without_validation()
        .unwrap_err();
    assert!(matches!(err, ConfigulatorError::ExplicitFileError { .. }));
}
// docgen:end

// docgen:region zeros
#[test]
fn explicit_zeros_stick() {
    let config = configure(Some(data("migrate-zero.yaml")))
        .with_env_vars(vars(&[]))
        .with_cli_args(vec![])
        .load_without_validation()
        .unwrap();
    assert_eq!(config.workers, 0);
    assert!(!config.metrics);
}
// docgen:end

#[test]
fn unknown_keys_and_quoted_numbers_fail() {
    for file in ["migrate-unknown.yaml", "migrate-quoted.yaml"] {
        let err = configure(Some(data(file)))
            .with_env_vars(vars(&[]))
            .with_cli_args(vec![])
            .load_without_validation()
            .unwrap_err();
        assert!(
            matches!(err, ConfigulatorError::DecodeError { .. }),
            "{file}"
        );
    }
}

// docgen:region bools
#[test]
fn bool_spellings_and_flag_values() {
    for (text, want) in [
        ("1", true),
        ("t", true),
        ("TRUE", true),
        ("0", false),
        ("False", false),
    ] {
        let config = configure(None)
            .with_env_vars(vars(&[("MYAPP_METRICS", text)]))
            .with_cli_args(vec![])
            .load_without_validation()
            .unwrap();
        assert_eq!(config.metrics, want, "{text}");
    }
    let config = configure(None)
        .with_env_vars(vars(&[]))
        .with_cli_args(vec!["--metrics=false".into()])
        .load_without_validation()
        .unwrap();
    assert!(!config.metrics);
}
// docgen:end

// docgen:region lists
#[test]
fn a_list_from_a_higher_layer_replaces_the_lower_one() {
    let config = configulator::Configulator::<Labels>::new()
        .with_environment_variables(configulator::EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "__".into(),
        })
        .with_env_vars(vars(&[("MYAPP_TAGS", "a,b")]))
        .load_without_validation()
        .unwrap();
    assert_eq!(config.tags, ["a", "b"]);
}
// docgen:end

// docgen:region wrong-separator
#[test]
fn a_wrong_separator_is_silent() {
    let config = configure(None)
        .with_env_vars(vars(&[("MYAPP_HTTP_PORT", "9001")]))
        .with_cli_args(vec![])
        .load_without_validation()
        .unwrap();
    assert_eq!(config.http.port, 8080);
}
// docgen:end
