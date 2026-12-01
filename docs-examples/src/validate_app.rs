use std::fmt;

use configulator::{Config, Validate};

#[derive(Debug)]
pub struct ValidationFailure {
    pub field: &'static str,
    pub reason: &'static str,
}

impl fmt::Display for ValidationFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.reason)
    }
}

impl std::error::Error for ValidationFailure {}

#[derive(Config, Debug)]
pub struct ValidateApp {
    #[configulator(name = "token", required, secret, description = "API token")]
    pub token: String,

    #[configulator(name = "http", nested)]
    pub http: ValidateHttp,

    #[configulator(name = "tls", nested)]
    pub tls: ValidateTls,
}

#[derive(Config, Debug)]
pub struct ValidateHttp {
    #[configulator(name = "host", default = "localhost", description = "listen host")]
    pub host: String,

    #[configulator(name = "port", default = "8080", description = "listen port")]
    pub port: u16,
}

#[derive(Config, Debug)]
pub struct ValidateTls {
    #[configulator(name = "cert", description = "certificate file")]
    pub cert: String,

    #[configulator(name = "key", description = "key file")]
    pub key: String,
}

impl Validate for ValidateApp {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self.http.port < 1024 {
            return Err(Box::new(ValidationFailure {
                field: "http.port",
                reason: "must be 1024 or higher",
            }));
        }
        if self.tls.cert.is_empty() != self.tls.key.is_empty() {
            return Err(Box::new(ValidationFailure {
                field: "tls",
                reason: "cert and key must be set together",
            }));
        }
        Ok(())
    }
}

#[derive(Config, Debug)]
pub struct ValidateBadDefault {
    #[configulator(name = "port", default = "80", description = "listen port")]
    pub port: u16,
}

impl Validate for ValidateBadDefault {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self.port < 1024 {
            return Err(Box::new(ValidationFailure {
                field: "port",
                reason: "must be 1024 or higher",
            }));
        }
        Ok(())
    }
}
