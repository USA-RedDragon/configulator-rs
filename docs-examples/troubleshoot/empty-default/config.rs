use configulator::Config;

#[derive(Config)]
struct Greeting {
    #[configulator(name = "user", default = "")]
    user: String,
}
