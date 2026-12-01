use configulator::Config;

#[derive(Config)]
struct Workers {
    #[configulator(name = "concurrency", short = 'c', default = "4")]
    concurrency: u32,
}
