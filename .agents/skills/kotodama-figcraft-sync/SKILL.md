---
name: kotodama-figcraft-sync
description: SOP untuk menyinkronkan design/build-figcraft.js, design/kotodama.figcraft, PNG exports, dan design/prototype/index.html 1:1 dengan UI nyata di crates/app/src/main.rs dan i18n.rs, termasuk inspeksi visual PNG wajib.
---

# Kotodama FigCraft & Prototype 1:1 Sync

Gunakan skill ini setiap kali ada perubahan UI di `crates/app` atau saat memperbarui berkas di folder `design/`.

## Langkah 1: Audit 1:1 terhadap Kode Aplikasi
Periksa langsung sumber kebenaran UI sebelum menyentuh `design/build-figcraft.js`:
- `crates/app/src/main.rs` (layar, komponen, hierarki kartu, badge, tombol, footer)
- `crates/app/src/i18n.rs` (kicker, judul layar, label tombol, status pill, versi aplikasi)
- `crates/app/index.html` (CSS custom properties **Indigo Ink**: `Indigo Terang` & `Indigo Gelap`)

Pastikan seluruh layar, kicker, jumlah kartu contoh, label tombol, dan versi cocok 1:1 dengan aplikasi yang berjalan.

## Langkah 2: Update & Validasi Otomatis `design/build-figcraft.js`
1. Perbarui artboard `DS-01..DS-03` dan seluruh layar mobile `390×844` di `design/build-figcraft.js`.
2. Daftarkan setiap elemen interaktif baru ke `trackTouchTarget(...)` agar audit otomatis memastikan:
   - Ukuran target sentuh minimal `44×44 px`
   - Posisi berada di dalam Safe Area (`y >= 48` dan `y + h <= 810`)
   - Seluruh pasangan warna lolos rasio kontras WCAG 2.1 AA/AAA.
3. Jalankan generator:
```powershell
node design/build-figcraft.js
```

## Langkah 3: Build `.figcraft` & Export PNG 2×
```powershell
$fc = "C:\Program Files\ArtCraft\FigCraft\figcraft-cli.exe"
& $fc run "$env:TEMP\kotodama-figcraft-script.json"
& $fc export design/kotodama.figcraft --page Screens -o design/exports/screens --format png --scale 2
& $fc export design/kotodama.figcraft --page "Design System" -o design/exports/design-system --format png
```

## Langkah 4: Inspeksi Visual Wajib
- Baca dan periksa secara visual seluruh PNG baru atau berubah di `design/exports/screens/` dan `design/exports/design-system/` menggunakan `read_file`.
- Jika ditemukan teks bertumpuk, terpotong, keluar frame, atau kontras lemah, perbaiki koordinat/lebar di `design/build-figcraft.js` lalu ekspor dan inspeksi ulang sampai bersih.

## Langkah 5: Sinkronisasi Prototipe HTML
- Perbarui `design/prototype/index.html` agar daftar layar, teks, token warna **Indigo Terang / Indigo Gelap**, dan alur klik antar layar cocok dengan 14 layar di `design/kotodama.figcraft`.
