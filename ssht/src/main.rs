use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about = "A simple SSH command manager", long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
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

    /// Remove a saved command
    Remove {
        /// Name of the command to remove
        name: String,
    },

    /// Execute a saved command by name
    #[command(external_subcommand)]
    Run(Vec<String>),
}

fn main() {
    let args = Args::parse();

    match args.command {
        Commands::Add { name, command } => {
            println!("Adding '{name}': {command}");
        }
        Commands::List => println!("Listing saved commands"),
        Commands::Remove { name } => println!("Removing '{name}'"),
        Commands::Run(args) => {
            println!("Running command: {}", args.join(" "));
        }
    }
}
