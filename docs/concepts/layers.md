## Rust

### One key from each layer

This program loads five keys. The file sets `host`, `port` and `workers`, an environment variable sets `port`, a flag sets `log-level`, and the default of `tags` is left alone:

<!-- docgen:code file=docs-examples/data/layers.yaml -->
```yaml
host: example.com
port: 9000
workers: 0
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/examples/layers.rs region=load -->
```rust
let result = Configulator::<Layered>::new()
    .with_file(FileOptions {
        explicit: Some("docs-examples/data/layers.yaml".into()),
        ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
    })
    .with_environment_variables(EnvironmentVariableOptions {
        prefix: "MYAPP_".into(),
        separator: "_".into(),
    })
    .with_env_vars(HashMap::from([(
        "MYAPP_PORT".to_string(),
        port.to_string(),
    )]))
    .with_cli_flags(CLIFlagOptions {
        separator: ".".into(),
    })
    .with_cli_args(vec!["--log-level".into(), "debug".into()])
    .load_with_report();
```
<!-- /docgen:code -->

`load_with_report` returns the config and a `Report`. The report has one origin for each key: the layer that set the final value and a detail, which is the file path, the variable name, the flag or `default tag`:

<!-- docgen:output crate=docs-examples example=layers -->
```text
log-level = debug
host = example.com
port = 9001
tags = [a b]
workers = 0
host: File docs-examples/data/layers.yaml
log-level: Cli --log-level
port: Env MYAPP_PORT
tags: Default default tag
workers: File docs-examples/data/layers.yaml
```
<!-- /docgen:output -->

Read the output from the bottom layer up:

- `port` is in the file and in the environment. The environment wins, so the origin is `MYAPP_PORT`.
- `log-level` has a default and a flag. The flag wins.
- `workers: 0` in the file stays `0`. A zero is a value, not a missing key.
- `tags` is set by no layer above the defaults, so its origin is `default tag`.

The load applies the layers in this order whatever the order of the `with_` calls. A layer you do not turn on is skipped. With no `with_cli_flags`, the load never reads the program's arguments. See [Builder methods](../reference/builder.md) for each method and for the `Report` type.

### A failed load returns no config

In Rust, `load` returns `Result<C, ConfigulatorError>`. On `Err` there is no partial config to read. A layer that fails stops the load, and the error says which value failed. Here the same program gets a bad port from the environment:

<!-- docgen:output crate=docs-examples example=layers args="bad" -->
```text
error: port: cannot parse "eighty" from MYAPP_PORT: invalid digit found in string
```
<!-- /docgen:output -->

To read the defaults without loading any other layer, for example in a test, call `Configulator::defaults()`. It does not check `required` fields or run `Validate`.

### Related

- [Builder methods](../reference/builder.md) lists every method and the `Report`.
- [Errors](../reference/errors.md) lists every error a load returns.
- [Derive attributes](../reference/attributes.md) covers `default`, `required` and the rest.
