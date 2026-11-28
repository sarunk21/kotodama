# DESIGN.md — Sistem desain dan prototipe Kotodama

Dokumen ini menjelaskan **bahasa visual** Kotodama dan cara membuka, menghubungkan MCP, atau membuat ulang berkas desainnya. Dokumen ini berada di luar gerbang M0 dan tidak mengubah keputusan arsitektur di `DECISIONS.md`. Fitur tetap mengikuti `SPEC.md`.

- Berkas desain native: `design/kotodama.figcraft` (FigCraft 0.18.1)
- Skrip generator: `design/build-figcraft.js` (Node tanpa dependency)
- Pratinjau PNG: `design/exports/screens/` (2×) dan `design/exports/design-system/`
- Prototipe interaktif browser: `design/prototype/index.html` (dengan toggle *Indigo Terang / Indigo Gelap* & *Safe Area Overlay*)

> **Pembaruan Palet Final (`v0.2.6`–`v0.5.0`):** Palet warna final yang dipakai di aplikasi, `design/kotodama.figcraft`, dan `design/prototype/index.html` diperbarui menjadi **Indigo Ink** — **Indigo Terang** (`#F4F6FA` / `#FFFFFF` / `#2B57B8`) & **Indigo Gelap** (`#0E131D` / `#161E2E` / `#3D6EE6`), lolos audit kontras WCAG 2.1 22/22 AA/AAA.

## 1. Status

- Sistem desain (3 artboard) dan 9 layar mobile (390×844) beserta tautan prototipe sudah tersedia di `design/kotodama.figcraft` dan `design/prototype/index.html`.
- Seluruh keputusan visual (`Q-02`, `Q-06`, palet warna seimbang, ikon vektor, safe layout, tata letak kartu CSV) sudah dikunci bersama Kautsar.
- Konten CSV (`docs/NTJ_N5_anki_id.csv`) dipakai hanya untuk pemakaian pribadi / mockup lokal — **tidak boleh dipublikasikan**. Lihat `CSV-IMPORT.md` §8.

## 2. Prinsip visual

1. **Satu pengguna, satu tangan, offline.** Target sentuh minimal 44×44 px, CTA utama 52 px di bagian bawah (*thumb zone*), tanpa gestur tersembunyi.
2. **Nyaman untuk sesi panjang (tidak terlalu terang, tidak terlalu gelap).** Palet default **Washi Soft** tanpa putih murni `#FFFFFF` yang menyilaukan, dengan mode alternatif **Warm Dusk** tanpa hitam pekat `#000000`.
3. **Karakter Jepang adalah bintang.** Kana dan kanji tampil besar (54–72 px). Soal Drill bersih tanpa romaji dan tanpa pitch accent; detail tambahan tampil setelah dijawab (Umpan Balik) dan di Detail Kartu.
4. **Umpan balik tidak hanya warna.** Benar/salah selalu menggabungkan **ikon vektor + teks + warna**.
5. **Hindari pola AI generik.** Tanpa sparkle, maskot robot, gradien neon, atau `backdrop-filter` / shadow berat (WebView Android tetap mulus 60 fps).
6. **Navigasi super sederhana.** Tetap 3 tab bawah (*Beranda, Telusuri, Pengaturan*), maksimal 2 tingkat kedalaman; bottom nav disembunyikan saat Drill agar bebas salah sentuh.

## 3. Token warna (2 Mode di Variabel FigCraft)

Nama token di FigCraft dan CSS custom properties disamakan 1:1.

