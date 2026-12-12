use kotodama_core::card::{Card, Kind, ReviewEvent};
use kotodama_core::drill::SessionState;
use kotodama_core::pack::PackEntry;
use serde::Deserialize;
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

pub mod raw_db {
    use super::*;

    #[wasm_bindgen(js_namespace = ["kd", "db"])]
    extern "C" {
        #[wasm_bindgen(catch, js_name = open)]
        pub async fn open() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = exec)]
        pub async fn exec(sql: &str, params_json: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = query)]
        pub async fn query(sql: &str, params_json: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = execBatch)]
        pub async fn exec_batch(stmts_json: &str) -> Result<JsValue, JsValue>;
    }
}

pub mod raw_files {
    use super::*;

    #[wasm_bindgen(js_namespace = ["kd", "files"])]
    extern "C" {
        #[wasm_bindgen(catch, js_name = saveAutoBackup)]
        pub async fn save_auto_backup(filename: &str, text: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = deleteAutoBackup)]
        pub async fn delete_auto_backup(filename: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = saveText)]
        pub async fn save_text(filename: &str, text: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = pickText)]
        pub async fn pick_text() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = pickFiles)]
        pub async fn pick_files(accept: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = pickFile)]
        pub async fn pick_file(accept: &str) -> Result<JsValue, JsValue>;
    }
}

pub mod raw_tts {
    use super::*;

    #[wasm_bindgen(js_namespace = ["kd", "tts"])]
    extern "C" {
        #[wasm_bindgen(js_name = setPreferredVoiceJp)]
        pub fn set_preferred_voice_jp(voice_name: &str);

        #[wasm_bindgen(catch, js_name = isJapaneseAvailable)]
        pub async fn is_japanese_available() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = speak)]
        pub async fn speak(text: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = speakSequence)]
        pub async fn speak_sequence(items_json: &str, pause_ms: u32) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = stop)]
        pub async fn stop() -> Result<JsValue, JsValue>;
    }
}

pub mod raw_app {
    use super::*;

    #[wasm_bindgen(js_namespace = ["kd", "app"])]
    extern "C" {
        #[wasm_bindgen(js_name = onBack)]
        pub fn on_back(cb: &js_sys::Function);

        #[wasm_bindgen(js_name = exitApp)]
        pub fn exit_app();

        #[wasm_bindgen(catch, js_name = latestRelease)]
        pub async fn latest_release() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(js_name = openUrl)]
        pub fn open_url(url: &str);

        #[wasm_bindgen(catch, js_name = loadContent)]
        pub async fn load_content() -> Result<JsValue, JsValue>;
    }
}

pub mod raw_ai {
    use super::*;

    #[wasm_bindgen(js_namespace = ["kd", "ai"])]
    extern "C" {
        #[wasm_bindgen(catch, js_name = chatJson)]
        pub async fn chat_json(
            api_key: &str,
            system_prompt: &str,
            user_prompt: &str,
        ) -> Result<JsValue, JsValue>;
    }
}

pub mod raw_notif {
    use super::*;

    #[wasm_bindgen(js_namespace = ["kd", "notif"])]
    extern "C" {
        #[wasm_bindgen(catch, js_name = syncSchedule)]
        pub async fn sync_schedule(
            enabled: bool,
            hour: u32,
            minute: u32,
            days_csv: &str,
            body_text: &str,
            skip_today: bool,
            rest_offsets: &str,
        ) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = sendTest)]
        pub async fn send_test(body_text: &str) -> Result<JsValue, JsValue>;
    }
}

pub mod raw_commute {
    use super::*;

