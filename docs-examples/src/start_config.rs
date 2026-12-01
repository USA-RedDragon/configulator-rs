use configulator::{Config, Validate};

/// The configuration of the first-config tutorial.
#[derive(Config, Debug)]
pub struct StartConfig {
    #[configulator(
        name = "log-level",
        default = "info",
        description = "log level: debug, info, warn or error"
    )]
    pub log_level: String,

    #[configulator(name = "http", nested)]
    pub http: StartHttp,
}

#[derive(Config, Debug)]
pub struct StartHttp {
    #[configulator(
        name = "host",
        default = "localhost",
        description = "address to listen on"
    )]
    pub host: String,

    #[configulator(name = "port", default = "8080", description = "port to listen on")]
    pub port: u16,
}

impl Validate for StartConfig {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        match self.log_level.as_str() {
            "debug" | "info" | "warn" | "error" => Ok(()),
            other => Err(format!("invalid log level {other:?}").into()),
        }
    }
}