| Token | Mode 1: **Washi Soft** (Default) | Mode 2: **Warm Dusk** (Mid-Dark) | Peran |
|---|---|---|---|
| `bg/canvas` | `#EFECE5` | `#24221F` | Latar layar utama |
| `bg/surface` | `#F7F4EE` | `#2E2B27` | Kartu, tombol sekunder, bottom nav |
| `bg/surface-alt` | `#E6E1D7` | `#393530` | Badge, rel progres, pil aktif |
| `text/ink` | `#23201D` | `#EAE5DC` | Teks utama & huruf Jepang |
| `text/muted` | `#625A52` | `#A9A096` | Label, metadata, romaji, subtitle |
| `accent/primary` | `#AE3B20` | `#D86448` | Latar tombol CTA utama |
| `accent/on-primary` | `#FAF8F4` | `#1C1917` | Teks di atas tombol CTA utama |
| `accent/text` | `#8F2E17` | `#E88267` | Teks aksen, tautan, tab aktif |
| `accent/indicator` | `#C74B2D` | `#DF6D51` | Bar progres, pitch accent, indikator non-teks |
| `border/subtle` | `#DDD6CA` | `#433E38` | Border kartu 1 px (pengganti shadow besar) |
| `status/success` | `#2D6A4F` | `#52A67E` | Border & ikon benar |
| `status/success-bg` | `#E4EFE9` | `#21352B` | Latar banner benar |
| `status/success-text` | `#1E4A35` | `#9AD8B8` | Teks benar |
| `status/error` | `#B33229` | `#D9665C` | Border & ikon salah / peringatan |
| `status/error-bg` | `#F4E4E2` | `#3B2422` | Latar banner salah / peringatan |
| `status/error-text` | `#8A2019` | `#F2A7A0` | Teks salah / peringatan |

Kontras terukur otomatis (WCAG 2.1, diaudit setiap kali `node design/build-figcraft.js` dijalankan):

| Pasangan | Washi Soft | Warm Dusk | Batas |
|---|---|---|---|
| `text/ink` di `bg/canvas` | 13,74:1 | 12,65:1 | AAA |
| `text/ink` di `bg/surface` | 14,76:1 | 11,23:1 | AAA |
| `text/muted` di `bg/canvas` | 5,74:1 | 6,16:1 | AA |
| `text/muted` di `bg/surface` | 6,16:1 | 5,47:1 | AA |
| `accent/text` di `bg/canvas` | 6,92:1 | 5,91:1 | AA |
| `accent/text` di `bg/surface` | 7,44:1 | 5,24:1 | AA |
| `accent/on-primary` di `accent/primary` | 5,74:1 | 4,86:1 | AA |
| `status/success-text` di `status/success-bg` | 8,54:1 | 8,01:1 | AA/AAA |
| `status/error-text` di `status/error-bg` | 7,41:1 | 7,40:1 | AA/AAA |
| `accent/indicator` di `bg/canvas` | 3,98:1 | 4,87:1 | UI/Non-teks (≥3:1) |

## 4. Safe Layout & Grid Mobile (390 × 844 px)

Seluruh layar mematuhi zona aman Android/iOS (langsung diterjemahkan ke `env(safe-area-inset-*)` di CSS Capacitor/PWA):

- **Top Safe Area:** `48 px` (`y: 0..48`) — hanya status bar, **dilarang** ada elemen interaktif.
- **App Bar:** `56 px` (`y: 48..104`) — tombol kembali/tutup minimal `44×44 px`.
- **Content Safe Zone:** gutter kiri-kanan `20 px` (lebar efektif `350 px`), jarak antar-kartu `10–12 px`, jarak antar-bagian `20–24 px`.
- **Bottom Nav:** `64 px` (`y: 746..810`), 3 tab (*Beranda, Telusuri, Pengaturan*), target tiap tab `120×56 px`. Disembunyikan saat sesi Drill.
- **Bottom Safe Area:** `34 px` (`y: 810..844`) — area gesture bar, **dilarang** ada elemen interaktif.
- Audit otomatis di `design/build-figcraft.js` memeriksa seluruh 52 target sentuh pada 9 layar agar tidak pernah < 44×44 px atau masuk ke zona aman.

## 5. Sistem Ikon Vektor & App Icon (Q-06)

- **Ikon UI:** 12 ikon SVG vektor outline 24×24 px (`strokeWeight: 1.8`, `strokeCap: round`, `strokeJoin: round`): `Home`, `BookOpen`, `Settings`, `ArrowLeft`, `X`, `CheckCircle`, `XCircle`, `Flame`, `Search`, `ChevronRight`, `Upload`, `AlertTriangle`. Bukan emoji/glyph acak.
- **App Launcher Icon (Q-06):** Karakter `あ` krem `#FAF8F4` di atas vermilion lembut `#AE3B20`, ditempatkan di dalam lingkaran **66% Android Adaptive Icon Safe Zone** agar aman di semua bentuk masker launcher.

## 6. Tipografi

