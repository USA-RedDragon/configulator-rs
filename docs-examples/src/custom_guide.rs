use std::str::FromStr;

use std::net::IpAddr;

use configulator::{Complex64, Config, Duration};

use crate::custom_types::Level;

#[derive(Config, Debug)]
pub struct LevelOnly {
    #[configulator(name = "level", default = "info", description = "log level")]
    pub level: Level,
}

#[derive(Config, Debug)]
pub struct BadLevelDefault {
    #[configulator(name = "level", default = "loud", description = "log level")]
    pub level: Level,
}

#[derive(Default)]
pub struct Plain(pub u32);

impl FromStr for Plain {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self)
    }
}

#[derive(Config)]
pub struct PlainConfig {
    #[configulator(name = "limit", default = "7", description = "a limit")]
    pub limit: Plain,
}

#[derive(Config, Debug)]
pub struct StdTypes {
    #[configulator(name = "bind", default = "::1", description = "address to bind")]
    pub bind: IpAddr,

    #[configulator(name = "timeout", default = "1h30m", description = "request timeout")]
    pub timeout: Duration,

    #[configulator(name = "gain", default = "1+2i", description = "signal gain")]
    pub gain: Complex64,
}
