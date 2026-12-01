use clap_complete::Shell;
use configulator::{serde_loader, Configulator, FileOptions};
use docs_examples::first_config::AppConfig;

fn main() {
    let configulator =
        Configulator::<AppConfig>::new().with_file(FileOptions::new(serde_loader(|s| {
            serde_yaml_ng::from_str(s)
        })));
    let mut command = configulator.command().expect("the command builds");
    clap_complete::generate(Shell::Bash, &mut command, "myapp", &mut std::io::stdout());
}
