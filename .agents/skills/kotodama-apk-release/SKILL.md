---
name: kotodama-apk-release
description: SOP lengkap untuk bump versi, verifikasi Rust/WASM, bundling esbuild + Trunk + Capacitor, build APK Release JDK 21, sign APK, install ke Android via ADB, serta gerbang QA sebelum git commit/tag/push.
---

# Kotodama APK Build & Release Workflow

Gunakan skill ini setiap kali mem-build APK Android, melakukan rilis versi baru (`vX.Y.Z`), atau menguji perubahan langsung di HP Android via ADB.

## Langkah 1: Sinkronisasi Versi & Cache-Buster
1. Pastikan versi konsisten di:
   - `Cargo.toml` (workspace `version`)
   - `package.json` (`version`)
   - `android/app/build.gradle` (`versionCode` dan `versionName`)
   - `crates/app/src/i18n.rs` (`APP_VERSION`)
2. Jika `content.json` atau `glue.js` berubah, naikkan query parameter cache-buster (`?v=...`) di `glue/index.js` (`loadContent`) dan `crates/app/index.html` (`./assets/glue.js?v=...`) agar Android WebView tidak memakai aset lama.

## Langkah 2: Gerbang Kualitas Rust & WASM (Wajib)
Jalankan dari root repo (`c:\Users\Sarunk\Documents\Code\kotodama`):
```powershell
cargo fmt --check
cargo test --workspace
cargo clippy -p kotodama-core -p kotodama-xtask -- -D warnings
cargo clippy -p kotodama-app --target wasm32-unknown-unknown -- -D warnings
```
Seluruh tes harus hijau dan 0 warning.

## Langkah 3: Bundle JS Glue + Build WASM + Sync Capacitor
```powershell
npx esbuild glue/index.js --bundle --minify --format=iife --outfile=crates/app/assets/glue.js
Push-Location crates/app; trunk build --release; Pop-Location
npx cap sync android
```

## Langkah 4: Build APK Release (JDK 21) + Zipalign + Sign + Install
```powershell
$env:JAVA_HOME = 'C:\Program Files\Microsoft\jdk-21.0.13.102-hotspot'
$env:PATH = "$env:JAVA_HOME\bin;$env:PATH"
Push-Location android; .\gradlew.bat assembleRelease; Pop-Location

$bt = (Get-ChildItem "$env:ANDROID_HOME\build-tools" | Sort-Object Name -Descending | Select-Object -First 1).FullName
& "$bt\zipalign.exe" -p 4 android\app\build\outputs\apk\release\app-release-unsigned.apk app-aligned.apk
& "$bt\apksigner.bat" sign --ks "$env:USERPROFILE\.android\debug.keystore" --ks-pass pass:android --key-pass pass:android --out android\app\build\outputs\apk\release\kotodama-release.apk app-aligned.apk
Remove-Item app-aligned.apk

adb install -r android\app\build\outputs\apk\release\kotodama-release.apk
```
Cek ukuran APK tetap `< 10 MB` (10.485.760 byte).

## Langkah 5: Gerbang QA Wajib (Sesuai `AGENTS.md` §1)
1. **STOP — JANGAN** `git commit`, `git tag`, atau `git push` terlebih dahulu.
2. Sajikan **Checklist Tes Internal** yang spesifik untuk perubahan rilis tersebut kepada Kautsar.
3. Baru setelah Kautsar menguji di perangkat dan menyatakan **`"LULUS"`**:
   - Pastikan `git status` bersih dari file terlarang (`*.apk`, `*.aab`, `*.keystore`, `docs/NTJ_N5_anki_id.csv`, `android/app/src/main/assets/public`).
   - Lakukan `git commit`, `git tag vX.Y.Z`, `git push origin main --tags`, dan (jika diminta) `gh release create vX.Y.Z`.
