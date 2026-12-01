use configulator::{Config, Configulator};

#[derive(Config, Debug)]
pub struct Plain {
    #[configulator(name = "port", default = "8080")]
    pub port: u16,
}

fn main() {
    let _ = Configulator::<Plain>::new().load();
}