    #[wasm_bindgen(js_namespace = ["kd", "commute"])]
    extern "C" {
        #[wasm_bindgen(catch, js_name = setQuiz)]
        pub async fn set_quiz(on: bool, live: bool) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = setFollow)]
        pub async fn set_follow(on: bool, live: bool) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(js_name = onState)]
        pub fn on_state(cb: &js_sys::Function);

        #[wasm_bindgen(catch, js_name = start)]
        pub async fn start(
            playlist_json: &str,
            start_index: u32,
            rate: f32,
            id_rate: f32,
            pause_ms: u32,
            repeat_jp: u32,
            include_example: bool,
            timer_minutes: u32,
            voice_jp: &str,
            voice_id: &str,
        ) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = pause)]
        pub async fn pause() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = resume)]
        pub async fn resume() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = next)]
        pub async fn next() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = prev)]
        pub async fn prev() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = stop)]
        pub async fn stop() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = updateConfig)]
        pub async fn update_config(
            rate: f32,
            id_rate: f32,
            pause_ms: u32,
            repeat_jp: u32,
            include_example: bool,
            timer_minutes: u32,
            voice_jp: &str,
            voice_id: &str,
        ) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = listVoices)]
        pub async fn list_voices() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = testVoice)]
        pub async fn test_voice(
            lang: &str,
            voice_name: &str,
            text: &str,
            rate: f32,
        ) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = checkOfflineVoices)]
        pub async fn check_offline_voices() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = openTtsSettings)]
        pub async fn open_tts_settings() -> Result<JsValue, JsValue>;
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct PickedFile {
    pub name: String,
    pub size: usize,
    pub text: String,
}

pub fn js_err_string(err: JsValue) -> String {
    if let Some(s) = err.as_string() {
        return s;
    }
    js_sys::JSON::stringify(&err)
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_else(|| format!("{err:?}"))
}

pub fn now_ms() -> i64 {
    js_sys::Date::now() as i64
}

pub fn now_iso_utc() -> String {
    js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_else(|| "2026-01-01T00:00:00Z".to_string())
}

pub fn tz_offset_minutes() -> i32 {
    -(js_sys::Date::new_0().get_timezone_offset() as i32)
}

#[derive(Deserialize)]
struct SettingRow {
    key: String,
    value: String,
}

#[derive(Deserialize)]
struct SessionRow {
    state_json: Option<String>,
}

#[derive(Deserialize)]
struct CustomCardRow {
    guid: String,
    kind: String,
    term: String,
    reading_kana: String,
    reading_romaji: String,
    meaning_en: String,
    meaning_id: Option<String>,
    jlpt_source: String,
    jlpt_display: String,
    source_name: Option<String>,
    source_ref: Option<String>,
    example_jp: Option<String>,
    example_id: Option<String>,
    note: Option<String>,
    tags_json: Option<String>,
}

pub async fn db_open() -> Result<(), String> {
    raw_db::open().await.map(|_| ()).map_err(js_err_string)
}

pub async fn db_load_reviews() -> Result<Vec<ReviewEvent>, String> {
    let val = raw_db::query(
        "SELECT card_guid, ts, correct, qtype, hinted, srs_counted, session_id FROM reviews ORDER BY ts ASC",
        "[]",
    )
    .await
    .map_err(js_err_string)?;
    let raw = val.as_string().unwrap_or_else(|| "[]".to_string());
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

pub async fn db_insert_review(ev: &ReviewEvent) -> Result<(), String> {
    let params = serde_json::json!([
        ev.card_guid,
        ev.ts,
        ev.correct,
        ev.qtype,
        ev.hinted,
        ev.srs_counted,
        ev.session_id
    ])
    .to_string();
    raw_db::exec(
        "INSERT INTO reviews (card_guid, ts, correct, qtype, hinted, srs_counted, session_id) VALUES (?, ?, ?, ?, ?, ?, ?)",
        &params,
    )
    .await
    .map(|_| ())
    .map_err(js_err_string)
}

pub async fn db_load_custom_cards() -> Result<Vec<Card>, String> {
    let val = raw_db::query(
        "SELECT guid, kind, term, reading_kana, reading_romaji, meaning_en, meaning_id, jlpt_source, jlpt_display, source_name, source_ref, example_jp, example_id, note, tags_json FROM custom_cards ORDER BY imported_at ASC, guid ASC",
        "[]",
    )
    .await
    .map_err(js_err_string)?;
    let raw = val.as_string().unwrap_or_else(|| "[]".to_string());
    let rows: Vec<CustomCardRow> = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let kind = match r.kind.as_str() {
                "kana" => Kind::Kana,
                "kanji" => Kind::Kanji,
                _ => Kind::Kotoba,
            };
            let tags: Vec<String> = r
                .tags_json
                .as_deref()
                .and_then(|j| serde_json::from_str(j).ok())
                .unwrap_or_default();
            Card {
                guid: r.guid,
                kind,
                term: r.term,
                reading_kana: r.reading_kana,
                reading_romaji: r.reading_romaji,
                meaning_en: r.meaning_en,
                meaning_id: r.meaning_id,
                jlpt_source: r.jlpt_source,
                jlpt_display: r.jlpt_display,
                deck_order: None,
                tags,
                related_kotoba: Vec::new(),
                components: Vec::new(),
                source_name: r.source_name,
                source_ref: r.source_ref,
                example_jp: r.example_jp,
                example_id: r.example_id,
                mnemonic_id: None,
                note: r.note,
            }
        })
        .collect())
}

