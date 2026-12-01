## Rust

### Declare the config

The config has a nested struct, a list, a bool, a nested struct with an `env` rename, and a field with `env = "-"`:

<!-- docgen:code file=docs-examples/src/env_vars.rs symbol=EnvApp -->
```rust
#[derive(Config, Debug)]
pub struct EnvApp {
    #[configulator(
        name = "log-level",
        default = "info",
        description = "log level: debug, info, warn or error"
    )]
    pub log_level: String,

    #[configulator(name = "debug", description = "print debug output")]
    pub debug: bool,

    #[configulator(name = "tags", description = "labels added to every record")]
    pub tags: Vec<String>,

    #[configulator(name = "http", nested)]
    pub http: EnvHttp,

    #[configulator(name = "cache", env = "CACHE_SERVER", nested)]
    pub cache: EnvCache,

    #[configulator(
        name = "scratch-dir",
        env = "-",
        default = "/var/tmp/myapp",
        description = "scratch directory, never read from the environment"
    )]
    pub scratch_dir: String,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/env_vars.rs symbol=EnvHttp -->
```rust
#[derive(Config, Debug)]
pub struct EnvHttp {
    #[configulator(
        name = "host",
        default = "localhost",
        description = "address to listen on"
    )]
    pub host: String,

    #[configulator(
        name = "listen-port",
        default = "8080",
        description = "port to listen on"
    )]
    pub port: u16,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/env_vars.rs symbol=EnvCache -->
```rust
#[derive(Config, Debug)]
pub struct EnvCache {
    #[configulator(
        name = "addr",
        default = "cache.example.com:6379",
        description = "cache address"
    )]
    pub addr: String,
}
```
<!-- /docgen:code -->

### Turn on the environment layer

`with_environment_variables` takes an `EnvironmentVariableOptions` with the prefix and the separator. The prefix is used as written, so it includes its trailing `_`. A real program writes both as constants. The program here reads them from its arguments, so the examples below can change them, and it reads variables from a map with `with_env_vars`, so no output depends on the machine. `with_env_vars` needs the `testing` feature. A real program leaves it out and the load reads the process environment.

<!-- docgen:code file=docs-examples/examples/environment-variables.rs region=load -->
```rust
let result = Configulator::<EnvApp>::new()
    .with_environment_variables(EnvironmentVariableOptions { prefix, separator })
    .with_env_vars(vars)
    .load_without_validation();
```
<!-- /docgen:code -->

With no variables set, every field has its default:

<!-- docgen:output crate=docs-examples example=environment-variables args="MYAPP_ _" -->
```text
log-level = info
debug = false
tags = []
http.host = localhost
http.listen-port = 8080
cache.addr = cache.example.com:6379
scratch-dir = /var/tmp/myapp
```
<!-- /docgen:output -->

### Set variables

<!-- docgen:output crate=docs-examples example=environment-variables args="MYAPP_ _ MYAPP_LOG_LEVEL=debug MYAPP_HTTP_LISTEN_PORT=9001 MYAPP_TAGS=web,eu,blue MYAPP_DEBUG=true" -->
```text
log-level = debug
debug = true
tags = [web eu blue]
http.host = localhost
http.listen-port = 9001
cache.addr = cache.example.com:6379
scratch-dir = /var/tmp/myapp
```
<!-- /docgen:output -->

A list is comma separated, and the elements are not trimmed. Use `with_array_separator` to change the separator. It applies to the environment and to list defaults.

### Rename one level with `env`

`env = "CACHE_SERVER"` on the `cache` field replaces `CACHE` in the names of its fields. The flag and the file key keep the name `cache`:

<!-- docgen:output crate=docs-examples example=environment-variables args="MYAPP_ _ MYAPP_CACHE_SERVER_ADDR=cache.example.org:6379" -->
```text
log-level = info
debug = false
tags = []
http.host = localhost
http.listen-port = 8080
cache.addr = cache.example.org:6379
scratch-dir = /var/tmp/myapp
```
<!-- /docgen:output -->

### Keep a field out with `env = "-"`

`scratch-dir` has `env = "-"`. Setting `MYAPP_SCRATCH_DIR` does nothing:

<!-- docgen:output crate=docs-examples example=environment-variables args="MYAPP_ _ MYAPP_SCRATCH_DIR=/elsewhere" -->
```text
log-level = info
debug = false
tags = []
http.host = localhost
http.listen-port = 8080
cache.addr = cache.example.com:6379
scratch-dir = /var/tmp/myapp
```
<!-- /docgen:output -->

### An empty prefix or another separator

An empty prefix gives names such as `LOG_LEVEL`:

