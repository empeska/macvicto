# Changelog

## [0.2.0] - 2026-12-04

### Added
- Wake-on-LAN API for checking device status.
- Wake-on-LAN API for waking up configured devices.

## [0.1.0] - 2026-11-28

### Added
- Basic single-threaded HTTP server.
- TOML configuration.
- Forgejo API integration.
- Forgejo user activity heatmap.
- `GET /heatmap` endpoint returning JSON.
- Basic logging of events and errors.

### Known limitations
- The server handles one request per connection.
- HTTP support is minimal.
- RSS functionality is not implemented yet.
