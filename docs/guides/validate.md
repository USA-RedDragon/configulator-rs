## Rust

### 1. Implement `Validate`

`Configulator::load()` requires the config type to implement `Validate`. The hook returns `Result<(), Box<dyn Error + Send + Sync>>`. This one rejects a privileged port and a certificate without a key, and returns its own error type:

<!-- docgen:code file=docs-examples/src/validate_app.rs symbol=ValidationFailure -->
```rust
#[derive(Debug)]
pub struct ValidationFailure {
    pub field: &'static str,
    pub reason: &'static str,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/validate_app.rs symbol="impl Validate for ValidateApp" -->
```rust
impl Validate for ValidateApp {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self.http.port < 1024 {
            return Err(Box::new(ValidationFailure {
                field: "http.port",
                reason: "must be 1024 or higher",
            }));
        }
        if self.tls.cert.is_empty() != self.tls.key.is_empty() {
            return Err(Box::new(ValidationFailure {
                field: "tls",
                reason: "cert and key must be set together",
            }));
        }
        Ok(())
    }
}
```
<!-- /docgen:code -->

A type with nothing to check implements the trait with `Ok(())`. A missing impl is a compile error at the `load()` call, because of the trait bound.

### 2. Load and handle the error

`load()` runs the hook after the required check. A failure comes back as `ConfigulatorError::ValidationError(Box<dyn Error + Send + Sync>)`. No config is returned with it. The `Display` text is the hook's message prefixed with `validation error: `, and `downcast_ref` on the boxed error gives your own type back:

<!-- docgen:code file=docs-examples/examples/validate-guide.rs region=run -->
```rust
fn run(env: HashMap<String, String>, skip_validation: bool) {
    let loader = Configulator::<ValidateApp>::new()
        .with_environment_variables(options())
        .with_env_vars(env);
    let loaded = if skip_validation {
        loader.load_without_validation()
    } else {
        loader.load()
    };
    match loaded {
        Ok(cfg) => print!("{}", cfg.print_config()),
        Err(ConfigulatorError::ValidationError(inner)) => {
            if let Some(failure) = inner.downcast_ref::<ValidationFailure>() {
                println!("field {} failed validation", failure.field);
            }
            println!("error: {}", ConfigulatorError::ValidationError(inner));
        }
        Err(e) => println!("error: {e}"),
    }
}
```
<!-- /docgen:code -->

With the token set and no other setting, the defaults pass:

<!-- docgen:output crate=docs-examples example=validate-guide -->
```text
token = (redacted)
http.host = localhost
http.port = 8080
tls.cert = 
tls.key = 
```
<!-- /docgen:output -->

`MYAPP_HTTP_PORT=80` breaks the first rule:

<!-- docgen:output crate=docs-examples example=validate-guide args="port" -->
```text
field http.port failed validation
error: validation error: http.port: must be 1024 or higher
```
<!-- /docgen:output -->

`MYAPP_TLS_CERT` without a key breaks the second:

<!-- docgen:output crate=docs-examples example=validate-guide args="tls" -->
```text
field tls failed validation
error: validation error: tls: cert and key must be set together
```
<!-- /docgen:output -->

### 3. Skip validation

`load_without_validation()` runs every layer and every other check, and skips the hook. Here the same bad port loads:

<!-- docgen:output crate=docs-examples example=validate-guide args="skip" -->
```text
token = (redacted)
http.host = localhost
http.port = 80
tls.cert = 
tls.key = 
```
<!-- /docgen:output -->

### Validate and required

The required check runs first, and it runs when validation is skipped. With no token, the load fails with the required error, and `validate` never runs:

<!-- docgen:output crate=docs-examples example=validate-guide args="required" -->
```text
error: token: required but not set by any layer
```
<!-- /docgen:output -->

### Rust pitfalls

**A default that breaks a rule.** The hook sees defaults too. This config has `default = "80"` on a port that the rule rejects, so every load fails, whatever the file, the environment and the flags say about other fields:

<!-- docgen:code file=docs-examples/examples/validate-guide.rs region=bad-default -->
```rust
fn bad_default() {
    match Configulator::<ValidateBadDefault>::new().load() {
        Ok(cfg) => print!("{}", cfg.print_config()),
        Err(e) => println!("error: {e}"),
    }
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=validate-guide args="bad-default" -->
```text
error: validation error: port: must be 1024 or higher
```
<!-- /docgen:output -->

**Expecting a config next to the error.** `load()` returns `Result<C, ConfigulatorError>`. On a validation error there is no `C`. Call `load_without_validation()` when a tool must inspect a config that fails its rules.

**A string error loses its type.** `Err(format!(...).into())` works, and `downcast_ref` to a type you own then finds nothing. Return a named error type when the caller needs to branch on the failure.

### Related

- [Errors](../reference/errors.md) for `ValidationError` and the other variants.
- [Builder methods](../reference/builder.md) for `load`, `load_without_validation` and `load_with_report`.
- [Require a setting](required-settings.md) for the check that runs before validation.
