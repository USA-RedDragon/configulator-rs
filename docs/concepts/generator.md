## Rust

### The derive is the generator

In Rust the generator is the derive macro. `#[derive(Config)]` runs inside `rustc` on each build, so there is no generate step to run and no generated file to commit. Nothing goes stale when you change the struct, because the loading code is rebuilt with the struct.

What the derive writes for a struct `AppConfig`:

- **A shadow struct,** named `__AppConfigShadow`, in which every field is an `Option`. Each layer fills a shadow. A field is set when its `Option` is `Some`, so a value equal to the default or to zero still counts as set. The layers are merged by presence, and one last step builds the real struct.
- **An implementation of `HasShadow`,** the trait that ties the struct to its shadow. It holds the functions that apply defaults, merge a layer, build the struct and record where each value came from. The trait is public so that your own `FileLoader` can name it as a bound. Its methods are hidden and are not API.
- **`fields()`,** the list of every key with its name, type, default, description, `required` and `secret` flags and shorthand. The loader builds the clap flags from this list when it loads. The schema, the sample and the table also render from it.
- **`print_config()`,** which returns one `path = value` line per field and shows `secret` fields as `(redacted)`.

There is no reflection at run time. The code that assigns each field is ordinary compiled code.

### Declaration errors are compile errors

A mistake in an attribute fails the build with a message at the field. For an empty default:

<!-- docgen:code file=configulator/tests/ui/empty-default.rs -->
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

<!-- docgen:code file=configulator/tests/ui/empty-default.stderr -->
```
error: empty default; remove it, the field's zero value is used without a default
 --> tests/ui/empty-default.rs:5:45
  |
5 |     #[configulator(name = "user", default = "")]
  |                                             ^^
```
<!-- /docgen:code -->

Two fields of one struct that use the same shorthand:

<!-- docgen:code file=configulator/tests/ui/short-duplicate.stderr -->
```
error: short = 'p' is already used by field "listen"
 --> tests/ui/short-duplicate.rs:9:5
  |
9 |     peer: u16,
  |     ^^^^
```
<!-- /docgen:code -->

A shorthand that the config file flag already uses:

<!-- docgen:code file=configulator/tests/ui/short-config.stderr -->
```
error: short = 'c' is the --config shorthand; pick another, or set #[configulator(config_shorthand = "...")] to the shorthand FileOptions uses ("" if the app has no config file)
 --> tests/ui/short-config.rs:6:5
  |
6 |     concurrency: u32,
  |     ^^^^^^^^^^^
```
<!-- /docgen:code -->

Two names that collide once case and `-` and `_` are folded:

<!-- docgen:code file=configulator/tests/ui/collision.stderr -->
```
error: config names "my-name" and "my_name" collide under case and -/_ folding
 --> tests/ui/collision.rs:3:10
  |
3 | #[derive(Config)]
  |          ^^^^^^
  |
  = note: this error originates in the derive macro `Config` (in Nightly builds, run with -Z macro-backtrace for more info)
```
<!-- /docgen:code -->

These files are the expected output of the `trybuild` tests in `configulator/tests/ui.rs`. Each test compiles a bad struct and compares the compiler's message with the `.stderr` file, so the messages on this page change with the code. [Derive attributes](../reference/attributes.md) lists every compile error.

### Defaults are parsed at load

The derive reads a default as a string literal. It does not parse the string, because a field type can have its own `FromStr`, and a derive cannot run it. A default that does not parse compiles and fails on every load. The error names the field and gives `default tag` as the source:

<!-- docgen:code file=docs-examples/src/generator.rs symbol=BadDefault -->
```rust
#[derive(Config, Debug)]
pub struct BadDefault {
    #[configulator(name = "port", default = "eighty", description = "port to listen on")]
    pub port: u16,
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=generator-default -->
```text
error: port: cannot parse "eighty" from default tag: invalid digit found in string
```
<!-- /docgen:output -->

Put a load of the defaults in a unit test, so that a bad default fails in CI and not in production: `Configulator::<AppConfig>::defaults_only()` parses every default and checks no `required` field.

### The command parses source separately

`configulator-cli` does not use the derive. It reads your `.rs` files with `syn`, finds the struct by name and rebuilds the same field list from the attributes. It reuses the library's renderers for the schema, the sample and the table, so the output matches `json_schema()`, `sample_config()` and the library's table.

Two copies of the attribute rules would drift, so tests tie them together. The Go generator's output for the same config is the expected value: the library's `configulator/tests/generated.rs` compares against the files in `configulator/tests/golden/`, and the command's own tests compare its samples with the same Go output. The command also rejects the declarations that the derive rejects, with the derive's reasons, so it never documents a struct that does not compile. See [Generate docs and a sample config](../guides/generate-docs.md).

### Related pages

- [Generate docs and a sample config](../guides/generate-docs.md)
- [Your first config](../start/02-first-config.md)
- [Derive attributes](../reference/attributes.md)
- [Errors](../reference/errors.md)