- UI Latin: **Inter** (fallback system UI).
- Karakter Jepang (Q-02): **Font sistem** (tanpa bundel font di APK agar ringan; prototipe Windows memakai `Yu Gothic UI`).
- `<ruby>` furigana: tinggi baris minimal `1.6–1.8` agar furigana tidak terpotong.
- Bagian opsional yang kosong (pitch accent, contoh kalimat, catatan) disembunyikan otomatis (*auto-collapse*).

## 7. Komponen & Layar

Sembilan layar mobile (390×844) dengan tautan prototipe klik lengkap:
1. `01 Beranda` — banner *Lanjutkan Sesi* (`F-05`), 3 StatTile (Due/Baru/Streak), 1 CTA utama *Mulai Drill* + 4 pil mode (*Campur · Kana · Kanji · Kotoba*), ringkasan progres, 3 tab bawah.
2. `02 Drill` — tanpa bottom nav; tombol `×` langsung simpan & kembali ke Beranda; kartu soal bersih (tanpa romaji & pitch accent); 4 opsi pilihan ganda **1 kolom vertikal** (aman untuk arti Indonesia panjang). Untuk soal **`kanji_in_word_reading`**, kanji target disorot dengan warna `accent/text` di dalam kata utuh (mis. `学` pada `学生`) disertai arti kata sebagai konteks, lalu pengguna memilih bacaan utuh (`がくせい`).
3. `03 Drill — Umpan Balik` — banner benar/salah (ikon + teks + warna), romaji, pitch accent, contoh kalimat `<ruby>`, daftar hingga 3 **Kotoba Terkait** (untuk kartu kanji), status SRS 5 titik (`Dikuasai · ●●●○○`), tombol *Lanjut*.
4. `04 Ringkasan Sesi` — skor, streak, daftar kartu salah, CTA *Ulangi* / *Kembali ke Beranda*.
5. `05 Telusuri` — kolom cari, 1 baris pil filter (*Semua · Kana · Kanji · Kotoba*) + chip *N5 · NTJ ▾*, daftar kartu dengan indikator SRS 5 titik.
6. `06 Detail Kartu` — hero `<ruby>`, romaji, pitch accent, arti + badge sumber, contoh kalimat, catatan (auto-collapse jika kosong), ringkasan SRS, CTA *Latih Kartu Ini*.
7. `07 Pengaturan` — kuota harian (`10`), ukuran sesi (`20`), tema (*Washi Soft / Warm Dusk*), ekspor/impor JSON, impor CSV lokal, About & Atribusi.
8. `08 Impor CSV` — pratinjau `NTJ_N5_anki_id.csv` (698 baris, 623 unik, 75 digabung, 0 error), banner peringatan pemakaian pribadi, pratinjau GUID.
9. `09 Impor Selesai` — hasil impor dan navigasi ke *Telusuri* / *Beranda*.

## 8. Integrasi FigCraft 0.18.1 (CLI & MCP)

### A. Membuat ulang `.figcraft` dan ekspor PNG 2× (Headless CLI)

```powershell
node design/build-figcraft.js
$fc = "C:\Program Files\ArtCraft\FigCraft\figcraft-cli.exe"
& $fc run "$env:TEMP\kotodama-figcraft-script.json"
& $fc export design/kotodama.figcraft --page Screens -o design/exports/screens --format png --scale 2
& $fc export design/kotodama.figcraft --page "Design System" -o design/exports/design-system --format png
```

### B. Koneksi MCP FigCraft (`figcraft-cli mcp`)

Untuk menyambungkan AI agent secara langsung ke FigCraft melalui MCP (stdio), tambahkan konfigurasi berikut pada daftar MCP server IDE/Antigravity:

```json
{
  "mcpServers": {
    "figcraft": {
      "command": "C:\\Program Files\\ArtCraft\\FigCraft\\figcraft-cli.exe",
      "args": ["mcp"]
    }
  }
}
```

Jika ingin mengedit file yang sedang terbuka secara live di jendela aplikasi FigCraft, jalankan aplikasi dengan kanal kontrol (`figcraft.exe --control 9222`) lalu hubungkan MCP ke port tersebut.

### C. Handoff ke Leptos (M1+)

FigCraft 0.18.1 mendukung `component.playground` dengan target bahasa `leptos` dan `figcraft-cli connect` (*Code Connect*) untuk memetakan komponen `crates/app/src/components/` langsung ke `design/kotodama.figcraft`.
