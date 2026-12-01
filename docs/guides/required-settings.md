## Rust

### Mark the fields

Add `required` to the field attribute. The config has a required region, a required zone that also has a default, a required database URL, an optional cache struct with a required address, and a list of servers with a required address each:

<!-- docgen:code file=docs-examples/src/required_app.rs symbol=RequiredApp -->
```rust
#[derive(Config, Debug)]
pub struct RequiredApp {
    #[configulator(name = "region", required, description = "cloud region")]
    pub region: String,

    #[configulator(
        name = "zone",
        required,
        default = "a",
        description = "zone inside the region"
    )]
    pub zone: String,

    #[configulator(name = "db", nested)]
    pub db: RequiredDb,

    #[configulator(name = "cache", nested)]
    pub cache: Option<RequiredCache>,

    #[configulator(name = "servers", nested)]
    pub servers: Vec<RequiredServer>,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/required_app.rs symbol=RequiredDb -->
```rust
#[derive(Config, Debug)]
pub struct RequiredDb {
    #[configulator(name = "url", required, description = "database URL")]
    pub url: String,

    #[configulator(
        name = "pool",
        default = "10",
        description = "connections to keep open"
    )]
    pub pool: u32,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/required_app.rs symbol=RequiredCache -->
```rust
#[derive(Config, Debug)]
pub struct RequiredCache {
    #[configulator(name = "addr", required, description = "cache address")]
    pub addr: String,

    #[configulator(name = "ttl", default = "5m", description = "entry lifetime")]
    pub ttl: String,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/required_app.rs symbol=RequiredServer -->
```rust
#[derive(Config, Debug)]
pub struct RequiredServer {
    #[configulator(name = "addr", required, description = "server address")]
    pub addr: String,

    #[configulator(name = "weight", default = "1", description = "load share")]
    pub weight: u8,
}
```
<!-- /docgen:code -->

A config file sets the region:

<!-- docgen:code file=docs-examples/data/required-region.yaml -->
```yaml
region: us-east-1
```
<!-- /docgen:code -->

### Match the error

`load()` returns `ConfigulatorError::Required { path }` for the first missing setting. The program prints the path in its own words, and then the default text:

<!-- docgen:code file=docs-examples/examples/required-guide.rs region=run -->
```rust
let loader = Configulator::<RequiredApp>::new()
    .with_file(FileOptions {
        explicit: Some(file.into()),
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
    .with_cli_args(args);
let loaded = if validate {
    loader.load()
} else {
    loader.load_without_validation()
};
match loaded {
    Ok(cfg) => print!("{}", cfg.print_config()),
    Err(e) => {
        if let ConfigulatorError::Required { path } = &e {
            println!("missing setting: {path}");
        }
        println!("{e}");
    }
}
```
<!-- /docgen:code -->

Nothing sets `db.url`:

<!-- docgen:output crate=docs-examples example=required-guide -->
```text
missing setting: db.url
db.url: required but not set by any layer
```
<!-- /docgen:output -->

Set `MYAPP_DB_URL` and the load passes. The zone has a default, so it passes too, and the required check does not report it:

<!-- docgen:output crate=docs-examples example=required-guide args="db-set" -->
```text
region = us-east-1
zone = a
db.url = postgres://db.example.com/app
db.pool = 10
cache = <unset>
servers = []
```
<!-- /docgen:output -->

`load_without_validation()` runs the same required check. Only the `Validate` hook is skipped:

<!-- docgen:output crate=docs-examples example=required-guide args="no-validation" -->
```text
missing setting: db.url
db.url: required but not set by any layer
```
<!-- /docgen:output -->

### The `Option` struct rule

`cache` is an `Option<RequiredCache>`. While no layer sets a field in it, it stays `None` and its required `addr` is not checked. The load above prints `cache = <unset>`.

A flag sets `cache.ttl`. Now the struct exists and `cache.addr` is required:

<!-- docgen:output crate=docs-examples example=required-guide args="cache-ttl" -->
```text
missing setting: cache.addr
cache.addr: required but not set by any layer
```
<!-- /docgen:output -->

With `MYAPP_CACHE_ADDR` set as well, the load passes:

<!-- docgen:output crate=docs-examples example=required-guide args="cache-full" -->
```text
region = us-east-1
zone = a
db.url = x
db.pool = 10
cache.addr = cache.example.com:6379
cache.ttl = 1m
servers = []
```
<!-- /docgen:output -->

A struct that is not wrapped in `Option` is always present, so its required fields are always checked. `db` is one.

### Required fields in lists and maps

A required field inside the element of a `Vec` or a map is checked for each element. The error path names the element. This file has two servers, and the second has no `addr`:

<!-- docgen:code file=docs-examples/data/required-servers.yaml -->
```yaml
region: us-east-1
servers:
  - addr: a.example.com
  - weight: 3
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=required-guide args="servers" -->
```text
missing setting: servers[1].addr
servers[1].addr: required but not set by any layer
```
<!-- /docgen:output -->

### Rust pitfalls

**An empty value counts as set.** `MYAPP_REGION=` in the environment sets `region` to the empty string, and the required check passes. Reject an empty string in [`Validate`](validate.md) if that matters:

<!-- docgen:output crate=docs-examples example=required-guide args="empty" -->
```text
region = 
zone = a
db.url = x
db.pool = 10
cache = <unset>
servers = []
```
<!-- /docgen:output -->

**A default on a required field.** `zone` has both attributes. The default satisfies the check, so the field is never reported. Remove the default if the operator must choose.

### Related

- [Attributes](../reference/attributes.md) for `required`.
- [Errors](../reference/errors.md) for `Required` and the other variants.
- [Validate the config](validate.md) for checks that run after the required check.
- [Builder methods](../reference/builder.md) for `load` and `load_without_validation`.
