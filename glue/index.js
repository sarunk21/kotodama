import { Capacitor, CapacitorHttp } from '@capacitor/core';
import { App } from '@capacitor/app';
import { CapacitorSQLite } from '@capacitor-community/sqlite';
import { TextToSpeech } from '@capacitor-community/text-to-speech';
import { Filesystem, Directory, Encoding } from '@capacitor/filesystem';
import { Share } from '@capacitor/share';
import { LocalNotifications } from '@capacitor/local-notifications';

const DB_NAME = 'kotodama';
const isNative = Capacitor.isNativePlatform();

// Embedded migrations/001_init.sql (IMMUTABLE)
const MIGRATION_001 = `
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
`;

// Embedded migrations/002_custom_cards.sql (IMMUTABLE)
const MIGRATION_002 = `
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
`;

// Embedded migrations/003_private_pack.sql (IMMUTABLE)
const MIGRATION_003 = `
CREATE TABLE IF NOT EXISTS private_packs (
  level        TEXT PRIMARY KEY,
  entries_json TEXT    NOT NULL,
  imported_at  INTEGER NOT NULL
);
`;

let dbOpened = false;

// In-memory dev fallback for browser preview only (D-011; persistent web = M5)
const mem = {
  reviews: [],
  sessions: new Map(),
  settings: new Map(),
  customCards: new Map(),
  userNotes: new Map(),
  privatePacks: new Map(),
};

function toErr(code, err) {
  return { code, message: err?.message || String(err) };
}

