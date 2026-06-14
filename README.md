# owntracks-rs-server

A lightweight [Owntracks](https://owntracks.org) HTTP server written in Rust. Receives location data from the Owntracks mobile app via HTTP POST, stores it in PostgreSQL, and exposes query endpoints for retrieval in JSON or GeoJSON format.

## Features

- Receives location, geofence transition, and waypoint data from Owntracks devices
- Query location history with filtering by user, device, and time range
- Get latest position per device for any user
- Retrieve geofence transition events (enter/leave)
- Query configured waypoints/regions
- GeoJSON output for location and transition queries (trajectory LineStrings + point markers)
- HTTP Basic Authentication for all endpoints (except `/health`)
- Duplicate location deduplication (same user + device + timestamp)
- Waypoint upsert support

## API Endpoints

All data endpoints require HTTP Basic Authentication.

| Endpoint | Method | Description |
|----------|--------|-------------|
| `POST /pub` | Auth | Receive location/transition/waypoint data from Owntracks app |
| `GET /locations?user=<user>` | Auth | Query location history |
| `GET /latest?user=<user>` | Auth | Get latest position per device |
| `GET /transitions?user=<user>` | Auth | Query geofence transition events |
| `GET /waypoints?user=<user>` | Auth | Query waypoints/regions |
| `GET /health` | None | Health check |

### Query Parameters

| Parameter | Endpoints | Description |
|-----------|-----------|-------------|
| `user` | All query endpoints | **Required.** Username to query |
| `device` | locations, transitions, waypoints | Filter by device name |
| `from` | locations, transitions | Start timestamp (Unix epoch) |
| `to` | locations, transitions | End timestamp (Unix epoch) |
| `limit` | locations, transitions | Max results (default 100, max 1000) |
| `format` | locations, transitions | Output format: `json` or `geojson` |

### POST /pub

The Owntracks app sends JSON payloads to this endpoint. Supported `_type` values:

- `location` — GPS location with optional battery, altitude, accuracy, etc.
- `transition` — Geofence enter/leave events
- `waypoint` — Region/beacon waypoint definitions

User and device are extracted from `X-Limit-U` / `X-Limit-D` headers, or from the `topic` field.

## Prerequisites

- Rust (edition 2024)
- PostgreSQL 14+

## Quick Start

1. **Set up the database**

```sql
CREATE USER owntracks WITH PASSWORD 'your-db-password';
CREATE DATABASE owntracks OWNER owntracks;
```

2. **Configure**

```bash
cp config.example.toml config.toml
# Edit config.toml with your database credentials and auth settings
```

3. **Run**

```bash
cargo run
```

The server will start on the configured host:port (default `0.0.0.0:5454`), run database migrations automatically, and start accepting requests.

## Configuration

Configuration is via `config.toml` (not tracked in git; use `config.example.toml` as a template):

```toml
[server]
host = "0.0.0.0"
port = 5454

[database]
host = "localhost"
port = 5432
user = "owntracks"
password = "your-db-password"
dbname = "owntracks"

[auth]
username = "owntracks"
password = "your-api-password"
```

## Architecture

- **Web framework:** [Axum](https://github.com/tokio-rs/axum) 0.7
- **Database:** PostgreSQL via [sqlx](https://github.com/launchbadge/sqlx) 0.8 (async, compile-time checked SQL)
- **Auth:** HTTP Basic Authentication
- **Logging:** `tracing` + `tracing-subscriber`

The server is designed to run behind a reverse proxy (nginx, Caddy) for TLS termination.

## Database Schema

Three tables are created automatically via migration files in `migrations/`:

- **`locations`** — GPS location history with deduplication on `(user_name, device, tst)`
- **`transitions`** — Geofence enter/leave events
- **`waypoints`** — Region definitions with upsert by `(user_name, device, descr)`

All tables include a `raw_json` column storing the original payload for reprocessing.

## Owntracks App Setup

In the Owntracks app, configure:

- **Mode:** HTTP
- **URL:** `https://your-server:5454/pub`
- **Auth:** HTTP Basic with your configured credentials
- **Identification:** Set `X-Limit-U` (user) and `X-Limit-D` (device), or use the `topic` field in payload

## License

MIT