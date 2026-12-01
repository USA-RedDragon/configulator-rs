use std::collections::HashMap;

use configulator::{Config, Duration};

#[derive(Config, Debug)]
pub struct ServerConfig {
    #[configulator(
        name = "listen",
        short = 'l',
        default = "[::]:8080",
        description = "address to listen on"
    )]
    pub listen: String,

    #[configulator(name = "timeout", default = "30s", description = "request timeout")]
    pub timeout: Duration,

    #[configulator(
        name = "admins",
        default = "alice,bob",
        description = "accounts that may change settings"
    )]
    pub admins: Vec<String>,

    #[configulator(name = "token", required, secret, description = "API token")]
    pub token: String,

    #[configulator(name = "db", nested)]
    pub db: Database,

    #[configulator(name = "tls", nested)]
    pub tls: Option<Tls>,

    #[configulator(name = "labels", description = "labels to add to every metric")]
    pub labels: HashMap<String, String>,

    #[configulator(
        name = "debug-addr",
        env = "-",
        flag = "-",
        description = "address of the debug listener, set only in the file"
    )]
    pub debug_addr: Option<String>,
}

#[derive(Config, Debug)]
pub struct Database {
    #[configulator(
        name = "url",
        env = "DSN",
        default = "sqlite://app.db",
        description = "database URL"
    )]
    pub url: String,

    #[configulator(
        name = "pool-size",
        flag = "pool",
        default = "4",
        description = "connections to keep open"
    )]
    pub pool_size: u32,
}

#[derive(Config, Debug)]
pub struct Tls {
    #[configulator(name = "cert", required, description = "certificate file")]
    pub cert: std::path::PathBuf,

    #[configulator(name = "key", required, secret, description = "private key file")]
    pub key: std::path::PathBuf,
}
