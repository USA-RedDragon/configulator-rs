use configulator::Config;

#[derive(Config, Debug)]
pub struct BadDefault {
    #[configulator(name = "port", default = "eighty", description = "port to listen on")]
    pub port: u16,
}
