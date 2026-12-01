use configulator::Config;

#[derive(Config, Debug)]
pub struct Credentials {
    #[configulator(name = "user", default = "alice", description = "account name")]
    pub user: String,

    #[configulator(
        name = "password",
        default = "hunter2",
        secret,
        description = "account password"
    )]
    pub password: String,

    #[configulator(name = "pin", secret, description = "numeric PIN")]
    pub pin: u16,
}
