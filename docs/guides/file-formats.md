## Rust

### One loader per format

`serde_loader` turns any serde format into a `FileLoader`. Pass a closure that calls the format crate. The config struct needs no `Deserialize` of its own, because the derive generates the type that serde reads:

<!-- docgen:code file=docs-examples/examples/file-formats.rs region=loaders -->
```rust
let yaml = FileOptions::<AppConfig> {
    explicit: Some("docs-examples/data/app.yaml".into()),
    ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
};
let toml = FileOptions::<AppConfig> {
    explicit: Some("docs-examples/data/app.toml".into()),
    ..FileOptions::new(serde_loader(|s| toml::from_str(s)))
};
let json = FileOptions::<AppConfig> {
    explicit: Some("docs-examples/data/app.json".into()),
    ..FileOptions::new(serde_loader(|s| serde_json::from_str(s)))
};
let commented = FileOptions::<AppConfig> {
    explicit: Some("docs-examples/data/app-commented.json".into()),
    ..FileOptions::new(Box::new(CommentedJson))
};
```
<!-- /docgen:code -->

The `Cargo.toml` of the program lists the crates: `serde_yaml_ng` for YAML, `toml` for TOML and `serde_json` for JSON. The three files hold the same settings:

<!-- docgen:code file=docs-examples/data/app.yaml -->
```yaml
log-level: warn
http:
  host: example.com
  port: 8443
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/data/app.toml -->
```toml
log-level = "warn"

[http]
host = "example.com"
port = 8443
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/data/app.json -->
```json
{
  "log-level": "warn",
  "http": {
    "host": "example.com",
    "port": 8443
  }
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=file-formats -->
```text
yaml: warn example.com:8443
toml: warn example.com:8443
json: warn example.com:8443
commented json: warn localhost:8443
```
<!-- /docgen:output -->

### Choose the format by extension

`FileOptions` holds one loader, and it decodes every path. There is no map of extensions. To accept `--config app.toml` and `--config app.yaml`, pick the loader from the path before you build the options. This function matches the extension:

<!-- docgen:code file=docs-examples/src/file_formats.rs symbol=loader_for -->
```rust
pub fn loader_for<C>(path: &std::path::Path) -> Box<dyn FileLoader<C>>
where
    C: HasShadow + 'static,
    C::Shadow: DeserializeOwned,
{
    match path.extension().and_then(|e| e.to_str()) {
        Some("toml") => configulator::serde_loader(|s| toml::from_str(s)),
        Some("json") => configulator::serde_loader(|s| serde_json::from_str(s)),
        _ => configulator::serde_loader(|s| serde_yaml_ng::from_str(s)),
    }
}
```
<!-- /docgen:code -->

The options use it for the explicit path:

<!-- docgen:code file=docs-examples/examples/file-formats-errors.rs region=load -->
```rust
let options = FileOptions::<AppConfig> {
    explicit: Some(path.clone()),
    ..FileOptions::new(loader_for(&path))
};
let result = Configulator::<AppConfig>::new()
    .with_file(options)
    .load_without_validation();
```
<!-- /docgen:code -->

This works for a path the program knows when it builds the options, such as one from its own environment variable. `--config` is parsed during the load, after the options exist. To pick the loader from `--config`, implement `FileLoader` yourself. It receives the file contents and not the path, so match on the content, or parse the arguments before the load and set `explicit` from them.

### Strict types

Scalar types are strict in every format. A quoted number for a port is an error, and the message names the key and the file:

<!-- docgen:output crate=docs-examples example=file-formats-errors args="docs-examples/data/formats-wrong-type.yaml docs-examples/data/formats-wrong-type.json" -->
```text
decoding docs-examples/data/formats-wrong-type.yaml: http.port: invalid type: string "8443", expected an integer at line 2 column 9
decoding docs-examples/data/formats-wrong-type.json: http.port: invalid type: string "8443", expected an integer at line 3 column 18
```
<!-- /docgen:output -->

TOML adds the source lines to its own message:

<!-- docgen:output crate=docs-examples example=file-formats-errors args="docs-examples/data/formats-wrong-type.toml" -->
```text
decoding docs-examples/data/formats-wrong-type.toml: http.port: invalid type: string "8443", expected an integer
 at line 4, column 8
  |
