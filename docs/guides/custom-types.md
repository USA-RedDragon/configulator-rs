## Rust

### A type from the standard library

`IpAddr`, `SocketAddr` and `PathBuf` are leaves with no extra code. So are the built-in `configulator::Duration`, which reads Go's syntax such as `1h30m`, and `Complex64`, which reads `1+2i`:

<!-- docgen:code file=docs-examples/src/custom_guide.rs symbol=StdTypes -->
```rust
#[derive(Config, Debug)]
pub struct StdTypes {
    #[configulator(name = "bind", default = "::1", description = "address to bind")]
    pub bind: IpAddr,

    #[configulator(name = "timeout", default = "1h30m", description = "request timeout")]
    pub timeout: Duration,

    #[configulator(name = "gain", default = "1+2i", description = "signal gain")]
    pub gain: Complex64,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/examples/custom-guide.rs region=std -->
```rust
fn std_types() {
    match Configulator::<StdTypes>::new().load_without_validation() {
        Ok(c) => print!("{}", c.print_config()),
        Err(e) => println!("{e}"),
    }
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=custom-guide args="std" -->
```text
bind = ::1
timeout = 1h30m0s
gain = (1+2i)
```
<!-- /docgen:output -->

A value that the type rejects is a parse error with the type's own message:

<!-- docgen:output crate=docs-examples example=custom-guide args="std-bad" -->
```text
bind: cannot parse "localhost" from MYAPP_BIND: invalid IP address syntax
```
<!-- /docgen:output -->

### A type of your own

Implement `FromStr` and `Default`. `Level` parses a level name and gives its reason in `Err`:

<!-- docgen:code file=docs-examples/src/custom_types.rs symbol=Level -->
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Level {
    Debug,
    #[default]
    Info,
    Warn,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/custom_types.rs symbol="impl FromStr for Level" -->
```rust
impl FromStr for Level {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "debug" => Ok(Self::Debug),
            "info" => Ok(Self::Info),
            "warn" => Ok(Self::Warn),
            other => Err(format!(
                "unknown level {other:?}, expected debug, info or warn"
            )),
        }
    }
}
```
<!-- /docgen:code -->

`Display` or `Debug` is what `print_config()` uses to show the value. `Level` has `Display` as well:

<!-- docgen:code file=docs-examples/src/custom_types.rs symbol="impl fmt::Display for Level" -->
```rust
impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
        })
    }
}
```
<!-- /docgen:code -->

The `Worker` config uses `Level`, `SocketAddr`, `Duration` and `PathBuf`, and a `Token` type of its own:

<!-- docgen:code file=docs-examples/src/custom_types.rs symbol=Worker -->
```rust
#[derive(Config, Debug)]
pub struct Worker {
    #[configulator(name = "level", default = "info", description = "log level")]
    pub level: Level,

    #[configulator(
        name = "listen",
        default = "127.0.0.1:9000",
        description = "address to listen on"
    )]
    pub listen: SocketAddr,

    #[configulator(name = "timeout", default = "30s", description = "request timeout")]
    pub timeout: Duration,

    #[configulator(
        name = "data-dir",
        default = "/var/lib/example",
        description = "where data lives"
    )]
    pub data_dir: PathBuf,

    #[configulator(name = "token", description = "API token")]
    pub token: Token,
}
```
<!-- /docgen:code -->

### Load it

A file reads the value as text, so `DEBUG` is parsed by `Level::from_str`:

<!-- docgen:code file=docs-examples/data/worker.yaml -->
```yaml
level: DEBUG
listen: 0.0.0.0:9443
timeout: 1m30s
token: tok_a1b2c3
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/examples/custom-guide.rs region=worker -->
```rust
fn worker() {
    let loaded = Configulator::<Worker>::new()
        .with_file(FileOptions {
            explicit: Some("docs-examples/data/worker.yaml".into()),
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .load_without_validation();
    match loaded {
        Ok(w) => print!("{}", w.print_config()),
        Err(e) => println!("{e}"),
    }
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=custom-guide args="worker" -->
```text
level = debug
listen = 0.0.0.0:9443
timeout = 1m30s
data-dir = /var/lib/example
token = Token("a1b2c3")
```
<!-- /docgen:output -->

`Token` has `Debug` and no `Display`, so `print_config()` shows its `Debug` text. The other fields use `Display`.

### Rust pitfalls

**A default is parsed at every load.** `default = "info"` on `level` runs `Level::from_str("info")` each time the config loads. The derive does not run your parser at compile time. A default that the parser rejects fails every load, with the source `default tag`:

<!-- docgen:code file=docs-examples/examples/custom-guide.rs region=bad-default -->
```rust
fn bad_default() {
    match Configulator::<BadLevelDefault>::new().load_without_validation() {
        Ok(c) => print!("{}", c.print_config()),
        Err(ConfigulatorError::ParseError { source, .. }) => println!("source: {source}"),
        Err(e) => println!("{e}"),
    }
    if let Err(e) = Configulator::<BadLevelDefault>::new().load_without_validation() {
        println!("{e}");
    }
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/custom_guide.rs symbol=BadLevelDefault -->
```rust
#[derive(Config, Debug)]
pub struct BadLevelDefault {
    #[configulator(name = "level", default = "loud", description = "log level")]
    pub level: Level,
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=custom-guide args="bad-default" -->
```text
source: default tag
level: cannot parse "loud" from default tag: unknown level "loud", expected debug, info or warn
```
<!-- /docgen:output -->

**An invalid value from the environment.** The message holds the field, the value, the variable and your parser's text:

<!-- docgen:output crate=docs-examples example=custom-guide args="env-bad" -->
```text
level: cannot parse "loud" from MYAPP_LEVEL: unknown level "loud", expected debug, info or warn
```
<!-- /docgen:output -->

The match ignores case, so `WARN` loads as `warn`:

<!-- docgen:output crate=docs-examples example=custom-guide args="env-ok" -->
```text
level = warn
```
<!-- /docgen:output -->

**An invalid value from a file.** The same parser rejects it, and the error is a decode error that names the file:

<!-- docgen:output crate=docs-examples example=custom-guide args="file-bad" -->
```text
decoding docs-examples/data/level-loud.yaml: level: unknown level "loud", expected debug, info or warn at line 1 column 8
```
<!-- /docgen:output -->

**A number in a file.** A file value for a `FromStr` type must be a string. A YAML number is a decode error,. Write the value as a string:

<!-- docgen:code file=docs-examples/data/level-number.yaml -->
```yaml
level: 3
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=custom-guide args="file-number" -->
```text
decoding docs-examples/data/level-number.yaml: level: invalid type: integer `3`, expected a string at line 1 column 8
```
<!-- /docgen:output -->

**No `Debug` or `Display`.** The type still loads, and `print_config()` shows `(no Debug impl)`:

<!-- docgen:code file=docs-examples/src/custom_guide.rs symbol=Plain -->
```rust
#[derive(Default)]
pub struct Plain(pub u32);
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=custom-guide args="no-debug" -->
```text
limit = (no Debug impl)
```
<!-- /docgen:output -->

### Related

- [Supported types](../reference/types.md) lists every built-in type and its forms.
- [Attributes](../reference/attributes.md) for `default`.
- [Errors](../reference/errors.md) for `ParseError` and `DecodeError`.
