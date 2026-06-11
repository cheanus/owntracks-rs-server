CREATE TABLE IF NOT EXISTS locations (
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

CREATE INDEX IF NOT EXISTS idx_locations_user_device_tst ON locations (user_name, device, tst DESC);
CREATE INDEX IF NOT EXISTS idx_locations_tst ON locations (tst DESC);