const db = {
  async open() {
    if (dbOpened) return;
    if (!isNative) {
      dbOpened = true;
      return;
    }
    try {
      try {
        await CapacitorSQLite.createConnection({
          database: DB_NAME,
          version: 1,
          encrypted: false,
          mode: 'no-encryption',
          readonly: false,
        });
      } catch (connErr) {
        const msg = String(connErr?.message || connErr || '');
        if (!/already\s+exists/i.test(msg)) {
          throw connErr;
        }
      }
      const openCheck = await CapacitorSQLite.isDBOpen({ database: DB_NAME, readonly: false });
      if (!openCheck.result) {
        await CapacitorSQLite.open({ database: DB_NAME, readonly: false });
      }
      // Apply immutable migrations 001 to 003 idempotently
      await CapacitorSQLite.execute({
        database: DB_NAME,
        statements: MIGRATION_001 + '\n' + MIGRATION_002 + '\n' + MIGRATION_003,
        transaction: true,
        readonly: false,
      });
      await CapacitorSQLite.run({
        database: DB_NAME,
        statement: 'INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (?, ?)',
        values: [1, Date.now()],
        transaction: true,
        readonly: false,
      });
      await CapacitorSQLite.run({
        database: DB_NAME,
        statement: 'INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (?, ?)',
        values: [2, Date.now()],
        transaction: true,
        readonly: false,
      });
      await CapacitorSQLite.run({
        database: DB_NAME,
        statement: 'INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (?, ?)',
        values: [3, Date.now()],
        transaction: true,
        readonly: false,
      });
      dbOpened = true;
    } catch (err) {
      throw toErr('DB_OPEN', err);
    }
  },

  async exec(sql, paramsJson = '[]') {
    const values = JSON.parse(paramsJson || '[]');
    if (!isNative) {
      if (/INSERT\s+INTO\s+reviews/i.test(sql) && values.length >= 7) {
        mem.reviews.push({
          card_guid: values[0],
          ts: values[1],
          correct: values[2],
          qtype: values[3],
          hinted: values[4],
          srs_counted: values[5],
          session_id: values[6],
        });
      } else if (/INSERT\s+OR\s+REPLACE\s+INTO\s+sessions/i.test(sql) && values.length >= 5) {
        mem.sessions.set(values[0], {
          id: values[0],
          started_at: values[1],
          ended_at: values[2],
          kind: values[3],
          state_json: values[4],
        });
      } else if (/UPDATE\s+sessions/i.test(sql) && values.length >= 2) {
        const s = mem.sessions.get(values[1]);
        if (s) {
          s.ended_at = values[0];
          s.state_json = null;
        }
      } else if (/INSERT\s+OR\s+REPLACE\s+INTO\s+settings/i.test(sql) && values.length >= 2) {
        mem.settings.set(values[0], String(values[1]));
      } else if (/INSERT\s+OR\s+REPLACE\s+INTO\s+user_notes/i.test(sql) && values.length >= 3) {
        mem.userNotes.set(values[0], { card_guid: values[0], note: String(values[1]), updated_at: values[2] });
      } else if (/DELETE\s+FROM\s+user_notes/i.test(sql) && values.length >= 1) {
        mem.userNotes.delete(values[0]);
      } else if (/INSERT\s+OR\s+REPLACE\s+INTO\s+private_packs/i.test(sql) && values.length >= 3) {
        mem.privatePacks.set(values[0], { level: values[0], entries_json: values[1], imported_at: values[2] });
      } else if (/DELETE\s+FROM\s+private_packs/i.test(sql)) {
        mem.privatePacks.clear();
      } else if (/DELETE\s+FROM\s+custom_cards/i.test(sql)) {
        mem.customCards.clear();
      }
      return JSON.stringify({ changes: 1, lastId: mem.reviews.length });
    }
    try {
      const res = await CapacitorSQLite.run({
        database: DB_NAME,
        statement: sql,
        values,
        transaction: true,
        readonly: false,
      });
      return JSON.stringify(res.changes || { changes: 0, lastId: 0 });
    } catch (err) {
      throw toErr('DB_EXEC', err);
    }
  },

  async query(sql, paramsJson = '[]') {
    const values = JSON.parse(paramsJson || '[]');
    if (!isNative) {
      if (/FROM\s+reviews/i.test(sql)) return JSON.stringify(mem.reviews);
      if (/FROM\s+private_packs/i.test(sql)) return JSON.stringify([...mem.privatePacks.values()]);
      if (/FROM\s+custom_cards/i.test(sql)) {
        return JSON.stringify(Array.from(mem.customCards.values()));
      }
      if (/FROM\s+settings/i.test(sql)) {
        return JSON.stringify(
          Array.from(mem.settings.entries()).map(([key, value]) => ({ key, value }))
        );
      }
      if (/FROM\s+user_notes/i.test(sql)) {
        return JSON.stringify(Array.from(mem.userNotes.values()));
      }
      if (/FROM\s+sessions/i.test(sql)) {
        const active = Array.from(mem.sessions.values()).filter((s) => s.state_json != null);
        active.sort((a, b) => b.started_at - a.started_at);
        return JSON.stringify(active.slice(0, 1));
      }
      return '[]';
    }
    try {
      const res = await CapacitorSQLite.query({
        database: DB_NAME,
        statement: sql,
        values,
        readonly: false,
      });
      return JSON.stringify(res.values || []);
    } catch (err) {
      throw toErr('DB_QUERY', err);
    }
  },

  async execBatch(stmtsJson = '[]') {
    const set = JSON.parse(stmtsJson || '[]');
    if (!isNative) {
      for (const item of set) {
        if (/INTO\s+reviews/i.test(item.statement) && Array.isArray(item.values) && item.values.length >= 7) {
          const v = item.values;
          mem.reviews.push({
            id: mem.reviews.length + 1,
            card_guid: v[0],
            ts: v[1],
            correct: v[2],
            qtype: v[3],
            hinted: v[4],
            srs_counted: v[5],
            session_id: v[6],
          });
        } else if (/INTO\s+custom_cards/i.test(item.statement) && Array.isArray(item.values) && item.values.length >= 16) {
          const v = item.values;
          mem.customCards.set(v[0], {
            guid: v[0], kind: v[1], term: v[2], reading_kana: v[3], reading_romaji: v[4],
            meaning_en: v[5], meaning_id: v[6], jlpt_source: v[7], jlpt_display: v[8],
            source_name: v[9], source_ref: v[10], example_jp: v[11], example_id: v[12],
            note: v[13], tags_json: v[14], imported_at: v[15],
          });
        } else if (/INTO\s+user_notes/i.test(item.statement) && Array.isArray(item.values) && item.values.length >= 3) {
          const v = item.values;
          mem.userNotes.set(v[0], { card_guid: v[0], note: v[1], updated_at: v[2] });
        }
      }
      return JSON.stringify({ changes: set.length });
    }
    try {
      const res = await CapacitorSQLite.executeSet({
        database: DB_NAME,
        set,
        transaction: true,
        readonly: false,
      });
      return JSON.stringify(res.changes || { changes: set.length });
    } catch (err) {
      throw toErr('DB_BATCH', err);
    }
  },
};

const AUTO_BACKUP_DIR = 'Kotodama';
const webAutoBackups = new Map();

