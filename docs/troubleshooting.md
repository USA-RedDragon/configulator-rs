## Rust

The messages below come from running `docs-examples/examples/errors.rs` with the case name as its argument, from the compile errors in `configulator/tests/ui`, and from the `configulator` command. Every error is a variant of `ConfigulatorError`; see [Errors](reference/errors.md).

### Two flags have the same name

Two fields with one flag name, or a field and an arg of your own `clap::Command`, give `FlagConflict` from every load, not only from a run that passes the flag:

<!-- docgen:output crate=docs-examples example=errors args=flag-conflict -->
```text
flag "port" is already defined; rename one of them (flag = "name", FileOptions::flag_name) or skip the field with flag = "-"
```
<!-- /docgen:output -->

A shorthand that is taken:

<!-- docgen:output crate=docs-examples example=errors args=shorthand-conflict -->
```text
flag "verbose": shorthand "v" is already used by flag "version"
```
<!-- /docgen:output -->

Rename the flag with `flag = "name"`, skip it with `flag = "-"`, or change the config file flag with `FileOptions::flag_name`. Two fields of one struct with the same `short` are a compile error:

<!-- docgen:code file=configulator/tests/ui/short-duplicate.stderr -->
```
error: short = 'p' is already used by field "listen"
 --> tests/ui/short-duplicate.rs:9:5
  |
9 |     peer: u16,
  |     ^^^^
```
<!-- /docgen:code -->

### A config file has an unknown key

The decoder rejects a key that no field has, and the message names the key and the keys that exist:

<!-- docgen:output crate=docs-examples example=errors args=unknown-key -->
```text
decoding docs-examples/data/unknown-key.yaml: log-levle: unknown field `log-levle`, expected `log-level` or `http`
```
<!-- /docgen:output -->

Fix the spelling, or add `#[configulator(allow_unknown_fields)]` to the struct to accept extra keys. YAML `<<` merge keys are unknown keys too. A value of the wrong type gives the same kind of error, `DecodeError`, with the path of the key:

<!-- docgen:output crate=docs-examples example=errors args=decode -->
```text
decoding docs-examples/data/wrong-type.yaml: http.port: invalid type: string "eighty", expected an integer at line 2 column 9
```
<!-- /docgen:output -->

### The config file is missing

A file named with `--config` or `FileOptions::explicit` must exist. There is no fallback to the search paths:

<!-- docgen:output crate=docs-examples example=errors args=explicit-file -->
```text
config file missing.yaml: No such file or directory (os error 2)
```
<!-- /docgen:output -->

A search path that does not exist is skipped. With `error_if_not_found` set, the load fails when no search path holds a file:

<!-- docgen:output crate=docs-examples example=errors args=no-file-found -->
```text
no config file found; searched [config.yaml /etc/example/config.yaml]
```
<!-- /docgen:output -->

A search path that exists and cannot be read, such as a directory, is always an error:

<!-- docgen:output crate=docs-examples example=errors args=search-path-unreadable -->
```text
config search path docs-examples/data: Is a directory (os error 21)
```
<!-- /docgen:output -->

Search paths are relative to the working directory of the program, not to the binary.

### An environment variable does not parse

The error names the key, the value and the variable. For a `secret` field the value is `(redacted)`:

<!-- docgen:output crate=docs-examples example=errors args=parse-env -->
```text
http.port: cannot parse "eighty" from MYAPP_HTTP_PORT: invalid digit found in string
```
<!-- /docgen:output -->

Fix the value. A flag gives the same error with the flag as its source:

<!-- docgen:output crate=docs-examples example=errors args=parse-flag -->
```text
http.port: cannot parse "eighty" from --http.port: invalid digit found in string
```
<!-- /docgen:output -->

### An environment variable has no effect

The name is the prefix as given, then each level uppercased with `-` as `_`, joined by the separator. A variable that matches no field is not an error, so a wrong prefix or separator is silent. A program with the separator `__` ignores `MYAPP_HTTP_PORT`:

<!-- docgen:output exec="MYAPP_HTTP_PORT=9 cargo run -q --locked -p docs-examples --example migrate -- configulator 2>&1" -->
```text
log-level = info
http.host = localhost
http.port = 8080
workers = 4
metrics = true
dsn = (redacted)
```
<!-- /docgen:output -->

Print the table of names, with the same prefix and separators the code uses:

