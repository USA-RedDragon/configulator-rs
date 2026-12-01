/// A struct field without `nested` is read as a scalar, so the build asks
/// for `FromStr`:
///
/// ```compile_fail,E0277
/// use configulator::Config;
///
/// #[derive(Config, Debug)]
/// pub struct Inner {
///     #[configulator(name = "port", default = "8080")]
///     pub port: u16,
/// }
///
/// #[derive(Config, Debug)]
/// pub struct Outer {
///     #[configulator(name = "inner")]
///     pub inner: Inner,
/// }
/// ```
pub mod missing_nested {}

/// `load()` needs `Validate`, so a config type without an impl does not
/// build:
///
/// ```compile_fail,E0277
/// use configulator::{Config, Configulator};
///
/// #[derive(Config, Debug)]
/// pub struct Plain {
///     #[configulator(name = "port", default = "8080")]
///     pub port: u16,
/// }
///
/// let _ = Configulator::<Plain>::new().load();
/// ```
pub mod missing_validate {}
