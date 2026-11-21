use clap::Parser;

use crate::command::Command;

#[derive(Parser)]
pub struct Args {
    #[command(subcommand)]
    pub command: Option<Command>,
}
