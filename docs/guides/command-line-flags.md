## Rust

### Declare the config

`short` gives a field a one-letter flag. `secret` keeps the value out of `--help`, error messages and `print_config`. `flag = "port"` on `listen-port` renames its level of the flag name, so the file key stays `http.listen-port` and the flag is `--http.port`. `flag = "-"` keeps a field out of the flags:

<!-- docgen:code file=docs-examples/src/flags.rs symbol=Server -->
```rust
#[derive(Config, Debug)]
pub struct Server {
    #[configulator(
        name = "log-level",
        short = 'l',
        default = "info",
        description = "log level: debug, info, warn or error"
    )]
    pub log_level: String,

    #[configulator(name = "tags", description = "labels added to every record")]
    pub tags: Vec<String>,

    #[configulator(name = "http", nested)]
    pub http: ServerHttp,

    #[configulator(
        name = "token",
        default = "changeme",
        secret,
        description = "API token"
    )]
    pub token: String,

    #[configulator(
        name = "scratch-dir",
        flag = "-",
        default = "/var/tmp/myapp",
        description = "scratch directory, set only in the file"
    )]
    pub scratch_dir: String,
}
```
<!-- /docgen:code -->

<!-- docgen:code file=docs-examples/src/flags.rs symbol=ServerHttp -->
```rust
#[derive(Config, Debug)]
pub struct ServerHttp {
    #[configulator(
        name = "host",
        default = "localhost",
        description = "address to listen on"
    )]
    pub host: String,

    #[configulator(
        name = "listen-port",
        flag = "port",
        short = 'p',
        default = "8080",
        description = "port to listen on"
    )]
    pub port: u16,
}
```
<!-- /docgen:code -->

### Turn on the flags

`with_cli_flags` takes a `CLIFlagOptions` with the separator that joins nested names, usually `.`. `with_cli_command` gives the program a name, a version and an about line. `with_cli_args` replaces the process arguments so this page's output does not depend on how it is run. It needs the `testing` feature, and a real program leaves it out:

<!-- docgen:code file=docs-examples/examples/command-line-flags.rs region=load -->
```rust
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
```
<!-- /docgen:code -->

`--help`, `--version` and a clap parse error come back as `ConfigulatorError::CLIError`. A real program calls `e.exit()` on it, which prints the text and exits with the right status. This program prints the text instead, so the output shows on the page.

<!-- docgen:output crate=docs-examples example=command-line-flags -->
```text
log-level = info
tags = []
http.host = localhost
http.listen-port = 8080
token = (redacted)
scratch-dir = /var/tmp/myapp
```
<!-- /docgen:output -->

A flag replaces the file and the environment. `-l` and `-p` are the shorthands. The token is a secret, so `print_config` shows `(redacted)`:

<!-- docgen:output crate=docs-examples example=command-line-flags args="-l warn -p 7000 --token abc" -->
```text
log-level = warn
tags = []
http.host = localhost
http.listen-port = 7000
token = (redacted)
scratch-dir = /var/tmp/myapp
```
<!-- /docgen:output -->

The flag for `listen-port` is `--http.port`, because of `flag = "port"`. The old name is not a flag:

<!-- docgen:output crate=docs-examples example=command-line-flags args="--http.listen-port 5" -->
```text
error: unexpected argument '--http.listen-port' found

  tip: a similar argument exists: '--http.port'

Usage: myapp --http.port <http.port>

For more information, try '--help'.
```
<!-- /docgen:output -->

### Help and version

`--help` lists every flag with its default and description. `token` has a default in the struct, and the help leaves it out because the field is secret. `scratch-dir` has no flag:

<!-- docgen:output crate=docs-examples example=command-line-flags args="--help" -->
```text
Print the loaded config

Usage: myapp [OPTIONS]

Options:
  -c, --config <config>        config file [default: config.yaml]
  -l, --log-level <log-level>  log level: debug, info, warn or error [default: info]
      --tags <tags>            labels added to every record
      --http.host <http.host>  address to listen on [default: localhost]
  -p, --http.port <http.port>  port to listen on [default: 8080]
      --token <token>          API token
  -h, --help                   Print help
  -V, --version                Print version
```
<!-- /docgen:output -->

`--version` exists only because the command has `.version(...)`:

<!-- docgen:output crate=docs-examples example=command-line-flags args="--version" -->
```text
myapp 1.2.0
```
<!-- /docgen:output -->

`--config` and `-c` come from the file layer, and the help shows the first search path as its default. See [Load a config file](load-a-config-file.md). A missing `-c` file is an error:

<!-- docgen:output crate=docs-examples example=command-line-flags args="-c nope.yaml" -->
```text
error: config file nope.yaml: No such file or directory (os error 2)
```
<!-- /docgen:output -->

### Bool flags

A bool flag takes a value only after `=`. `--debug` sets it, `--debug=false` clears it. The struct has a `debug` field with `short = 'd'` and a `color` field that defaults to true:

<!-- docgen:code file=docs-examples/src/flags.rs symbol=Switches -->
```rust
#[derive(Config, Debug)]
pub struct Switches {
    #[configulator(
        name = "debug",
        short = 'd',
        default = "false",
        description = "print debug output"
    )]
    pub debug: bool,

    #[configulator(name = "color", default = "true", description = "color the output")]
    pub color: bool,
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=bool-flags -->
```text
--debug: debug=true color=true
--debug=false: debug=false color=true
--color=false -d: debug=true color=false
--debug false: error: unexpected argument 'false' found
```
<!-- /docgen:output -->

In `--debug false`, the flag is set and `false` is left over as the next argument. A command with no positional arguments rejects it, as the last line shows. Because a bool flag never takes the next argument, it cannot swallow a subcommand name.

### Lists

A list flag repeats, and it does not split at commas. `--tags a,b --tags c` is two elements, `a,b` and `c`. The line below prints them with a space between, so `a,b c` is two elements:

<!-- docgen:output crate=docs-examples example=command-line-flags args="--tags a,b --tags c" -->
```text
log-level = info
tags = [a,b c]
http.host = localhost
http.listen-port = 8080
token = (redacted)
scratch-dir = /var/tmp/myapp
```
<!-- /docgen:output -->

Splitting at commas is for default values and environment variables. See [Read environment variables](environment-variables.md).

### Completions

`Configulator::command()` returns the clap `Command` that the load parses, with every config flag. Pass it to `clap_complete`. This prints a fish script, which has one line for each flag:

<!-- docgen:code file=docs-examples/examples/completions.rs region=generate -->
```rust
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
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=completions -->
```text
complete -c myapp -s c -l config -d 'config file' -r -F
complete -c myapp -s l -l log-level -d 'log level: debug, info, warn or error' -r
complete -c myapp -l tags -d 'labels added to every record' -r
complete -c myapp -l http.host -d 'address to listen on' -r
complete -c myapp -s p -l http.port -d 'port to listen on' -r
complete -c myapp -l token -d 'API token' -r
complete -c myapp -s h -l help -d 'Print help'
```
<!-- /docgen:output -->

`Shell::Bash`, `Shell::Zsh`, `Shell::PowerShell` and `Shell::Elvish` print the other scripts. The `command` call returns an error when two flags clash.

### Pitfalls

**A value that does not parse.** The loader reports it, and the message names the key and the flag. Clap does not check the type:

<!-- docgen:output crate=docs-examples example=command-line-flags args="--http.port eighty" -->
```text
error: http.listen-port: cannot parse "eighty" from --http.port: invalid digit found in string
```
<!-- /docgen:output -->

**An unknown flag.** Clap rejects it and suggests a close one:

<!-- docgen:output crate=docs-examples example=command-line-flags args="--scratch-dir x" -->
```text
error: unexpected argument '--scratch-dir' found

Usage: myapp [OPTIONS]

For more information, try '--help'.
```
<!-- /docgen:output -->

**Two fields of one struct with the same `short`.** This does not compile. The derive names the first field that has the letter:

<!-- docgen:code file=configulator/tests/ui/short-duplicate.stderr -->
```
error: short = 'p' is already used by field "listen"
 --> tests/ui/short-duplicate.rs:9:5
  |
9 |     peer: u16,
  |     ^^^^
```
<!-- /docgen:code -->

**Two flags with the same name or shorthand at load.** The load returns `FlagConflict` and does not panic. It happens when two fields produce one long flag name, when two structs share a `short`, because each struct is checked on its own at compile time, or when a field and a custom arg on the command share a name or shorthand. The two ports here both use `flag = "port"`:

<!-- docgen:code file=docs-examples/src/conflicts.rs symbol=TwoPorts -->
```rust
#[derive(Config, Debug)]
pub struct TwoPorts {
    #[configulator(name = "listen-port", flag = "port", default = "80")]
    pub listen: u16,

    #[configulator(name = "admin-port", flag = "port", default = "81")]
    pub admin: u16,
}
```
<!-- /docgen:code -->

<!-- docgen:output crate=docs-examples example=errors args="flag-conflict" -->
```text
flag "port" is already defined; rename one of them (flag = "name", FileOptions::flag_name) or skip the field with flag = "-"
```
<!-- /docgen:output -->

A custom arg that takes a field's shorthand gives the other form of the message:

<!-- docgen:output crate=docs-examples example=errors args="shorthand-conflict" -->
```text
flag "verbose": shorthand "v" is already used by flag "version"
```
<!-- /docgen:output -->

**`-c`, `-h` and `-V`.** They are reserved. See [Names of keys, variables and flags](../concepts/naming.md).

### Related

- [Use subcommands](subcommands.md) for a command with several subcommands.
- [Derive attributes](../reference/attributes.md) for `short`, `flag` and `secret`.
- [Builder methods](../reference/builder.md) for `with_cli_flags`, `with_cli_command` and `command`.
- [Errors](../reference/errors.md) for `CLIError`, `ParseError` and `FlagConflict`.
- [Layers and precedence](../concepts/layers.md) for the order of the layers.
