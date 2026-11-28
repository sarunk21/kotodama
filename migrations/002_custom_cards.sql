-- migrations/002_custom_cards.sql (IMMUTABLE after installed on Kautsar's device)
CREATE TABLE IF NOT EXISTS custom_cards (
  guid           TEXT PRIMARY KEY,
  kind           TEXT NOT NULL,
  term           TEXT NOT NULL,
  reading_kana   TEXT NOT NULL,
  reading_romaji TEXT NOT NULL,
  meaning_en     TEXT NOT NULL,
  meaning_id     TEXT,
  jlpt_source    TEXT NOT NULL,
  jlpt_display   TEXT NOT NULL,
  source_name    TEXT,
  source_ref     TEXT,
  example_jp     TEXT,
  example_id     TEXT,
  note           TEXT,
  tags_json      TEXT NOT NULL DEFAULT '[]',
  imported_at    INTEGER NOT NULL
);
