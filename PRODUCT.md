# Product

<!-- impeccable:product-schema 1 -->

## Platform

android

(Rust/Leptos WASM UI inside an Android WebView via Capacitor 8; portrait phone, 390×844 reference, must hold at 320×640. The design language is the app's own, not Material.)

## Users

One learner: Kautsar, an Indonesian adult self-studying Japanese for JLPT N5, then N4. Studies 5–15 minutes a day on the phone, usually one-handed in short gaps (between classes, before sleep), and listens hands-free through a helmet intercom or earphones while riding a motorbike ("Mode Motor"). Interface language is Indonesian.

## Product Purpose

Kotodama (言霊, "word spirit") is an offline-first drill app for kana, kanji, kotoba (vocabulary), particles, conjugation and N5 sentence patterns, scheduled by spaced repetition. Success: Kautsar walks into the JLPT on the date he set having learned and retained the N5 (then N4) material, with a daily habit that takes minutes and never feels like a chore.

## Positioning

A personal study companion built for exactly one learner and one exam date: everything (what to study today, how much, how far behind) is planned backwards from that date, it works fully offline with no account, every meaning and mnemonic is written in Indonesian, and the same deck can be studied with eyes closed on a motorbike.

## Operating Context

- Daily loop: open app → today's due + new cards → one short session → summary. Occasional browsing of a card, kanji, or particle guide.
- Commute: Mode Motor plays cards as audio (meaning, pause, Japanese) with lock-screen/headset controls; screen is not looked at.
- Data lives on the phone (SQLite event log). Weekly automatic JSON backup to Documents/Kotodama.
- Optional DeepSeek AI with the user's own key, for mnemonics, example sentences, "how to tell apart" tips and extra cards.

## Capabilities and Constraints

- Content: 208 kana, 307 kanji (N5 108 + N4 199), 1,304 kotoba (N5 674 + N4 630), 12-particle guide + 36 particle cloze, conjugation (ます/て/ない/た), 22 N5 pattern clozes; 307 Indonesian kanji mnemonics, 149 kanji components, ~1,288 example sentences with Indonesian translations.
- Scheduling: classic SRS (1·3·7·14·30 days) or FSRS, both derived from an append-only review log. Practice/retry answers do not move the schedule.
- Question types: kana↔romaji, meaning↔term, reading, kanji-in-word reading, cloze sentence, particle cloze, pattern cloze, conjugation, listening, typing (romaji→kana) for stage 2+.
- Features today: session resume, retry wrong, free practice, Kilat 5, confused-pair drill, leech list, JLPT date countdown with suggested new cards/day, streak, 16-week heatmap, retention, per-particle accuracy, daily reminder, CSV/Anki import and private packs, backup/restore, update check, theme (follow system / light / dark), furigana modes (smart/always/tap/off).
- Hard constraints: APK under 10 MB; offline; no account, cloud sync, ads, telemetry, XP or leaderboards; system fonts only (D-034, reconfirmed 2026-12-08); 44 px touch targets; all UI text Indonesian and centralized in i18n.rs; card guid format, SQLite migrations and backup JSON compatibility are immutable.
- Learning content must come from licensed sources (OpenJLPT/EDRDG CC BY-SA, Tatoeba CC BY), be written originally in Indonesian by the project, or be generated on request through the user's own AI key. No copied Heisig/WaniKani/KanjiDamage mnemonics.

## Brand Commitments

- Name Kotodama / ことだま / 言霊.
- Palette "Indigo Ink" is binding (2026-12-08): light Indigo Terang and dark Indigo Gelap token sets in docs/DESIGN.md, including status colors. Redesign keeps these colors.
- Voice: plain, direct Indonesian, sentence case, no emoji decoration, no hype; one term per concept (latihan, sesi, hafal, kartu lemah, cerita).

## Evidence on Hand

- Real content in crates/app/assets/content.json and content-src/seed/.
- Use [kotodama.html](design/exports/kotodama.html) as the visual and interaction reference for the next Android UI. The daily workload precedes the JLPT route. The main action stays above the bottom tabs.
- [FigCraft](design/kotodama.figcraft) and the offline prototype share [boards.js](design/prototype/boards.js). The 125 frames include 25 additional result variants. Use the [coverage map](design/redesign/REDESIGN.md) and [implementation plan](design/redesign/PLAN-IMPLEMENTASI.md) to preserve existing app behavior. The original mockup is archived.
- Audit 2026-12-07 (.impeccable/critique/): 54 findings, 19/40.
- No testimonials, users beyond Kautsar, or usage analytics exist; none may be invented.

## Product Principles

1. Plan backwards from the exam date: the app always answers "what do I do today, and am I on track?"
2. Show before testing, then test to learn: new material is introduced, then retrieved; mistakes are explained, not just marked.
3. Minutes, not marathons: one clear next action, sessions that end on time, no guilt mechanics.
4. Honest numbers: scores, streaks and progress never flatter or punish beyond what happened.
5. Works with eyes, ears or one thumb: every core loop holds up one-handed and audio-only.

## Accessibility & Inclusion

The Android redesign targets 48 × 48 touch areas and 56 px primary buttons on the reference board. Preserve the existing 44 px minimum on compact layouts. Check WCAG 2.1 AA contrast in both themes, TalkBack-readable states (aria-pressed, role=switch, live feedback), reduced motion, 320 px layouts and larger text.
