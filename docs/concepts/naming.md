## Rust

### Names come from the `name` attribute

A field takes its key from `name = "..."`. Nested structs join the names of their parents. This struct has one field of each kind:

<!-- docgen:code file=docs-examples/src/naming.rs symbol=Names -->
```rust
#[derive(Config, Debug)]
pub struct Names {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(default = "10", description = "connection limit")]
    pub max_conns: u32,

    #[configulator(name = "http", nested)]
    pub http: NamesHttp,

    #[configulator(name = "cache", env = "CACHE_SERVER", flag = "cache-server", nested)]
    pub cache: NamesCache,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/naming.rs symbol=NamesHttp -->
```rust
#[derive(Config, Debug)]
pub struct NamesHttp {
    #[configulator(
        name = "listen-port",
        short = 'p',
        default = "8080",
        description = "port to listen on"
    )]
    pub listen_port: u16,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/naming.rs symbol=NamesCache -->
```rust
#[derive(Config, Debug)]
pub struct NamesCache {
    #[configulator(
        name = "addr",
        default = "localhost:6379",
        description = "cache address"
    )]
    pub addr: String,
}
```
<!-- /docgen:code -->

The table comes from the source, with the prefix `MYAPP_`:

<!-- docgen:configulator crate=docs-examples type=naming::Names env=MYAPP_ -->
| Key                | Type    | Default          | Environment               | Flag                       | Description       |
|--------------------|---------|------------------|---------------------------|----------------------------|-------------------|
| `log-level`        | string  | `info`           | `MYAPP_LOG_LEVEL`         | `--log-level`              | log level         |
| `max_conns`        | integer | `10`             | `MYAPP_MAX_CONNS`         | `--max_conns`              | connection limit  |
| `http.listen-port` | integer | `8080`           | `MYAPP_HTTP_LISTEN_PORT`  | `-p`, `--http.listen-port` | port to listen on |
| `cache.addr`       | string  | `localhost:6379` | `MYAPP_CACHE_SERVER_ADDR` | `--cache-server.addr`      | cache address     |
<!-- /docgen:configulator -->

- `log-level` and `http.listen-port` have a key, a variable and a flag built from their names. The variable is the prefix, then each level in upper case with `-` turned into `_`.
- `max_conns` has no `name`, so Rust uses the field name as written. The key is `max_conns`, with the underscore, and so is the flag. The variable is `MYAPP_MAX_CONNS`. Give every field a `name` so the key does not depend on how you spell the field.
- `env = "CACHE_SERVER"` replaces the `CACHE` level of the variable name, and `flag = "cache-server"` replaces it in the flag name. The file key stays `cache.addr`.
- `short = 'p'` adds `-p` as a shorthand for `--http.listen-port`. A shorthand is a single character.

To check the names by running the code, load with the matching environment and arguments and print the origin of each key. The origin of a key from the environment is the variable name, and the origin of a key from a flag is the long flag:

<!-- docgen:code file=docs-examples/examples/naming.rs region=load -->
```rust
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
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=naming -->
```text
cache.addr: MYAPP_CACHE_SERVER_ADDR
http.listen-port: --http.listen-port
log-level: default tag
max_conns: MYAPP_MAX_CONNS
```
<!-- /docgen:output -->

The `Report` is described in [Builder methods](../reference/builder.md). The attributes are in [Derive attributes](../reference/attributes.md).

### The prefix, the separators and the flag name

`EnvironmentVariableOptions` takes the prefix and the separator, and `CLIFlagOptions` takes the flag separator. A lowercase prefix or a separator with `-` is a `BadEnvOptions` error at load. The prefix is used as given, so write the trailing separator yourself: `MYAPP_` and not `MYAPP`. Set both options in new code, even where the default is what you want. An empty separator means `_`. See [Errors](../reference/errors.md) for the messages.

### Reserved shorthands

The config file flag is `--config` with the shorthand `-c`. Clap adds `-h` for help, and adds `-V` when the command has a version. These three are not free for fields:

- `short = 'c'` is a compile error. The error is in [Derive attributes](../reference/attributes.md). If the file layer uses another shorthand, set `FileOptions::shorthand`, and set `config_shorthand` on the struct to tell the derive.
- `short = 'h'` is a `FlagConflict` at load:

<!-- docgen:output crate=docs-examples example=naming args="help-shorthand" -->
```text
flag "host": shorthand "h" is already used by flag "help"
```
<!-- /docgen:output -->

- `short = 'V'` is a `FlagConflict` at load when the command passed to `with_cli_command` has a version:

<!-- docgen:output crate=docs-examples example=naming args="version-shorthand" -->
```text
flag "verbose": shorthand "V" is already used by flag "version"
```
<!-- /docgen:output -->

### Related

- [Derive attributes](../reference/attributes.md) lists `name`, `env`, `flag` and `short`.
- [Command line](../reference/command-line.md) covers the `configulator` command that prints the same table for any struct.
