use configulator::{
    serde_loader, CLIFlagOptions, Config, Configulator, EnvironmentVariableOptions, FileOptions,
    Validate,
};

/// The config that the testing guide loads.
#[derive(Config, Debug)]
pub struct TestedConfig {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(name = "http", nested)]
    pub http: Listener,

    #[configulator(name = "db", nested)]
    pub db: Store,
}

/// The listener settings.
#[derive(Config, Debug)]
pub struct Listener {
    #[configulator(name = "host", default = "localhost", description = "listen address")]
    pub host: String,

    #[configulator(
        name = "port",
        short = 'p',
        default = "8080",
        description = "listen port"
    )]
    pub port: u16,
}

/// The database settings.
#[derive(Config, Debug)]
pub struct Store {
    #[configulator(name = "url", required, secret, description = "database URL")]
    pub url: String,
}

impl Validate for TestedConfig {
    fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        match self.log_level.as_str() {
            "debug" | "info" | "warn" | "error" => Ok(()),
            other => Err(format!("invalid log level {other:?}").into()),
        }
    }
}

// docgen:region configure
/// The loader of the app. Tests call it with their own file paths.
pub fn configure(paths: Vec<std::path::PathBuf>) -> Configulator<TestedConfig> {
    Configulator::<TestedConfig>::new()
        .with_file(FileOptions {
            paths,
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "_".into(),
        })
        .with_cli_flags(CLIFlagOptions {
            separator: ".".into(),
        })
}
// docgen:end
