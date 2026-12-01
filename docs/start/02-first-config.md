## Rust

### Declare the config

Derive `Config` on a struct. Each field has a `name`, a `default` and a `description`, and a field that holds a struct is marked `nested`. The [attribute reference](../reference/attributes.md) lists the rest.

<!-- docgen:code file=docs-examples/src/start_config.rs symbol=StartConfig -->
```rust
#[derive(Config, Debug)]
pub struct StartConfig {
    #[configulator(
        name = "log-level",
        default = "info",
        description = "log level: debug, info, warn or error"
    )]
    pub log_level: String,

    #[configulator(name = "http", nested)]
    pub http: StartHttp,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/start_config.rs symbol=StartHttp -->
```rust
#[derive(Config, Debug)]
pub struct StartHttp {
    #[configulator(
        name = "host",
        default = "localhost",
        description = "address to listen on"
    )]
    pub host: String,

    #[configulator(name = "port", default = "8080", description = "port to listen on")]
    pub port: u16,
}
```
<!-- /docgen:code -->

`load` runs `Validate` after the layers merge, so the struct needs an implementation. Return `Ok(())` when there is nothing to check:

<!-- docgen:code file=docs-examples/src/start_config.rs symbol="impl Validate for StartConfig" -->
```rust
impl Validate for StartConfig {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        match self.log_level.as_str() {
            "debug" | "info" | "warn" | "error" => Ok(()),
            other => Err(format!("invalid log level {other:?}").into()),
        }
    }
}
```
<!-- /docgen:code -->

A default is parsed when the config loads, not when the program compiles. The `port` default `8080` becomes a `u16` on each load.

The config file is plain YAML. It sets two keys and leaves the rest to the defaults:

<!-- docgen:code file=docs-examples/first-config.yaml -->
```yaml
log-level: debug
http:
  port: 9000
```
<!-- /docgen:code -->

### Build the loader and load

Turn on each layer with a `with_` method, then call a `load` method. `load_with_report` returns the config and a `Report` of where each value came from:

<!-- docgen:code file=docs-examples/examples/start-first-config.rs region=load -->
```rust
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
```
<!-- /docgen:code -->

The program takes a case name so that each run below sets its own environment variables and arguments through the `testing` feature. A real program leaves out `with_env_vars` and `with_cli_args`, and the loader reads the process environment and arguments. With `with_cli_flags` set in a test, always call `with_cli_args`, or the loader parses the test harness's own arguments.

Match the result. `CLIError` gets its own arm, and the catch-all arm is required because `ConfigulatorError` is `#[non_exhaustive]`:

<!-- docgen:code file=docs-examples/examples/start-first-config.rs region=handle -->
```rust
let (config, report) = match result {
    Ok(loaded) => loaded,
    Err(ConfigulatorError::CLIError(e)) => e.exit(),
    Err(e) => {
        println!("error: {e}");
        return;
    }
};
```
<!-- /docgen:code -->

Then use the config:

<!-- docgen:code file=docs-examples/examples/start-first-config.rs region=print -->
```rust
print!("{}", config.print_config());
```
<!-- /docgen:code -->

`print_config` prints one `path = value` line for each field, and shows a `secret` field as `(redacted)`. Log it at startup instead of writing out the fields by hand.

### Run it

With no file, no variables and no flags, every field has its default:

<!-- docgen:output crate=docs-examples example=start-first-config args="defaults" -->
```text
log-level = info
http.host = localhost
http.port = 8080
```
<!-- /docgen:output -->

A search path that does not exist is skipped. With `first-config.yaml` found, the file sets `log-level` and `http.port`:

<!-- docgen:output crate=docs-examples example=start-first-config args="file" -->
```text
log-level = debug
http.host = localhost
http.port = 9000
```
<!-- /docgen:output -->

An environment variable beats the file. `MYAPP_LOG_LEVEL=warn` replaces `debug`:

<!-- docgen:output crate=docs-examples example=start-first-config args="env" -->
```text
log-level = warn
http.host = localhost
http.port = 9000
```
<!-- /docgen:output -->

A flag beats the environment. `--log-level error` replaces `warn`:

<!-- docgen:output crate=docs-examples example=start-first-config args="flag" -->
```text
log-level = error
http.host = localhost
http.port = 9000
```
<!-- /docgen:output -->

Each layer replaces only the keys it sets. `http.port` stays `9000` from the file through all of these runs.

### Where each value came from

The `Report` names the layer and the detail of each key. The detail is `default tag`, the file path, the variable name or the flag:

<!-- docgen:code file=docs-examples/examples/start-first-config.rs region=origin -->
```rust
for path in report.paths() {
    if let Some(origin) = report.origin(path) {
        println!("{path}: {} ({})", origin.layer, origin.detail);
    }
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=start-first-config args="report" -->
```text
log-level = error
http.host = localhost
http.port = 9000
http.host: default (default tag)
http.port: file (docs-examples/first-config.yaml)
log-level: cli (--log-level)
```
<!-- /docgen:output -->

### Handle `--help` and errors

`--help` and a bad flag come back from `load` as `ConfigulatorError::CLIError`. Call `e.exit()` on it. It prints the help or the usage error and exits with the status that clap picks, which is 0 for `--help`. Without that arm, `--help` would print as an error and exit 1.

<!-- docgen:output crate=docs-examples example=start-first-config args="help" -->
```text
Usage: start-first-config [OPTIONS]

Options:
  -c, --config <config>        config file [default: docs-examples/first-config.yaml]
      --log-level <log-level>  log level: debug, info, warn or error [default: info]
      --http.host <http.host>  address to listen on [default: localhost]
      --http.port <http.port>  port to listen on [default: 8080]
  -h, --help                   Print help
```
<!-- /docgen:output -->

### Rust pitfalls

**A missing explicit config file is an error.** Search paths are skipped when they do not exist. A file named by `FileOptions::explicit`, or by `--config`, must exist:

<!-- docgen:output crate=docs-examples example=start-first-config args="missing" -->
```text
error: config file docs-examples/missing.yaml: No such file or directory (os error 2)
```
<!-- /docgen:output -->

**A required field with no value stops the load.** Every layer is checked, and the error names the key. The next run uses a struct whose `db.url` is `required`:

<!-- docgen:code file=docs-examples/src/start_required.rs symbol=StartDb -->
```rust
#[derive(Config, Debug)]
pub struct StartDb {
    #[configulator(name = "url", required, secret, description = "database URL")]
    pub url: String,
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=start-first-config args="required" -->
```text
error: db.url: required but not set by any layer
```
<!-- /docgen:output -->

**A failed load returns no config.** The result is `Result<C, ConfigulatorError>`, so the defaults and the layers that did load are not available on the error path. Handle the error or exit.

### Related pages

- [Builder methods](../reference/builder.md)
- [Errors](../reference/errors.md)
- [Derive attributes](../reference/attributes.md)
- [Generated docs](03-generated-docs.md)