pub async fn db_save_custom_cards(cards: &[Card], imported_at: i64) -> Result<(), String> {
    let stmt = "INSERT OR REPLACE INTO custom_cards (guid, kind, term, reading_kana, reading_romaji, meaning_en, meaning_id, jlpt_source, jlpt_display, source_name, source_ref, example_jp, example_id, note, tags_json, imported_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";
    let batch: Vec<serde_json::Value> = cards
        .iter()
        .map(|c| {
            let kind_str = match c.kind {
                Kind::Kana => "kana",
                Kind::Kanji => "kanji",
                Kind::Kotoba => "kotoba",
            };
            let tags_json = serde_json::to_string(&c.tags).unwrap_or_else(|_| "[]".to_string());
            serde_json::json!({
                "statement": stmt,
                "values": [
                    c.guid,
                    kind_str,
                    c.term,
                    c.reading_kana,
                    c.reading_romaji,
                    c.meaning_en,
                    c.meaning_id,
                    c.jlpt_source,
                    c.jlpt_display,
                    c.source_name,
                    c.source_ref,
                    c.example_jp,
                    c.example_id,
                    c.note,
                    tags_json,
                    imported_at
                ]
            })
        })
        .collect();
    let payload = serde_json::to_string(&batch).map_err(|e| e.to_string())?;
    raw_db::exec_batch(&payload)
        .await
        .map(|_| ())
        .map_err(js_err_string)
}

pub async fn db_clear_custom_cards() -> Result<(), String> {
    raw_db::exec("DELETE FROM custom_cards", "[]")
        .await
        .map(|_| ())
        .map_err(js_err_string)
}

#[derive(Deserialize)]
struct PackRow {
    entries_json: String,
}

pub async fn db_load_private_pack() -> Result<Vec<PackEntry>, String> {
    let val = raw_db::query(
        "SELECT entries_json FROM private_packs ORDER BY level DESC",
        "[]",
    )
    .await
    .map_err(js_err_string)?;
    let raw = val.as_string().unwrap_or_else(|| "[]".to_string());
    let rows: Vec<PackRow> = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let mut entries = Vec::new();
    for row in rows {
        let level: Vec<PackEntry> =
            serde_json::from_str(&row.entries_json).map_err(|e| e.to_string())?;
        entries.extend(level);
    }
    Ok(entries)
}

/// Replaces the stored entries of one level.
pub async fn db_save_private_pack(
    level: &str,
    entries: &[PackEntry],
    imported_at: i64,
) -> Result<(), String> {
    let json = serde_json::to_string(entries).map_err(|e| e.to_string())?;
    let params = serde_json::json!([level, json, imported_at]).to_string();
    raw_db::exec(
        "INSERT OR REPLACE INTO private_packs (level, entries_json, imported_at) VALUES (?, ?, ?)",
        &params,
    )
    .await
    .map(|_| ())
    .map_err(js_err_string)
}

pub async fn db_clear_private_pack() -> Result<(), String> {
    raw_db::exec("DELETE FROM private_packs", "[]")
        .await
        .map(|_| ())
        .map_err(js_err_string)
}

pub async fn db_load_settings() -> Result<BTreeMap<String, String>, String> {
    let val = raw_db::query("SELECT key, value FROM settings", "[]")
        .await
        .map_err(js_err_string)?;
    let raw = val.as_string().unwrap_or_else(|| "[]".to_string());
    let rows: Vec<SettingRow> = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    Ok(rows.into_iter().map(|r| (r.key, r.value)).collect())
}

