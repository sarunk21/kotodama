use crate::card::{Card, CoreError, ReviewEvent};
use crate::pack::PACK_SOURCE;
use crate::srs::local_day_index;
use crate::stats::civil_from_days;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub const BACKUP_FORMAT: &str = "kotodama-backup";
pub const BACKUP_VERSION: u32 = 1;
/// Local-only secret that must never leave the device inside a backup file.
const SECRET_SETTING: &str = "deepseek_api_key";
pub const AUTO_BACKUP_KEEP: usize = 3;
const AUTO_BACKUP_INTERVAL_MS: i64 = 7 * 86_400_000;
const AUTO_BACKUP_PREFIX: &str = "kotodama-auto-";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserNote {
    pub card_guid: String,
    pub note: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupV1 {
    pub format: String,
    pub version: u32,
    pub exported_at: String,
    pub app_version: String,
    #[serde(default)]
    pub settings: BTreeMap<String, String>,
    #[serde(default)]
    pub reviews: Vec<ReviewEvent>,
    #[serde(default)]
    pub user_notes: Vec<UserNote>,
    /// CSV and AI cards; absent in backups made before v0.10.0.
    #[serde(default)]
    pub custom_cards: Vec<Card>,
}

pub fn export_backup(
    exported_at: String,
    app_version: String,
    mut settings: BTreeMap<String, String>,
    reviews: Vec<ReviewEvent>,
    user_notes: Vec<UserNote>,
    mut custom_cards: Vec<Card>,
) -> Result<String, CoreError> {
    settings.remove(SECRET_SETTING);
    // A pack word edited on this device is still pack content.
    custom_cards.retain(|c| c.source_name.as_deref() != Some(PACK_SOURCE));
    let payload = BackupV1 {
        format: BACKUP_FORMAT.to_string(),
        version: BACKUP_VERSION,
        exported_at,
        app_version,
        settings,
        reviews,
        user_notes,
        custom_cards,
    };
    serde_json::to_string_pretty(&payload).map_err(|e| CoreError::InvalidJson(e.to_string()))
}

/// True when no automatic backup exists yet, the last one is a week old, or the clock moved back.
pub fn auto_backup_due(last_ms: Option<i64>, now_ms: i64) -> bool {
    last_ms.is_none_or(|last| last > now_ms || now_ms - last >= AUTO_BACKUP_INTERVAL_MS)
}

/// `kotodama-auto-YYYY-MM-DD-<ms>.json`; names sort chronologically.
pub fn auto_backup_file_name(now_ms: i64, tz_offset_minutes: i32) -> String {
    let (y, m, d) = civil_from_days(local_day_index(now_ms, tz_offset_minutes));
    format!("{AUTO_BACKUP_PREFIX}{y:04}-{m:02}-{d:02}-{now_ms}.json")
}

/// Automatic backups beyond the newest `keep`. Files not written by this feature are never listed.
pub fn auto_backups_to_delete(names: &[String], keep: usize) -> Vec<String> {
    let mut own: Vec<&String> = names
        .iter()
        .filter(|n| n.starts_with(AUTO_BACKUP_PREFIX) && n.ends_with(".json"))
        .collect();
    own.sort();
    let excess = own.len().saturating_sub(keep);
    own.into_iter().take(excess).cloned().collect()
}

pub fn parse_backup(json: &str) -> Result<BackupV1, CoreError> {
    let parsed: BackupV1 =
        serde_json::from_str(json).map_err(|e| CoreError::InvalidJson(e.to_string()))?;
    if parsed.format != BACKUP_FORMAT {
        return Err(CoreError::UnsupportedBackupFormat(parsed.format));
    }
    if parsed.version != BACKUP_VERSION {
        return Err(CoreError::UnsupportedBackupVersion(parsed.version));
    }
    Ok(parsed)
}

/// Merges incoming reviews into existing reviews, deduplicating by `(card_guid, ts, session_id)` (SPEC.md §10).
pub fn merge_reviews(existing: &[ReviewEvent], incoming: &[ReviewEvent]) -> Vec<ReviewEvent> {
    let mut seen: HashSet<(&str, i64, &str)> = HashSet::new();
    let mut merged: Vec<ReviewEvent> = Vec::with_capacity(existing.len() + incoming.len());

    for ev in existing.iter().chain(incoming.iter()) {
        let key = (ev.card_guid.as_str(), ev.ts, ev.session_id.as_str());
        if seen.insert(key) {
            merged.push(ev.clone());
        }
    }

    merged.sort_by(|a, b| {
        a.ts.cmp(&b.ts)
            .then_with(|| a.card_guid.cmp(&b.card_guid))
            .then_with(|| a.session_id.cmp(&b.session_id))
    });
    merged
}
