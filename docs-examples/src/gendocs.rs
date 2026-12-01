use configulator::{Config, Duration};

/// The configuration that the generate-docs guides document.
#[derive(Config, Debug)]
pub struct GendocsConfig {
    #[configulator(
        name = "log-level",
        default = "info",
        description = "log level: debug, info, warn or error"
    )]
    pub log_level: String,

    #[configulator(name = "timeout", default = "30s", description = "request timeout")]
    pub timeout: Duration,

    #[configulator(name = "http", nested)]
    pub http: GendocsHttp,

    #[configulator(name = "db", nested)]
    pub db: GendocsDb,

    #[configulator(
        name = "admins",
        default = "alice,bob",
        description = "users with admin rights"
    )]
    pub admins: Vec<String>,
}

#[derive(Config, Debug)]
pub struct GendocsHttp {
    #[configulator(name = "host", default = "localhost", description = "listen address")]
    pub host: String,

    #[configulator(name = "port", default = "8080", description = "listen port")]
    pub port: u16,
}

#[derive(Config, Debug)]
pub struct GendocsDb {
    #[configulator(name = "url", required, secret, description = "database URL")]
    pub url: String,
}
