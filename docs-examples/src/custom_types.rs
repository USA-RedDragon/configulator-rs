use std::fmt;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::str::FromStr;

use configulator::{Config, Duration};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Level {
    Debug,
    #[default]
    Info,
    Warn,
}

impl FromStr for Level {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "debug" => Ok(Self::Debug),
            "info" => Ok(Self::Info),
            "warn" => Ok(Self::Warn),
            other => Err(format!(
                "unknown level {other:?}, expected debug, info or warn"
            )),
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Token(String);

impl FromStr for Token {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.strip_prefix("tok_") {
            Some(rest) if !rest.is_empty() => Ok(Self(rest.to_string())),
            _ => Err("a token starts with tok_".to_string()),
        }
    }
}

impl Token {
    pub fn id(&self) -> &str {
        &self.0
    }
}

#[derive(Config, Debug)]
pub struct Worker {
    #[configulator(name = "level", default = "info", description = "log level")]
    pub level: Level,

    #[configulator(
        name = "listen",
        default = "127.0.0.1:9000",
        description = "address to listen on"
    )]
    pub listen: SocketAddr,

    #[configulator(name = "timeout", default = "30s", description = "request timeout")]
    pub timeout: Duration,

    #[configulator(
        name = "data-dir",
        default = "/var/lib/example",
        description = "where data lives"
    )]
    pub data_dir: PathBuf,

    #[configulator(name = "token", description = "API token")]
    pub token: Token,
}
