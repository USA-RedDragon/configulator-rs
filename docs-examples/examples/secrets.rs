use configulator::{Configulator, EnvironmentVariableOptions};
use docs_examples::secrets::Credentials;
use std::collections::HashMap;

fn main() {
    let loaded = Configulator::<Credentials>::new()
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "_".into(),
        })
        .with_env_vars(HashMap::from([
            ("MYAPP_PASSWORD".to_string(), "correct horse".to_string()),
            ("MYAPP_PIN".to_string(), "12345".to_string()),
        ]))
        .load_without_validation();
    match loaded {
        Ok(c) => print!("{}", c.print_config()),
        Err(e) => println!("{e}"),
    }
    let bad = Configulator::<Credentials>::new()
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "_".into(),
        })
        .with_env_vars(HashMap::from([(
            "MYAPP_PIN".to_string(),
            "banana".to_string(),
        )]))
        .load_without_validation();
    if let Err(e) = bad {
        println!("{e}");
    }
}
