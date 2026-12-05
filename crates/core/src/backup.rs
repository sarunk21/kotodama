use crate::card::{Card, CoreError, ReviewEvent};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub const BACKUP_FORMAT: &str = "kotodama-backup";
pub const BACKUP_VERSION: u32 = 1;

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
    settings: BTreeMap<String, String>,
    reviews: Vec<ReviewEvent>,
    user_notes: Vec<UserNote>,
    custom_cards: Vec<Card>,
) -> Result<String, CoreError> {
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
