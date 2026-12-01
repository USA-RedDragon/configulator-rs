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
