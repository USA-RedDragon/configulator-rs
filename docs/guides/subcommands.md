## Rust

### Declare the config and the subcommands

The config is a struct that derives `Config`:

<!-- docgen:code file=docs-examples/src/subcommands.rs symbol=ToolConfig -->
```rust
#[derive(Config, Debug)]
pub struct ToolConfig {
    #[configulator(
        name = "port",
        short = 'p',
        default = "8080",
        description = "port to listen on"
    )]
    pub port: u16,

    #[configulator(name = "db", nested)]
    pub db: Db,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/subcommands.rs symbol=Db -->
```rust
#[derive(Config, Debug)]
pub struct Db {
    #[configulator(
        name = "url",
        default = "sqlite://example.db",
        description = "database URL"
    )]
    pub url: String,
}
```
<!-- /docgen:code -->

The subcommands live on the clap `Command` that you give to `with_cli_command`. Configulator adds the config flags to it. `serve` takes a positional name, and `migrate` takes its own `--dry-run` flag:

<!-- docgen:code file=docs-examples/examples/subcommands.rs region=command -->
```rust
let cmd = Command::new("tool")
    .subcommand(Command::new("serve").arg(Arg::new("name")))
    .subcommand(
        Command::new("migrate").arg(
            Arg::new("dry-run")
                .long("dry-run")
                .action(ArgAction::SetTrue),
        ),
    );
```
<!-- /docgen:code -->

### One load before dispatch

`load_with_matches` parses the arguments, loads the config once, and returns the config with the clap matches. It turns on the flag layer with `.` as the separator. Add `with_cli_flags` to set another separator. The program then matches on the subcommand:

<!-- docgen:code file=docs-examples/examples/subcommands.rs region=load -->
```rust
let result = Configulator::<ToolConfig>::new()
    .with_cli_command(cmd)
    .with_cli_args(args)
    .load_with_matches();
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/examples/subcommands.rs region=dispatch -->
```rust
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
```
<!-- /docgen:code -->

The config is loaded once, whatever subcommand runs, so the same file, environment prefix and `--config` serve every subcommand.

<!-- docgen:output crate=docs-examples example=subcommands args="serve web" -->
```text
serve web on port 8080
```
<!-- /docgen:output -->

### Flags before or after the subcommand

Every config flag, and `--config`, is global. It works on either side of the subcommand name, and together with the flags of the subcommand:

<!-- docgen:output crate=docs-examples example=subcommands args="--port 9000 serve" -->
```text
serve (none) on port 9000
```
<!-- /docgen:output -->

<!-- docgen:output crate=docs-examples example=subcommands args="serve -p 9001" -->
```text
serve (none) on port 9001
```
<!-- /docgen:output -->

<!-- docgen:output crate=docs-examples example=subcommands args="migrate --dry-run --db.url=sqlite://other.db" -->
```text
migrate sqlite://other.db, dry run: true
```
<!-- /docgen:output -->

A flag that belongs to one subcommand stays with it. `serve` has no `--dry-run`:

<!-- docgen:output crate=docs-examples example=subcommands args="serve --dry-run" -->
```text
error: unexpected argument '--dry-run' found

  tip: to pass '--dry-run' as a value, use '-- --dry-run'

Usage: tool serve [OPTIONS] [name]

For more information, try '--help'.
```
<!-- /docgen:output -->

A config section that only one subcommand reads is a normal `nested` struct. Its flags are accepted on every subcommand, and the generated docs list it with the rest.

### Help lists the config flags

The help of each subcommand lists the config flags in the same Options group as its own flags. The config flags are not in a separate group:

<!-- docgen:output crate=docs-examples example=subcommands args="serve --help" -->
```text
Usage: tool serve [OPTIONS] [name]

Arguments:
  [name]  

Options:
  -p, --port <port>      port to listen on [default: 8080]
      --db.url <db.url>  database URL [default: sqlite://example.db]
  -h, --help             Print help
```
<!-- /docgen:output -->

### With clap derive

With clap derive, pass `Cli::command()` to `with_cli_command`. Then run `Cli::from_arg_matches` on the matches that come back. The extra config args are ignored by it:

<!-- docgen:code file=docs-examples/src/subcommands_derive.rs -->
```rust
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "tool", about = "A tool with subcommands")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Print the address the server would listen on
    Serve {
        /// Serve over TLS
        #[arg(long)]
        tls: bool,
    },
    /// Print the database the migration would use
    Migrate {
        /// The migration to run
        name: String,
    },
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/examples/subcommands-derive.rs region=load -->
```rust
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
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/examples/subcommands-derive.rs region=dispatch -->
```rust
match cli.command {
    Commands::Serve { tls } => println!("serve on port {}, tls: {tls}", config.port),
    Commands::Migrate { name } => println!("migrate {name} on {}", config.db.url),
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=subcommands-derive args="serve --tls -p 1" -->
```text
serve on port 1, tls: true
```
<!-- /docgen:output -->

<!-- docgen:output crate=docs-examples example=subcommands-derive args="migrate 001 --db.url sqlite://other.db" -->
```text
migrate 001 on sqlite://other.db
```
<!-- /docgen:output -->

Clap checks the derive types, so a missing argument is a clap error and comes back as `CLIError`:

<!-- docgen:output crate=docs-examples example=subcommands-derive args="migrate" -->
```text
error: the following required arguments were not provided:
  <NAME>

Usage: tool migrate <NAME>

For more information, try '--help'.
```
<!-- /docgen:output -->

To parse the arguments yourself, parse `Configulator::command()` with clap, dispatch, and pass the root matches or the matches of a subcommand to `with_matches`. Config flags are global, so they are in both. `with_matches` reads the flags from those matches and does not parse the arguments again.

### Pitfalls

**A subcommand arg that reuses a config flag.** A long name or shorthand that a config flag has, or `-c`, `-h` or `-V`, is a `FlagConflict` at load, even when the arg is on a subcommand. Here `serve` has `--port` and `-p`, and the config has both:

<!-- docgen:code file=docs-examples/examples/subcommands-conflict.rs region=load -->
```rust
let result = Configulator::<ToolConfig>::new()
    .with_cli_command(
        Command::new("tool")
            .subcommand(Command::new("serve").arg(Arg::new("port").long("port").short('p'))),
    )
    .with_cli_args(vec!["serve".into()])
    .load_with_matches();
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=subcommands-conflict -->
```text
error: flag "port" is already defined; rename one of them (flag = "name", FileOptions::flag_name) or skip the field with flag = "-"
```
<!-- /docgen:output -->

Rename the config flag with `flag = "name"`, or rename the subcommand arg.

**Passing the commands to `Configulator::load`.** `load` does not return the matches. Use `load_with_matches` when the program has subcommands.

### Related

- [Use command-line flags](command-line-flags.md) for a single command, completions and help.
- [Builder methods](../reference/builder.md) for `load_with_matches` and `with_matches`.
- [Errors](../reference/errors.md) for `CLIError` and `FlagConflict`.
- [Names of keys, variables and flags](../concepts/naming.md) for flag names.
