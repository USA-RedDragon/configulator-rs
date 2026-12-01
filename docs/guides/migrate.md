## Rust

### 1. The loader before, with clap

A clap program with `#[derive(Parser)]` reads each setting from a flag, then from its `env = "..."` variable, then from the default. It has no config file layer, and its variable names follow one pattern: the prefix `MYAPP_`, with `__` between nested levels:

<!-- docgen:code file=docs-examples/src/migrate.rs region=clap-before -->
```rust
pub mod clap_before {
    use clap::{ArgAction, Parser};

    #[derive(Parser, Debug)]
    pub struct Args {
        #[arg(long, env = "MYAPP_LOG_LEVEL", default_value = "info")]
        pub log_level: String,

        #[arg(
            long = "http-host",
            env = "MYAPP_HTTP__HOST",
            default_value = "localhost"
        )]
        pub http_host: String,

        #[arg(long = "http-port", env = "MYAPP_HTTP__PORT", default_value_t = 8080)]
        pub http_port: u16,

        #[arg(long, env = "MYAPP_WORKERS", default_value_t = 4)]
        pub workers: u32,

        #[arg(long, env = "MYAPP_METRICS", action = ArgAction::Set, default_value_t = true)]
        pub metrics: bool,

        #[arg(long = "database-url", env = "MYAPP_DATABASE_URL", default_value = "")]
        pub dsn: String,
    }
}
```
<!-- /docgen:code -->

### 2. The loader before, with figment

A figment or envy-style loader merges serialized defaults, a YAML file and the environment into a struct that derives `Deserialize`. The prefix is `MYAPP_` and `__` splits nested levels, and two variables are renamed by hand:

<!-- docgen:code file=docs-examples/src/migrate.rs region=figment-before -->
```rust
pub mod figment_before {
    use figment::providers::{Env, Format, Serialized, Yaml};
    use figment::Figment;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Debug)]
    pub struct Settings {
        #[serde(rename = "log-level")]
        pub log_level: String,
        pub http: Endpoint,
        pub workers: u32,
        pub metrics: bool,
        pub dsn: String,
    }

    #[derive(Serialize, Deserialize, Debug)]
    pub struct Endpoint {
        pub host: String,
        pub port: u16,
    }

    impl Default for Settings {
        fn default() -> Self {
            Settings {
                log_level: "info".into(),
                http: Endpoint {
                    host: "localhost".into(),
                    port: 8080,
                },
                workers: 4,
                metrics: true,
                dsn: String::new(),
            }
        }
    }

    pub fn load(path: &str) -> Result<Settings, Box<figment::Error>> {
        Figment::from(Serialized::defaults(Settings::default()))
            .merge(Yaml::file(path))
            .merge(
                Env::prefixed("MYAPP_")
                    .map(|key| match key.as_str() {
                        "database_url" => "dsn".into(),
                        "log_level" => "log-level".into(),
                        _ => key.into(),
                    })
                    .split("__"),
            )
            .extract()
            .map_err(Box::new)
    }
}
```
<!-- /docgen:code -->

### 3. The loader after

The struct declares the same keys. Each default moves from `default_value`, `Default` or a `.merge` call to a `default` attribute, and each description moves to `description`. A variable that does not follow the pattern gets `env = "..."`. A flag that does not follow the pattern gets `flag = "..."`:

<!-- docgen:code file=docs-examples/src/migrate.rs symbol=Settings -->
```rust
#[derive(Config, Debug)]
pub struct Settings {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(name = "http", nested)]
    pub http: Endpoint,

    #[configulator(name = "workers", default = "4", description = "worker count")]
    pub workers: u32,

    #[configulator(name = "metrics", default = "true", description = "serve metrics")]
    pub metrics: bool,

    #[configulator(
        name = "dsn",
        env = "DATABASE_URL",
        flag = "database-url",
        secret,
        description = "database URL"
    )]
    pub dsn: String,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/migrate.rs symbol=Endpoint -->
```rust
#[derive(Config, Debug)]
pub struct Endpoint {
    #[configulator(name = "host", default = "localhost", description = "listen address")]
    pub host: String,

    #[configulator(name = "port", default = "8080", description = "listen port")]
    pub port: u16,
}
```
<!-- /docgen:code -->

The loader sets the prefix and the separator to what the old code produced, and the flag separator to `-` so that `--http-port` keeps working:

<!-- docgen:code file=docs-examples/src/migrate.rs region=after -->
```rust
/// The old environment names and flag names, kept as they were.
pub fn configure(config_path: Option<String>) -> Configulator<Settings> {
    let loader = serde_loader(|s| serde_yaml_ng::from_str(s));
    let file = match config_path {
        Some(path) => FileOptions {
            explicit: Some(path.into()),
            ..FileOptions::new(loader)
        },
        None => FileOptions {
            paths: vec!["config.yaml".into()],
            ..FileOptions::new(loader)
        },
    };
    Configulator::<Settings>::new()
        .with_file(file)
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "__".into(),
        })
        .with_cli_flags(CLIFlagOptions {
            separator: "-".into(),
        })
}

