pub mod agent;
pub mod cmd;
pub mod config;
pub mod db;
pub mod lsp;
pub mod mcp;
pub mod models;
pub mod ui;
pub mod hooks;

use crate::config::Config;
use crate::cmd::Cli;
use clap::Parser;
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let args = Cli::parse();

    let working_dir = env::current_dir()?;
    let _config = Config::load(working_dir, None, args.debug)?;

    if let Some(command) = args.command {
        match command {
            crate::cmd::Commands::Run { prompt, .. } => {
                println!("Running with prompt: {}", prompt);
            }
            crate::cmd::Commands::Session { .. } => {
                println!("Session management");
            }
        }
    } else {
        println!("Starting interactive mode (TUI)");
    }

    Ok(())
}
