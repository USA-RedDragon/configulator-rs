use configulator::{
    serde_loader, CLIFlagOptions, Config, Configulator, EnvironmentVariableOptions, FileOptions,
};

/// The settings of the app after the move.
#[derive(Config, Debug)]
pub struct Settings {
    #[configulator(name = "log-level", default = "info", description = "log level")]
    pub log_level: String,

    #[configulator(name = "http", nested)]
    pub http: Endpoint,

    #[configulator(name = "workers", default = "4", description = "worker count")]
    pub workers: u32,

    #[configulator(name = "metrics", default = "true", description = "serve metrics")]
    pub metrics: bool,

    #[configulator(
        name = "dsn",
        env = "DATABASE_URL",
        flag = "database-url",
        secret,
        description = "database URL"
    )]
    pub dsn: String,
}

/// The listener settings.
#[derive(Config, Debug)]
pub struct Endpoint {
    #[configulator(name = "host", default = "localhost", description = "listen address")]
    pub host: String,

    #[configulator(name = "port", default = "8080", description = "listen port")]
    pub port: u16,
}

/// The labels of a service, to show how a list merges.
#[derive(Config, Debug)]
pub struct Labels {
    #[configulator(name = "tags", default = "base", description = "labels to attach")]
    pub tags: Vec<String>,
}

// docgen:region clap-before
pub mod clap_before {
    use clap::{ArgAction, Parser};

    #[derive(Parser, Debug)]
    pub struct Args {
        #[arg(long, env = "MYAPP_LOG_LEVEL", default_value = "info")]
        pub log_level: String,

        #[arg(
            long = "http-host",
            env = "MYAPP_HTTP__HOST",
            default_value = "localhost"
        )]
        pub http_host: String,

        #[arg(long = "http-port", env = "MYAPP_HTTP__PORT", default_value_t = 8080)]
        pub http_port: u16,

        #[arg(long, env = "MYAPP_WORKERS", default_value_t = 4)]
        pub workers: u32,

        #[arg(long, env = "MYAPP_METRICS", action = ArgAction::Set, default_value_t = true)]
        pub metrics: bool,

        #[arg(long = "database-url", env = "MYAPP_DATABASE_URL", default_value = "")]
        pub dsn: String,
    }
}
// docgen:end

// docgen:region figment-before
pub mod figment_before {
    use figment::providers::{Env, Format, Serialized, Yaml};
    use figment::Figment;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Debug)]
    pub struct Settings {
        #[serde(rename = "log-level")]
        pub log_level: String,
        pub http: Endpoint,
        pub workers: u32,
        pub metrics: bool,
        pub dsn: String,
    }

    #[derive(Serialize, Deserialize, Debug)]
    pub struct Endpoint {
        pub host: String,
        pub port: u16,
    }

    impl Default for Settings {
        fn default() -> Self {
            Settings {
                log_level: "info".into(),
                http: Endpoint {
                    host: "localhost".into(),
                    port: 8080,
                },
                workers: 4,
                metrics: true,
                dsn: String::new(),
            }
        }
    }

    pub fn load(path: &str) -> Result<Settings, Box<figment::Error>> {
        Figment::from(Serialized::defaults(Settings::default()))
            .merge(Yaml::file(path))
            .merge(
                Env::prefixed("MYAPP_")
                    .map(|key| match key.as_str() {
                        "database_url" => "dsn".into(),
                        "log_level" => "log-level".into(),
                        _ => key.into(),
                    })
                    .split("__"),
            )
            .extract()
            .map_err(Box::new)
    }
}
// docgen:end

// docgen:region after
/// The old environment names and flag names, kept as they were.
pub fn configure(config_path: Option<String>) -> Configulator<Settings> {
    let loader = serde_loader(|s| serde_yaml_ng::from_str(s));
    let file = match config_path {
        Some(path) => FileOptions {
            explicit: Some(path.into()),
            ..FileOptions::new(loader)
        },
        None => FileOptions {
            paths: vec!["config.yaml".into()],
            ..FileOptions::new(loader)
        },
    };
    Configulator::<Settings>::new()
        .with_file(file)
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "__".into(),
        })
        .with_cli_flags(CLIFlagOptions {
            separator: "-".into(),
        })
}

/// The path in `MYAPP_CONFIG`, when it is set and not empty.
pub fn config_path(lookup: impl Fn(&str) -> Option<String>) -> Option<String> {
    lookup("MYAPP_CONFIG").filter(|path| !path.is_empty())
}
// docgen:end
