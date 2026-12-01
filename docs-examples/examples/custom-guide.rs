use std::collections::HashMap;

use configulator::{
    serde_loader, Configulator, ConfigulatorError, EnvironmentVariableOptions, FileOptions,
};
use docs_examples::custom_guide::{BadLevelDefault, LevelOnly, PlainConfig, StdTypes};
use docs_examples::custom_types::Worker;

fn env(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn options() -> EnvironmentVariableOptions {
    EnvironmentVariableOptions {
        prefix: "MYAPP_".into(),
        separator: "_".into(),
    }
}

fn main() {
    let scenario = std::env::args().nth(1).unwrap_or_default();
    match scenario.as_str() {
        "worker" => worker(),
        "env-ok" => level(&[("MYAPP_LEVEL", "WARN")]),
        "env-bad" => level(&[("MYAPP_LEVEL", "loud")]),
        "file-bad" => level_file("docs-examples/data/level-loud.yaml"),
        "file-number" => level_file("docs-examples/data/level-number.yaml"),
        "bad-default" => bad_default(),
        "std" => std_types(),
        "std-bad" => std_bad(),
        "no-debug" => no_debug(),
        _ => {}
    }
}

fn level(pairs: &[(&str, &str)]) {
    let loaded = Configulator::<LevelOnly>::new()
        .with_environment_variables(options())
        .with_env_vars(env(pairs))
        .load_without_validation();
    match loaded {
        Ok(c) => print!("{}", c.print_config()),
        Err(e) => println!("{e}"),
    }
}

fn level_file(path: &str) {
    let loaded = Configulator::<LevelOnly>::new()
        .with_file(FileOptions {
            explicit: Some(path.into()),
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .load_without_validation();
    match loaded {
        Ok(c) => print!("{}", c.print_config()),
        Err(e) => println!("{e}"),
    }
}

// docgen:region worker
fn worker() {
    let loaded = Configulator::<Worker>::new()
        .with_file(FileOptions {
            explicit: Some("docs-examples/data/worker.yaml".into()),
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .load_without_validation();
    match loaded {
        Ok(w) => print!("{}", w.print_config()),
        Err(e) => println!("{e}"),
    }
}
// docgen:end

// docgen:region bad-default
fn bad_default() {
    match Configulator::<BadLevelDefault>::new().load_without_validation() {
        Ok(c) => print!("{}", c.print_config()),
        Err(ConfigulatorError::ParseError { source, .. }) => println!("source: {source}"),
        Err(e) => println!("{e}"),
    }
    if let Err(e) = Configulator::<BadLevelDefault>::new().load_without_validation() {
        println!("{e}");
    }
}
// docgen:end

fn no_debug() {
    match Configulator::<PlainConfig>::new().load_without_validation() {
        Ok(c) => print!("{}", c.print_config()),
        Err(e) => println!("{e}"),
    }
}

// docgen:region std
fn std_types() {
    match Configulator::<StdTypes>::new().load_without_validation() {
        Ok(c) => print!("{}", c.print_config()),
        Err(e) => println!("{e}"),
    }
}
// docgen:end

fn std_bad() {
    let loaded = Configulator::<StdTypes>::new()
        .with_environment_variables(options())
        .with_env_vars(env(&[("MYAPP_BIND", "localhost")]))
        .load_without_validation();
    if let Err(e) = loaded {
        println!("{e}");
    }
}
