use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "crush")]
#[command(about = "Crush is a terminal-based AI coding assistant", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    #[arg(short, long)]
    pub debug: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Run Crush with a prompt
    Run {
        /// The prompt to send to the agent
        prompt: String,
        /// Model to use for the large model
        #[arg(long)]
        model: Option<String>,
    },
    /// Manage sessions
    Session {
        #[command(subcommand)]
        command: SessionCommands,
    },
}

#[derive(Subcommand)]
pub enum SessionCommands {
    /// List all sessions
    List,
    /// Delete a session
    Delete { id: String },
}
