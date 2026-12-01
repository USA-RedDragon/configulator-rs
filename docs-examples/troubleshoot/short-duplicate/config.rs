use configulator::Config;

#[derive(Config)]
struct Ports {
    #[configulator(name = "listen", short = 'p', default = "80")]
    listen: u16,

    #[configulator(name = "peer", short = 'p', default = "81")]
    peer: u16,
}
