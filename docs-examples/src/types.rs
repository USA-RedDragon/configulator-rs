use std::collections::{BTreeMap, HashMap};
use std::net::IpAddr;
use std::path::PathBuf;

use configulator::{Complex64, Config, Duration};

#[derive(Config, Debug)]
pub struct Everything {
    #[configulator(name = "name", default = "web")]
    pub name: String,

    #[configulator(name = "workers", default = "4")]
    pub workers: u8,

    #[configulator(name = "offset", default = "-3")]
    pub offset: i64,

    #[configulator(name = "ratio", default = "0.25")]
    pub ratio: f64,

    #[configulator(name = "debug", default = "t")]
    pub debug: bool,

    #[configulator(name = "dir", default = "/var/lib/web")]
    pub dir: PathBuf,

    #[configulator(name = "bind", default = "::1")]
    pub bind: IpAddr,

    #[configulator(name = "timeout", default = "1m30s")]
    pub timeout: Duration,

    #[configulator(name = "gain", default = "1+2i")]
    pub gain: Complex64,

    #[configulator(name = "retries")]
    pub retries: Option<u32>,

    #[configulator(name = "ports", default = "80,443")]
    pub ports: Vec<u16>,

    #[configulator(name = "limits")]
    pub limits: BTreeMap<String, u32>,

    #[configulator(name = "upstream", nested)]
    pub upstream: Upstream,

    #[configulator(name = "tls", nested)]
    pub tls: Option<TlsFiles>,

    #[configulator(name = "backends", nested)]
    pub backends: Vec<Upstream>,

    #[configulator(name = "zones", nested)]
    pub zones: HashMap<String, Upstream>,
}

#[derive(Config, Debug)]
pub struct Upstream {
    #[configulator(name = "url", default = "http://localhost")]
    pub url: String,

    #[configulator(name = "weight", default = "1")]
    pub weight: u8,
}

#[derive(Config, Debug)]
pub struct TlsFiles {
    #[configulator(name = "cert")]
    pub cert: PathBuf,
}