/// The path in `MYAPP_CONFIG`, when it is set and not empty.
pub fn config_path(lookup: impl Fn(&str) -> Option<String>) -> Option<String> {
    lookup("MYAPP_CONFIG").filter(|path| !path.is_empty())
}
```
<!-- /docgen:code -->

### 4. Keep the names

An environment name is the prefix as given, then each level uppercased with `-` as `_`, joined by the separator. Set `prefix` and `separator` to the old spelling instead of relying on the defaults. An empty separator means `_`, and it was `__` before 0.3.0.

`env = "NAME"` replaces one level of the name, not the whole name. The prefix is still added, so `env = "DATABASE_URL"` on the field `dsn` is `MYAPP_DATABASE_URL`. A variable that has no `MYAPP_` prefix cannot be named by an attribute. Rename it in the deployment, or read it yourself.

The table that the loader accepts, from the struct:

<!-- docgen:configulator crate=docs-examples type=migrate::Settings env=MYAPP_ envsep=__ flagsep=- -->
| Key         | Type    | Default     | Environment          | Flag             | Description           |
|-------------|---------|-------------|----------------------|------------------|-----------------------|
| `log-level` | string  | `info`      | `MYAPP_LOG_LEVEL`    | `--log-level`    | log level             |
| `http.host` | string  | `localhost` | `MYAPP_HTTP__HOST`   | `--http-host`    | listen address        |
| `http.port` | integer | `8080`      | `MYAPP_HTTP__PORT`   | `--http-port`    | listen port           |
| `workers`   | integer | `4`         | `MYAPP_WORKERS`      | `--workers`      | worker count          |
| `metrics`   | boolean | `true`      | `MYAPP_METRICS`      | `--metrics`      | serve metrics         |
| `dsn`       | string  |             | `MYAPP_DATABASE_URL` | `--database-url` | database URL (secret) |
<!-- /docgen:configulator -->

### 5. The config file path variable

There is no built-in variable for the path of the config file. The old app read `MYAPP_CONFIG`, so the new one reads it too and passes the value as `FileOptions::explicit`. An explicit file must exist, and the search paths are not tried while it is set. `config_path` ignores an empty value:

<!-- docgen:output exec="MYAPP_CONFIG=docs-examples/data/migrate.yaml cargo run -q --locked -p docs-examples --example migrate -- configulator 2>&1" -->
```text
log-level = debug
http.host = example.com
http.port = 9090
workers = 4
metrics = true
dsn = (redacted)
```
<!-- /docgen:output -->

A path that does not exist is an error:

<!-- docgen:output exec="MYAPP_CONFIG=absent.yaml cargo run -q --locked -p docs-examples --example migrate -- configulator 2>&1" -->
```text
config file absent.yaml: No such file or directory (os error 2)
```
<!-- /docgen:output -->

### 6. Same inputs, same result

The file sets `log-level`, `http.host` and `http.port`, and the environment sets the port again. The figment loader and the configulator loader give the same values:

<!-- docgen:output exec="MYAPP_HTTP__PORT=9001 cargo run -q --locked -p docs-examples --example migrate -- figment docs-examples/data/migrate.yaml 2>&1" -->
```text
log-level = debug
http.host = example.com
http.port = 9001
workers = 4
metrics = true
dsn = (redacted)
```
<!-- /docgen:output -->

<!-- docgen:output exec="MYAPP_HTTP__PORT=9001 MYAPP_CONFIG=docs-examples/data/migrate.yaml cargo run -q --locked -p docs-examples --example migrate -- configulator 2>&1" -->
```text
log-level = debug
http.host = example.com
http.port = 9001
workers = 4
metrics = true
dsn = (redacted)
```
<!-- /docgen:output -->

The test sets every old variable name, loads the old file, and checks the path variable. Keep it until the old loader is gone:

<!-- docgen:code file=docs-examples/tests/test_migrate.rs region=every-old-name -->
```rust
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
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/tests/test_migrate.rs region=old-file -->
```rust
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
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/tests/test_migrate.rs region=path-variable -->
```rust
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
```
<!-- /docgen:code -->

### 7. Behavior that changes

**Explicit zeros stick.** `workers: 0` and `metrics: false` in the file are applied, whatever the default is:

<!-- docgen:code file=docs-examples/tests/test_migrate.rs region=zeros -->
```rust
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
```
<!-- /docgen:code -->

**Unknown keys are an error.** figment loads the file and ignores a key that no field has. configulator fails with the full path of the key, unless the struct has `allow_unknown_fields`. With `log-levle` in the file:

<!-- docgen:output exec="cargo run -q --locked -p docs-examples --example migrate -- figment docs-examples/data/migrate-unknown.yaml 2>&1" -->
```text
log-level = info
http.host = localhost
http.port = 8080
workers = 4
metrics = true
dsn = (redacted)
```
<!-- /docgen:output -->

<!-- docgen:output exec="cargo run -q --locked -p docs-examples --example migrate -- configulator --config docs-examples/data/migrate-unknown.yaml 2>&1" -->
```text
decoding docs-examples/data/migrate-unknown.yaml: log-levle: unknown field `log-levle`, expected one of `log-level`, `http`, `workers`, `metrics`, `dsn`
```
<!-- /docgen:output -->

**File types are strict.** A quoted number is an error. `http.port: "81"` is a string, and there is no conversion:

<!-- docgen:output exec="cargo run -q --locked -p docs-examples --example migrate -- configulator --config docs-examples/data/migrate-quoted.yaml 2>&1" -->
```text
decoding docs-examples/data/migrate-quoted.yaml: http.port: invalid type: string "81", expected an integer at line 2 column 9
```
<!-- /docgen:output -->

**Bool spellings.** The environment, flags and defaults accept `1`, `t`, `T`, `TRUE`, `true`, `True`, `0`, `f`, `F`, `FALSE`, `false` and `False`. The old clap loader accepts only `true` and `false`:

<!-- docgen:output exec="MYAPP_METRICS=0 cargo run -q --locked -p docs-examples --example migrate -- clap 2>&1 | head -2" -->
```text
error: invalid value '0' for '--metrics <METRICS>'
  [possible values: true, false]
