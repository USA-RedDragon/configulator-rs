use std::process::{Command, ExitCode};

const TARGETS: [(&str, &[&str]); 2] = [
    (
        "README.md",
        &[
            "--markdown",
            "--markdown-file",
            "README.md",
            "--env-prefix",
            "MYAPP_",
        ],
    ),
    (
        "config.example.yaml",
        &["--sample", "--sample-file", "config.example.yaml"],
    ),
];

fn main() -> ExitCode {
    let check = std::env::args().nth(1).as_deref() == Some("check");
    let program = std::env::var("CONFIGULATOR").unwrap_or_else(|_| "configulator".into());
    let mut status = ExitCode::SUCCESS;
    for (file, args) in TARGETS {
        let mut command = Command::new(&program);
        command.args(["--type", "GendocsConfig"]).args(args);
        if check {
            command.arg("--check");
        }
        match command.status() {
            Ok(s) if s.success() => {}
            Ok(_) => status = ExitCode::FAILURE,
            Err(e) => {
                eprintln!("xtask: cannot run {program} for {file}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    status
}
