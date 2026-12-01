## Rust

`load()` returns `Result<C, ConfigulatorError>`. A failed load returns no config: there is no partly filled struct next to the error, so a program either has a complete config or an error to report. Each failure is a variant of the enum, and the variant carries the data a program needs. [Errors](../reference/errors.md) lists every variant and what returns it.

### 1. Match the error

`ConfigulatorError` is `#[non_exhaustive]`, so a `match` needs a last arm for the variants a later version adds. Match the kinds the program reacts to, and print the rest:

<!-- docgen:code file=docs-examples/examples/errors.rs region=handle -->
```rust
fn handle(result: Result<AppConfig, ConfigulatorError>) -> String {
    match result {
        Ok(config) => format!("loaded {config:?}"),
        Err(ConfigulatorError::CLIError(e)) => {
            format!("clap kind {:?}, exit code {}", e.kind(), e.exit_code())
        }
        Err(ConfigulatorError::ParseError {
            path,
            source,
            value,
            message,
        }) => format!("path={path} source={source} value={value} message={message}"),
        Err(ConfigulatorError::Required { path }) => format!("required path={path}"),
        Err(e) => format!("other: {e}"),
    }
}
```
<!-- /docgen:code -->

### 2. Handle the command line

`--help`, `--version` and a bad flag all arrive as `CLIError`. It holds a `clap::Error`, and `e.exit()` prints the text and exits the way a clap program does: code 0 for `--help` and `--version`, code 2 for a usage error. A program that treats `CLIError` like any other failure prints an error for `--help` and exits 1. With `--help` as the argument:

<!-- docgen:output crate=docs-examples example=errors args=handle-help -->
```text
clap kind DisplayHelp, exit code 0
```
<!-- /docgen:output -->

A flag that does not exist:

<!-- docgen:output crate=docs-examples example=errors args=handle-usage -->
```text
clap kind UnknownArgument, exit code 2
```
<!-- /docgen:output -->

A program that only needs the command line arm calls `e.exit()` there and prints every other error:

<!-- docgen:code file=docs-examples/examples/first-config.rs symbol=main -->
```rust
fn main() {
    let result = Configulator::<AppConfig>::new()
        .with_file(FileOptions {
            paths: vec!["config.yaml".into()],
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "_".into(),
        })
        .with_cli_flags(CLIFlagOptions {
            separator: ".".into(),
        })
        .load_without_validation();
    let config = match result {
        Ok(config) => config,
        Err(ConfigulatorError::CLIError(e)) => e.exit(),
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };
    print!("{}", config.print_config());
}
```
<!-- /docgen:code -->

### 3. Read the fields

A `ParseError` has `path`, `source`, `value` and `message`. `source` is the variable name, the `--flag` or `default tag`, and `value` is `(redacted)` for a `secret` field. A `Required` error has the dotted `path` of the field. `handle` above reads these fields. With `MYAPP_HTTP_PORT=eighty`:

<!-- docgen:output crate=docs-examples example=errors args=handle-parse -->
```text
path=http.port source=MYAPP_HTTP_PORT value=eighty message=invalid digit found in string
```
<!-- /docgen:output -->

### 4. Downcast a validation error

`ValidationError` holds the `Box<dyn Error + Send + Sync>` that your `Validate` returned, with no wrapper. Call `downcast_ref` on it to get your own type back:

<!-- docgen:code file=docs-examples/examples/errors.rs region=downcast -->
```rust
fn describe_validation(result: Result<Ranged, ConfigulatorError>) -> String {
    match result {
        Err(ConfigulatorError::ValidationError(cause)) => {
            match cause.downcast_ref::<OutOfRange>() {
                Some(range) => format!("value={} max={}", range.value, range.max),
                None => format!("other validation error: {cause}"),
            }
        }
        Err(e) => format!("other: {e}"),
        Ok(config) => format!("loaded {config:?}"),
    }
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=errors args=downcast -->
```text
value=100 max=64
```
<!-- /docgen:output -->

### 5. The kinds of failure

Each message below is the `Display` text of the variant, from one run of the `errors` example with the case name as its argument. Match on the variant and read its fields, because the text can change between versions.

**`no-file-found`**: `FileNotFound { searched }`. The program requires a file (`error_if_not_found`) and no search path held one.

<!-- docgen:output crate=docs-examples example=errors args=no-file-found -->
```text
no config file found; searched [config.yaml /etc/example/config.yaml]
```
<!-- /docgen:output -->

**`search-path-unreadable`**: `SearchPathUnreadable { path, message }`. A search path exists but cannot be read. A path that does not exist is skipped.

<!-- docgen:output crate=docs-examples example=errors args=search-path-unreadable -->
```text
config search path docs-examples/data: Is a directory (os error 21)
```
<!-- /docgen:output -->

**`decode`**: `DecodeError { path, message }`. The file was read and a value has the wrong type. `path` is the file.

<!-- docgen:output crate=docs-examples example=errors args=decode -->
```text
decoding docs-examples/data/wrong-type.yaml: http.port: invalid type: string "eighty", expected an integer at line 2 column 9
```
<!-- /docgen:output -->

**`unknown-key`**: `DecodeError { path, message }`. The file has a key that no field has. Add `allow_unknown_fields` to the struct to accept it.

<!-- docgen:output crate=docs-examples example=errors args=unknown-key -->
```text
decoding docs-examples/data/unknown-key.yaml: log-levle: unknown field `log-levle`, expected `log-level` or `http`
```
<!-- /docgen:output -->

**`explicit-file`**: `ExplicitFileError { path, message }`. The file named by `--config` or `FileOptions::explicit` cannot be read. The search paths are not tried.

<!-- docgen:output crate=docs-examples example=errors args=explicit-file -->
```text
config file missing.yaml: No such file or directory (os error 2)
```
<!-- /docgen:output -->

**`parse-env`**: `ParseError { path, source, value, message }`. A value from an environment variable does not parse.

<!-- docgen:output crate=docs-examples example=errors args=parse-env -->
```text
http.port: cannot parse "eighty" from MYAPP_HTTP_PORT: invalid digit found in string
```
<!-- /docgen:output -->

**`parse-flag`**: `ParseError { path, source, value, message }`. A value from a flag does not parse.

<!-- docgen:output crate=docs-examples example=errors args=parse-flag -->
```text
http.port: cannot parse "eighty" from --http.port: invalid digit found in string
```
<!-- /docgen:output -->

**`bad-env-options`**: `BadEnvOptions { field, value, reason }`. The prefix has a lowercase letter or the separator has a `-`.

<!-- docgen:output crate=docs-examples example=errors args=bad-env-options -->
```text
EnvironmentVariableOptions.Prefix "myapp_": must be uppercase; env names are constructed uppercase and a lowercase prefix can never match
```
<!-- /docgen:output -->

**`required`**: `Required { path }`. No layer set a `required` field.

<!-- docgen:output crate=docs-examples example=errors args=required -->
```text
database.url: required but not set by any layer
```
<!-- /docgen:output -->

**`validation`**: `ValidationError(cause)`. Your `Validate` returned an error.

<!-- docgen:output crate=docs-examples example=errors args=validation -->
```text
validation error: min (10) must not be greater than max (8)
```
<!-- /docgen:output -->

**`unknown-flag`**: `CLIError(e)`. clap rejected the arguments.

<!-- docgen:output crate=docs-examples example=errors args=unknown-flag -->
```text
error: unexpected argument '--http.prot' found

  tip: a similar argument exists: '--http.port'

Usage: errors --http.port <http.port>

For more information, try '--help'.
```
<!-- /docgen:output -->

**`flag-conflict`**: `FlagConflict { flag, shorthand, existing }`. Two fields have one flag name.

<!-- docgen:output crate=docs-examples example=errors args=flag-conflict -->
```text
flag "port" is already defined; rename one of them (flag = "name", FileOptions::flag_name) or skip the field with flag = "-"
```
<!-- /docgen:output -->

**`shorthand-conflict`**: `FlagConflict { flag, shorthand, existing }`. A field `short` is taken by an arg of the command passed to `with_cli_command`.

<!-- docgen:output crate=docs-examples example=errors args=shorthand-conflict -->
```text
flag "verbose": shorthand "v" is already used by flag "version"
```
<!-- /docgen:output -->

### Pitfalls

**Matching without a catch-all arm.** The enum is `#[non_exhaustive]`, so a `match` with every current variant and no `_` arm does not compile outside the crate.

**Treating `CLIError` as a failure.** `--help` and `--version` come back as errors. Call `e.exit()`.

**Expecting a partial config.** A failed load returns only the error. Fix the input, or fall back to `Configulator::defaults()` if the program can run on defaults, which skips the `required` check.

**Reading the message to decide what happened.** Match the variant. The message is for people.

### Related

- [Errors reference](../reference/errors.md) lists every variant.
- [Troubleshooting](../troubleshooting.md) covers common symptoms.
- [Test code that loads config](test-config-loading.md) shows how to assert on these errors.