```
<!-- /docgen:output -->

<!-- docgen:output exec="MYAPP_METRICS=0 cargo run -q --locked -p docs-examples --example migrate -- configulator 2>&1" -->
```text
log-level = info
http.host = localhost
http.port = 8080
workers = 4
metrics = false
dsn = (redacted)
```
<!-- /docgen:output -->

<!-- docgen:code file=docs-examples/tests/test_migrate.rs region=bools -->
```rust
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
```
<!-- /docgen:code -->

**`--flag=false`.** A bool flag takes a value only with `=`. `--metrics` sets true and `--metrics=false` sets false. `--metrics false` leaves `false` as the next argument, so a bool flag never swallows a subcommand. A clap field with `ArgAction::Set` took `--metrics false`, so change those calls to `--metrics=false`:

<!-- docgen:output exec="cargo run -q --locked -p docs-examples --example migrate -- configulator --metrics=false 2>&1" -->
```text
log-level = info
http.host = localhost
http.port = 8080
workers = 4
metrics = false
dsn = (redacted)
```
<!-- /docgen:output -->

**Lists replace.** A list from a higher layer replaces the list of a lower one, and an environment value splits on `,`:

<!-- docgen:code file=docs-examples/tests/test_migrate.rs region=lists -->
```rust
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
```
<!-- /docgen:code -->

**A bad number is an error.** The error names the key, the value and the variable:

<!-- docgen:output exec="MYAPP_HTTP__PORT=abc cargo run -q --locked -p docs-examples --example migrate -- configulator 2>&1" -->
```text
http.port: cannot parse "abc" from MYAPP_HTTP__PORT: invalid digit found in string
```
<!-- /docgen:output -->

### Pitfalls

**A wrong separator is silent.** A variable that matches no field is not an error. With the separator `__`, `MYAPP_HTTP_PORT` sets nothing:

<!-- docgen:code file=docs-examples/tests/test_migrate.rs region=wrong-separator -->
```rust
#[test]
fn a_wrong_separator_is_silent() {
    let config = configure(None)
        .with_env_vars(vars(&[("MYAPP_HTTP_PORT", "9001")]))
        .with_cli_args(vec![])
        .load_without_validation()
        .unwrap();
    assert_eq!(config.http.port, 8080);
}
```
<!-- /docgen:code -->

<!-- docgen:output exec="MYAPP_HTTP_PORT=9 cargo run -q --locked -p docs-examples --example migrate -- configulator 2>&1" -->
```text
log-level = info
http.host = localhost
http.port = 8080
workers = 4
metrics = true
dsn = (redacted)
```
<!-- /docgen:output -->

**The flag separator.** The separator here is `-`, so the flags are `--http-port` and the old spelling `--http.port` is an error. Set `CLIFlagOptions::separator` to what the old flags used:

<!-- docgen:output exec="cargo run -q --locked -p docs-examples --example migrate -- configulator --http.port=7 2>&1" -->
```text
error: unexpected argument '--http.port' found

  tip: a similar argument exists: '--http-port'

Usage: migrate --http-port <http-port>

For more information, try '--help'.
```
<!-- /docgen:output -->

**The prefix must be uppercase and include its trailing separator.** `prefix: "MYAPP_".into()` is correct. A lowercase prefix is `BadEnvOptions`; see [Handle load errors](load-errors.md).

### Related

- [Test code that loads config](test-config-loading.md)
- [Handle load errors](load-errors.md)
- [Derive attributes](../reference/attributes.md) covers `env` and `flag`.
- [Builder methods](../reference/builder.md)
- [Errors](../reference/errors.md)
