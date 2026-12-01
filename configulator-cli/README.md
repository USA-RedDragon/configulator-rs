# configulator-cli

Prints a JSON Schema, sample config, or Markdown table of options for a [`configulator-rs`](https://crates.io/crates/configulator-rs) `#[derive(Config)]` struct.
It reads your source code instead of compiling it, so you don't need to add anything to your app.

```sh
cargo install configulator-cli
configulator --type AppConfig --schema > appconfig.schema.json
configulator --type AppConfig --sample > config.sample.yaml
configulator --type AppConfig --sample --format toml > config.sample.toml
configulator --type AppConfig --markdown >> README.md
```

Run it from your crate's directory, or pass `--dir`.

See [the configulator command](https://usa-reddragon.github.io/configulator/latest/reference/rust/command-line.html) for every flag, the pre-commit hooks and the check mode, and [Generate docs](https://usa-reddragon.github.io/configulator/latest/guides/generate-docs.html) and [Check docs in CI](https://usa-reddragon.github.io/configulator/latest/guides/check-docs-in-ci.html) for how to use it.
