# ssht

A small Rust CLI for saving SSH commands under names and running them without retyping the full command.

## Install from GitHub

Install Rust and Cargo first. Then install `ssht` directly from the `master` branch:

```sh
cargo install --git https://github.com/stbestichhh/ssht --branch master --locked ssht
```

Cargo installs the `ssht` executable in its `bin` directory, usually `~/.cargo/bin`. Make sure that directory is on your `PATH`.

The `ssh` executable from OpenSSH must also be available on your `PATH` when you run saved commands.

## Usage

Save an SSH command:

```sh
ssht add tunnel_border --command "ssh -f -N -L 3307:db.example.com:3306 border"
```

Run it by its saved name:

```sh
ssht tunnel_border
```

Or use its numbered ID from the list:

```sh
ssht list
# 0 tunnel_border
ssht 0
```

List, inspect, and remove saved commands:

```sh
ssht list
ssht show tunnel_border
ssht remove tunnel_border
```

IDs follow the alphabetical order shown by `ssht list` and can change when aliases are added or removed.

Run `ssht --help` for the full command list and the path to the config file.

## License

MIT. See [LICENSE](LICENSE).