const files = {
  // Silent write into the public Documents/Kotodama folder; returns the file names now in it.
  async saveAutoBackup(filename, text) {
    if (!isNative) {
      webAutoBackups.set(filename, text);
      return JSON.stringify([...webAutoBackups.keys()]);
    }
    try {
      await Filesystem.writeFile({
        path: `${AUTO_BACKUP_DIR}/${filename}`,
        data: text,
        directory: Directory.Documents,
        encoding: Encoding.UTF8,
        recursive: true,
      });
    } catch (err) {
      throw toErr('FILE_AUTO_BACKUP', err);
    }
    try {
      const res = await Filesystem.readdir({ path: AUTO_BACKUP_DIR, directory: Directory.Documents });
      return JSON.stringify(res.files.map((f) => f.name));
    } catch {
      return '[]'; // the backup is written; rotation can wait for the next run
    }
  },

  async deleteAutoBackup(filename) {
    if (!isNative) {
      webAutoBackups.delete(filename);
      return;
    }
    try {
      await Filesystem.deleteFile({ path: `${AUTO_BACKUP_DIR}/${filename}`, directory: Directory.Documents });
    } catch {
      /* an old copy left behind is harmless */
    }
  },

  async saveText(filename, text) {
    if (!isNative) {
      const mime = filename.endsWith('.csv') ? 'text/csv;charset=utf-8' : 'application/json;charset=utf-8';
      const blob = new Blob([text], { type: mime });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = filename;
      document.body.appendChild(a);
      a.click();
      a.remove();
      URL.revokeObjectURL(url);
      return filename;
    }
    try {
      const written = await Filesystem.writeFile({
        path: filename,
        data: text,
        directory: Directory.Cache,
        encoding: Encoding.UTF8,
      });
      await Share.share({
        title: filename.endsWith('.csv') ? 'Ekspor Kartu CSV Kotodama' : 'Backup Kotodama',
        url: written.uri,
        dialogTitle: 'Simpan atau bagikan berkas Kotodama',
      });
      return written.uri;
    } catch (err) {
      throw toErr('FILE_SAVE', err);
    }
  },

  async pickText() {
    const res = await files.pickFile('.json,application/json,text/plain');
    return res ? JSON.parse(res).text : null;
  },

  async pickFiles(accept) {
    return new Promise((resolve) => {
      const input = document.createElement('input');
      input.type = 'file';
      input.accept = accept;
      input.multiple = true;
      input.onchange = async () => {
        try {
          const picked = await Promise.all(
            [...input.files].map(async (f) => ({ name: f.name, size: f.size, text: await f.text() })),
          );
          resolve(JSON.stringify(picked));
        } catch {
          resolve(null);
        }
      };
      input.oncancel = () => resolve(null);
      input.click();
    });
  },

  async pickFile(accept = '.csv,.json,text/csv,application/json,text/plain') {
    return new Promise((resolve) => {
      const input = document.createElement('input');
      input.type = 'file';
      input.accept = accept;
      let settled = false;
      const done = (val) => {
        if (!settled) {
          settled = true;
          resolve(val);
        }
      };
      input.onchange = async () => {
        const file = input.files && input.files[0];
        if (!file) return done(null);
        try {
          const text = await file.text();
          done(JSON.stringify({ name: file.name, size: file.size, text }));
        } catch {
          done(null);
        }
      };
      input.oncancel = () => done(null);
      input.click();
    });
  },
};

let ttsSeqId = 0;
let preferredVoiceJp = '';
let cachedTtsVoices = null;
const sleepMs = (ms) => new Promise((r) => setTimeout(r, ms));

async function resolveNativeJpVoiceIndex() {
  if (!isNative || !preferredVoiceJp) return undefined;
  try {
    if (!cachedTtsVoices || cachedTtsVoices.length === 0) {
      const res = await TextToSpeech.getSupportedVoices();
      cachedTtsVoices = Array.isArray(res && res.voices) ? res.voices : [];
    }
    const idx = cachedTtsVoices.findIndex(
      (v) => v && (v.name === preferredVoiceJp || v.voiceURI === preferredVoiceJp),
    );
    return idx >= 0 ? idx : undefined;
  } catch {
    return undefined;
  }
}

