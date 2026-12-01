use configulator::Config;

#[derive(Config, Debug)]
pub struct Inner {
    #[configulator(name = "port", default = "8080")]
    pub port: u16,
}

#[derive(Config, Debug)]
pub struct Outer {
    #[configulator(name = "inner")]
    pub inner: Inner,
}

fn main() {}
