mod config;
mod cli;

use std::process::Command;
use cli::{Args, Commands};
use clap::Parser;
use config::{Config, SavedCommand};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let mut config = Config::load()?;

    match args.command {
        Commands::Add { name, command } => {
            if config.commands.contains_key(&name) {
                eprintln!("Command '{name}' already exists");
                return Ok(());
            }

            let Some(parts) = shlex::split(&command) else {
                eprintln!("Invalid command syntax");
                return Ok(());
            };

            let Some((program, args)) = parts.split_first() else {
                eprintln!("Command cannot be empty");
                return Ok(());
            };

            config.commands.insert(name.clone(), SavedCommand {
                program: program.to_string(),
                args: args.to_vec(),
            });
            config.save()?;

            println!("Command '{name}' saved successfully")
        }
        Commands::List => {
            if config.commands.is_empty() {
                eprintln!("No saved commands");
                return Ok(());
            }

            for (id, name) in config.commands.keys().enumerate() {
                println!("{id} {name}")
            }
        },
        Commands::Show { name } => {
            let Some(command) = config.commands.get(&name) else {
                eprintln!("Command '{name}' not found");
                return Ok(());
            };

            println!("Name:\t\t{name}");
            println!("Program:\t{}", command.program);
            println!("Args:\t\t{}", command.args.join(" "));
        },
        Commands::Remove { name } => {
            if config.commands.remove(&name).is_none() {
                eprintln!("Command '{name}' not found");
                return Ok(());
            }

            config.save()?;

            println!("Command '{name}' removed");
        },
        Commands::Run(args) => {
            let Some(name) = args.first() else {
                eprintln!("Missing command name");
                return Ok(());
            };

            let command = name
                .parse::<usize>()
                .ok()
                .and_then(|id| config.commands.keys().nth(id))
                .and_then(|alias| config.commands.get(alias))
                .or_else(|| config.commands.get(name));

            let Some(command) = command else {
                eprintln!("Command '{name}' not found");
                return Ok(());
            };

            let status = Command::new(&command.program)
                .args(&command.args)
                .args(&args[1..])
                .status()?;

            if !status.success() {
                eprintln!("Command exited with status: {status}");
                std::process::exit(status.code().unwrap_or(1));
            }
        },
    }

    Ok(())
}
