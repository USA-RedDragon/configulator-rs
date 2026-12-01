use std::collections::BTreeMap;

use configulator::{Config, Validate};

#[derive(Config, Debug)]
pub struct ReportApp {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(name = "http", nested)]
    pub http: ReportHttp,

    #[configulator(name = "token", secret, description = "API token")]
    pub token: String,

    #[configulator(name = "hosts", description = "allowed hosts")]
    pub hosts: Vec<String>,

    #[configulator(name = "peers", nested)]
    pub peers: Vec<ReportPeer>,

    #[configulator(name = "pools", nested)]
    pub pools: BTreeMap<String, ReportPool>,
}

#[derive(Config, Debug)]
pub struct ReportHttp {
    #[configulator(name = "host", default = "localhost", description = "listen host")]
    pub host: String,

    #[configulator(name = "port", default = "8080", description = "listen port")]
    pub port: u16,
}

#[derive(Config, Debug)]
pub struct ReportPeer {
    #[configulator(name = "name", description = "peer name")]
    pub name: String,

    #[configulator(name = "slots", default = "2", description = "connection slots")]
    pub slots: u32,
}

#[derive(Config, Debug)]
pub struct ReportPool {
    #[configulator(name = "size", default = "5", description = "worker count")]
    pub size: u32,
}

impl Validate for ReportApp {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}
