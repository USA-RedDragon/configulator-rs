use configulator::Config;

#[derive(Config, Debug)]
pub struct StartRequired {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(name = "db", nested)]
    pub db: StartDb,
}

#[derive(Config, Debug)]
pub struct StartDb {
    #[configulator(name = "url", required, secret, description = "database URL")]
    pub url: String,
}

impl configulator::Validate for StartRequired {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}