<!-- docgen:configulator crate=docs-examples type=migrate::Settings env=MYAPP_ envsep=__ flagsep=- -->
| Key         | Type    | Default     | Environment          | Flag             | Description           |
|-------------|---------|-------------|----------------------|------------------|-----------------------|
| `log-level` | string  | `info`      | `MYAPP_LOG_LEVEL`    | `--log-level`    | log level             |
| `http.host` | string  | `localhost` | `MYAPP_HTTP__HOST`   | `--http-host`    | listen address        |
| `http.port` | integer | `8080`      | `MYAPP_HTTP__PORT`   | `--http-port`    | listen port           |
| `workers`   | integer | `4`         | `MYAPP_WORKERS`      | `--workers`      | worker count          |
| `metrics`   | boolean | `true`      | `MYAPP_METRICS`      | `--metrics`      | serve metrics         |
| `dsn`       | string  |             | `MYAPP_DATABASE_URL` | `--database-url` | database URL (secret) |
<!-- /docgen:configulator -->

A prefix with a lowercase letter, or a separator with a `-`, fails before any variable is read:

<!-- docgen:output crate=docs-examples example=errors args=bad-env-options -->
```text
EnvironmentVariableOptions.Prefix "myapp_": must be uppercase; env names are constructed uppercase and a lowercase prefix can never match
```
<!-- /docgen:output -->

The prefix must be uppercase and include its trailing separator. An empty `separator` means `_`. See [Derive attributes](reference/attributes.md) for `env`.

### A required setting is missing

The message names the dotted path of the field. Set it in a file, with its variable or with its flag:

<!-- docgen:output crate=docs-examples example=errors args=required -->
```text
database.url: required but not set by any layer
```
<!-- /docgen:output -->

An empty file sets nothing, and an empty value from the environment counts as set.

### The generator rejects a declaration

The derive rejects a bad declaration when the program compiles, and the `configulator` command rejects the same declarations with the same message and exit code 1. A shorthand that two fields share:

<!-- docgen:code file=configulator/tests/ui/short-duplicate.stderr -->
```
error: short = 'p' is already used by field "listen"
 --> tests/ui/short-duplicate.rs:9:5
  |
9 |     peer: u16,
  |     ^^^^
```
<!-- /docgen:code -->

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples/troubleshoot/short-duplicate --type Ports --sample 2>&1 || true" -->
```text
configulator: Ports.peer: short = 'p' is already used by field "listen"
```
<!-- /docgen:output -->

An empty `default`:

<!-- docgen:code file=configulator/tests/ui/empty-default.stderr -->
```
error: empty default; remove it, the field's zero value is used without a default
 --> tests/ui/empty-default.rs:5:45
  |
5 |     #[configulator(name = "user", default = "")]
  |                                             ^^
```
<!-- /docgen:code -->

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples/troubleshoot/empty-default --type Greeting --sample 2>&1 || true" -->
```text
configulator: Greeting.user: empty default; remove it, the field's zero value is used without a default
```
<!-- /docgen:output -->

Remove the attribute. A field with no default starts at the zero value of its type. The shorthand `c` belongs to the config file flag:

<!-- docgen:code file=configulator/tests/ui/short-config.stderr -->
```
error: short = 'c' is the --config shorthand; pick another, or set #[configulator(config_shorthand = "...")] to the shorthand FileOptions uses ("" if the app has no config file)
 --> tests/ui/short-config.rs:6:5
  |
6 |     concurrency: u32,
  |     ^^^^^^^^^^^
```
<!-- /docgen:code -->

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples/troubleshoot/short-config --type Workers --sample 2>&1 || true" -->
```text
configulator: Workers.concurrency: short = 'c' is the --config shorthand; pick another, or set #[configulator(config_shorthand = "...")] to the shorthand FileOptions uses ("" if the app has no config file)
```
<!-- /docgen:output -->

Pick another letter. If `FileOptions::shorthand` is not `c`, set `config_shorthand` on the struct to the letter it uses. `-h` and `-V` are taken too, and a clash with them is `FlagConflict` at load.

### The README or sample is stale

`--check` exits 1 and prints the command that fixes the file. Here a sample was written before `http.port` had a description:

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples --type AppConfig --sample --sample-file docs-examples/data/stale-sample.yaml --check 2>&1 || true" -->
```text
configulator: docs-examples/data/stale-sample.yaml is out of date; run configulator --dir docs-examples --type AppConfig --sample --sample-file docs-examples/data/stale-sample.yaml
```
<!-- /docgen:output -->

Run the command that the message shows and commit the result. See [The configulator command](reference/command-line.md).

### The generated code is out of date

In Rust the derive generates the loading code again on every build, so the code cannot go stale. Only the README table and the sample config are generated files. Run the commands of the previous problem after you change a struct or upgrade `configulator-rs`, and install the `configulator-cli` version that `Cargo.lock` names.

### A nested struct has no `nested` attribute

A field whose type is a struct with `#[derive(Config)]` needs `nested`. Without it, the compiler treats the type as a scalar and asks for `FromStr`:

<!-- docgen:code file=docs-examples/tests/ui/troubleshoot_missing_nested.stderr -->
```
error[E0277]: the trait bound `Inner: FromStr` is not satisfied
  --> tests/ui/troubleshoot_missing_nested.rs:12:16
   |
12 |     pub inner: Inner,
   |                ^^^^^ unsatisfied trait bound
   |
help: the trait `FromStr` is not implemented for `Inner`
  --> tests/ui/troubleshoot_missing_nested.rs:4:1
   |
 4 | pub struct Inner {
   | ^^^^^^^^^^^^^^^^
   = help: the following other types implement trait `FromStr`:
             ByteString
             CString
             Complex128
             Complex64
             IpAddr
             Ipv4Addr
             Ipv6Addr
             NonZero<i128>
           and $N others
note: required by a bound in `configulator::__private::leaf_named`
  --> $WORKSPACE/configulator/src/shadow.rs
   |
   |     pub fn leaf_named<'de, D, T>(d: D, name: &str, secret: bool) -> Result<Option<T>, D::Error>
   |            ---------- required by a bound in this function
...
   |         T: FromStr + 'static,
   |            ^^^^^^^ required by this bound in `leaf_named`

error[E0277]: the trait bound `Inner: std::default::Default` is not satisfied
  --> tests/ui/troubleshoot_missing_nested.rs:12:16
   |
12 |     pub inner: Inner,
   |                ^^^^^ the trait `std::default::Default` is not implemented for `Inner`
   |
help: consider annotating `Inner` with `#[derive(Default)]`
   |
 4 + #[derive(Default)]
 5 | pub struct Inner {
   |

error[E0277]: the trait bound `Inner: FromStr` is not satisfied
  --> tests/ui/troubleshoot_missing_nested.rs:12:16
   |
12 |     pub inner: Inner,
   |                ^^^^^ unsatisfied trait bound
   |
help: the trait `FromStr` is not implemented for `Inner`
  --> tests/ui/troubleshoot_missing_nested.rs:4:1
   |
 4 | pub struct Inner {
   | ^^^^^^^^^^^^^^^^
   = help: the following other types implement trait `FromStr`:
             ByteString
             CString
             Complex128
             Complex64
             IpAddr
             Ipv4Addr
             Ipv6Addr
             NonZero<i128>
           and $N others
note: required by a bound in `configulator::__private::parse_leaf`
  --> $WORKSPACE/configulator/src/shadow.rs
   |
   |     pub fn parse_leaf<T: FromStr + 'static>(
   |                          ^^^^^^^ required by this bound in `parse_leaf`
```
<!-- /docgen:code -->

Add `nested` to the attribute of the field, as in `#[configulator(name = "inner", nested)]`.

### `load()` needs a `Validate` impl

`load`, `load_with_report` and `load_with_matches` run `Validate`. A config type without an impl does not compile:

<!-- docgen:code file=docs-examples/tests/ui/troubleshoot_missing_validate.stderr -->
```
error[E0277]: the trait bound `Plain: Validate` is not satisfied
  --> tests/ui/troubleshoot_missing_validate.rs:10:42
   |
10 |     let _ = Configulator::<Plain>::new().load();
   |                                          ^^^^ unsatisfied trait bound
   |
help: the trait `Validate` is not implemented for `Plain`
  --> tests/ui/troubleshoot_missing_validate.rs:4:1
   |
 4 | pub struct Plain {
   | ^^^^^^^^^^^^^^^^
note: required by a bound in `Configulator::<C>::load`
  --> $WORKSPACE/configulator/src/configulator.rs
   |
   |     pub fn load(self) -> Result<C, ConfigulatorError>
   |            ---- required by a bound in this associated function
   |     where
   |         C: Validate,
   |            ^^^^^^^^ required by this bound in `Configulator::<C>::load`
```
<!-- /docgen:code -->

Implement `Validate` for the type, or call `load_without_validation()`.

### A test reads the arguments of the test harness

With `with_cli_flags` on and no `with_cli_args`, the loader parses the arguments of the process. Under `cargo test` these are the harness's own, so a flag such as `--nocapture` is an unknown argument:

<!-- docgen:code file=docs-examples/examples/troubleshoot-args.rs -->
```rust
use std::collections::HashMap;

use docs_examples::test_config::configure;

fn main() {
    let env = HashMap::from([("MYAPP_DB_URL".to_string(), "x".to_string())]);
    match configure(vec![]).with_env_vars(env).load() {
        Ok(config) => println!("loaded {config:?}"),
        Err(e) => println!("{e}"),
    }
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=troubleshoot-args args=--nocapture -->
```text
error: unexpected argument '--nocapture' found

Usage: troubleshoot-args [OPTIONS]

For more information, try '--help'.
```
<!-- /docgen:output -->

Always pass `with_cli_args`, even `vec![]`. See [Test code that loads config](guides/test-config-loading.md).

### Related

- [Handle load errors](guides/load-errors.md)
- [Errors](reference/errors.md)