4 | port = "8443"
  |        ^^^^^^
http.port: invalid type: string "8443", expected an integer
```
<!-- /docgen:output -->

### Unknown keys

An unknown key is an error in every format. The message has the key and the keys the struct has. Add `#[configulator(allow_unknown_fields)]` on the struct to ignore unknown keys. See [Derive attributes](../reference/attributes.md).

<!-- docgen:output crate=docs-examples example=file-formats-errors args="docs-examples/data/formats-unknown-key.yaml docs-examples/data/formats-unknown-key.json docs-examples/data/formats-unknown-key.toml" -->
```text
decoding docs-examples/data/formats-unknown-key.yaml: log-levle: unknown field `log-levle`, expected `log-level` or `http`
decoding docs-examples/data/formats-unknown-key.json: log-levle: unknown field `log-levle`, expected `log-level` or `http` at line 2 column 13
decoding docs-examples/data/formats-unknown-key.toml: log-levle: TOML parse error at line 1, column 1
  |
1 | log-levle = "debug"
  | ^^^^^^^^^
unknown field `log-levle`, expected `log-level` or `http`
```
<!-- /docgen:output -->

### Key case

Keys match exactly in every format. `Log-Level` does not match `log-level`:

<!-- docgen:output crate=docs-examples example=file-formats-errors args="docs-examples/data/formats-case.yaml docs-examples/data/formats-case.json" -->
```text
decoding docs-examples/data/formats-case.yaml: Log-Level: unknown field `Log-Level`, expected `log-level` or `http`
decoding docs-examples/data/formats-case.json: Log-Level: unknown field `Log-Level`, expected `log-level` or `http` at line 2 column 13
```
<!-- /docgen:output -->

### Duplicate keys

A key that appears twice in one file is a decode error in YAML, JSON and TOML:

<!-- docgen:output crate=docs-examples example=file-formats-errors args="docs-examples/data/formats-duplicate.yaml docs-examples/data/formats-duplicate.json docs-examples/data/formats-duplicate.toml" -->
```text
decoding docs-examples/data/formats-duplicate.yaml: duplicate field `log-level`
decoding docs-examples/data/formats-duplicate.json: duplicate field `log-level` at line 3 column 13
decoding docs-examples/data/formats-duplicate.toml: TOML parse error at line 2, column 1
  |
2 | log-level = "debug"
  | ^^^^^^^^^
duplicate key
```
<!-- /docgen:output -->

### JSON with comments

`serde_json` rejects comments. A comment-aware format needs a loader of your own. A `FileLoader` gets the file contents and returns the shadow type, which is `C::Shadow`. This one drops lines that start with `//` and hands the rest to `serde_json`:

<!-- docgen:code file=docs-examples/src/file_formats.rs symbol=CommentedJson -->
```rust
pub struct CommentedJson;
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/data/app-commented.json -->
```json
// The log level of the app.
{
  "log-level": "warn",
  "http": {
    // The port to listen on.
    "port": 8443
  }
}
```
<!-- /docgen:code -->

The fourth line of the output above is this file, loaded with `FileOptions::new(Box::new(CommentedJson))`. The error type is `ConfigulatorError::DecodeError`. Leave `path` empty, and the file layer fills in the file name.

### Pitfalls

- **A format the loader does not read.** A TOML file passed to a YAML loader fails with that format's parse error. Decode errors are `DecodeError`, and they name the file.
- **A wrong type.** `port: "8443"` is an error. Write `port: 8443`.
- **Key case.** A file that works in one format and fails in another has a key in the wrong case.

### Related

- [Load a config file](load-a-config-file.md) for search paths and `--config`.
- [Builder methods](../reference/builder.md) for `FileOptions`, `serde_loader` and `FileLoader`.
- [Supported types](../reference/types.md) for how each type is written in a file.
- [Errors](../reference/errors.md) for `DecodeError`.
