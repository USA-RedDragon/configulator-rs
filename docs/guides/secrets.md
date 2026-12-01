## Rust

### Mark the fields

Add `secret` to the field attribute. The config has a database password, an API key with a development default, a numeric PIN, and a list of nodes that each hold a token:

<!-- docgen:code file=docs-examples/src/secrets_app.rs symbol=SecretsApp -->
```rust
#[derive(Config, Debug)]
pub struct SecretsApp {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(name = "db", nested)]
    pub db: SecretsDb,

    #[configulator(name = "api", nested)]
    pub api: SecretsApi,

    #[configulator(name = "nodes", nested)]
    pub nodes: Vec<SecretsNode>,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/secrets_app.rs symbol=SecretsDb -->
```rust
#[derive(Config, Debug)]
pub struct SecretsDb {
    #[configulator(
        name = "host",
        default = "db.example.com",
        description = "database host"
    )]
    pub host: String,

    #[configulator(name = "password", secret, description = "database password")]
    pub password: String,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/secrets_app.rs symbol=SecretsApi -->
```rust
#[derive(Config, Debug)]
pub struct SecretsApi {
    #[configulator(
        name = "key",
        secret,
        default = "dev-only-key",
        description = "API key"
    )]
    pub key: String,

    #[configulator(name = "pin", secret, description = "four digit PIN")]
    pub pin: u16,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/secrets_app.rs symbol=SecretsNode -->
```rust
#[derive(Config, Debug)]
pub struct SecretsNode {
    #[configulator(name = "name", description = "node name")]
    pub name: String,

    #[configulator(name = "token", secret, description = "node token")]
    pub token: String,
}
```
<!-- /docgen:code -->

The nodes come from a config file. The password and the PIN come from the environment:

<!-- docgen:code file=docs-examples/data/secrets-nodes.yaml -->
```yaml
nodes:
  - name: east
    token: tok_east_1
  - name: west
    token: tok_west_2
```
<!-- /docgen:code -->

### Print the config

`print_config()` returns one `path = value` line per leaf. The program loads the config, prints it, and then uses the key in code, which it shows by printing its length:

<!-- docgen:code file=docs-examples/examples/secrets-guide.rs region=run -->
```rust
let loaded = Configulator::<SecretsApp>::new()
    .with_cli_command(clap::Command::new("myapp"))
    .with_file(FileOptions {
        explicit: Some("docs-examples/data/secrets-nodes.yaml".into()),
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
    .with_cli_args(args)
    .load_without_validation();
match loaded {
    Ok(cfg) => {
        print!("{}", cfg.print_config());
        println!("key length: {}", cfg.api.key.len());
    }
    Err(ConfigulatorError::CLIError(e)) => print!("{e}"),
    Err(e) => println!("{e}"),
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=secrets-guide -->
```text
log-level = info
db.host = db.example.com
db.password = (redacted)
api.key = (redacted)
api.pin = (redacted)
nodes = (redacted)
key length: 12
```
<!-- /docgen:output -->

Every secret prints as `(redacted)`, whatever layer set it. A `Vec` or a map of structs prints as one `(redacted)` line when any field in its elements is a secret, so `nodes` shows no names. The default of `api.key` is in use, and `key length` shows that the field holds the real value.

### Flag help leaves out the default

`--api.key` has a default, and the help does not print it. The non-secret flags print theirs:

<!-- docgen:output crate=docs-examples example=secrets-guide args="help" -->
```text
Usage: myapp [OPTIONS]

Options:
  -c, --config <config>            config file
      --log-level <log-level>      log level [default: info]
      --db.host <db.host>          database host [default: db.example.com]
      --db.password <db.password>  database password
      --api.key <api.key>          API key
      --api.pin <api.pin>          four digit PIN
  -h, --help                       Print help
```
<!-- /docgen:output -->

### Generated documentation

`configulator --markdown` marks the field as secret and leaves the default column empty, although `api.key` has one. A collection of structs has no env var or flag, so its env and flag cells hold a dash:

<!-- docgen:configulator crate=docs-examples type=secrets_app::SecretsApp env=MYAPP_ -->
| Key             | Type            | Default          | Environment         | Flag            | Description                |
|-----------------|-----------------|------------------|---------------------|-----------------|----------------------------|
| `log-level`     | string          | `info`           | `MYAPP_LOG_LEVEL`   | `--log-level`   | log level                  |
| `db.host`       | string          | `db.example.com` | `MYAPP_DB_HOST`     | `--db.host`     | database host              |
| `db.password`   | string          |                  | `MYAPP_DB_PASSWORD` | `--db.password` | database password (secret) |
| `api.key`       | string          |                  | `MYAPP_API_KEY`     | `--api.key`     | API key (secret)           |
| `api.pin`       | integer         |                  | `MYAPP_API_PIN`     | `--api.pin`     | four digit PIN (secret)    |
| `nodes`         | list of objects |                  | —                   | —               |                            |
| `nodes[].name`  | string          |                  | —                   | —               | node name                  |
| `nodes[].token` | string          |                  | —                   | —               | node token (secret)        |
<!-- /docgen:configulator -->

`configulator --sample` comments out each secret and writes `(secret)` in place of the value:

<!-- docgen:output crate=configulator-cli bin=configulator args="--dir docs-examples --type SecretsApp --sample" -->
```text
# Sample configuration
# log level
log-level: "info"
db:
  # database host
  host: "db.example.com"
  # database password
  # password: "(secret)"
api:
  # API key
  # key: "(secret)"
  # four digit PIN
  # pin: "(secret)"
# nodes:
#   - name: ""
#     token: "(secret)"
```
<!-- /docgen:output -->

The JSON and TOML samples leave secret fields out instead of commenting them. `api` is an empty object because both of its fields are secrets:

<!-- docgen:output crate=configulator-cli bin=configulator args="--dir docs-examples --type SecretsApp --sample --format json" -->
```text
{
  "log-level": "info",
  "db": {
    "host": "db.example.com"
  },
  "api": {},
  "nodes": []
}
```
<!-- /docgen:output -->

<!-- docgen:output crate=configulator-cli bin=configulator args="--dir docs-examples --type SecretsApp --sample --format toml" -->
```text
log-level = "info"
nodes = []

[db]
host = "db.example.com"

[api]
```
<!-- /docgen:output -->

### Rust pitfalls

**An error about a secret value.** `MYAPP_API_PIN=12x4` fails to parse. The message names the field and the variable, and the value is `(redacted)`:

<!-- docgen:output crate=docs-examples example=secrets-guide args="bad-pin" -->
```text
api.pin: cannot parse "(redacted)" from MYAPP_API_PIN: invalid value
```
<!-- /docgen:output -->

A flag gives the same error with the flag as the source:

<!-- docgen:output crate=docs-examples example=secrets-guide args="bad-flag" -->
```text
api.pin: cannot parse "(redacted)" from --api.pin: invalid value
```
<!-- /docgen:output -->

In Rust the parser's own reason is also hidden. A secret always reports `invalid value`, so the message cannot say that the text was not a number. Check the source named in the message.

**Formatting the field yourself.** Code that formats `cfg.db.password`, or prints the whole struct with `{:?}`, shows the real value. `secret` changes only what the library displays. A `Debug` derive on the config struct prints every field, secrets included, so log `print_config()` and not `{:?}`.

### Related

- [Attributes](../reference/attributes.md) for `secret`, `default` and `description`.
- [Errors](../reference/errors.md) for `ParseError` and its `value` field.
- [Command line](../reference/command-line.md) for the `configulator` command.
- [Require a setting](required-settings.md) for a secret that must be present.
