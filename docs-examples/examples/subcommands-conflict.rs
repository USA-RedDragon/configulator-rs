use clap::{Arg, Command};
use configulator::Configulator;
use docs_examples::subcommands::ToolConfig;

fn main() {
    // docgen:region load
    let result = Configulator::<ToolConfig>::new()
        .with_cli_command(
            Command::new("tool")
                .subcommand(Command::new("serve").arg(Arg::new("port").long("port").short('p'))),
        )
        .with_cli_args(vec!["serve".into()])
        .load_with_matches();
    // docgen:end
    match result {
        Ok(_) => println!("loaded"),
        Err(e) => println!("error: {e}"),
    }
}
