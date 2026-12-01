use configulator::Config;

#[derive(Config, Debug)]
pub struct SecretsApp {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(name = "db", nested)]
    pub db: SecretsDb,

    #[configulator(name = "api", nested)]
    pub api: SecretsApi,

    #[configulator(name = "nodes", nested)]
    pub nodes: Vec<SecretsNode>,
}

#[derive(Config, Debug)]
pub struct SecretsDb {
    #[configulator(
        name = "host",
        default = "db.example.com",
        description = "database host"
    )]
    pub host: String,

    #[configulator(name = "password", secret, description = "database password")]
    pub password: String,
}

#[derive(Config, Debug)]
pub struct SecretsApi {
    #[configulator(
        name = "key",
        secret,
        default = "dev-only-key",
        description = "API key"
    )]
    pub key: String,

    #[configulator(name = "pin", secret, description = "four digit PIN")]
    pub pin: u16,
}

#[derive(Config, Debug)]
pub struct SecretsNode {
    #[configulator(name = "name", description = "node name")]
    pub name: String,

    #[configulator(name = "token", secret, description = "node token")]
    pub token: String,
}
