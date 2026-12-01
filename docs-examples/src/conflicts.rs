use configulator::Config;

#[derive(Config, Debug)]
pub struct TwoPorts {
    #[configulator(name = "listen-port", flag = "port", default = "80")]
    pub listen: u16,

    #[configulator(name = "admin-port", flag = "port", default = "81")]
    pub admin: u16,
}

#[derive(Config, Debug)]
pub struct Verbose {
    #[configulator(name = "verbose", short = 'v', default = "false")]
    pub verbose: bool,
}

/// The error that [`Ranged`] returns from its check.
#[derive(Debug)]
pub struct OutOfRange {
    pub value: u32,
    pub max: u32,
}

impl std::fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} is above the limit of {}", self.value, self.max)
    }
}

impl std::error::Error for OutOfRange {}

#[derive(Config, Debug)]
pub struct Ranged {
    #[configulator(name = "workers", default = "4", description = "worker count")]
    pub workers: u32,
}

impl configulator::Validate for Ranged {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self.workers > 64 {
            return Err(Box::new(OutOfRange {
                value: self.workers,
                max: 64,
            }));
        }
        Ok(())
    }
}
