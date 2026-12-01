use configulator::{CLIFlagOptions, Configulator};
use docs_examples::flags::Switches;

fn main() {
    for args in [
        vec!["--debug"],
        vec!["--debug=false"],
        vec!["--color=false", "-d"],
        vec!["--debug", "false"],
    ] {
        let result = Configulator::<Switches>::new()
            .with_cli_flags(CLIFlagOptions {
                separator: ".".into(),
            })
            .with_cli_args(args.iter().map(|a| a.to_string()).collect())
            .load_without_validation();
        match result {
            Ok(c) => println!("{}: debug={} color={}", args.join(" "), c.debug, c.color),
            Err(e) => println!(
                "{}: {}",
                args.join(" "),
                e.to_string().lines().next().unwrap()
            ),
        }
    }
}
