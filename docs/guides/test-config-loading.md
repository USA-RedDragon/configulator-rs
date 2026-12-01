## Rust

The loader reads the real environment and the real process arguments unless a test replaces them. The `testing` feature adds `with_env_vars` and `with_cli_args` for that. There is no injection point for the file layer: a test writes a real file into a temporary directory with the `tempfile` crate and points `paths` at it. The tests on this page run in parallel and leave nothing behind.

### 1. Turn on the `testing` feature

Add the feature as a dev-dependency, next to the normal one, and add `tempfile`:

```sh
cargo add --dev configulator-rs --features testing
cargo add --dev tempfile
```

### 2. Put the loader in one function

The tests call the same function as `main`, so no test can leave a layer out. It takes the search paths, because a test has its own directory:

<!-- docgen:code file=docs-examples/src/test_config.rs region=configure -->
```rust
/// The loader of the app. Tests call it with their own file paths.
pub fn configure(paths: Vec<std::path::PathBuf>) -> Configulator<TestedConfig> {
    Configulator::<TestedConfig>::new()
        .with_file(FileOptions {
            paths,
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "_".into(),
        })
        .with_cli_flags(CLIFlagOptions {
            separator: ".".into(),
        })
}
```
<!-- /docgen:code -->

The config has a log level, a listener and a required, secret database URL, with a `Validate` impl that checks the log level:

<!-- docgen:code file=docs-examples/src/test_config.rs symbol=TestedConfig -->
```rust
#[derive(Config, Debug)]
pub struct TestedConfig {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(name = "http", nested)]
    pub http: Listener,

    #[configulator(name = "db", nested)]
    pub db: Store,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/test_config.rs symbol=Listener -->
```rust
#[derive(Config, Debug)]
pub struct Listener {
    #[configulator(name = "host", default = "localhost", description = "listen address")]
    pub host: String,

    #[configulator(
        name = "port",
        short = 'p',
        default = "8080",
        description = "listen port"
    )]
    pub port: u16,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/test_config.rs symbol=Store -->
```rust
#[derive(Config, Debug)]
pub struct Store {
    #[configulator(name = "url", required, secret, description = "database URL")]
    pub url: String,
}
```
<!-- /docgen:code -->

### 3. Test the defaults

`Configulator::defaults()` returns the config with only the defaults applied. It reads no file, no variable and no argument, and it skips the `required` check and `Validate`, so `db.url` stays empty:

<!-- docgen:code file=docs-examples/tests/test_config_loading.rs region=defaults -->
```rust
#[test]
fn defaults() {
    let config = configure(vec![]).defaults().unwrap();
    assert_eq!(config.log_level, "info");
    assert_eq!(config.http.port, 8080);
    assert_eq!(config.db.url, "");
}
```
<!-- /docgen:code -->

### 4. Test the layers

Write a file, then inject the environment and the arguments. The environment wins over the file for `http.port`, and the file supplies `log-level`. Always call `with_cli_args`, even with `vec![]`:

<!-- docgen:code file=docs-examples/tests/test_config_loading.rs region=layers -->
```rust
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
```
<!-- /docgen:code -->

A flag wins over the environment:

<!-- docgen:code file=docs-examples/tests/test_config_loading.rs region=flags -->
```rust
#[test]
fn flag_overrides_env() {
    let config = configure(vec![])
        .with_env_vars(vars(&[("MYAPP_HTTP_PORT", "9001"), ("MYAPP_DB_URL", "x")]))
        .with_cli_args(args(&["-p", "7000"]))
        .load()
        .unwrap();
    assert_eq!(config.http.port, 7000);
}
```
<!-- /docgen:code -->

### 5. Test where a value came from

`load_with_report` returns the `Report`. `origin(path)` gives the layer and a detail: the variable name, the flag, the file path or `default tag`. `report.file()` is the file that was loaded:

<!-- docgen:code file=docs-examples/tests/test_config_loading.rs region=origins -->
```rust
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
```
<!-- /docgen:code -->

### 6. Test the errors

Match the variant, then read its fields. Do not compare message text. For a validation error the cause is inside the variant:

<!-- docgen:code file=docs-examples/tests/test_config_loading.rs region=errors -->
```rust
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
```
<!-- /docgen:code -->

A file named explicitly must exist:

<!-- docgen:code file=docs-examples/tests/test_config_loading.rs region=missing-explicit -->
```rust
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
```
<!-- /docgen:code -->

### 7. Run the tests

<!-- docgen:output exec="cargo test --locked -p docs-examples --test test_config_loading -- --test-threads=1 2>&1 | grep '^test .* \.\.\. '" -->
```text
test bad_port_is_a_parse_error ... ok
test defaults ... ok
test defaults_skip_the_required_check ... ok
test env_overrides_file ... ok
test explicit_file_must_exist ... ok
test flag_overrides_env ... ok
test report_names_the_origin_of_each_value ... ok
test required_is_a_typed_error ... ok
test validation_error_holds_the_cause ... ok
```
<!-- /docgen:output -->

### Pitfalls

**Leaving out `with_cli_args`.** With `with_cli_flags` on and no `with_cli_args`, the loader parses the arguments of the process. Under `cargo test` those are the harness's own, such as `--nocapture` or a test name filter. The loader treats them as flags and returns a `CLIError`, so a test passes on one machine and fails with `cargo test -- --nocapture` on another. The same call from a program run with `--nocapture`:

<!-- docgen:code file=docs-examples/examples/troubleshoot-args.rs symbol=main -->
```rust
fn main() {
    let env = HashMap::from([("MYAPP_DB_URL".to_string(), "x".to_string())]);
    match configure(vec![]).with_env_vars(env).load() {
        Ok(config) => println!("loaded {config:?}"),
        Err(e) => println!("{e}"),
    }
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=troubleshoot-args args=--nocapture -->
```text
error: unexpected argument '--nocapture' found

Usage: troubleshoot-args [OPTIONS]

For more information, try '--help'.
```
<!-- /docgen:output -->

**Leaving out `with_env_vars`.** The loader reads the real environment, so a test depends on the machine. Pass a map, even an empty one.

**Expecting `defaults()` to check anything.** It skips `required` and `Validate`. Use `load()` when a test needs them.

**Setting the process environment.** `std::env::set_var` changes the environment for every test thread, and is `unsafe` in the 2024 edition. Use `with_env_vars`.

### Related

- [Handle load errors](load-errors.md) lists the error variants.
- [Builder methods](../reference/builder.md)
- [Migrate from clap, figment or envy](migrate.md)
