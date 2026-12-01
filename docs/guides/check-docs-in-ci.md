## Rust

### Run `--check` by hand

`--check` works with `--markdown-file` and `--sample-file`. Add it to the command that writes the file. It changes nothing, prints nothing for a current file, and exits 1 with the command that fixes a stale one. The copies in `docs-examples/gendocs/stale/` have `9090` where the struct has `8080`:

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples --type GendocsConfig --markdown --markdown-file docs-examples/gendocs/stale/README.md --env-prefix MYAPP_ --check 2>&1; echo \"exit status $?\"" -->
```text
configulator: docs-examples/gendocs/stale/README.md is out of date; run configulator --dir docs-examples --type GendocsConfig --markdown --markdown-file docs-examples/gendocs/stale/README.md --env-prefix MYAPP_
exit status 1
```
<!-- /docgen:output -->

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples --type GendocsConfig --sample --sample-file docs-examples/gendocs/stale/config.example.yaml --check 2>&1; echo \"exit status $?\"" -->
```text
configulator: docs-examples/gendocs/stale/config.example.yaml is out of date; run configulator --dir docs-examples --type GendocsConfig --sample --sample-file docs-examples/gendocs/stale/config.example.yaml
exit status 1
```
<!-- /docgen:output -->

The real files are current:

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples --type GendocsConfig --sample --sample-file docs-examples/gendocs/config.example.yaml --check 2>&1; echo \"exit status $?\"" -->
```text
exit status 0
```
<!-- /docgen:output -->

### Exit codes

- **0:** every checked file is current.
- **1:** a file is stale, or any other error, such as a type the command cannot find, a README with no markers, or a struct that the derive would reject.
- **2:** bad usage, such as `--check` with no file to check:

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples --type GendocsConfig --markdown --check 2>&1; echo \"exit status $?\"" -->
```text
configulator: --check needs --markdown-file or --sample-file
exit status 2
```
<!-- /docgen:output -->

So a status of 1 does not always mean a stale file. Read the message. A struct that the derive rejects stops the command with the derive's reason, and the same struct would fail to compile:

<!-- docgen:code file=docs-examples/gendocs/bad/duplicate_short.rs -->
```rust
use configulator::Config;

#[derive(Config)]
struct DuplicateShort {
    #[configulator(name = "listen", short = 'p')]
    listen: u16,

    #[configulator(name = "peer", short = 'p')]
    peer: u16,
}
```
<!-- /docgen:code -->

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples/gendocs/bad --type DuplicateShort --sample --sample-file docs-examples/gendocs/bad/none.yaml --check 2>&1; echo \"exit status $?\"" -->
```text
configulator: DuplicateShort.peer: short = 'p' is already used by field "listen"
exit status 1
```
<!-- /docgen:output -->

The command also rejects flags that would clash when the program loads: two with one name or shorthand, or one that takes `--config`, `-c`, `--help` or `-h`.

### Add pre-commit hooks

The repository ships two hooks in `.pre-commit-hooks.yaml`:

<!-- docgen:code file=.pre-commit-hooks.yaml -->
```yaml
- id: configulator-markdown
  name: configulator markdown
  description: Render the config reference table into a Markdown file between configulator markers.
  entry: scripts/pre-commit-configulator.sh --markdown
  language: script
  pass_filenames: false
  files: '\.(rs|md)$'
- id: configulator-sample
  name: configulator sample
  description: Write a sample config file, such as config.example.yaml.
  entry: scripts/pre-commit-configulator.sh --sample
  language: script
  pass_filenames: false
  files: '\.(rs|ya?ml)$'
```
<!-- /docgen:code -->

Each hook runs `scripts/pre-commit-configulator.sh`. It reads the `configulator-rs` version from `Cargo.lock`, installs that `configulator-cli` into `~/.cache/configulator-cli/<version>` the first time, and runs it with your `args`:

<!-- docgen:code file=scripts/pre-commit-configulator.sh -->
```sh
#!/usr/bin/env bash
set -euo pipefail

if [[ ! -f Cargo.lock ]]; then
  echo "configulator: no Cargo.lock in $PWD" >&2
  exit 1
fi
version=$(awk '/^name = "configulator-rs"$/ { found = 1; next } found && /^version = / { gsub(/"/, "", $3); print $3; exit }' Cargo.lock)
if [[ -z $version ]]; then
  echo "configulator: configulator-rs is not in Cargo.lock" >&2
  exit 1
fi

root=${XDG_CACHE_HOME:-$HOME/.cache}/configulator-cli/$version
if [[ ! -x $root/bin/configulator ]]; then
  cargo install --quiet --locked --root "$root" --version "=$version" configulator-cli
fi
exec "$root/bin/configulator" "$@"
```
<!-- /docgen:code -->

