use clap::{Arg, ArgAction, Command};
use configulator::{Configulator, ConfigulatorError};
use docs_examples::subcommands::ToolConfig;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // docgen:region command
    let cmd = Command::new("tool")
        .subcommand(Command::new("serve").arg(Arg::new("name")))
        .subcommand(
            Command::new("migrate").arg(
                Arg::new("dry-run")
                    .long("dry-run")
                    .action(ArgAction::SetTrue),
            ),
        );
    // docgen:end
    // docgen:region load
    let result = Configulator::<ToolConfig>::new()
        .with_cli_command(cmd)
        .with_cli_args(args)
        .load_with_matches();
    // docgen:end
    let (config, matches) = match result {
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
    // docgen:region dispatch
    match matches.subcommand() {
        Some(("serve", sub)) => {
            let name = sub
                .get_one::<String>("name")
                .map_or("(none)", |n| n.as_str());
            println!("serve {name} on port {}", config.port);
        }
        Some(("migrate", sub)) => {
            println!(
                "migrate {}, dry run: {}",
                config.db.url,
                sub.get_flag("dry-run")
            );
        }
        _ => println!("no subcommand"),
    }
    // docgen:end
}
