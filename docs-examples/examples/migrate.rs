use clap::Parser;
use docs_examples::migrate::{self, clap_before, figment_before, Endpoint, Settings};

fn from_clap(args: clap_before::Args) -> Settings {
    Settings {
        log_level: args.log_level,
        http: Endpoint {
            host: args.http_host,
            port: args.http_port,
        },
        workers: args.workers,
        metrics: args.metrics,
        dsn: args.dsn,
    }
}

fn from_figment(settings: figment_before::Settings) -> Settings {
    Settings {
        log_level: settings.log_level,
        http: Endpoint {
            host: settings.http.host,
            port: settings.http.port,
        },
        workers: settings.workers,
        metrics: settings.metrics,
        dsn: settings.dsn,
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_default();
    let rest: Vec<String> = args.collect();
    let loaded = match mode.as_str() {
        "clap" => {
            clap_before::Args::try_parse_from(std::iter::once("myapp".to_string()).chain(rest))
                .map(from_clap)
                .map_err(|e| e.to_string())
        }
        "figment" => {
            let path = rest.first().map(String::as_str).unwrap_or("config.yaml");
            figment_before::load(path)
                .map(from_figment)
                .map_err(|e| e.to_string())
        }
        "configulator" => {
            let path = migrate::config_path(|name| std::env::var(name).ok());
            migrate::configure(path)
                .with_cli_args(rest)
                .load_without_validation()
                .map_err(|e| e.to_string())
        }
        other => Err(format!("unknown mode {other:?}")),
    };
    match loaded {
        Ok(settings) => print!("{}", settings.print_config()),
        Err(message) => println!("{message}"),
    }
}
