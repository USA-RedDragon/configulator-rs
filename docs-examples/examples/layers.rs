use std::collections::HashMap;

use configulator::{
    serde_loader, CLIFlagOptions, Configulator, EnvironmentVariableOptions, FileOptions,
};
use docs_examples::layers::Layered;

fn main() {
    let bad = std::env::args().nth(1).is_some();
    let port = if bad { "eighty" } else { "9001" };
    // docgen:region load
    let result = Configulator::<Layered>::new()
        .with_file(FileOptions {
            explicit: Some("docs-examples/data/layers.yaml".into()),
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "_".into(),
        })
        .with_env_vars(HashMap::from([(
            "MYAPP_PORT".to_string(),
            port.to_string(),
        )]))
        .with_cli_flags(CLIFlagOptions {
            separator: ".".into(),
        })
        .with_cli_args(vec!["--log-level".into(), "debug".into()])
        .load_with_report();
    // docgen:end
    match result {
        Ok((config, report)) => {
            print!("{}", config.print_config());
            for path in report.paths() {
                let origin = report.origin(path).expect("a recorded path has an origin");
                println!("{path}: {:?} {}", origin.layer, origin.detail);
            }
        }
        Err(e) => println!("error: {e}"),
    }
}
