use std::collections::HashMap;

use configulator::{Configulator, EnvironmentVariableOptions};
use docs_examples::env_vars::EnvApp;

fn main() {
    let mut args = std::env::args().skip(1);
    let prefix = args.next().unwrap_or_default();
    let separator = args.next().unwrap_or_default();
    let vars: HashMap<String, String> = args
        .filter_map(|a| {
            a.split_once('=')
                .map(|(k, v)| (k.to_string(), v.to_string()))
        })
        .collect();
    // docgen:region load
    let result = Configulator::<EnvApp>::new()
        .with_environment_variables(EnvironmentVariableOptions { prefix, separator })
        .with_env_vars(vars)
        .load_without_validation();
    // docgen:end
    match result {
        Ok(config) => print!("{}", config.print_config()),
        Err(e) => println!("error: {e}"),
    }
}