const tts = {
  setPreferredVoiceJp(voiceName) {
    preferredVoiceJp = String(voiceName || '').trim();
    cachedTtsVoices = null;
  },
  async isJapaneseAvailable() {
    if (!isNative) return typeof window !== 'undefined' && 'speechSynthesis' in window;
    // Primary check via native CommuteAudio plugin (waits for Android TextToSpeech.onInit)
    if (CommuteAudioNative) {
      try {
        const res = await CommuteAudioNative.checkOfflineVoices();
        if (res && (res.jpAvailable || res.jpOffline)) return true;
      } catch {
        // fall through to plugin check with cold-start retry
      }
    }
    for (const delay of [0, 350, 800]) {
      if (delay > 0) await sleepMs(delay);
      try {
        const res = await TextToSpeech.isLanguageSupported({ lang: 'ja-JP' });
        if (res && res.supported) return true;
      } catch {
        // retry on cold start
      }
    }
    return false;
  },
  async speak(text) {
    ttsSeqId += 1;
    if (!isNative) {
      if (typeof window !== 'undefined' && 'speechSynthesis' in window) {
        const u = new SpeechSynthesisUtterance(text);
        u.lang = 'ja-JP';
        if (preferredVoiceJp) {
          const v = window.speechSynthesis.getVoices().find((x) => x.name === preferredVoiceJp);
          if (v) u.voice = v;
        }
        window.speechSynthesis.cancel();
        window.speechSynthesis.speak(u);
      }
      return;
    }
    try {
      const opts = { text, lang: 'ja-JP', rate: 1.0, pitch: 1.0, volume: 1.0 };
      const voiceIdx = await resolveNativeJpVoiceIndex();
      if (voiceIdx !== undefined) opts.voice = voiceIdx;
      await TextToSpeech.speak(opts);
    } catch (err) {
      throw toErr('TTS_SPEAK', err);
    }
  },
  async speakSequence(itemsJson, pauseMs = 450) {
    const myId = ++ttsSeqId;
    let items = [];
    try {
      const parsed = JSON.parse(itemsJson || '[]');
      if (Array.isArray(parsed)) {
        items = parsed.map((s) => String(s || '').trim()).filter(Boolean);
      }
    } catch {
      return;
    }
    if (items.length === 0) return;
    if (items.length === 1) {
      return tts.speak(items[0]);
    }
    const gap = Math.max(150, Math.min(2000, Number(pauseMs) || 450));
    if (!isNative) {
      if (typeof window !== 'undefined' && 'speechSynthesis' in window) {
        window.speechSynthesis.cancel();
        for (let i = 0; i < items.length; i += 1) {
          if (myId !== ttsSeqId) return;
          await new Promise((resolve) => {
            const u = new SpeechSynthesisUtterance(items[i]);
            u.lang = 'ja-JP';
            u.rate = 0.95;
            if (preferredVoiceJp) {
              const v = window.speechSynthesis.getVoices().find((x) => x.name === preferredVoiceJp);
              if (v) u.voice = v;
            }
            u.onend = () => resolve();
            u.onerror = () => resolve();
            window.speechSynthesis.speak(u);
          });
          if (myId !== ttsSeqId) return;
          if (i + 1 < items.length) await sleepMs(gap);
        }
      }
      return;
    }
    try {
      await TextToSpeech.stop().catch(() => {});
      const voiceIdx = await resolveNativeJpVoiceIndex();
      for (let i = 0; i < items.length; i += 1) {
        if (myId !== ttsSeqId) return;
        const opts = {
          text: items[i],
          lang: 'ja-JP',
          rate: 0.95,
          pitch: 1.0,
          volume: 1.0,
        };
        if (voiceIdx !== undefined) opts.voice = voiceIdx;
        await TextToSpeech.speak(opts);
        if (myId !== ttsSeqId) return;
        if (i + 1 < items.length) {
          await sleepMs(gap);
        }
      }
    } catch (err) {
      throw toErr('TTS_SEQ', err);
    }
  },
  async stop() {
    ttsSeqId += 1;
    if (!isNative) {
      if (typeof window !== 'undefined' && 'speechSynthesis' in window) {
        window.speechSynthesis.cancel();
      }
      return;
    }
    try {
      await TextToSpeech.stop();
    } catch (err) {
      throw toErr('TTS_STOP', err);
    }
  },
};

let backHandler = null;
let lastNativeBackAt = 0;
if (isNative) {
  App.addListener('backButton', () => {
    const now = Date.now();
    // Guard against duplicate hardware/gesture back dispatch within 120ms
    if (now - lastNativeBackAt < 120) return;
    lastNativeBackAt = now;
    if (typeof backHandler === 'function') {
      backHandler();
    }
  });
}

// Accurate Android WebView soft-keyboard detector via viewport height (never gets stuck on blur)
if (typeof window !== 'undefined' && typeof document !== 'undefined') {
  const viewportH = () => (window.visualViewport ? window.visualViewport.height : window.innerHeight);
  let maxViewportH = viewportH();
  // Only a focused text field can open the soft keyboard; a shrink without one (split screen,
  // display-size change) must not hide the bottom nav.
  const isEditing = () => {
    const el = document.activeElement;
    return !!el && (el.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName));
  };
  const syncKeyboardClass = () => {
    const curH = viewportH();
    if (curH > maxViewportH || !isEditing()) maxViewportH = curH;
    const isKbOpen = isEditing() && maxViewportH - curH > 150;
    document.body.classList.toggle('kb-open', isKbOpen);
  };
  window.addEventListener('resize', syncKeyboardClass);
  window.addEventListener('orientationchange', () => {
    maxViewportH = viewportH();
    syncKeyboardClass();
  });
  document.addEventListener('focusin', syncKeyboardClass);
  document.addEventListener('focusout', () => setTimeout(syncKeyboardClass, 0));
  if (window.visualViewport) {
    window.visualViewport.addEventListener('resize', syncKeyboardClass);
  }
}

