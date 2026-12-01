use configulator::{Config, Validate};

#[derive(Config, Debug)]
pub struct Layered {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(
        name = "host",
        default = "localhost",
        description = "address to listen on"
    )]
    pub host: String,

    #[configulator(name = "port", default = "8080", description = "port to listen on")]
    pub port: u16,

    #[configulator(name = "tags", default = "a,b", description = "labels")]
    pub tags: Vec<String>,

    #[configulator(name = "workers", default = "4", description = "worker count")]
    pub workers: u32,
}

impl Validate for Layered {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}
