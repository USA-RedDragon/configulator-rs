use configulator::{Config, Validate};

#[derive(Config, Debug)]
pub struct RequiredApp {
    #[configulator(name = "region", required, description = "cloud region")]
    pub region: String,

    #[configulator(
        name = "zone",
        required,
        default = "a",
        description = "zone inside the region"
    )]
    pub zone: String,

    #[configulator(name = "db", nested)]
    pub db: RequiredDb,

    #[configulator(name = "cache", nested)]
    pub cache: Option<RequiredCache>,

    #[configulator(name = "servers", nested)]
    pub servers: Vec<RequiredServer>,
}

#[derive(Config, Debug)]
pub struct RequiredDb {
    #[configulator(name = "url", required, description = "database URL")]
    pub url: String,

    #[configulator(
        name = "pool",
        default = "10",
        description = "connections to keep open"
    )]
    pub pool: u32,
}

#[derive(Config, Debug)]
pub struct RequiredCache {
    #[configulator(name = "addr", required, description = "cache address")]
    pub addr: String,

    #[configulator(name = "ttl", default = "5m", description = "entry lifetime")]
    pub ttl: String,
}

#[derive(Config, Debug)]
pub struct RequiredServer {
    #[configulator(name = "addr", required, description = "server address")]
    pub addr: String,

    #[configulator(name = "weight", default = "1", description = "load share")]
    pub weight: u8,
}

impl Validate for RequiredApp {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}
