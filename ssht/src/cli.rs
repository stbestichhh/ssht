use clap::{Parser, Subcommand};

use crate::config::Config;

#[derive(Parser, Debug)]
#[command(
    version,
    about = "A simple SSH command manager",
    long_about = None,
    after_help = format!("Config file: {}", Config::config_path().display())
)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Save a new SSH command
    Add {
        /// Name of the saved command
        name: String,

        /// SSH command to save
        #[arg(short = 'c', long)]
        command: String,
    },

    /// List all saved commands
    List,

    /// Show details of a saved command
    Show {
        /// Name of the saved command
        name: String,
    },

    /// Remove a saved command
    Remove {
        /// Name of the command to remove
        name: String,
    },

    /// Execute a saved command by name
    #[command(external_subcommand)]
    Run(Vec<String>),
}
