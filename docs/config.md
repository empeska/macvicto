# Configuration

MacVicto uses a TOML file for configuration.

## Config file location

MacVicto checks the following paths in order:

1. Path specified by the `MACVICTO_CONFIG` environment variable.
2. `/etc/macvicto/macvicto.toml`
3. `./macvicto.toml`
4. `./macvicto.example.toml`

The first available file is used.

## Configuration sections

### `[app]`

| Option | Description |
|---|---|
| `log_level` | Log level |
| `data_dir` | Application data directory |

### `[network]`

| Option | Description |
|---|---|
| `host` | Address the HTTP server listens on |
| `port` | Port the HTTP server listens on |

### `[services.<name>]`

Configuration for external services.

| Option | Description |
|---|---|
| `host` | Service hostname or IP address |
| `port` | Service port |
| `user` | Optional username |
| `token` | Optional API token |

### `[wol.<name>]`

Configuration for Wake-on-LAN devices.

| Option | Description |
|---|---|
| `ip` | Device IP address |
| `mac` | Device MAC address |

### `[rss]`

RSS configuration is defined in the config structure, but the RSS service is not implemented yet.

## Example

See [`macvicto.example.toml`](../macvicto.example.toml).

## Notes

Unknown configuration fields are rejected during deserialization. Configuration values are currently loaded only from the TOML file.
