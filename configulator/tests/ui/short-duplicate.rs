use configulator::Config;

#[derive(Config)]
struct Ports {
    #[configulator(name = "listen", short = 'p')]
    listen: u16,

    #[configulator(name = "peer", short = 'p')]
    peer: u16,
}

fn main() {}
