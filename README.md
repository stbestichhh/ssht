# ssht

A small personal CLI for saving SSH commands under names and running them without retyping the full command. Built with Rust.

## Usage

Save a command:

```sh
ssht add tunnel_border --command "ssh -f -N -L 3307:db.example.com:3306 border"
```

Run it:

```sh
ssht tunnel_border
```

List and remove saved commands:

```sh
ssht list
ssht remove tunnel_border
```

## Why

This is a personal tool for my own SSH workflow, not a production-ready product or a project aimed at supporting a broad range of users. The focus is on keeping it simple and useful for everyday tasks.

## Scope

- Save commands under memorable names
- Execute a saved command by name
- List and remove saved commands
- Use the system's OpenSSH client

More functionality can be added when I actually need it.

## Status

Personal project in early development.