// While a sheet is open, everything behind it is inert, so TalkBack and Tab stay inside it
// (Android WebView ignores aria-modal). Focus moves into the sheet and back to its opener.
if (typeof document !== 'undefined' && typeof MutationObserver !== 'undefined') {
  let openSheet = null;
  let opener = null;
  const release = () => {
    document.querySelectorAll('[data-kd-inert]').forEach((el) => {
      el.inert = false;
      el.removeAttribute('data-kd-inert');
    });
  };
  const syncSheet = () => {
    const sheet = document.querySelector('.sheet-backdrop');
    if (sheet === openSheet) return;
    release();
    if (!sheet) {
      if (opener && opener.isConnected) opener.focus({ preventScroll: true });
      openSheet = opener = null;
      return;
    }
    if (!openSheet) opener = document.activeElement;
    openSheet = sheet;
    for (let n = sheet; n.parentElement && n !== document.body; n = n.parentElement) {
      for (const sib of n.parentElement.children) {
        if (sib !== n && !sib.inert && sib.tagName !== 'SCRIPT') {
          sib.inert = true;
          sib.setAttribute('data-kd-inert', '');
        }
      }
    }
    const first = sheet.querySelector('[role=dialog] button, [role=dialog] input, button');
    if (first) first.focus({ preventScroll: true });
  };
  new MutationObserver(syncSheet).observe(document.documentElement, { childList: true, subtree: true });
}

const app = {
  async onPause(cb) {
    if (!isNative) return;
    await App.addListener('appStateChange', ({ isActive }) => {
      if (!isActive) cb();
    });
  },
  onBack(cb) {
    backHandler = typeof cb === 'function' ? cb : null;
  },
  async exitApp() {
    if (!isNative) return;
    await App.exitApp();
  },
  async latestRelease() {
    const res = await fetch('https://api.github.com/repos/sarunk21/kotodama/releases/latest', {
      cache: 'no-store',
      headers: { Accept: 'application/vnd.github+json' },
      signal: AbortSignal.timeout(8000),
    });
    if (res.status === 404) return '{}';
    if (!res.ok) throw toErr('UPDATE_CHECK', new Error(`HTTP ${res.status}`));
    return await res.text();
  },
  openUrl(url) {
    // Android hands external addresses to the system browser, which downloads the APK.
    window.open(url, '_blank');
  },
  async loadContent() {
    const res = await fetch('./content.json?v=01200', { cache: 'no-store' });
    if (!res.ok) throw toErr('CONTENT_LOAD', new Error(`HTTP ${res.status}`));
    return await res.text();
  },
};

const ai = {
  async chatJson(apiKey, systemPrompt, userPrompt) {
    const key = String(apiKey || '').trim();
    if (!key) throw toErr('AI_NO_KEY', new Error('API Key DeepSeek belum diatur di Pengaturan.'));
    const url = 'https://api.deepseek.com/chat/completions';
    const headers = {
      'Content-Type': 'application/json',
      Authorization: `Bearer ${key}`,
    };
    const payload = {
      model: 'deepseek-chat',
      temperature: 0.7,
      response_format: { type: 'json_object' },
      messages: [
        { role: 'system', content: systemPrompt },
        { role: 'user', content: userPrompt },
      ],
    };
    try {
      let status = 0;
      let body = null;
      if (isNative) {
        const res = await CapacitorHttp.post({ url, headers, data: payload });
        status = res.status;
        body = typeof res.data === 'string' ? JSON.parse(res.data) : res.data;
      } else {
        const res = await fetch(url, {
          method: 'POST',
          headers,
          body: JSON.stringify(payload),
        });
        status = res.status;
        body = await res.json().catch(() => null);
      }
      if (status === 401) throw new Error('API Key DeepSeek tidak valid (401).');
      if (status === 402) throw new Error('Saldo kredit DeepSeek habis (402).');
      if (status === 429) throw new Error('Batas permintaan DeepSeek tercapai (429). Coba sebentar lagi.');
      if (status < 200 || status >= 300) {
        const apiMsg = body?.error?.message || `HTTP ${status}`;
        throw new Error(`DeepSeek error: ${apiMsg}`);
      }
      const content = body?.choices?.[0]?.message?.content;
      if (!content || typeof content !== 'string') {
        throw new Error('Respons DeepSeek kosong.');
      }
      return content;
    } catch (err) {
      const msg = err?.message || String(err);
      if (/failed to fetch|network|unable to resolve|timeout/i.test(msg)) {
        throw toErr('AI_OFFLINE', new Error('Tidak ada koneksi internet untuk menghubungi DeepSeek.'));
      }
      throw toErr('AI_ERR', err);
    }
  },
};

const NOTIF_CHANNEL_ID = 'kotodama_reminder';
const REMINDER_HORIZON_DAYS = 14;
const REMINDER_IDS = Array.from({ length: REMINDER_HORIZON_DAYS }, (_, i) => 701 + i);

