# MacVicto

MacVicto is a small self-hosted HTTP server written in Rust. It provides a few utilities for managing services on a local network.

## Features

- Forgejo activity heatmap in JSON format
- Wake-on-LAN device status
- Wake-on-LAN device activation
- TOML-based configuration

## API

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/heatmap` | Returns a Forgejo activity heatmap |
| `GET` | `/wol/status` | Returns the status of configured devices |
| `GET` | `/wol/wake?device=<name>` | Sends a Wake-on-LAN packet to a device |

## Configuration

MacVicto reads its configuration from a TOML file.

By default, it checks these locations in order:

1. `/etc/macvicto/macvicto.toml`
2. `./macvicto.toml`
3. `./macvicto.example.toml`

You can specify a different configuration file using the `MACVICTO_CONFIG` environment variable.

See [`macvicto.example.toml`](macvicto.example.toml) for an example configuration.

## Running

```bash
cargo run --release
```

## Status

MacVicto is a work in progress. Some planned features, such as RSS feed updates, are not implemented yet.
