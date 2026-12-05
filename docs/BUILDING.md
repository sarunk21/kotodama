# Panduan Build & Rilis Developer (`Kotodama`)

Panduan ini ditujukan bagi pengembang yang ingin membangun ulang Kotodama dari kode sumber. Untuk AI agent, ikuti juga SOP di [../.agents/skills/kotodama-apk-release/SKILL.md](../.agents/skills/kotodama-apk-release/SKILL.md).

## Prasyarat (Windows / macOS / Linux)
- **Rust** (`rustup target add wasm32-unknown-unknown`) + **Trunk** (`cargo install trunk`)
- **Node.js 20+** (`npm install`)
- **JDK 21** (wajib untuk Capacitor 8 / Gradle 8.14+, mis. Microsoft OpenJDK 21)
- **Android SDK** (`ANDROID_HOME` dengan `build-tools` & `platform-tools` / `adb`)

## Perintah Build & Verifikasi (PowerShell)

```powershell
# 1. Format, 22 Golden Tests (+ xtask tests), dan Clippy (0 warning)
cargo fmt --check
cargo test --workspace
cargo clippy -p kotodama-core -p kotodama-xtask -- -D warnings
cargo clippy -p kotodama-app --target wasm32-unknown-unknown -- -D warnings

# 2. (Opsional jika mengubah seed/sumber konten) Bangun ulang content.json deterministik
# Catatan: jika content.json berubah, naikkan query cache-buster (?v=...) di glue/index.js
cargo run -p kotodama-xtask -- build-content

# 3. Bundel glue JS & WASM release
npx esbuild glue/index.js --bundle --minify --format=iife --outfile=crates/app/assets/glue.js
Push-Location crates/app; trunk build --release; Pop-Location
npx cap sync android

# 4. Build APK Release (R8 minified) dengan JDK 21
$env:JAVA_HOME = 'C:\Program Files\Microsoft\jdk-21.0.13.102-hotspot'
$env:PATH = "$env:JAVA_HOME\bin;$env:PATH"
Push-Location android; .\gradlew.bat assembleRelease; Pop-Location

# 5. Zipalign + Sign APK (pakai keystore rilis di luar repo untuk produksi)
$bt = (Get-ChildItem "$env:ANDROID_HOME\build-tools" | Sort-Object Name -Descending | Select-Object -First 1).FullName
& "$bt\zipalign.exe" -p 4 android\app\build\outputs\apk\release\app-release-unsigned.apk app-aligned.apk
& "$bt\apksigner.bat" sign --ks "$env:USERPROFILE\.android\debug.keystore" --ks-pass pass:android --key-pass pass:android --out android\app\build\outputs\apk\release\kotodama-release.apk app-aligned.apk
Remove-Item app-aligned.apk

# 6. Install sebagai update di HP Android (tanpa menghapus data SQLite)
adb install -r android\app\build\outputs\apk\release\kotodama-release.apk
```

## Regenerasi Desain FigCraft, Export PNG, & Ikon Android
```powershell
node design/build-figcraft.js
$fc = "C:\Program Files\ArtCraft\FigCraft\figcraft-cli.exe"
& $fc run "$env:TEMP\kotodama-figcraft-script.json"
& $fc export design/kotodama.figcraft --page Screens -o design/exports/screens --format png --scale 2
& $fc export design/kotodama.figcraft --page "Design System" -o design/exports/design-system --format png
node design/build-android-icons.js
```
