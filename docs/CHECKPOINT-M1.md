# CHECKPOINT-M1.md — Bukti Gerbang M1 (Core + Drill Kana + Progres + Backup)

Status: **BUILD & TEST CORE HIJAU; APK `v0.2.0` (`2000`) TERPASANG DI HP — MENUNGGU UJI HARIAN KAUTSAR & "LULUS M1"**

## Ringkasan Build
- Versi: `0.2.0` (`versionCode 2000`, aturan `D-013`)
- APK Release (R8): `9.203.295 byte` (**8,78 MB**) di `android/app/build/outputs/apk/release/app-release-0.2.0.apk`
- WASM Release (termasuk 208 kartu kana): `406.698 byte` (~397 KB)
- Plugin Capacitor (5): `sqlite@8.1.1`, `text-to-speech@8.0.2`, `app@8.1.2`, `filesystem@8.1.6`, `share@8.0.3`

## Daftar Checkpoint M1

| CP | Kriteria | Status | Bukti |
|---|---|---|---|
| CP1.1 | `cargo test -p kotodama-core` hijau; golden test SRS + sesi + backup ada | **LULUS** | 5/5 golden test hijau (`0.01s`), `cargo fmt --check` & `cargo clippy -- -D warnings` bersih |
| CP1.2 | 208 kartu kana termuat, guid unik | **LULUS** | `golden_kana_seed_is_exact_208_unique_guids` (104 hiragana + 104 katakana, 208 GUID unik) |
| CP1.3 | Drill di HP, benar/salah tercatat ke DB | MENUNGGU UJI HP | `v0.2.0` sudah terpasang & terbuka di `2407FPN8EG` |
| CP1.4 | Kill app di tengah sesi → resume ke soal yang sama tanpa review hilang | MENUNGGU UJI HP | `sessions.state_json` diperbarui setiap jawaban + banner *Lanjutkan Sesi* di Beranda |
| CP1.5 | Ekspor → hapus data/install ulang → impor → stage/due/streak identik | MENUNGGU UJI HP | Tombol *Ekspor Backup JSON* (`Filesystem` + `Share`) & *Impor Backup JSON (Merge)* di Pengaturan |
| CP1.6 | Jawaban salah diulang 1× di akhir sesi dan tidak mengubah stage (`srs_counted=0`) | **LULUS DI CORE**; uji HP menyusul | Terverifikasi di `golden_drill_deterministic_no_dup_options_ji_zu_safe_and_retry` |
| CP1.7 | Kartu due muncul sesuai interval (1/3/7/14/30 hari) | **LULUS DI CORE**; uji harian menyusul | Terverifikasi di `golden_srs_progression_reset_cap_and_retry_ignored` |
| CP1.8 | Tidak ada jank terasa; ukuran APK dicatat | **UKURAN LULUS (8,78 MB)**; `gfxinfo` menyusul | APK `9.203.295 byte` (`8,78 MB < 10 MB`) |
