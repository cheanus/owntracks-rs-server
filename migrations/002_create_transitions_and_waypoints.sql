CREATE TABLE IF NOT EXISTS transitions (
    id          BIGSERIAL PRIMARY KEY,
    user_name   TEXT NOT NULL,
    device      TEXT NOT NULL,
    event       TEXT NOT NULL,
    descr       TEXT,
    lat         DOUBLE PRECISION,
    lon         DOUBLE PRECISION,
    tst         TIMESTAMPTZ NOT NULL,
    wtst        TIMESTAMPTZ,
    t           TEXT,
    rid         TEXT,
    acc         INTEGER,
    tid         TEXT,
    raw_json    JSONB NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT uq_transition UNIQUE NULLS NOT DISTINCT (user_name, device, tst, rid)
);

CREATE INDEX IF NOT EXISTS idx_transitions_user_device_tst ON transitions (user_name, device, tst DESC);
CREATE INDEX IF NOT EXISTS idx_transitions_tst ON transitions (tst DESC);

CREATE TABLE IF NOT EXISTS waypoints (
    id          BIGSERIAL PRIMARY KEY,
    user_name   TEXT NOT NULL,
    device      TEXT NOT NULL,
    descr       TEXT NOT NULL,
    lat         DOUBLE PRECISION,
    lon         DOUBLE PRECISION,
    rad         INTEGER,
    tst         TIMESTAMPTZ NOT NULL,
    rid         TEXT,
    uuid        TEXT,
    major       INTEGER,
    minor       INTEGER,
    raw_json    JSONB NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT uq_waypoint UNIQUE NULLS NOT DISTINCT (user_name, device, descr)
);

CREATE INDEX IF NOT EXISTS idx_waypoints_user_device ON waypoints (user_name, device);