async function ensureNotifPermission() {
  if (!isNative) return false;
  let perm = await LocalNotifications.checkPermissions();
  if (perm.display !== 'granted') {
    perm = await LocalNotifications.requestPermissions();
  }
  if (perm.display !== 'granted') {
    throw toErr('NOTIF_DENIED', new Error('Izin notifikasi belum diaktifkan di Android.'));
  }
  try {
    await LocalNotifications.createChannel({
      id: NOTIF_CHANNEL_ID,
      name: 'Pengingat Harian Kotodama',
      description: 'Pengingat latihan harian bahasa Jepang (offline)',
      importance: 4,
      visibility: 1,
      vibration: true,
    });
  } catch {
    // Channel may already exist on older/newer Android builds
  }
  return true;
}

const notif = {
  async syncSchedule(enabled, hour, minute, daysCsv, bodyText, skipToday = false, restOffsets = '') {
    if (!isNative) {
      if (!enabled) return 'Pengingat dimatikan.';
      return skipToday
        ? 'Jadwal tersimpan · Hari ini sudah latihan (dilewati).'
        : 'Jadwal tersimpan (notifikasi lokal aktif di Android).';
    }
    try {
      await LocalNotifications.cancel({
        notifications: REMINDER_IDS.map((id) => ({ id })),
      });
    } catch {
      // Ignore cancel errors if none scheduled yet
    }
    if (!enabled) {
      return 'Pengingat harian dimatikan.';
    }
    const daySet = new Set(
      String(daysCsv || '')
        .split(',')
        .map((s) => parseInt(s.trim(), 10))
        .filter((n) => n >= 1 && n <= 7),
    );
    if (daySet.size === 0) {
      return 'Pilih minimal 1 hari untuk mengaktifkan pengingat.';
    }
    await ensureNotifPermission();
    const h = Math.max(0, Math.min(23, Number(hour) || 20));
    const m = Math.max(0, Math.min(59, Number(minute) || 0));
    const body = String(bodyText || '').trim() || 'Waktunya latihan 5 menit di Kotodama!';
    const now = new Date();
    const notifications = [];
    // Planned rest days, as day offsets from today.
    const rest = new Set(String(restOffsets || '').split(',').filter(Boolean).map(Number));
    for (let offset = 0; offset < REMINDER_HORIZON_DAYS; offset += 1) {
      if (offset === 0 && skipToday) continue;
      if (rest.has(offset)) continue;
      const candidate = new Date(
        now.getFullYear(),
        now.getMonth(),
        now.getDate() + offset,
        h,
        m,
        0,
        0,
      );
      if (candidate.getTime() <= now.getTime()) continue;
      // JS getDay(): 0=Sun..6=Sat -> Capacitor weekday: 1=Sun..7=Sat
      const capWeekday = candidate.getDay() + 1;
      if (!daySet.has(capWeekday)) continue;
      notifications.push({
        id: 701 + notifications.length,
        title: 'Kotodama · Latihan Harian',
        body,
        channelId: NOTIF_CHANNEL_ID,
        schedule: {
          at: candidate,
          allowWhileIdle: true,
        },
      });
    }
    if (notifications.length > 0) {
      await LocalNotifications.schedule({ notifications });
    }
    const hh = String(h).padStart(2, '0');
    const mm = String(m).padStart(2, '0');
    if (skipToday) {
      return `Jadwal pukul ${hh}:${mm} disimpan · Hari ini dilewati karena kamu sudah latihan.`;
    }
    return `Pengingat dijadwalkan pukul ${hh}:${mm} (${daySet.size} hari/minggu).`;
  },

  async sendTest(bodyText) {
    if (!isNative) {
      return 'Mode browser: tes notifikasi hanya tampil di HP Android.';
    }
    await ensureNotifPermission();
    const body = String(bodyText || '').trim() || 'Waktunya latihan 5 menit di Kotodama!';
    const at = new Date(Date.now() + 2000);
    await LocalNotifications.schedule({
      notifications: [
        {
          id: 799,
          title: 'Kotodama · Tes Pengingat',
          body,
          channelId: NOTIF_CHANNEL_ID,
          schedule: { at, allowWhileIdle: true },
        },
      ],
    });
    return 'Notifikasi uji dikirim — muncul dalam ~2 detik!';
  },
};

const CommuteAudioNative = Capacitor.Plugins?.CommuteAudio || null;
let commuteListener = null;

if (isNative && CommuteAudioNative) {
  CommuteAudioNative.addListener('commuteState', (state) => {
    if (typeof commuteListener === 'function') {
      try {
        commuteListener(JSON.stringify(state || {}));
      } catch {
        // Ignore listener errors
      }
    }
  });
}

// Browser fallback state for Commute Audio Mode (desktop preview)
const webCommute = {
  tracks: [],
  index: 0,
  playing: false,
  completedCount: 0,
  phase: 'idle',
  rate: 1.0,
  pauseMs: 2500,
  repeatJp: 1,
  includeExample: false,
  quizMode: false,
  followMode: false,
  gen: 0,
};

