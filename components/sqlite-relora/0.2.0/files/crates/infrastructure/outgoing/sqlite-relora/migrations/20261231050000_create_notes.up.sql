-- Example notes table (removable vertical slice).
-- Timestamps are TEXT in fixed-width RFC 3339 UTC, the storage
-- form Relora uses for jiff::Timestamp on SQLite; the strftime
-- defaults are a backstop for rows inserted outside Relora.
CREATE TABLE notes (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
