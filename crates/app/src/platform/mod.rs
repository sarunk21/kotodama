use kotodama_core::card::{Card, Kind, ReviewEvent};
use kotodama_core::drill::SessionState;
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
        #[wasm_bindgen(catch, js_name = saveText)]
        pub async fn save_text(filename: &str, text: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = pickText)]
        pub async fn pick_text() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = pickFile)]
        pub async fn pick_file(accept: &str) -> Result<JsValue, JsValue>;
    }
}

pub mod raw_tts {
    use super::*;

    #[wasm_bindgen(js_namespace = ["kd", "tts"])]
    extern "C" {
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
        ) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch, js_name = sendTest)]
        pub async fn send_test(body_text: &str) -> Result<JsValue, JsValue>;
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

pub async fn files_pick_text() -> Result<Option<String>, String> {
    let val = raw_files::pick_text().await.map_err(js_err_string)?;
    if val.is_null() || val.is_undefined() {
        return Ok(None);
    }
    Ok(val.as_string())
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

/// Exits the Android app via `@capacitor/app`.
pub fn exit_app() {
    raw_app::exit_app();
}

/// Fetches the static `content.json` asset (ARCHITECTURE.md §9 #5).
pub async fn load_content_json() -> Result<String, String> {
    let val = raw_app::load_content().await.map_err(js_err_string)?;
    val.as_string()
        .ok_or_else(|| "content.json kosong".to_string())
}

/// Calls DeepSeek (`deepseek-chat`) JSON mode via native `CapacitorHttp`.
pub async fn ai_chat_json(
    api_key: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String, String> {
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
) -> Result<String, String> {
    let val = raw_notif::sync_schedule(enabled, hour, minute, days_csv, body_text, skip_today)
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