function emitWebCommute() {
  if (typeof commuteListener !== 'function') return;
  const cur = webCommute.tracks[webCommute.index];
  commuteListener(
    JSON.stringify({
      active: webCommute.tracks.length > 0,
      playing: webCommute.playing,
      index: webCommute.index,
      total: webCommute.tracks.length,
      completedCount: webCommute.completedCount,
      phase: webCommute.phase,
      currentGuid: cur ? cur.guid : '',
      jpReady: true,
      idReady: true,
      jpOffline: true,
      idOffline: true,
    }),
  );
}

async function runWebCommuteLoop(gen) {
  const alive = () => webCommute.playing && gen === webCommute.gen;
  const phase = (name) => {
    webCommute.phase = name;
    emitWebCommute();
  };
  const say = (text, lang, rate, fallbackMs) =>
    new Promise((resolve) => {
      if (typeof window !== 'undefined' && 'speechSynthesis' in window && text) {
        const u = new SpeechSynthesisUtterance(text);
        u.lang = lang;
        u.rate = rate;
        u.onend = resolve;
        u.onerror = resolve;
        window.speechSynthesis.cancel();
        window.speechSynthesis.speak(u);
      } else {
        setTimeout(resolve, fallbackMs);
      }
    });
  while (alive() && webCommute.tracks.length > 0) {
    const t = webCommute.tracks[webCommute.index];
    const quiz = webCommute.quizMode;
    const meaning = () => say(t.id_tts, 'id-ID', Math.min(1.1, webCommute.rate), 700);
    if (quiz) {
      phase('ask');
      await meaning();
      if (!alive()) return;
      phase('answer');
      await sleepMs(webCommute.pauseMs);
      if (!alive()) return;
    }
    phase('jp');
    for (let r = 0; r < webCommute.repeatJp; r += 1) {
      if (!alive()) return;
      await say(t.jp_tts || t.term, 'ja-JP', webCommute.rate, 800);
      if (r + 1 < webCommute.repeatJp) await sleepMs(850);
    }
    if (!alive()) return;
    if (!quiz) {
      if (webCommute.followMode) {
        phase('pause');
        await sleepMs(webCommute.pauseMs);
        if (!alive()) return;
      }
      phase('id');
      await meaning();
      if (!alive()) return;
    }
    webCommute.completedCount += 1;
    emitWebCommute();
    await sleepMs(900);
    if (!alive()) return;
    webCommute.index = (webCommute.index + 1) % webCommute.tracks.length;
  }
}

