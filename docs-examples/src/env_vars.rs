use configulator::Config;

#[derive(Config, Debug)]
pub struct EnvApp {
    #[configulator(
        name = "log-level",
        default = "info",
        description = "log level: debug, info, warn or error"
    )]
    pub log_level: String,

    #[configulator(name = "debug", description = "print debug output")]
    pub debug: bool,

    #[configulator(name = "tags", description = "labels added to every record")]
    pub tags: Vec<String>,

    #[configulator(name = "http", nested)]
    pub http: EnvHttp,

    #[configulator(name = "cache", env = "CACHE_SERVER", nested)]
    pub cache: EnvCache,

    #[configulator(
        name = "scratch-dir",
        env = "-",
        default = "/var/tmp/myapp",
        description = "scratch directory, never read from the environment"
    )]
    pub scratch_dir: String,
}

#[derive(Config, Debug)]
pub struct EnvHttp {
    #[configulator(
        name = "host",
        default = "localhost",
        description = "address to listen on"
    )]
    pub host: String,

    #[configulator(
        name = "listen-port",
        default = "8080",
        description = "port to listen on"
    )]
    pub port: u16,
}

#[derive(Config, Debug)]
pub struct EnvCache {
    #[configulator(
        name = "addr",
        default = "cache.example.com:6379",
        description = "cache address"
    )]
    pub addr: String,
}
