use configulator::Config;

#[derive(Config, Debug)]
pub struct Service {
    #[configulator(name = "name", required, description = "name of the service")]
    pub name: String,

    #[configulator(name = "database", nested)]
    pub database: Database,
}

#[derive(Config, Debug)]
pub struct Database {
    #[configulator(name = "url", required, description = "database URL")]
    pub url: String,

    #[configulator(name = "pool", default = "4", description = "connections to keep open")]
    pub pool: u32,
}
