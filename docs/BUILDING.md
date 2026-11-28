# Panduan Build & Rilis Developer (`Kotodama`)

Panduan ini ditujukan bagi pengembang yang ingin membangun ulang Kotodama dari kode sumber.

## Prasyarat (Windows / macOS / Linux)
- **Rust** (`rustup target add wasm32-unknown-unknown`) + **Trunk** (`cargo install trunk`)
- **Node.js 20+** (`npm install`)
- **JDK 21** (wajib untuk Capacitor 8 / Gradle 8.14+, mis. Microsoft OpenJDK 21)
- **Android SDK** (`ANDROID_HOME` dengan `build-tools` & `platform-tools` / `adb`)

## Perintah Build & Verifikasi (PowerShell)

```powershell
# 1. Format, 12 Golden Tests, dan Clippy (0 warning)
cargo fmt --check
cargo test -p kotodama-core
cargo clippy -p kotodama-core -p kotodama-xtask -- -D warnings
cargo clippy -p kotodama-app --target wasm32-unknown-unknown -- -D warnings

# 2. (Opsional jika mengubah sumber konten OpenJLPT) Bangun ulang content.json deterministik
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

## Regenerasi Desain FigCraft & Ikon Android
```powershell
node design/build-figcraft.js
"C:\Program Files\ArtCraft\FigCraft\figcraft-cli.exe" run "$env:TEMP\kotodama-figcraft-script.json"
node design/build-android-icons.js
```
