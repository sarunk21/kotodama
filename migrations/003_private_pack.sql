-- migrations/003_private_pack.sql (IMMUTABLE after installed on Kautsar's device)
-- One row per level file of the private study pack. Never part of Backup JSON.
CREATE TABLE IF NOT EXISTS private_packs (
  level        TEXT PRIMARY KEY,
  entries_json TEXT    NOT NULL,
  imported_at  INTEGER NOT NULL
);
