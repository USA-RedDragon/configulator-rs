use configulator::Config;

#[derive(Config, Debug)]
pub struct TwoPorts {
    #[configulator(name = "listen-port", flag = "port", default = "80")]
    pub listen: u16,

    #[configulator(name = "admin-port", flag = "port", default = "81")]
    pub admin: u16,
}

#[derive(Config, Debug)]
pub struct Verbose {
    #[configulator(name = "verbose", short = 'v', default = "false")]
    pub verbose: bool,
}
