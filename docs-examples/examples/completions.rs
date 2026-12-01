use clap_complete::Shell;
use configulator::{serde_loader, CLIFlagOptions, Configulator, FileOptions};
use docs_examples::flags::Server;

fn main() {
    // docgen:region generate
    let configulator = Configulator::<Server>::new()
        .with_file(FileOptions {
            paths: vec!["config.yaml".into()],
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .with_cli_flags(CLIFlagOptions {
            separator: ".".into(),
        });
    let mut command = configulator.command().expect("the command builds");
    clap_complete::generate(Shell::Fish, &mut command, "myapp", &mut std::io::stdout());
    // docgen:end
}
