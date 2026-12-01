use std::collections::HashMap;

use configulator::{
    serde_loader, CLIFlagOptions, Configulator, EnvironmentVariableOptions, FileOptions,
};
use docs_examples::report_app::ReportApp;

fn main() {
    let layered = std::env::args().nth(1).as_deref() == Some("layers");
    let mut env = HashMap::new();
    let mut args: Vec<String> = Vec::new();
    if layered {
        env.insert("MYAPP_HTTP_PORT".to_string(), "9001".to_string());
        env.insert("MYAPP_TOKEN".to_string(), "abc123".to_string());
        args.push("--http.host=0.0.0.0".into());
    }
    // docgen:region run
    let (_config, report) = Configulator::<ReportApp>::new()
        .with_file(FileOptions {
            explicit: Some("docs-examples/data/report-app.yaml".into()),
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .with_environment_variables(EnvironmentVariableOptions {
            prefix: "MYAPP_".into(),
            separator: "_".into(),
        })
        .with_cli_flags(CLIFlagOptions {
            separator: ".".into(),
        })
        .with_env_vars(env)
        .with_cli_args(args)
        .load_with_report()
        .expect("the config loads");
    for path in report.paths() {
        if let Some(origin) = report.origin(path) {
            println!(
                "{path:<22} {:<8} {}",
                origin.layer.to_string(),
                origin.detail
            );
        }
    }
    if report.origin("token").is_none() {
        println!("token has no origin");
    }
    println!("file: {:?}", report.file());
    // docgen:end
}
