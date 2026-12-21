# ssht

A minimal SSH command manager for saving and executing reusable SSH connections, tunnels, and commands. Built with Rust.

## Overview

`ssht` lets you save frequently used SSH invocations under short, memorable names and run them without retyping the full command.

```sh
# Save a tunnel
ssht add tunnel_border --command "ssh -f -N -L 3307:db.example.com:3306 border"

# Run it
ssht tunnel_border

# Save a host connection
ssht add my_server --host 10.0.0.5

# Connect
ssht my_server
```

The goal is to keep the interface small and predictable while relying on the system's OpenSSH client for SSH functionality.

## Planned features

- Add, edit, remove, and list profiles
- Execute a saved profile by name
- Support SSH connections, tunnels, and custom commands
- Store configuration locally in a human-readable format
- Support macOS and Linux

## Status

Early development. The command-line interface and configuration format are not finalized yet.