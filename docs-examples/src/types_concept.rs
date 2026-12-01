use std::net::IpAddr;

use configulator::Config;

#[derive(Config, Debug)]
pub struct Service {
    #[configulator(name = "bind", default = "::1", description = "address to bind")]
    pub bind: IpAddr,

    #[configulator(name = "ports", default = "80,443", description = "listen ports")]
    pub ports: Vec<u16>,

    #[configulator(name = "retries", description = "retry count, unset by default")]
    pub retries: Option<u32>,

    #[configulator(name = "db", nested)]
    pub db: ServiceDb,

    #[configulator(name = "peers", nested)]
    pub peers: Vec<ServicePeer>,
}

#[derive(Config, Debug)]
pub struct ServiceDb {
    #[configulator(
        name = "url",
        default = "postgres://db.example.com/app",
        description = "database URL"
    )]
    pub url: String,
}

#[derive(Config, Debug)]
pub struct ServicePeer {
    #[configulator(name = "name", description = "peer name")]
    pub name: String,
}
