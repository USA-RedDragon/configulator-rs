use std::collections::HashMap;

use configulator::{Configulator, EnvironmentVariableOptions};
use docs_examples::validate::Limits;

fn main() {
    let result = Configulator::<Limits>::new()
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "_".into(),
        })
        .with_env_vars(HashMap::from([("MYAPP_MIN".to_string(), "10".to_string())]))
        .load();
    match result {
        Ok(limits) => println!("{limits:?}"),
        Err(e) => println!("{e}"),
    }
}
