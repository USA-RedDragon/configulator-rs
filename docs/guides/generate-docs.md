## Rust

### What the derive gives you and what the command gives you

`#[derive(Config)]` writes the loader. It also adds three methods that work at run time, with no extra tool. They render the same documents as the command, from the same field list:

- `Configulator::<C>::json_schema()` returns the JSON Schema.
- `Configulator::<C>::sample_config()` returns the commented YAML sample.
- `config.print_config()` returns one `path = value` line per field, with secrets as `(redacted)`.

<!-- docgen:code file=docs-examples/examples/gendocs-runtime.rs symbol=main -->
```rust
fn main() {
    let sample = Configulator::<GendocsConfig>::sample_config();
    println!("sample_config():");
    println!("{}", sample.lines().take(3).collect::<Vec<_>>().join("\n"));
    let schema = Configulator::<GendocsConfig>::json_schema();
    println!("json_schema():");
    println!("{}", schema.lines().take(3).collect::<Vec<_>>().join("\n"));
    let defaults = Configulator::<GendocsConfig>::defaults_only().expect("defaults parse");
    println!("print_config():");
    print!("{}", defaults.print_config());
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=gendocs-runtime -->
```text
sample_config():
# Sample configuration
# log level: debug, info, warn or error
log-level: "info"
json_schema():
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "additionalProperties": false,
print_config():
log-level = info
timeout = 30s
http.host = localhost
http.port = 8080
db.url = (redacted)
admins = [alice bob]
```
<!-- /docgen:output -->

`configulator-cli` reads the `.rs` files of your crate and prints the same schema and sample, plus the Markdown table, as text or into a file. It does not build or run your program, so it works in a pre-commit hook or a CI step before anything compiles. Use the methods when the program serves or prints its own schema. Use the command to keep files in the repository current.

The command rebuilds the field list from source. The crate's golden tests keep its schema and sample output in step with the derive's. A struct it cannot read, such as one that the derive would reject, is an error and nothing is printed.

### Declare the config

The guide documents this struct. `db.url` is required and secret, so the documents mark it as required and leave its value out:

<!-- docgen:code file=docs-examples/src/gendocs.rs symbol=GendocsConfig -->
```rust
#[derive(Config, Debug)]
pub struct GendocsConfig {
    #[configulator(
        name = "log-level",
        default = "info",
        description = "log level: debug, info, warn or error"
    )]
    pub log_level: String,

    #[configulator(name = "timeout", default = "30s", description = "request timeout")]
    pub timeout: Duration,

    #[configulator(name = "http", nested)]
    pub http: GendocsHttp,

    #[configulator(name = "db", nested)]
    pub db: GendocsDb,

    #[configulator(
        name = "admins",
        default = "alice,bob",
        description = "users with admin rights"
    )]
    pub admins: Vec<String>,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/gendocs.rs symbol=GendocsDb -->
```rust
#[derive(Config, Debug)]
pub struct GendocsDb {
    #[configulator(name = "url", required, secret, description = "database URL")]
    pub url: String,
}
```
<!-- /docgen:code -->

### Run the command by hand

`--type` is the name of the root struct alone. `--dir` is the crate directory to scan, `.` by default, and `target/` is skipped. Without a file flag, the output goes to standard output. The table, with the prefix that the program uses:

<!-- docgen:output crate=configulator-cli bin=configulator args="--dir docs-examples --type GendocsConfig --markdown --env-prefix MYAPP_" -->
```text
# Configuration

| Key         | Type           | Default     | Environment       | Flag          | Description                           |
|-------------|----------------|-------------|-------------------|---------------|---------------------------------------|
| `log-level` | string         | `info`      | `MYAPP_LOG_LEVEL` | `--log-level` | log level: debug, info, warn or error |
| `timeout`   | string         | `30s`       | `MYAPP_TIMEOUT`   | `--timeout`   | request timeout                       |
| `http.host` | string         | `localhost` | `MYAPP_HTTP_HOST` | `--http.host` | listen address                        |
| `http.port` | integer        | `8080`      | `MYAPP_HTTP_PORT` | `--http.port` | listen port                           |
| `db.url`    | string         |             | `MYAPP_DB_URL`    | `--db.url`    | database URL (required) (secret)      |
| `admins`    | list of string | `alice,bob` | `MYAPP_ADMINS`    | `--admins`    | users with admin rights               |
```
<!-- /docgen:output -->

Add `--markdown-file README.md` to write the table between the markers, and `--sample-file config.example.yaml` to write the sample. The first run on a README that has the markers:

```markdown
<!-- configulator:begin -->
<!-- configulator:end -->
```

The command replaces what is between them and keeps the markers and the rest of the file. A file with no `configulator:begin` line, or with two, is an error and is not changed. A sample file is created when it does not exist. Neither write happens when the content is unchanged.

### Sample formats and the schema

`--format` picks the sample syntax: `yaml` (the default, with comments), `json` or `toml`. JSON and TOML have no comments, and a secret has no key at all.

<!-- docgen:output crate=configulator-cli bin=configulator args="--dir docs-examples --type GendocsConfig --sample --format json" -->
```text
{
  "log-level": "info",
  "timeout": "30s",
  "http": {
    "host": "localhost",
    "port": 8080
  },
  "db": {},
  "admins": [
    "alice",
    "bob"
  ]
}
```
<!-- /docgen:output -->