pub async fn db_set_setting(key: &str, value: &str) -> Result<(), String> {
    let params = serde_json::json!([key, value]).to_string();
    raw_db::exec(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)",
        &params,
    )
    .await
    .map(|_| ())
    .map_err(js_err_string)
}

pub async fn db_save_session(session: &SessionState) -> Result<(), String> {
    let state_json = serde_json::to_string(session).map_err(|e| e.to_string())?;
    let params = serde_json::json!([
        session.session_id,
        session.started_at,
        Option::<i64>::None,
        session.kind.as_str(),
        state_json
    ])
    .to_string();
    raw_db::exec(
        "INSERT OR REPLACE INTO sessions (id, started_at, ended_at, kind, state_json) VALUES (?, ?, ?, ?, ?)",
        &params,
    )
    .await
    .map(|_| ())
    .map_err(js_err_string)
}

pub async fn db_finish_session(session_id: &str, ended_at: i64) -> Result<(), String> {
    let params = serde_json::json!([ended_at, session_id]).to_string();
    raw_db::exec(
        "UPDATE sessions SET ended_at = ?, state_json = NULL WHERE id = ?",
        &params,
    )
    .await
    .map(|_| ())
    .map_err(js_err_string)
}

pub async fn db_load_active_session() -> Result<Option<SessionState>, String> {
    let val = raw_db::query(
        "SELECT state_json FROM sessions WHERE state_json IS NOT NULL ORDER BY started_at DESC LIMIT 1",
        "[]",
    )
    .await
    .map_err(js_err_string)?;
    let raw = val.as_string().unwrap_or_else(|| "[]".to_string());
    let rows: Vec<SessionRow> = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let Some(first) = rows.into_iter().next() else {
        return Ok(None);
    };
    let Some(json) = first.state_json else {
        return Ok(None);
    };
    let parsed: SessionState = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    if parsed.finished {
        Ok(None)
    } else {
        Ok(Some(parsed))
    }
}

pub async fn files_save_text(filename: &str, text: &str) -> Result<String, String> {
    let val = raw_files::save_text(filename, text)
        .await
        .map_err(js_err_string)?;
    Ok(val.as_string().unwrap_or_else(|| filename.to_string()))
}

/// Writes an automatic backup and returns the names of the files in the backup folder.
pub async fn files_save_auto_backup(filename: &str, text: &str) -> Result<Vec<String>, String> {
    let val = raw_files::save_auto_backup(filename, text)
        .await
        .map_err(js_err_string)?;
    Ok(val
        .as_string()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default())
}

pub async fn files_delete_auto_backup(filename: &str) {
    let _ = raw_files::delete_auto_backup(filename).await;
}

pub async fn files_pick_text() -> Result<Option<String>, String> {
    let val = raw_files::pick_text().await.map_err(js_err_string)?;
    if val.is_null() || val.is_undefined() {
        return Ok(None);
    }
    Ok(val.as_string())
}

/// Lets the user pick any number of CSV files; empty when the picker is dismissed.
pub async fn files_pick_csv_many() -> Result<Vec<PickedFile>, String> {
    let val = raw_files::pick_files(".csv,text/csv,text/plain")
        .await
        .map_err(js_err_string)?;
    match val.as_string() {
        Some(raw) => serde_json::from_str(&raw).map_err(|e| e.to_string()),
        None => Ok(Vec::new()),
    }
}

pub async fn files_pick_csv() -> Result<Option<PickedFile>, String> {
    let val = raw_files::pick_file(".csv,text/csv,text/plain")
        .await
        .map_err(js_err_string)?;
    if val.is_null() || val.is_undefined() {
        return Ok(None);
    }
    let raw = val.as_string().ok_or_else(|| "Berkas kosong".to_string())?;
    let parsed: PickedFile = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    Ok(Some(parsed))
}

pub async fn tts_speak(text: &str) {
    let _ = raw_tts::speak(text).await;
}

