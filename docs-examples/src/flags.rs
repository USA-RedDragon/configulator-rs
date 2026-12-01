use configulator::Config;

#[derive(Config, Debug)]
pub struct Switches {
    #[configulator(
        name = "debug",
        short = 'd',
        default = "false",
        description = "print debug output"
    )]
    pub debug: bool,

    #[configulator(name = "color", default = "true", description = "color the output")]
    pub color: bool,
}

#[derive(Config, Debug)]
pub struct Server {
    #[configulator(
        name = "log-level",
        short = 'l',
        default = "info",
        description = "log level: debug, info, warn or error"
    )]
    pub log_level: String,

    #[configulator(name = "tags", description = "labels added to every record")]
    pub tags: Vec<String>,

    #[configulator(name = "http", nested)]
    pub http: ServerHttp,

    #[configulator(
        name = "token",
        default = "changeme",
        secret,
        description = "API token"
    )]
    pub token: String,

    #[configulator(
        name = "scratch-dir",
        flag = "-",
        default = "/var/tmp/myapp",
        description = "scratch directory, set only in the file"
    )]
    pub scratch_dir: String,
}

#[derive(Config, Debug)]
pub struct ServerHttp {
    #[configulator(
        name = "host",
        default = "localhost",
        description = "address to listen on"
    )]
    pub host: String,

    #[configulator(
        name = "listen-port",
        flag = "port",
        short = 'p',
        default = "8080",
        description = "port to listen on"
    )]
    pub port: u16,
}
