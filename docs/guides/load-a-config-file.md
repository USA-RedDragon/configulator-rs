## Rust

### Declare the config

The config is a struct that derives `Config`. Each field has a `name`, which is its key in the file, and a `default`:

<!-- docgen:code file=docs-examples/src/load_file.rs symbol=FileService -->
```rust
#[derive(Config, Debug)]
pub struct FileService {
    #[configulator(
        name = "log-level",
        default = "info",
        description = "log level: debug, info, warn or error"
    )]
    pub log_level: String,

    #[configulator(name = "http", nested)]
    pub http: FileHttp,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/load_file.rs symbol=FileHttp -->
```rust
#[derive(Config, Debug)]
pub struct FileHttp {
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

### Turn on the file layer

`with_file` takes a `FileOptions`. `paths` lists the search paths, and `loader` decodes the file. Build the options as a literal that spreads over `FileOptions::new(loader)`, so a field added in a later release does not break your code. `serde_loader` wraps any serde format, here YAML through `serde_yaml_ng`:

<!-- docgen:code file=docs-examples/examples/load-a-config-file.rs region=load -->
```rust
let mut file = FileOptions {
    paths: vec!["config.yaml".into(), "docs-examples/data/app.yaml".into()],
    ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
};
if let Ok(path) = std::env::var("MYAPP_CONFIG") {
    file.explicit = Some(path.into());
}
let result = Configulator::<FileService>::new()
    .with_file(file)
    .with_cli_flags(CLIFlagOptions {
        separator: ".".into(),
    })
    .load_with_report();
```
<!-- /docgen:code -->

`with_cli_flags` adds the `--config` flag and the flag for every field. Without it, no flag exists and the program's arguments are not read. See [Builder methods](../reference/builder.md) for every `FileOptions` field.

The search paths are `config.yaml` and `docs-examples/data/app.yaml`. The first one that exists wins. The program runs from the repository root, which has no `config.yaml`, so it reads the second:

<!-- docgen:code file=docs-examples/data/app.yaml -->
```yaml
log-level: warn
http:
  host: example.com
  port: 8443
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=load-a-config-file -->
```text
log-level = warn
http.host = example.com
http.port = 8443
file: docs-examples/data/app.yaml
```
<!-- /docgen:output -->

The last line comes from `report.file()`, which names the file that was read.

### A different file with `--config`

`--config` and `-c` name one file. The help shows the first search path as the default:

<!-- docgen:output crate=docs-examples example=load-a-config-file args="--help" -->
```text
Usage: load-a-config-file [OPTIONS]

Options:
  -c, --config <config>        config file [default: config.yaml]
      --log-level <log-level>  log level: debug, info, warn or error [default: info]
      --http.host <http.host>  address to listen on [default: localhost]
      --http.port <http.port>  port to listen on [default: 8080]
  -h, --help                   Print help
```
<!-- /docgen:output -->

Passing a file replaces the search. Here is an empty one:

<!-- docgen:output crate=docs-examples example=load-a-config-file args="-c docs-examples/data/empty.yaml" -->
```text
log-level = info
http.host = localhost
http.port = 8080
file: docs-examples/data/empty.yaml
```
<!-- /docgen:output -->

An empty file loads as no keys, and every value is a default. `report.file()` still names it, because a file was read. To use another flag name or shorthand, set `flag_name` or `shorthand` in `FileOptions`. Keep `-h` and `-V` out of `shorthand`, because clap uses them.

A file that is named and does not exist is an error. The search paths are not tried instead:

<!-- docgen:output crate=docs-examples example=load-a-config-file args="--config nope.yaml" -->
```text
error: config file nope.yaml: No such file or directory (os error 2)
```
<!-- /docgen:output -->

### A path from the environment

configulator-rs has no environment variable for the config file path. The program reads its own and passes it as `explicit`. The `load` region above does this with `MYAPP_CONFIG`:

<!-- docgen:output exec="MYAPP_CONFIG=docs-examples/data/service-prod.yaml cargo run -q --locked -p docs-examples --example load-a-config-file" -->
```text
log-level = error
http.host = example.com
http.port = 443
file: docs-examples/data/service-prod.yaml
```
<!-- /docgen:output -->

`explicit` must exist, like `--config`, and the search paths are not read. A `--config` flag on the command line wins over `explicit`.

### No file found

When no search path exists, the file layer adds nothing. The load succeeds on the defaults, and `report.file()` is `None`:

<!-- docgen:code file=docs-examples/examples/load-a-config-file-search.rs region=search -->
```rust
let file = FileOptions {
    paths: paths.iter().map(Into::into).collect(),
    error_if_not_found: require,
    ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
};
let result = Configulator::<FileService>::new()
    .with_file(file)
    .load_with_report();
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=load-a-config-file-search args="config.yaml /etc/myapp/config.yaml" -->
```text
log-level = info
http.host = localhost
http.port = 8080
file: none
```
<!-- /docgen:output -->

Set `error_if_not_found: true` to make this an error. The program here turns it on with `--require`:

<!-- docgen:output crate=docs-examples example=load-a-config-file-search args="--require config.yaml /etc/myapp/config.yaml" -->
```text
error: no config file found; searched [config.yaml /etc/myapp/config.yaml]
```
<!-- /docgen:output -->

`error_if_not_found` does not affect `explicit` or `--config`, which must always exist.

### Pitfalls

**A directory in the search path.** A path that exists and cannot be read is an error. Only a missing path is skipped. The error is `SearchPathUnreadable`, and the paths after it are not tried:

<!-- docgen:output crate=docs-examples example=load-a-config-file-search args="docs-examples/data docs-examples/data/app.yaml" -->
```text
error: config search path docs-examples/data: Is a directory (os error 21)
```
<!-- /docgen:output -->

**A misspelled key.** An unknown key is an error in Rust, not a quiet default. `--config` with a file that has other keys fails and names the key:

<!-- docgen:output exec="MYAPP_CONFIG=docs-examples/data/tool.yaml cargo run -q --locked -p docs-examples --example load-a-config-file" -->
```text
error: decoding docs-examples/data/tool.yaml: port: unknown field `port`, expected `log-level` or `http`
```
<!-- /docgen:output -->

**A file format the loader does not read.** One `FileLoader` decodes every path, whatever the extension. A TOML file passed to a YAML loader fails to decode. See [Use JSON, YAML or TOML files](file-formats.md) for choosing the loader from the path.

### Related

- [Builder methods](../reference/builder.md) for `FileOptions`, `serde_loader` and `Report`.
- [Errors](../reference/errors.md) for `ExplicitFileError`, `FileNotFound`, `SearchPathUnreadable` and `DecodeError`.
- [Use JSON, YAML or TOML files](file-formats.md) for the other formats.
- [Names of keys, variables and flags](../concepts/naming.md) for how a `name` becomes a key.
