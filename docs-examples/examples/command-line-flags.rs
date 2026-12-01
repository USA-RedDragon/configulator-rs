use clap::Command;
use configulator::{serde_loader, CLIFlagOptions, Configulator, ConfigulatorError, FileOptions};
use docs_examples::flags::Server;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // docgen:region load
    let result = Configulator::<Server>::new()
        .with_cli_command(
            Command::new("myapp")
                .version("1.2.0")
                .about("Print the loaded config"),
        )
        .with_file(FileOptions {
            paths: vec!["config.yaml".into()],
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .with_cli_flags(CLIFlagOptions {
            separator: ".".into(),
        })
        .with_cli_args(args)
        .load_without_validation();
    // docgen:end
    match result {
        Ok(config) => print!("{}", config.print_config()),
        Err(ConfigulatorError::CLIError(e)) => print!("{}", e.render()),
        Err(e) => println!("error: {e}"),
    }
}
