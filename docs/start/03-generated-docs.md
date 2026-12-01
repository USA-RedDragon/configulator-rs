## Rust

### Add the markers to the README

`configulator-cli` writes the table between the two marker lines and leaves the rest of the README alone. Put these two lines where the table should go:

```markdown
## Configuration

<!-- configulator:begin -->
<!-- configulator:end -->
```

The command reads Rust source and does not build it. Install it first, as [Install](01-install.md) shows.

### Generate the table and the sample

Pass the name of the root struct, the environment prefix that the program uses, and the files to write. `--dir` is the directory to scan for `.rs` files. It defaults to the current directory, and `target/` is skipped:

```sh
configulator --type GendocsConfig --markdown --markdown-file README.md --env-prefix MYAPP_
configulator --type GendocsConfig --sample --sample-file config.example.yaml
```

The first command replaces everything between the markers with the table. The second writes the whole sample file. Each run prints a line for a file that it changed and nothing for a file that was already current. The README in the sample app after the run:

<!-- docgen:code file=docs-examples/gendocs/README.md -->
```
# myapp

A small service that loads its configuration from defaults, a YAML file and `MYAPP_` environment variables.

## Configuration

<!-- configulator:begin -->

| Key         | Type           | Default     | Environment       | Flag          | Description                           |
|-------------|----------------|-------------|-------------------|---------------|---------------------------------------|
| `log-level` | string         | `info`      | `MYAPP_LOG_LEVEL` | `--log-level` | log level: debug, info, warn or error |
| `timeout`   | string         | `30s`       | `MYAPP_TIMEOUT`   | `--timeout`   | request timeout                       |
| `http.host` | string         | `localhost` | `MYAPP_HTTP_HOST` | `--http.host` | listen address                        |
| `http.port` | integer        | `8080`      | `MYAPP_HTTP_PORT` | `--http.port` | listen port                           |
| `db.url`    | string         |             | `MYAPP_DB_URL`    | `--db.url`    | database URL (required) (secret)      |
| `admins`    | list of string | `alice,bob` | `MYAPP_ADMINS`    | `--admins`    | users with admin rights               |

<!-- configulator:end -->

Copy `config.example.yaml` to `config.yaml` and edit it.
```
<!-- /docgen:code -->

The sample file next to it. The required secret `db.url` is commented out, so a copy of the sample stops with a required-field error until you set the value:

<!-- docgen:code file=docs-examples/gendocs/config.example.yaml -->
```yaml
# Sample configuration
# log level: debug, info, warn or error
log-level: "info"
# request timeout
timeout: "30s"
http:
  # listen address
  host: "localhost"
  # listen port
  port: 8080
db:
  # database URL
  # url: "(secret)"
# users with admin rights
admins: ["alice", "bob"]
```
<!-- /docgen:code -->

The struct behind both:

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

### Check that the files are current

`--check` changes nothing and exits 1 when a file differs from what the command would write. A current file prints nothing and exits 0:

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples --type GendocsConfig --markdown --markdown-file docs-examples/gendocs/README.md --env-prefix MYAPP_ --check 2>&1; echo \"exit status $?\"" -->
```text
exit status 0
```
<!-- /docgen:output -->

A stale README prints the command that fixes it. Here the copy in `docs-examples/gendocs/stale/` has `9090` where the struct has `8080`:

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples --type GendocsConfig --markdown --markdown-file docs-examples/gendocs/stale/README.md --env-prefix MYAPP_ --check 2>&1; echo \"exit status $?\"" -->
```text
configulator: docs-examples/gendocs/stale/README.md is out of date; run configulator --dir docs-examples --type GendocsConfig --markdown --markdown-file docs-examples/gendocs/stale/README.md --env-prefix MYAPP_
exit status 1
```
<!-- /docgen:output -->

Run the printed command to update the file.

### Rust pitfalls

**The table shows the prefix you pass.** A check without `--env-prefix` compares a table with no prefix against one with `MYAPP_`, so it reports a file that is current as stale:

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples --type GendocsConfig --markdown --markdown-file docs-examples/gendocs/README.md --check 2>&1; echo \"exit status $?\"" -->
```text
configulator: docs-examples/gendocs/README.md is out of date; run configulator --dir docs-examples --type GendocsConfig --markdown --markdown-file docs-examples/gendocs/README.md
exit status 1
```
<!-- /docgen:output -->

**A README without the markers is an error,** and the file is not changed. See [Generate docs and a sample config](../guides/generate-docs.md).

### Related pages

- [Generate docs and a sample config](../guides/generate-docs.md)
- [Check docs in CI and pre-commit](../guides/check-docs-in-ci.md)
- [The configulator command](../reference/command-line.md)
