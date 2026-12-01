## Rust

### Add the crates

The crate is `configulator-rs` and the import path is `configulator`. Pin an exact version. The pre-commit hooks and the CI workflow read that version from `Cargo.lock` and install the `configulator-cli` that matches it, so a range would let the two drift apart.

<!-- docgen:output exec="V=$(cargo pkgid -p configulator-rs | sed 's/.*[#@]//'); echo cargo add configulator-rs@=$V serde_yaml_ng clap; echo cargo add --dev configulator-rs@=$V --features testing" -->
```text
cargo add configulator-rs@=0.5.0 serde_yaml_ng clap
cargo add --dev configulator-rs@=0.5.0 --features testing
```
<!-- /docgen:output -->

- `serde_yaml_ng` reads YAML config files. Any serde format works through [`serde_loader`](../reference/builder.md), so use `toml` or `serde_json` for those formats.
- `clap` is the command-line parser. You need it in your own `Cargo.toml` only when you build a `clap::Command` for `with_cli_command`.
- The `testing` feature adds `with_env_vars` and `with_cli_args`, which let a test load a config without touching the process environment or arguments. Turn it on for tests only.

The minimum supported Rust version is <!-- docgen:cargo field=package.rust-version crate=configulator-rs -->`1.85`<!-- /docgen:cargo -->.

### Cargo features

<!-- docgen:cargo field=features crate=configulator-rs -->
| Feature | Default | Enables |
|---|---|---|
| `cli` | yes | `dep:clap`, `configulator-derive/cli` |
| `env` | yes | `configulator-derive/env` |
| `file` | yes | `dep:serde`, `configulator-derive/file` |
| `num-complex` |  | `dep:num-complex` |
| `testing` |  | `cli` |
<!-- /docgen:cargo -->

`file`, `env` and `cli` are on by default. Turn off a layer you do not use with `default-features = false` and list the layers you keep. A method of a layer that is off does not exist, so a program that calls it stops compiling.

### Install the generator

`configulator-cli` installs the `configulator` binary. It reads your source and does not build it. Install the same version as the library:

<!-- docgen:output exec="echo cargo install configulator-cli --locked --version =$(cargo pkgid -p configulator-cli | sed 's/.*[#@]//')" -->
```text
cargo install configulator-cli --locked --version =0.5.0
```
<!-- /docgen:output -->

In your own project, use the version that `Cargo.lock` has for `configulator-rs`. The pre-commit hooks do this for you, as [Check docs in CI and pre-commit](../guides/check-docs-in-ci.md) shows.

### Related pages

- [Your first config](02-first-config.md)
- [Generated docs](03-generated-docs.md)
- [The configulator command](../reference/command-line.md)
