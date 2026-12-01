use configulator::{Config, Validate};

#[derive(Config, Debug)]
pub struct ToolConfig {
    #[configulator(
        name = "port",
        short = 'p',
        default = "8080",
        description = "port to listen on"
    )]
    pub port: u16,

    #[configulator(name = "db", nested)]
    pub db: Db,
}

#[derive(Config, Debug)]
pub struct Db {
    #[configulator(
        name = "url",
        default = "sqlite://example.db",
        description = "database URL"
    )]
    pub url: String,
}

impl Validate for ToolConfig {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}