pub async fn tts_speak_sequence(items: &[String], pause_ms: u32) {
    if items.is_empty() {
        return;
    }
    if items.len() == 1 {
        let _ = raw_tts::speak(&items[0]).await;
        return;
    }
    if let Ok(json) = serde_json::to_string(items) {
        let _ = raw_tts::speak_sequence(&json, pause_ms).await;
    }
}

pub async fn tts_stop() {
    let _ = raw_tts::stop().await;
}

pub async fn tts_is_japanese_available() -> bool {
    raw_tts::is_japanese_available()
        .await
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

pub async fn db_load_user_notes() -> Result<Vec<kotodama_core::backup::UserNote>, String> {
    let val = raw_db::query(
        "SELECT card_guid, note, updated_at FROM user_notes ORDER BY updated_at DESC",
        "[]",
    )
    .await
    .map_err(js_err_string)?;
    let raw = val.as_string().unwrap_or_else(|| "[]".to_string());
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

pub async fn db_save_user_note(card_guid: &str, note: &str, updated_at: i64) -> Result<(), String> {
    if note.trim().is_empty() {
        let params = serde_json::json!([card_guid]).to_string();
        raw_db::exec("DELETE FROM user_notes WHERE card_guid = ?", &params)
            .await
            .map(|_| ())
            .map_err(js_err_string)
    } else {
        let params = serde_json::json!([card_guid, note, updated_at]).to_string();
        raw_db::exec(
            "INSERT OR REPLACE INTO user_notes (card_guid, note, updated_at) VALUES (?, ?, ?)",
            &params,
        )
        .await
        .map(|_| ())
        .map_err(js_err_string)
    }
}

pub async fn db_save_user_notes_batch(
    notes: &[kotodama_core::backup::UserNote],
) -> Result<(), String> {
    if notes.is_empty() {
        return Ok(());
    }
    let stmts: Vec<serde_json::Value> = notes
        .iter()
        .map(|n| {
            serde_json::json!({
                "statement": "INSERT OR REPLACE INTO user_notes (card_guid, note, updated_at) VALUES (?, ?, ?)",
                "values": [n.card_guid, n.note, n.updated_at]
            })
        })
        .collect();
    let payload = serde_json::to_string(&stmts).map_err(|e| e.to_string())?;
    raw_db::exec_batch(&payload)
        .await
        .map(|_| ())
        .map_err(js_err_string)
}

pub fn scroll_content_to_top() {
    if let Ok(Some(el)) = leptos::prelude::document().query_selector("main.content") {
        el.set_scroll_top(0);
    }
}

/// Subtle 10ms tactile haptic feedback via Web Vibration API (no extra crate dependency).
pub fn haptic_tap() {
    let global = js_sys::global();
    if let Ok(nav) = js_sys::Reflect::get(&global, &JsValue::from_str("navigator"))
        && let Ok(vib) = js_sys::Reflect::get(&nav, &JsValue::from_str("vibrate"))
        && let Some(func) = vib.dyn_ref::<js_sys::Function>()
    {
        let _ = func.call1(&nav, &JsValue::from_f64(10.0));
    }
}

/// Schedules a one-shot browser timer and returns its handle id (cancelable with `clear_timeout`).
pub fn set_timeout_ms<F: FnOnce() + 'static>(ms: i32, cb: F) -> i32 {
    let closure = Closure::once_into_js(cb);
    let global = js_sys::global();
    if let Ok(st) = js_sys::Reflect::get(&global, &JsValue::from_str("setTimeout"))
        && let Some(func) = st.dyn_ref::<js_sys::Function>()
        && let Ok(val) = func.call2(&global, &closure, &JsValue::from_f64(ms as f64))
    {
        return val.as_f64().unwrap_or(0.0) as i32;
    }
    0
}

pub fn clear_timeout(handle: i32) {
    if handle == 0 {
        return;
    }
    let global = js_sys::global();
    if let Ok(ct) = js_sys::Reflect::get(&global, &JsValue::from_str("clearTimeout"))
        && let Some(func) = ct.dyn_ref::<js_sys::Function>()
    {
        let _ = func.call1(&global, &JsValue::from_f64(handle as f64));
    }
}

/// Registers the Android hardware back-button / gesture listener once at startup.
pub fn register_back_handler<F: Fn() + 'static>(cb: F) {
    let closure = Closure::<dyn Fn()>::new(cb);
    if let Some(func) = closure.as_ref().dyn_ref::<js_sys::Function>() {
        raw_app::on_back(func);
    }
    closure.forget();
}

