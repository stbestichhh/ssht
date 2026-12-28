mod config;
mod cli;

use std::process::Command;
use cli::{Args, Commands};
use clap::Parser;
use config::{Config, SavedCommand};

fn main() {
    let args = Args::parse();
    let mut config = Config::load();

    match args.command {
        Commands::Add { name, command } => {
            if config.commands.contains_key(&name) {
                eprintln!("Command '{name}' already exists");
                return;
            }

            let Some(parts) = shlex::split(&command) else {
                eprintln!("Invalid command syntax");
                return;
            };

            let Some((program, args)) = parts.split_first() else {
                eprintln!("Command cannot be empty");
                return;
            };

            config.commands.insert(name.clone(), SavedCommand {
                program: program.to_string(),
                args: args.to_vec(),
            });
            config.save();

            println!("Command '{name}' saved successfully")
        }
        Commands::List => {
            if config.commands.is_empty() {
                eprintln!("No saved commands");
                return;
            }

            for name in config.commands.keys() {
                eprintln!("{name}")
            }
        },
        Commands::Show { name } => {
            let Some(command) = config.commands.get(&name) else {
                eprintln!("Command '{name}' not found");
                return;
            };

            println!("Name:\t\t{name}");
            println!("Program:\t{}", command.program);
            println!("Args:\t\t{}", command.args.join(" "));
        },
        Commands::Remove { name } => {
            if config.commands.remove(&name).is_none() {
                eprintln!("Command '{name}' not found");
                return;
            }

            config.save();

            println!("Command '{name}' removed");
        },
        Commands::Run(args) => {
            let Some(name) = args.first() else {
                eprintln!("Missing command name");
                return;
            };

            let Some(command) = config.commands.get(name) else {
                eprintln!("Command '{name}' not found");
                return;
            };

            let status = Command::new(&command.program)
                .args(&command.args)
                .status()
                .expect("Failed to execute command");

            if !status.success() {
                eprintln!("Command exited with status: {status}");
            }
        },
    }
}