const commute = {
  // Sent with the next start; `live` also pushes it to the running service.
  async setQuiz(on, live) {
    webCommute.quizMode = Boolean(on);
    if (live && isNative && CommuteAudioNative) {
      await CommuteAudioNative.updateConfig({ quizMode: webCommute.quizMode });
    }
  },
  // Sent with the next start; `live` also pushes it to the running service.
  async setFollow(on, live) {
    webCommute.followMode = Boolean(on);
    if (live && isNative && CommuteAudioNative) {
      await CommuteAudioNative.updateConfig({ followMode: webCommute.followMode });
    }
  },
  onState(cb) {
    commuteListener = typeof cb === 'function' ? cb : null;
  },
  async start(
    playlistJson,
    startIndex,
    rate,
    idRate,
    pauseMs,
    repeatJp,
    includeExample,
    timerMinutes,
    voiceJp = '',
    voiceId = '',
  ) {
    if (isNative && CommuteAudioNative) {
      await CommuteAudioNative.start({
        playlistJson,
        startIndex: Number(startIndex) || 0,
        rate: Number(rate) || 1.0,
        idRate: Number(idRate) || 1.2,
        pauseMs: Number(pauseMs) || 2500,
        repeatJp: Number(repeatJp) || 1,
        includeExample: Boolean(includeExample),
        timerMinutes: Number(timerMinutes) || 0,
        voiceJp: String(voiceJp || ''),
        voiceId: String(voiceId || ''),
        quizMode: webCommute.quizMode,
        followMode: webCommute.followMode,
      });
      return;
    }
    webCommute.gen += 1;
    webCommute.tracks = JSON.parse(playlistJson || '[]');
    webCommute.index = Math.max(0, Math.min(webCommute.tracks.length - 1, Number(startIndex) || 0));
    webCommute.rate = Number(rate) || 1.0;
    webCommute.pauseMs = Number(pauseMs) || 2500;
    webCommute.repeatJp = Number(repeatJp) >= 2 ? 2 : 1;
    webCommute.includeExample = Boolean(includeExample);
    webCommute.completedCount = 0;
    webCommute.playing = webCommute.tracks.length > 0;
    emitWebCommute();
    if (webCommute.playing) runWebCommuteLoop(webCommute.gen);
  },
  async pause() {
    if (isNative && CommuteAudioNative) return await CommuteAudioNative.pause();
    webCommute.gen += 1;
    webCommute.playing = false;
    webCommute.phase = 'paused';
    if (typeof window !== 'undefined' && 'speechSynthesis' in window) window.speechSynthesis.cancel();
    emitWebCommute();
  },
  async resume() {
    if (isNative && CommuteAudioNative) return await CommuteAudioNative.resume();
    if (webCommute.tracks.length === 0) return;
    webCommute.gen += 1;
    webCommute.playing = true;
    emitWebCommute();
    runWebCommuteLoop(webCommute.gen);
  },
  async next() {
    if (isNative && CommuteAudioNative) return await CommuteAudioNative.next();
    if (webCommute.tracks.length === 0) return;
    webCommute.gen += 1;
    webCommute.index = (webCommute.index + 1) % webCommute.tracks.length;
    emitWebCommute();
    if (webCommute.playing) runWebCommuteLoop(webCommute.gen);
  },
  async prev() {
    if (isNative && CommuteAudioNative) return await CommuteAudioNative.prev();
    if (webCommute.tracks.length === 0) return;
    webCommute.gen += 1;
    webCommute.index = (webCommute.index - 1 + webCommute.tracks.length) % webCommute.tracks.length;
    emitWebCommute();
    if (webCommute.playing) runWebCommuteLoop(webCommute.gen);
  },
  async stop() {
    if (isNative && CommuteAudioNative) return await CommuteAudioNative.stop();
    webCommute.gen += 1;
    webCommute.playing = false;
    webCommute.tracks = [];
    webCommute.index = 0;
    webCommute.phase = 'idle';
    if (typeof window !== 'undefined' && 'speechSynthesis' in window) window.speechSynthesis.cancel();
    emitWebCommute();
  },
  async updateConfig(
    rate,
    idRate,
    pauseMs,
    repeatJp,
    includeExample,
    timerMinutes,
    voiceJp = '',
    voiceId = '',
  ) {
    if (isNative && CommuteAudioNative) {
      return await CommuteAudioNative.updateConfig({
        rate: Number(rate) || 1.0,
        idRate: Number(idRate) || 1.2,
        pauseMs: Number(pauseMs) || 2500,
        repeatJp: Number(repeatJp) || 1,
        includeExample: Boolean(includeExample),
        timerMinutes: Number(timerMinutes) || 0,
        voiceJp: String(voiceJp || ''),
        voiceId: String(voiceId || ''),
      });
    }
    webCommute.rate = Number(rate) || 1.0;
    webCommute.pauseMs = Number(pauseMs) || 2500;
    webCommute.repeatJp = Number(repeatJp) >= 2 ? 2 : 1;
    webCommute.includeExample = Boolean(includeExample);
  },
  async listVoices() {
    if (isNative && CommuteAudioNative) {
      const res = await CommuteAudioNative.listVoices();
      return JSON.stringify(res || { jp: [], id: [] });
    }
    if (typeof window !== 'undefined' && 'speechSynthesis' in window) {
      const all = window.speechSynthesis.getVoices() || [];
      const jp = all
        .filter((v) => v.lang && v.lang.toLowerCase().startsWith('ja'))
        .map((v, i) => ({ name: v.name, label: `Suara ${i + 1} · ${v.name}`, offline: Boolean(v.localService) }));
      const id = all
        .filter((v) => v.lang && (v.lang.toLowerCase().startsWith('id') || v.lang.toLowerCase().startsWith('in')))
        .map((v, i) => ({ name: v.name, label: `Suara ${i + 1} · ${v.name}`, offline: Boolean(v.localService) }));
      return JSON.stringify({ jp, id });
    }
    return JSON.stringify({ jp: [], id: [] });
  },
  async testVoice(lang, voiceName, text, rate = 1.0) {
    if (isNative && CommuteAudioNative) {
      await CommuteAudioNative.testVoice({
        lang: String(lang || 'id-ID'),
        voiceName: String(voiceName || ''),
        text: String(text || ''),
        rate: Number(rate) || 1.0,
      });
      return;
    }
    if (typeof window !== 'undefined' && 'speechSynthesis' in window && text) {
      const u = new SpeechSynthesisUtterance(text);
      u.lang = lang || 'id-ID';
      u.rate = Number(rate) || 1.0;
      if (voiceName) {
        const v = window.speechSynthesis.getVoices().find((x) => x.name === voiceName);
        if (v) u.voice = v;
      }
      window.speechSynthesis.cancel();
      window.speechSynthesis.speak(u);
    }
  },
  async checkOfflineVoices() {
    if (isNative && CommuteAudioNative) {
      const res = await CommuteAudioNative.checkOfflineVoices();
      return JSON.stringify(res || {});
    }
    return JSON.stringify({ jpAvailable: true, idAvailable: true, jpOffline: true, idOffline: true });
  },
  async openTtsSettings() {
    if (isNative && CommuteAudioNative) {
      await CommuteAudioNative.openTtsSettings();
    }
  },
};

window.kd = { db, files, tts, app, ai, notif, commute };