fn dark_media_query() -> Option<JsValue> {
    let global = js_sys::global();
    let mm = js_sys::Reflect::get(&global, &JsValue::from_str("matchMedia")).ok()?;
    let func = mm.dyn_ref::<js_sys::Function>()?;
    func.call1(&global, &JsValue::from_str("(prefers-color-scheme: dark)"))
        .ok()
}

/// Whether the OS/WebView currently prefers a dark colour scheme.
pub fn system_prefers_dark() -> bool {
    dark_media_query()
        .and_then(|mql| js_sys::Reflect::get(&mql, &JsValue::from_str("matches")).ok())
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// Calls `cb` with the new value whenever the system colour scheme changes (registered once).
pub fn watch_system_dark<F: Fn(bool) + 'static>(cb: F) {
    let Some(mql) = dark_media_query() else {
        return;
    };
    let closure = Closure::<dyn Fn(JsValue)>::new(move |ev: JsValue| {
        let dark = js_sys::Reflect::get(&ev, &JsValue::from_str("matches"))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        cb(dark);
    });
    if let Ok(add) = js_sys::Reflect::get(&mql, &JsValue::from_str("addEventListener"))
        && let Some(func) = add.dyn_ref::<js_sys::Function>()
    {
        let _ = func.call2(&mql, &JsValue::from_str("change"), closure.as_ref());
    }
    closure.forget();
}

/// Exits the Android app via `@capacitor/app`.
pub fn exit_app() {
    raw_app::exit_app();
}

/// Raw JSON of the latest GitHub release.
pub async fn latest_release_json() -> Result<String, String> {
    let val = raw_app::latest_release().await.map_err(js_err_string)?;
    Ok(val.as_string().unwrap_or_default())
}

pub fn open_url(url: &str) {
    raw_app::open_url(url);
}

/// Fetches the static `content.json` asset (ARCHITECTURE.md §9 #5).
pub async fn load_content_json() -> Result<String, String> {
    let val = raw_app::load_content().await.map_err(js_err_string)?;
    val.as_string()
        .ok_or_else(|| "content.json kosong".to_string())
}

/// `navigator.onLine`; true when it cannot be read.
fn is_online() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("navigator"))
        .and_then(|nav| js_sys::Reflect::get(&nav, &JsValue::from_str("onLine")))
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