<!-- docgen:output crate=docs-examples example=environment-variables args="'' _ LOG_LEVEL=warn" -->
```text
log-level = info
debug = false
tags = []
http.host = localhost
http.listen-port = 8080
cache.addr = cache.example.com:6379
scratch-dir = /var/tmp/myapp
```
<!-- /docgen:output -->

With the separator `__`, the nested name is `MYAPP_HTTP__LISTEN_PORT`, and the single-underscore name no longer matches:

<!-- docgen:output crate=docs-examples example=environment-variables args="MYAPP_ __ MYAPP_HTTP__LISTEN_PORT=9001 MYAPP_HTTP_LISTEN_PORT=7" -->
```text
log-level = info
debug = false
tags = []
http.host = localhost
http.listen-port = 9001
cache.addr = cache.example.com:6379
scratch-dir = /var/tmp/myapp
```
<!-- /docgen:output -->

An empty separator means `_`. Set it anyway, so a later change of the default cannot rename your variables.

### Values

An empty variable is a value. For a string it is the empty string, for a list it is the empty list, and for a number it is a parse error:

<!-- docgen:output crate=docs-examples example=environment-variables args="MYAPP_ _ MYAPP_LOG_LEVEL= MYAPP_TAGS=" -->
```text
log-level = 
debug = false
tags = []
http.host = localhost
http.listen-port = 8080
cache.addr = cache.example.com:6379
scratch-dir = /var/tmp/myapp
```
<!-- /docgen:output -->

A bool reads `1`, `t`, `T`, `TRUE`, `true`, `True`, `0`, `f`, `F`, `FALSE`, `false` and `False`. Anything else is a parse error. `T` is true:

<!-- docgen:output crate=docs-examples example=environment-variables args="MYAPP_ _ MYAPP_DEBUG=T" -->
```text
log-level = info
debug = true
tags = []
http.host = localhost
http.listen-port = 8080
cache.addr = cache.example.com:6379
scratch-dir = /var/tmp/myapp
```
<!-- /docgen:output -->

Maps and lists of structs get no variables. Set them in a file. An `env = "NAME"` on one is a compile error. See [Derive attributes](../reference/attributes.md).

### Tests

Tests give variables to the load with `with_env_vars`, so the process environment stays untouched. It needs the `testing` feature of `configulator-rs` as a dev dependency. See [Builder methods](../reference/builder.md).

### Pitfalls

**A lowercase prefix.** The load returns `BadEnvOptions`. Names are built in upper case, so a lowercase prefix can never match:

<!-- docgen:output crate=docs-examples example=environment-variables args="myapp_ _" -->
```text
error: EnvironmentVariableOptions.Prefix "myapp_": must be uppercase; env names are constructed uppercase and a lowercase prefix can never match
```
<!-- /docgen:output -->

**A separator with a hyphen:**

<!-- docgen:output crate=docs-examples example=environment-variables args="MYAPP_ a-b" -->
```text
error: EnvironmentVariableOptions.Separator "a-b": must not contain "-"; tag-segment folding would desync the constructed name from the lookup name
```
<!-- /docgen:output -->

**A value that does not parse.** The error names the key and the variable:

<!-- docgen:output crate=docs-examples example=environment-variables args="MYAPP_ _ MYAPP_HTTP_LISTEN_PORT=abc" -->
```text
error: http.listen-port: cannot parse "abc" from MYAPP_HTTP_LISTEN_PORT: invalid digit found in string
```
<!-- /docgen:output -->

**An empty number:**

<!-- docgen:output crate=docs-examples example=environment-variables args="MYAPP_ _ MYAPP_HTTP_LISTEN_PORT=" -->
```text
error: http.listen-port: cannot parse "" from MYAPP_HTTP_LISTEN_PORT: cannot parse integer from empty string
```
<!-- /docgen:output -->

**A bad bool:**

<!-- docgen:output crate=docs-examples example=environment-variables args="MYAPP_ _ MYAPP_DEBUG=yes" -->
```text
error: debug: cannot parse "yes" from MYAPP_DEBUG: invalid boolean
```
<!-- /docgen:output -->

**A path for the config file.** There is no built-in variable for it. Read your own and pass it as `FileOptions::explicit`, as in [Load a config file](load-a-config-file.md).

### Related

- [Derive attributes](../reference/attributes.md) for `env`.
- [Errors](../reference/errors.md) for `BadEnvOptions` and `ParseError`.
- [Builder methods](../reference/builder.md) for `EnvironmentVariableOptions`.
- [Layers and precedence](../concepts/layers.md) for what replaces what.
- [Load a config file](load-a-config-file.md) for the layer below this one.
