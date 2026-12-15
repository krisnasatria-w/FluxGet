CREATE TABLE downloads (
    id TEXT PRIMARY KEY NOT NULL,
    file_name TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN (
        'downloading', 'paused', 'retrying', 'completed', 'failed', 'cancelled'
    )),
    bytes_received INTEGER NOT NULL CHECK (bytes_received >= 0),
    total_bytes INTEGER CHECK (total_bytes IS NULL OR total_bytes >= 0),
    bytes_per_second INTEGER NOT NULL CHECK (bytes_per_second >= 0),
    error TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX downloads_created_at_idx ON downloads (created_at DESC);

PRAGMA user_version = 1;
