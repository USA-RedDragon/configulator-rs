use configulator::{Config, Validate};

#[derive(Config, Debug)]
pub struct Limits {
    #[configulator(name = "min", default = "1", description = "smallest worker count")]
    pub min: u32,

    #[configulator(name = "max", default = "8", description = "largest worker count")]
    pub max: u32,
}

impl Validate for Limits {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self.min > self.max {
            return Err(format!(
                "min ({}) must not be greater than max ({})",
                self.min, self.max
            )
            .into());
        }
        Ok(())
    }
}
