## Rust

### One struct with each kind

`Gateway` has leaves, a composite, a collection and an `Option`:

<!-- docgen:code file=docs-examples/src/types_concept.rs symbol=Gateway -->
```rust
#[derive(Config, Debug)]
pub struct Gateway {
    #[configulator(name = "bind", default = "::1", description = "address to bind")]
    pub bind: IpAddr,

    #[configulator(name = "ports", default = "80,443", description = "listen ports")]
    pub ports: Vec<u16>,

    #[configulator(name = "retries", description = "retry count, unset by default")]
    pub retries: Option<u32>,

    #[configulator(name = "db", nested)]
    pub db: ServiceDb,

    #[configulator(name = "peers", nested)]
    pub peers: Vec<ServicePeer>,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/types_concept.rs symbol=ServiceDb -->
```rust
#[derive(Config, Debug)]
pub struct ServiceDb {
    #[configulator(
        name = "url",
        default = "postgres://db.example.com/app",
        description = "database URL"
    )]
    pub url: String,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/types_concept.rs symbol=ServicePeer -->
```rust
#[derive(Config, Debug)]
pub struct ServicePeer {
    #[configulator(name = "name", description = "peer name")]
    pub name: String,
}
```
<!-- /docgen:code -->

- `bind` is a leaf. Any type with `FromStr` is a leaf, and a file value reaches it as a string. `ports` is a `Vec` of a leaf, and `retries` is an `Option` of a leaf.
- `db` is a composite. The `nested` attribute marks a field whose type derives `Config`. Its keys are `db.url` in a file as a nested `url` key, `MYAPP_DB_URL` in the environment and `--db.url` as a flag.
- `peers` is a collection: a `Vec` of nested structs. A file sets it. The environment and the flags skip it, and `env` or `flag` on it is a compile error. A `HashMap` or `BTreeMap` of nested structs works the same way.

### Optional fields

`retries` is `None` until a layer sets it, so the program can tell unset from zero. An `Option<Struct>` is `Some` when a layer sets one of its fields, and a required field inside it is checked only then. `Option<Option<T>>` and an `Option` of a collection are compile errors. See [Require a setting](../guides/required-settings.md).

### Text types

A leaf is any type with `FromStr`, so your own types and types from other crates work. The default of such a field is parsed at every load. See [Use your own types](../guides/custom-types.md).

The full list of types, with their file, env and flag forms, is in [Supported types](../reference/types.md).
