use configulator::{Config, Validate};

#[derive(Config, Debug)]
pub struct Names {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(default = "10", description = "connection limit")]
    pub max_conns: u32,

    #[configulator(name = "http", nested)]
    pub http: NamesHttp,

    #[configulator(name = "cache", env = "CACHE_SERVER", flag = "cache-server", nested)]
    pub cache: NamesCache,
}

#[derive(Config, Debug)]
pub struct NamesHttp {
    #[configulator(
        name = "listen-port",
        short = 'p',
        default = "8080",
        description = "port to listen on"
    )]
    pub listen_port: u16,
}

#[derive(Config, Debug)]
pub struct NamesCache {
    #[configulator(
        name = "addr",
        default = "localhost:6379",
        description = "cache address"
    )]
    pub addr: String,
}

#[derive(Config, Debug)]
pub struct ReservedH {
    #[configulator(name = "host", short = 'h', default = "localhost")]
    pub host: String,
}

#[derive(Config, Debug)]
pub struct ReservedV {
    #[configulator(name = "verbose", short = 'V', default = "false")]
    pub verbose: bool,
}

impl Validate for Names {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}