<!-- docgen:output crate=configulator-cli bin=configulator args="--dir docs-examples --type GendocsConfig --sample --format toml" -->
```text
log-level = "info"
timeout = "30s"
admins = ["alice", "bob"]

[http]
host = "localhost"
port = 8080

[db]
```
<!-- /docgen:output -->

`--schema` prints the JSON Schema. An editor can use it to complete and check a config file:

<!-- docgen:output crate=configulator-cli bin=configulator args="--dir docs-examples --type GendocsConfig --schema" -->
```text
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "additionalProperties": false,
  "properties": {
    "admins": {
      "default": [
        "alice",
        "bob"
      ],
      "description": "users with admin rights",
      "items": {
        "type": "string"
      },
      "type": "array"
    },
    "db": {
      "additionalProperties": false,
      "properties": {
        "url": {
          "description": "database URL",
          "type": "string"
        }
      },
      "required": [
        "url"
      ],
      "type": "object"
    },
    "http": {
      "additionalProperties": false,
      "properties": {
        "host": {
          "default": "localhost",
          "description": "listen address",
          "type": "string"
        },
        "port": {
          "default": 8080,
          "description": "listen port",
          "type": "integer"
        }
      },
      "type": "object"
    },
    "log-level": {
      "default": "info",
      "description": "log level: debug, info, warn or error",
      "type": "string"
    },
    "timeout": {
      "default": "30s",
      "description": "request timeout",
      "type": "string"
    }
  },
  "title": "Configuration",
  "type": "object"
}
```
<!-- /docgen:output -->

The file written by `--sample-file` takes the same `--format`.

### Run it from a build script, an xtask or pre-commit

A Rust workspace has no `go generate`, so nothing runs the command for you. Pick one place to run it:

- **An xtask or a build script.** Run the `configulator` binary with `std::process::Command`. This xtask updates both files, or checks them when it gets `check`. It runs `configulator` from the `PATH`, or the program in `CONFIGULATOR`:

<!-- docgen:code file=docs-examples/examples/gendocs-xtask.rs -->
```rust
use std::process::{Command, ExitCode};

const TARGETS: [(&str, &[&str]); 2] = [
    (
        "README.md",
        &[
            "--markdown",
            "--markdown-file",
            "README.md",
            "--env-prefix",
            "MYAPP_",
        ],
    ),
    (
        "config.example.yaml",
        &["--sample", "--sample-file", "config.example.yaml"],
    ),
];

fn main() -> ExitCode {
    let check = std::env::args().nth(1).as_deref() == Some("check");
    let program = std::env::var("CONFIGULATOR").unwrap_or_else(|_| "configulator".into());
    let mut status = ExitCode::SUCCESS;
    for (file, args) in TARGETS {
        let mut command = Command::new(&program);
        command.args(["--type", "GendocsConfig"]).args(args);
        if check {
            command.arg("--check");
        }
        match command.status() {
            Ok(s) if s.success() => {}
            Ok(_) => status = ExitCode::FAILURE,
            Err(e) => {
                eprintln!("xtask: cannot run {program} for {file}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    status
}
```
<!-- /docgen:code -->

  A build script runs with the package directory as its working directory, and it can make the same calls. Prefer an xtask, so that an ordinary build does not rewrite tracked files.
- **pre-commit.** The repository ships hooks that install the matching version for you. See [Check docs in CI and pre-commit](check-docs-in-ci.md).
- **By hand,** after each change to the struct.

### Rust pitfalls

**A bad declaration stops the command.** It rejects the declarations that the derive rejects, so it never documents a struct that does not compile. The message names the type and the field, and the exit status is 1:

<!-- docgen:code file=docs-examples/gendocs/bad/empty_default.rs -->
```rust
use configulator::Config;

#[derive(Config)]
struct EmptyDefault {
    #[configulator(name = "user", default = "")]
    user: String,
}

fn main() {}
```
<!-- /docgen:code -->

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples/gendocs/bad --type EmptyDefault --sample 2>&1; echo \"exit status $?\"" -->
```text
configulator: EmptyDefault.user: empty default; remove it, the field's zero value is used without a default
exit status 1
```
<!-- /docgen:output -->

**A type the command cannot find is an error:**

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples --type Nope --schema 2>&1; echo \"exit status $?\"" -->
```text
configulator: type Nope not found in the scanned tree
exit status 1
```
<!-- /docgen:output -->

**A wrong format is rejected before anything is written:**

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples --type GendocsConfig --sample --format xml 2>&1; echo \"exit status $?\"" -->
```text
configulator: --format must be yaml, json or toml (got "xml")
exit status 2
```
<!-- /docgen:output -->

**The table shows the names you pass.** Use the same `--env-prefix`, `--env-separator` and `--flag-separator` as the program. The defaults are no prefix, `_` and `.`.

### Related pages

- [Check docs in CI and pre-commit](check-docs-in-ci.md)
- [The generator](../concepts/generator.md)
- [The configulator command](../reference/command-line.md)
- [Derive attributes](../reference/attributes.md)
