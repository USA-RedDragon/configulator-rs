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
