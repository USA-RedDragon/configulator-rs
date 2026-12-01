use std::collections::HashMap;

use docs_examples::test_config::configure;

fn main() {
    let env = HashMap::from([("MYAPP_DB_URL".to_string(), "x".to_string())]);
    match configure(vec![]).with_env_vars(env).load() {
        Ok(config) => println!("loaded {config:?}"),
        Err(e) => println!("{e}"),
    }
}