/// Calls DeepSeek (`deepseek-chat`) JSON mode via native `CapacitorHttp`.
pub async fn ai_chat_json(
    api_key: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String, String> {
    if !is_online() {
        return Err(crate::i18n::AI_OFFLINE.to_string());
    }
    let val = raw_ai::chat_json(api_key, system_prompt, user_prompt)
        .await
        .map_err(|e| {
            // Extract human-readable `message` field from `{ code, message }` JS error object
            if let Ok(msg) = js_sys::Reflect::get(&e, &JsValue::from_str("message"))
                && let Some(s) = msg.as_string()
            {
                return s;
            }
            js_err_string(e)
        })?;
    val.as_string()
        .ok_or_else(|| "Respons AI kosong".to_string())
}

/// Inserts multiple review events in a single SQLite batch transaction (v0.7.0 bulk mark/unmark).
pub async fn db_insert_reviews_batch(events: &[ReviewEvent]) -> Result<(), String> {
    if events.is_empty() {
        return Ok(());
    }
    let stmts: Vec<serde_json::Value> = events
        .iter()
        .map(|ev| {
            serde_json::json!({
                "statement": "INSERT INTO reviews (card_guid, ts, correct, qtype, hinted, srs_counted, session_id) VALUES (?, ?, ?, ?, ?, ?, ?)",
                "values": [
                    ev.card_guid,
                    ev.ts,
                    ev.correct,
                    ev.qtype,
                    ev.hinted,
                    ev.srs_counted,
                    ev.session_id
                ]
            })
        })
        .collect();
    let json = serde_json::to_string(&stmts).map_err(|e| e.to_string())?;
    raw_db::exec_batch(&json)
        .await
        .map(|_| ())
        .map_err(js_err_string)
}

/// Syncs offline Android local notifications (next 14 days) via `@capacitor/local-notifications`,
/// automatically skipping today's slot when `skip_today` is true (v0.8.0).
pub async fn notif_sync_schedule(
    enabled: bool,
    hour: u32,
    minute: u32,
    days_csv: &str,
    body_text: &str,
    skip_today: bool,
    rest_offsets: &str,
) -> Result<String, String> {
    let val = raw_notif::sync_schedule(
        enabled,
        hour,
        minute,
        days_csv,
        body_text,
        skip_today,
        rest_offsets,
    )
    .await
    .map_err(|e| {
        if let Ok(msg) = js_sys::Reflect::get(&e, &JsValue::from_str("message"))
            && let Some(s) = msg.as_string()
        {
            return s;
        }
        js_err_string(e)
    })?;
    Ok(val.as_string().unwrap_or_default())
}

/// Sends a one-shot test local notification (~2 seconds delay).
pub async fn notif_send_test(body_text: &str) -> Result<String, String> {
    let val = raw_notif::send_test(body_text).await.map_err(|e| {
        if let Ok(msg) = js_sys::Reflect::get(&e, &JsValue::from_str("message"))
            && let Some(s) = msg.as_string()
        {
            return s;
        }
        js_err_string(e)
    })?;
    Ok(val.as_string().unwrap_or_default())
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommuteLiveState {
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub playing: bool,
    #[serde(default)]
    pub index: usize,
    #[serde(default)]
    pub total: usize,
    #[serde(default)]
    pub completed_count: usize,
    #[serde(default)]
    pub phase: String,
    #[serde(default)]
    pub current_guid: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineVoiceStatus {
    #[serde(default)]
    pub jp_available: bool,
    #[serde(default)]
    pub id_available: bool,
    #[serde(default)]
    pub jp_offline: bool,
    #[serde(default)]
    pub id_offline: bool,
}

pub fn register_commute_listener<F: Fn(CommuteLiveState) + 'static>(cb: F) {
    let closure = Closure::<dyn Fn(JsValue)>::new(move |val: JsValue| {
        if let Some(raw) = val.as_string()
            && let Ok(parsed) = serde_json::from_str::<CommuteLiveState>(&raw)
        {
            cb(parsed);
        }
    });
    if let Some(func) = closure.as_ref().dyn_ref::<js_sys::Function>() {
        raw_commute::on_state(func);
    }
    closure.forget();
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceOption {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub offline: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceCatalog {
    #[serde(default)]
    pub jp: Vec<VoiceOption>,
    #[serde(default)]
    pub id: Vec<VoiceOption>,
}

/// One entry per speaker: Android lists `x-local` / `x-network` variants and a
/// `<locale>-language` alias separately. The saved voice always stays listed.
pub fn tidy_voices(list: &[VoiceOption], selected: &str) -> Vec<VoiceOption> {
    fn speaker(name: &str) -> String {
        let lower = name.to_lowercase();
        let base = lower
            .strip_suffix("-local")
            .or_else(|| lower.strip_suffix("-network"));
        base.unwrap_or(&lower).to_string()
    }
    let is_alias = |v: &VoiceOption| v.name.to_lowercase().ends_with("-language");
    let has_real = list.iter().any(|v| !is_alias(v));
    let rank = |v: &VoiceOption| (v.name == selected, v.offline);

    let mut out: Vec<VoiceOption> = Vec::new();
    for v in list {
        if has_real && is_alias(v) && v.name != selected {
            continue;
        }
        match out
            .iter_mut()
            .find(|o| speaker(&o.name) == speaker(&v.name))
        {
            Some(o) if rank(v) > rank(o) => *o = v.clone(),
            Some(_) => {}
            None => out.push(v.clone()),
        }
    }
    for (i, v) in out.iter_mut().enumerate() {
        v.label = crate::i18n::voice_label(i + 1, v.offline);
    }
    out
}

pub fn tts_set_preferred_voice_jp(voice_name: &str) {
    raw_tts::set_preferred_voice_jp(voice_name);
}

#[allow(clippy::too_many_arguments)]
pub async fn commute_start(
    tracks: &[kotodama_core::drill::CommuteTrack],
    start_index: usize,
    rate: f32,
    id_rate: f32,
    pause_ms: u32,
    repeat_jp: u32,
    include_example: bool,
    timer_minutes: u32,
    voice_jp: &str,
    voice_id: &str,
) -> Result<(), String> {
    let json = serde_json::to_string(tracks).map_err(|e| e.to_string())?;
    raw_commute::start(
        &json,
        start_index as u32,
        rate,
        id_rate,
        pause_ms,
        repeat_jp,
        include_example,
        timer_minutes,
        voice_jp,
        voice_id,
    )
    .await
    .map(|_| ())
    .map_err(js_err_string)
}

/// Question-and-answer order (meaning first). `live` applies it to the running playback.
pub async fn commute_set_quiz(on: bool, live: bool) {
    let _ = raw_commute::set_quiz(on, live).await;
}

/// Pause after the Japanese so the rider can repeat it. `live` applies it to the running playback.
pub async fn commute_set_follow(on: bool, live: bool) {
    let _ = raw_commute::set_follow(on, live).await;
}

pub async fn commute_pause() {
    let _ = raw_commute::pause().await;
}

pub async fn commute_resume() {
    let _ = raw_commute::resume().await;
}

pub async fn commute_next() {
    let _ = raw_commute::next().await;
}

pub async fn commute_prev() {
    let _ = raw_commute::prev().await;
}

pub async fn commute_stop() {
    let _ = raw_commute::stop().await;
}

#[allow(clippy::too_many_arguments)]
pub async fn commute_update_config(
    rate: f32,
    id_rate: f32,
    pause_ms: u32,
    repeat_jp: u32,
    include_example: bool,
    timer_minutes: u32,
    voice_jp: &str,
    voice_id: &str,
) {
    let _ = raw_commute::update_config(
        rate,
        id_rate,
        pause_ms,
        repeat_jp,
        include_example,
        timer_minutes,
        voice_jp,
        voice_id,
    )
    .await;
}

pub async fn commute_list_voices() -> VoiceCatalog {
    raw_commute::list_voices()
        .await
        .ok()
        .and_then(|v| v.as_string())
        .and_then(|s| serde_json::from_str::<VoiceCatalog>(&s).ok())
        .unwrap_or_default()
}

pub async fn commute_test_voice(lang: &str, voice_name: &str, text: &str, rate: f32) {
    let _ = raw_commute::test_voice(lang, voice_name, text, rate).await;
}

pub async fn commute_check_offline_voices() -> OfflineVoiceStatus {
    raw_commute::check_offline_voices()
        .await
        .ok()
        .and_then(|v| v.as_string())
        .and_then(|s| serde_json::from_str::<OfflineVoiceStatus>(&s).ok())
        .unwrap_or_default()
}

pub async fn commute_open_tts_settings() {
    let _ = raw_commute::open_tts_settings().await;
}

#[cfg(test)]
mod tests {
    use super::{VoiceOption, tidy_voices};

    fn voice(name: &str, offline: bool) -> VoiceOption {
        VoiceOption {
            name: name.into(),
            label: String::new(),
            offline,
        }
    }

    #[test]
    fn tidy_voices_lists_each_speaker_once() {
        let list = [
            voice("ja-JP-language", true),
            voice("ja-jp-x-jab-local", true),
            voice("ja-jp-x-htm-network", false),
            voice("ja-jp-x-jab-network", false),
        ];
        let names = |sel: &str| {
            tidy_voices(&list, sel)
                .into_iter()
                .map(|v| v.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(names(""), ["ja-jp-x-jab-local", "ja-jp-x-htm-network"]);
        assert_eq!(
            names("ja-jp-x-jab-network"),
            ["ja-jp-x-jab-network", "ja-jp-x-htm-network"]
        );
        assert!(names("ja-JP-language").contains(&"ja-JP-language".to_string()));
        assert_eq!(tidy_voices(&list[..1], "").len(), 1);
        assert_eq!(tidy_voices(&list, "")[1].label, "Suara 2 (Online)");
    }
}
