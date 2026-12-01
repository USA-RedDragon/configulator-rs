## Rust

### 1. The config

The config has a default, a nested struct, a secret, a list of scalars, a list of structs and a map of structs:

<!-- docgen:code file=docs-examples/src/report_app.rs symbol=ReportApp -->
```rust
#[derive(Config, Debug)]
pub struct ReportApp {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(name = "http", nested)]
    pub http: ReportHttp,

    #[configulator(name = "token", secret, description = "API token")]
    pub token: String,

    #[configulator(name = "hosts", description = "allowed hosts")]
    pub hosts: Vec<String>,

    #[configulator(name = "peers", nested)]
    pub peers: Vec<ReportPeer>,

    #[configulator(name = "pools", nested)]
    pub pools: BTreeMap<String, ReportPool>,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/report_app.rs symbol=ReportPeer -->
```rust
#[derive(Config, Debug)]
pub struct ReportPeer {
    #[configulator(name = "name", description = "peer name")]
    pub name: String,

    #[configulator(name = "slots", default = "2", description = "connection slots")]
    pub slots: u32,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/report_app.rs symbol=ReportPool -->
```rust
#[derive(Config, Debug)]
pub struct ReportPool {
    #[configulator(name = "size", default = "5", description = "worker count")]
    pub size: u32,
}
```
<!-- /docgen:code -->

The file sets some fields and leaves others to defaults. One map key has a dot:

<!-- docgen:code file=docs-examples/data/report-app.yaml -->
```yaml
log-level: debug
hosts:
  - example.com
  - alice.example.com
http:
  port: 9090
peers:
  - name: bob
  - name: carol
    slots: 4
pools:
  web:
    size: 8
  "eu.west": {}
```
<!-- /docgen:code -->

### 2. Read the report

`load_with_report()` returns the config and a `Report`. `report.paths()` lists every path with an entry. `report.origin(path)` returns `Option<Origin>`, where `Origin` has a `layer` and a `detail`. `Layer` implements `Display`, and prints `default`, `file`, `env` or `cli`:

<!-- docgen:code file=docs-examples/examples/report-guide.rs region=run -->
```rust
let (_config, report) = Configulator::<ReportApp>::new()
    .with_file(FileOptions {
        explicit: Some("docs-examples/data/report-app.yaml".into()),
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
    .load_with_report()
    .expect("the config loads");
for path in report.paths() {
    if let Some(origin) = report.origin(path) {
        println!(
            "{path:<22} {:<8} {}",
            origin.layer.to_string(),
            origin.detail
        );
    }
}
if report.origin("token").is_none() {
    println!("token has no origin");
}
println!("file: {:?}", report.file());
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=report-guide -->
```text
hosts                  file     docs-examples/data/report-app.yaml
http.host              default  default tag
http.port              file     docs-examples/data/report-app.yaml
log-level              file     docs-examples/data/report-app.yaml
peers                  file     docs-examples/data/report-app.yaml
peers[0].name          file     docs-examples/data/report-app.yaml
peers[0].slots         default  element default
peers[1].name          file     docs-examples/data/report-app.yaml
peers[1].slots         file     docs-examples/data/report-app.yaml
pools                  file     docs-examples/data/report-app.yaml
pools."eu.west".size   default  element default
pools.web.size         file     docs-examples/data/report-app.yaml
token has no origin
file: Some("docs-examples/data/report-app.yaml")
```
<!-- /docgen:output -->

- `http.host` is a default, and its detail is `default tag`.
- `peers[0].slots` and `pools."eu.west".size` are defaults that filled an element the file left out. Their detail is `element default`.
- `peers` and `pools` have an entry for the layer that set the collection, and each element has its own entries.
- The map key `eu.west` contains a dot, so its path quotes it. `web` does not need quotes.
- `token` has no default and no layer set it, so it has no entry and `origin` returns `None`.

### 3. Every layer at once

An environment variable, a flag and a file now set values. The flag wins over the file, and the environment variable wins over a default:

<!-- docgen:output crate=docs-examples example=report-guide args="layers" -->
```text
hosts                  file     docs-examples/data/report-app.yaml
http.host              cli      --http.host
http.port              env      MYAPP_HTTP_PORT
log-level              file     docs-examples/data/report-app.yaml
peers                  file     docs-examples/data/report-app.yaml
peers[0].name          file     docs-examples/data/report-app.yaml
peers[0].slots         default  element default
peers[1].name          file     docs-examples/data/report-app.yaml
peers[1].slots         file     docs-examples/data/report-app.yaml
pools                  file     docs-examples/data/report-app.yaml
pools."eu.west".size   default  element default
pools.web.size         file     docs-examples/data/report-app.yaml
token                  env      MYAPP_TOKEN
file: Some("docs-examples/data/report-app.yaml")
```
<!-- /docgen:output -->

`http.host` is `cli` with the detail `--http.host`. `http.port` is `env` with the variable name. `token` now has an entry, and the report shows its layer and never its value.

### 4. The file that was loaded

`report.file()` returns `Option<PathBuf>`: the file that was read, or `None` when no file was read. The last line of each output above shows it. Rust has no origin kind for the file and no list of searched paths. Rust also has no report before a load: the report exists only as the second value of `load_with_report()`.

### Rust pitfalls

**Expecting an entry for every field.** `token` has no entry in the first run. Test `origin(path).is_some()` before you unwrap it.

**Building a path by hand for a map key.** A key with a `.` or a `[` is quoted, as in `pools."eu.west".size`. Iterate `report.paths()` when unsure.

### Related

- [Builder methods](../reference/builder.md) for `load_with_report`, `Origin` and `Layer`.
- [Errors](../reference/errors.md) for the errors that the load returns.
- [Validate a config](validate.md) checks the merged result.
