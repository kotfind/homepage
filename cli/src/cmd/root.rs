use clap::Parser;

use super::server::ServerCmd;

#[derive(Parser)]
#[command(name = "homepage", disable_help_subcommand = true)]
pub struct Cmd {
    #[command(subcommand)]
    command: Command,
}

#[derive(clap::Subcommand)]
enum Command {
    /// Start the HTTP server
    Server(ServerCmd),
}

impl Cmd {
    pub async fn run(self) {
        match self.command {
            Command::Server(cmd) => cmd.run().await,
        }
    }
}
