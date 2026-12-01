use configulator::Config;

#[derive(Config)]
struct DuplicateShort {
    #[configulator(name = "listen", short = 'p')]
    listen: u16,

    #[configulator(name = "peer", short = 'p')]
    peer: u16,
}
