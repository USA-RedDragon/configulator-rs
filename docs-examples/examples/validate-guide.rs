use std::collections::HashMap;

use configulator::{Configulator, ConfigulatorError, EnvironmentVariableOptions};
use docs_examples::validate_app::{ValidateApp, ValidateBadDefault, ValidationFailure};

fn options() -> EnvironmentVariableOptions {
    EnvironmentVariableOptions {
        prefix: "MYAPP_".into(),
        separator: "_".into(),
    }
}

// docgen:region run
fn run(env: HashMap<String, String>, skip_validation: bool) {
    let loader = Configulator::<ValidateApp>::new()
        .with_environment_variables(options())
        .with_env_vars(env);
    let loaded = if skip_validation {
        loader.load_without_validation()
    } else {
        loader.load()
    };
    match loaded {
        Ok(cfg) => print!("{}", cfg.print_config()),
        Err(ConfigulatorError::ValidationError(inner)) => {
            if let Some(failure) = inner.downcast_ref::<ValidationFailure>() {
                println!("field {} failed validation", failure.field);
            }
            println!("error: {}", ConfigulatorError::ValidationError(inner));
        }
        Err(e) => println!("error: {e}"),
    }
}
// docgen:end

fn main() {
    let scenario = std::env::args().nth(1).unwrap_or_default();
    let mut env = HashMap::from([("MYAPP_TOKEN".to_string(), "abc123".to_string())]);
    match scenario.as_str() {
        "port" => {
            env.insert("MYAPP_HTTP_PORT".into(), "80".into());
        }
        "tls" => {
            env.insert("MYAPP_TLS_CERT".into(), "cert.pem".into());
        }
        "skip" => {
            env.insert("MYAPP_HTTP_PORT".into(), "80".into());
            return run(env, true);
        }
        "required" => {
            env.clear();
            return run(env, true);
        }
        "bad-default" => return bad_default(),
        _ => {}
    }
    run(env, false);
}

// docgen:region bad-default
fn bad_default() {
    match Configulator::<ValidateBadDefault>::new().load() {
        Ok(cfg) => print!("{}", cfg.print_config()),
        Err(e) => println!("error: {e}"),
    }
}
// docgen:end
