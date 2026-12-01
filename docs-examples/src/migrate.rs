use clap::Parser;
use configulator::Config;

#[derive(Parser, Debug)]
pub struct ClapArgs {
    #[arg(long, env = "MYAPP_HOST", default_value = "localhost")]
    pub host: String,

    #[arg(long, env = "MYAPP_PORT", default_value_t = 8080)]
    pub port: u16,
}

#[derive(Config, Debug)]
pub struct ConfigulatorArgs {
    #[configulator(name = "host", default = "localhost")]
    pub host: String,

    #[configulator(name = "port", default = "8080")]
    pub port: u16,
}
