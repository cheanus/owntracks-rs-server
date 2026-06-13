# Owntracks Rust Server — Design Specification

## Overview

A lightweight Rust HTTP server that receives location data from the [Owntracks](https://owntracks.org) Android app via HTTPS, stores it in PostgreSQL, and exposes readable query endpoints. Built for a single user running on a cloud server.

## Architecture

```
                         ┌──────────────────┐
                         │  Owntracks App    │
                         │  (Android)        │
                         └────────┬─────────┘
                                   │ POST /pub
                                   │ Basic Auth, JSON body
                                   ▼
┌──────────────────────────────────────────────────────┐
│                   Axum HTTP Server                    │
│                                                      │
│  GET  /health   → health()               ← no auth   │
│  POST /pub      → handle_pub()  → parse → upsert     │
│  GET  /locations   → handle_locations() → select       │
│  GET  /latest      → handle_latest() → select           │
│  GET  /transitions → handle_transitions() → select      │
│  GET  /waypoints   → handle_waypoints() → select        │
│                                                      │
│  Middleware: TraceLayer (INFO request logging)        │
│  Middleware: Basic Auth (all except /health)    │
│  Middleware: CorsLayer (permissive)                   │
└──────────────────────┬───────────────────────────────┘
                       │ sqlx (async)
                       ▼
              ┌──────────────────┐
              │   PostgreSQL 16   │
              │   (cloud server)  │
              └──────────────────┘
```

## Key Decisions

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Web framework | **Axum** | Lightweight, tokio-native, minimal boilerplate |
| DB driver | **sqlx** | Compile-time SQL checks, async, no ORM overhead |
| Configuration | **TOML** | Standard Rust format, serde support |
| Auth | **HTTP Basic Auth** | Owntracks natively supports it; sufficient for single user |
| Serialization | **serde + serde_json** | Standard Rust ecosystem |

## Project Structure

```
owntracks-rs-server/
├── Cargo.toml
├── config.example.toml        # 配置模板（config.toml 被 gitignore）
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── db.rs
│   ├── models.rs
│   ├── errors.rs
│   └── handlers/
│       ├── mod.rs
│       ├── pub_handler.rs
│       └── query_handler.rs
├── migrations/
│   ├── 001_create_locations.sql
│   └── 002_create_transitions_and_waypoints.sql
└── docs/
    ├── client/
    └── superpowers/
```

## Database Schema

### `locations` table (primary)

```sql
CREATE TABLE locations (
    id          BIGSERIAL PRIMARY KEY,
    user_name   TEXT NOT NULL,
    device      TEXT NOT NULL,
    tst         TIMESTAMPTZ NOT NULL,
    lat         DOUBLE PRECISION NOT NULL,
    lon         DOUBLE PRECISION NOT NULL,
    acc         INTEGER,
    alt         INTEGER,
    batt        INTEGER,
    bs          SMALLINT,
    cog         INTEGER,
    vel         INTEGER,
    vac         INTEGER,
    tid         TEXT,
    t           TEXT,
    conn        TEXT,
    tag         TEXT,
    inregions   JSONB,
    inrids      JSONB,
    raw_json    JSONB NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT uq_location UNIQUE NULLS NOT DISTINCT (user_name, device, tst)
);

CREATE INDEX idx_locations_user_device_tst ON locations (user_name, device, tst DESC);
CREATE INDEX idx_locations_tst ON locations (tst DESC);
```

- `raw_json` stores the complete original payload for future reprocessing
- `tst` is the Owntracks epoch timestamp (time of GPS fix)
- `created_at` is server receive time

### `transitions` table (geofence events)

```sql
CREATE TABLE transitions (
    id          BIGSERIAL PRIMARY KEY,
    user_name   TEXT NOT NULL,
    device      TEXT NOT NULL,
    event       TEXT NOT NULL,         -- "enter" or "leave"
    descr       TEXT,                   -- waypoint name
    lat         DOUBLE PRECISION,
    lon         DOUBLE PRECISION,
    tst         TIMESTAMPTZ NOT NULL,
    wtst        TIMESTAMPTZ,            -- waypoint creation time
    t           TEXT,                    -- trigger type (c/b/l)
    rid         TEXT,                    -- region ID
    acc         INTEGER,
    tid         TEXT,
    raw_json    JSONB NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT uq_transition UNIQUE NULLS NOT DISTINCT (user_name, device, tst, rid)
);
```

### `waypoints` table (region definitions)

```sql
CREATE TABLE waypoints (
    id          BIGSERIAL PRIMARY KEY,
    user_name   TEXT NOT NULL,
    device      TEXT NOT NULL,
    descr       TEXT NOT NULL,           -- waypoint name (unique per user+device)
    lat         DOUBLE PRECISION,
    lon         DOUBLE PRECISION,
    rad         INTEGER,                 -- radius (meters)
    tst         TIMESTAMPTZ NOT NULL,
    rid         TEXT,                     -- region ID
    uuid        TEXT,                     -- BLE beacon UUID (iOS)
    major       INTEGER,
    minor       INTEGER,
    raw_json    JSONB NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT uq_waypoint UNIQUE NULLS NOT DISTINCT (user_name, device, descr)
);
```

## API Endpoints

### `POST /pub` — Receive location, transition, and waypoint data from Owntracks app

- **Auth**: Basic Auth required
- **Headers**: `X-Limit-U`, `X-Limit-D` (optional, used for user/device identification)
- **Body**: Owntracks JSON payload (e.g., `{"_type":"location",...}` or `{"_type":"transition",...}` or `{"_type":"waypoint",...}`)
- **Behavior**:
  - Empty payload → return 200 + `[]` (Owntracks friend deletion)
  - Unknown `_type` → return 200 + `[]`, no DB write
  - `location` → upsert into `locations`, return 200 + `[]`
  - `transition` → upsert into `transitions`, return 200 + `[]`
  - `waypoint` → upsert into `waypoints` (update on conflict by `desc`), return 200 + `[]`
- **Success response**: `200` + `[]`
- **Error response**: `400`/`401`/`500` + `{"error":"...","code":"..."}`

### `GET /locations` — Query location history

- **Auth**: Basic Auth required
- **Query params**:
  - `user` (required) — username
  - `device` (optional) — device name; omitting queries all devices for the user
  - `from` (optional) — Unix timestamp lower bound
  - `to` (optional) — Unix timestamp upper bound
  - `limit` (optional, default 100, max 1000) — max results
  - `format` (optional, default `"json"`, or `"geojson"`) — results sorted by `tst ASC` for trajectory output
- **Success response** (json format):
  ```json
  [
    {
      "id": 1, "user": "jane", "device": "phone",
      "tst": 1700000000, "lat": 48.856826, "lon": 2.292713,
      "acc": 10, "alt": 35, "batt": 85, "vel": 0,
      "tid": "JJ", "t": "p", "conn": "w"
    }
  ]
  ```
- **Success response** (geojson format):
  ```json
  {
    "type": "FeatureCollection",
    "features": [
      {
        "type": "Feature",
        "geometry": {
          "type": "LineString",
          "coordinates": [[2.292713, 48.856826], [2.293715, 48.857828]]
        },
        "properties": {
          "user": "jane",
          "device": "phone",
          "from_tst": 1700000000,
          "to_tst": 1700000100,
          "count": 2
        }
      },
      {
        "type": "Feature",
        "geometry": { "type": "Point", "coordinates": [2.292713, 48.856826] },
        "properties": { "tst": 1700000000, "device": "phone", "user": "jane", "batt": 85 }
      }
    ]
  }
  ```
  Results are grouped by device and ordered by `tst` ascending. Each device group produces one `LineString` feature (trajectory line) plus individual `Point` features for each location.

### `GET /latest` — Get latest position per device for a user

- **Auth**: Basic Auth required
- **Query params**:
  - `user` (required) — username
- **Success response**:
  ```json
  [
    {
      "device": "phone",
      "tst": 1700000000, "lat": 48.856826, "lon": 2.292713,
      "batt": 85, "tid": "JJ"
    }
  ]
  ```

### `GET /transitions` — Query geofence transition events

- **Auth**: Basic Auth required
- **Query params**:
  - `user` (required) — username
  - `device` (optional) — device name; omitting queries all devices for the user
  - `from` (optional) — Unix timestamp lower bound
  - `to` (optional) — Unix timestamp upper bound
  - `limit` (optional, default 100, max 1000) — max results
  - `format` (optional, `"json"` or `"geojson"`)
- **Success response** (json format):
  ```json
  [{
    "id": 1, "user": "jane", "device": "phone",
    "event": "enter", "desc": "Home",
    "lat": 48.8568, "lon": 2.2927,
    "tst": 1700000000, "wtst": 1699990000,
    "rid": "abc123", "t": "c"
  }]
  ```
- **Success response** (geojson format):
  ```json
  {
    "type": "FeatureCollection",
    "features": [{
      "type": "Feature",
      "geometry": { "type": "Point", "coordinates": [2.2927, 48.8568] },
      "properties": { "tst": 1700000000, "device": "phone", "event": "enter", "desc": "Home" }
    }]
  }
  ```

### `GET /waypoints` — Query configured waypoints (regions)

- **Auth**: Basic Auth required
- **Query params**:
  - `user` (required) — username
  - `device` (optional) — device name
- **Success response**:
  ```json
  [{
    "id": 1, "user": "jane", "device": "phone",
    "desc": "Home", "lat": 48.8568, "lon": 2.2927, "rad": 100,
    "tst": 1699990000, "rid": "abc123"
  }]
  ```

### `GET /health` — Health check

- **Auth**: None (public)
- **Success response**: `200` + `{"status": "ok"}`

## Configuration

File: `config.toml`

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

`config.toml` is gitignored; use `config.example.toml` as a template.

## Error Handling

| Scenario | Status | Code |
|----------|--------|------|
| Invalid/missing Basic Auth | 401 | `UNAUTHORIZED` |
| Invalid JSON body | 400 | `INVALID_JSON` |
| Missing lat/lon/tst in location | 400 | `MISSING_FIELDS` |
| DB connection failure | 500 | `DB_ERROR` |
| Invalid query parameters | 400 | `INVALID_PARAMS` |

Response format: `{"error": "<message>", "code": "<CODE>"}`

## Out of Scope (v1)

- Encrypted payload (`_type=encrypted`) decryption
- `_type=card`, `_type=steps`, `_type=beacon`, `_type=status`, `_type=configuration` processing
- Friend/card return in HTTP response
- MQTT support
- WebSocket / real-time push
- Rate limiting
- HTTPS termination (expected to run behind nginx/caddy)

## Dependencies (Cargo.toml)

```toml
[dependencies]
axum = "0.7"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sqlx = { version = "0.8", features = ["runtime-tokio", "postgres", "chrono"] }
tower-http = { version = "0.5", features = ["cors", "auth", "trace"] }
toml = "0.8"
chrono = { version = "0.4", features = ["serde"] }
tracing = "0.1"
tracing-subscriber = "0.3"
base64 = "0.22"
```