Use the repository tag that matches the `configulator-rs` version in your `Cargo.lock` as `rev`, and pass the same flags as your generation step:

<!-- docgen:output exec="printf 'repos:\n  - repo: https://github.com/USA-RedDragon/configulator-rs\n    rev: v%s\n    hooks:\n      - id: configulator-sample\n        args: [--type, AppConfig, --sample-file, config.example.yaml]\n      - id: configulator-markdown\n        args: [--type, AppConfig, --markdown-file, README.md, --env-prefix, MYAPP_]\n' $(cargo pkgid -p configulator-rs | sed 's/.*[#@]//')" -->
```text
repos:
  - repo: https://github.com/USA-RedDragon/configulator-rs
    rev: v0.5.3
    hooks:
      - id: configulator-sample
        args: [--type, AppConfig, --sample-file, config.example.yaml]
      - id: configulator-markdown
        args: [--type, AppConfig, --markdown-file, README.md, --env-prefix, MYAPP_]
```
<!-- /docgen:output -->

Without `--check`, a hook that changes a file fails the commit. Stage the change and commit again. Add `--check` to an `args` list to fail without writing. The hooks run only when a `.rs`, `.md` or `.yaml` file changes.

### Check in GitHub Actions

A plain step needs a checkout, a Rust toolchain and the same version as `Cargo.lock`. This job reads the version from the lock file, installs the command and runs both checks:

```yaml
jobs:
  config-docs:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - name: Install configulator-cli
        run: |
          version=$(awk '/^name = "configulator-rs"$/ { found = 1; next } found && /^version = / { gsub(/"/, "", $3); print $3; exit }' Cargo.lock)
          cargo install configulator-cli --locked --version "=${version}"
      - run: configulator --type AppConfig --markdown --markdown-file README.md --env-prefix MYAPP_ --check
      - run: configulator --type AppConfig --sample --sample-file config.example.yaml --check
```

### Use the reusable workflow

The [configulator-docs reusable workflow](https://github.com/USA-RedDragon/reusable-actions#configulator-docs-workflow) with `language: rust` installs the `configulator-cli` that matches `Cargo.lock`. It needs `configulator-rs` 0.2.2 or later. Pass the same prefix and separators as the program:

```yaml
jobs:
  config-docs:
    permissions:
      contents: read
    uses: USA-RedDragon/reusable-actions/.github/workflows/configulator-docs.yaml@v2
    with:
      language: rust
      type: AppConfig
      env-prefix: MYAPP_
      env-separator: _
      app-id: ${{ vars.AUTO_COMMIT_APP_ID }}
    secrets:
      app-key: ${{ secrets.AUTO_COMMIT_APP_KEY }}
```

It generates in a read-only job and commits from a second job that runs no repository code. The job that holds the app token does not run `cargo install`, tests or build scripts. The inputs `dir`, `file`, `sample-file`, `sample-format`, `flag-separator` and `working-directory` change where it looks and what it writes. `version` overrides the version from `Cargo.lock`.

### Rust pitfalls

**A command version that differs from `Cargo.lock`.** The command renders with the version it was built from. An older or newer one can print a different table or sample than the library the program links, so the check fails or passes for the wrong reason. Install `=<version>` from the lock file, as the hook script and the workflow do, and let Renovate bump both together.

**Prefix and separator flags that differ from the program.** The table shows the names you pass. A check without the program's `--env-prefix` reports a current file as stale:

<!-- docgen:output exec="cargo run -q --locked -p configulator-cli -- --dir docs-examples --type GendocsConfig --markdown --markdown-file docs-examples/gendocs/README.md --check 2>&1; echo \"exit status $?\"" -->
```text
configulator: docs-examples/gendocs/README.md is out of date; run configulator --dir docs-examples --type GendocsConfig --markdown --markdown-file docs-examples/gendocs/README.md
exit status 1
```
<!-- /docgen:output -->

**Commit the generated files.** The check compares the working tree, so output that is not committed passes locally and fails in CI.

**Forks cannot push.** The reusable workflow fails a fork's pull request instead of committing to it, so the contributor runs the command and commits the result.

### Related pages

- [Generate docs and a sample config](generate-docs.md)
- [The generator](../concepts/generator.md)
- [The configulator command](../reference/command-line.md)
