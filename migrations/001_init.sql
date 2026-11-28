-- migrations/001_init.sql (IMMUTABLE after installed on Kautsar's device, SPEC.md §6.2)

CREATE TABLE IF NOT EXISTS reviews (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  card_guid    TEXT    NOT NULL,
  ts           INTEGER NOT NULL,
  correct      INTEGER NOT NULL CHECK (correct IN (0,1)),
  qtype        TEXT    NOT NULL,
  hinted       INTEGER NOT NULL DEFAULT 0,
  srs_counted  INTEGER NOT NULL DEFAULT 1,
  session_id   TEXT    NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_reviews_card ON reviews(card_guid, ts);
CREATE INDEX IF NOT EXISTS idx_reviews_ts   ON reviews(ts);

CREATE TABLE IF NOT EXISTS sessions (
  id         TEXT PRIMARY KEY,
  started_at INTEGER NOT NULL,
  ended_at   INTEGER,
  kind       TEXT NOT NULL,
  state_json TEXT
);

CREATE TABLE IF NOT EXISTS settings (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS user_notes (
  card_guid  TEXT PRIMARY KEY,
  note       TEXT NOT NULL,
  updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS schema_migrations (
  version    INTEGER PRIMARY KEY,
  applied_at INTEGER NOT NULL
);
