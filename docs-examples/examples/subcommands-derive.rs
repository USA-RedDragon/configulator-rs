use clap::{CommandFactory, FromArgMatches};
use configulator::{Configulator, ConfigulatorError};
use docs_examples::subcommands::ToolConfig;
use docs_examples::subcommands_derive::{Cli, Commands};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // docgen:region load
    let (config, matches) = match Configulator::<ToolConfig>::new()
        .with_cli_command(Cli::command())
        .with_cli_args(args)
        .load_with_matches()
    {
        Ok(loaded) => loaded,
        Err(ConfigulatorError::CLIError(e)) => {
            print!("{}", e.render());
            return;
        }
        Err(e) => {
            println!("error: {e}");
            return;
        }
    };
    let cli = Cli::from_arg_matches(&matches).expect("the matches fit the command");
    // docgen:end
    // docgen:region dispatch
    match cli.command {
        Commands::Serve { tls } => println!("serve on port {}, tls: {tls}", config.port),
        Commands::Migrate { name } => println!("migrate {name} on {}", config.db.url),
    }
    // docgen:end
}
