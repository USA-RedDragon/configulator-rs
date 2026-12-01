## Rust

### The corpus runner

`configulator-rs` runs the shared conformance corpus from `configulator/tests/corpus.rs`. The test finds the spec directory in `CONFIGULATOR_SPEC_DIR`, runs every directory under `cases/`, and fails on a case that does not pass. A case named in `skip-rust.txt` is skipped, and that file is empty for this release. If `CONFIGULATOR_SPEC_DIR` is not set and no sibling checkout exists, the test prints `SKIP` and passes, so set the variable when you want the corpus to run. When the variable is set, a missing or empty `cases/` directory fails the test.

CI checks out the Go repository at a pinned commit, so a change to the spec on the Go default branch never breaks Rust CI by itself:

<!-- docgen:code file=.github/workflows/ci.yaml region=corpus-checkout -->
```yaml
- name: Checkout configulator (SPEC owner)
  uses: actions/checkout@d23441a48e516b6c34aea4fa41551a30e30af803 # v6.1.0
  with:
    repository: USA-RedDragon/configulator
    ref: ee63c5d2ef638250e59b541c7716a6ed6fd5eecb
    path: spec-repo
```
<!-- /docgen:code -->

It then fails unless `spec/SPEC_VERSION` of that checkout equals the version that the workflow pins:

<!-- docgen:code file=.github/workflows/ci.yaml region=corpus-version -->
```yaml
EXPECTED_SPEC_VERSION: 0.4.2
```
<!-- /docgen:code -->

A change to the spec moves the commit and the version together, once the corpus job passes. To run the corpus on your machine, check out the Go repository at that commit and point the variable at its `spec` directory:

<!-- docgen:code file=.github/workflows/ci.yaml region=corpus-run -->
```yaml
- name: Run corpus
  run: |
    CONFIGULATOR_SPEC_DIR="$PWD/spec-repo/spec" \
      cargo test --features testing --test corpus -- --nocapture
```
<!-- /docgen:code -->

### Where Rust differs

The spec records these as divergences of the language and its libraries. They are not bugs:

- **A failed load returns no partial config.** The result is `Result<C, ConfigulatorError>`, so an error carries no config. The spec rule is that a failing layer contributes nothing, and Rust has no way to return the layers that did load.
- **One `FileLoader` reads every path.** Go picks a decoder by file extension. Rust uses the loader you pass to `FileOptions::new`, for `config.yaml` and `config.json` alike. To accept two formats, write a loader that picks by content or by path.
- **Negative durations are rejected.** `configulator::Duration` is unsigned, so `-1h` is a parse error.
- **A list flag repeats and does not split commas.** `--admins alice --admins bob` gives two elements. `--admins alice,bob` gives one element, `alice,bob`. Lists from the environment and from defaults still split on the array separator.
- **File keys are case sensitive,** and unknown keys are an error with the full path of the key, because the derive sets `deny_unknown_fields` on the shadow. `#[configulator(allow_unknown_fields)]` turns that off.

### Related pages

- [Derive attributes](../reference/attributes.md)
- [Builder methods](../reference/builder.md)
- [Errors](../reference/errors.md)
