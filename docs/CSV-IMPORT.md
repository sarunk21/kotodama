# CSV-IMPORT.md — Rancangan impor CSV Anki

Dokumen ini merancang impor berkas `docs/NTJ_N5_anki_id.csv` ke Kotodama. Statusnya **usulan**. Fitur belum masuk MVP dan belum boleh dibangun sebelum Kautsar menjawab pertanyaan di §10.

Contoh berkas: `docs/NTJ_N5_anki_id.csv` (477.865 byte).

## 1. Fakta berkas

Angka di bawah dihitung dari berkas contoh dengan parser RFC 4180.

| Hal | Nilai |
|---|---|
| Baris data | 698 |
| GUID unik | 698 |
| Term unik | 515 |
| Pasangan term+arti unik | 623 |
| Catatan yang mengulang term | 183 |
| Catatan yang mengulang term+arti | 75 |
| Pelajaran (deck) | 47 |
| Nomor pelajaran | 2–49 |
| Baris dengan kanji dan `<ruby>` | 373 |
| Baris kana saja | 325 |
| Baris dengan contoh/terjemahan | 267 |
| Baris dengan contoh+terjemahan+catatan | 274 |
| Baris dengan arti saja | 81 |
| Baris dengan arti+catatan | 76 |
| Term berbentuk frasa (mengandung spasi/tanda baca) | 12 |

Baris header:

```text
#separator:Comma
#html:true
#columns:Front,Back,Tags,Deck,GUID
#tags column:3
#deck column:4
#guid column:5
```

Data mulai setelah enam baris itu. Kolom: `Front`, `Back`, `Tags`, `Deck`, `GUID`.

## 2. Bentuk HTML

`Front`:
- 2 `<div>`: term, lalu romaji. Contoh kana: `ゆ` + `yu`.
- 3 `<div>`: term, bacaan kana, lalu romaji. Contoh: `学生`, `がくせい`, `gakusei`.
- Jika term memuat `<ruby>`, bacaan ada di `<rt>` dan div kedua adalah romaji.
- 373 baris memakai `<ruby>`; 255 baris memakai tiga div.

`Back`:
- 1 `<div>`: arti Indonesia.
- 2 `<div>`: arti + catatan.
- 3 `<div>`: arti + kalimat contoh + terjemahan.
- 4 `<div>`: arti + kalimat contoh + terjemahan + catatan.

Arti ada di div pertama dengan `font-weight:bold`. Kalimat contoh memakai `<ruby>`. Terjemahan berwarna `#826453`. Catatan berwarna `#8F4210`.

`Tags`: tag dipisah spasi, misalnya `NTJ::N5::L06_sentence NTJ::N5`.
`Deck`: `Nihongo to Japan::N5::Pelajaran 06 わたしは リンです`.
`GUID`: misalnya `ntj:hiragana:vocab.yu:id`, `ntj:sentence:v.gakusei:id`.

## 3. Aturan parsing

1. Baca sebagai UTF-8. Dukung kutip ganda dan baris baru di dalam field (RFC 4180). Jangan memecah baris dengan `split("\n")`.
2. Lewati baris yang dimulai `#`, tetapi baca direktif `#columns`, `#tags column`, `#deck column`, dan `#guid column` untuk memetakan kolom.
3. Ambil isi `<div>` tingkat atas. Jangan memakai regex yang menelan div bersarang.
4. Buang `<rt>…</rt>` saat mengambil teks tampilan. Teks `<ruby>` adalah term; `<rt>` adalah bacaan.
5. Untuk teks biasa, hapus tag tanpa menyisipkan spasi. Tag inline seperti `<span>` tidak boleh memecah kata. Ganti `<br>` dengan spasi.
6. Decode entitas: `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&nbsp;`.
7. Normalisasi spasi berlebih. Pertahankan spasi yang memang bagian frasa, misalnya `もういちど おねがいします`.
8. Tolak HTML berbahaya: `script`, `iframe`, `img`, `a`, dan atribut `on*`. Simpan hanya teks.
9. Jika `<rt>` ada tetapi kosong, atau term memuat kanji tanpa bacaan, catat sebagai error baris. Dari contoh, kasus ini nol.

## 4. Pemetaan ke konten

Usulan pemetaan ke `content.json`:

| Sumber CSV | Field Kotodama | Catatan |
|---|---|---|
| `Front` div 1 (tanpa `<rt>`) | `term` | Teks tampilan |
| `<rt>` atau div 2 | `reading_kana` | Jika tidak ada, `reading_kana = term` |
| `Front` div terakhir | `reading_romaji` | Normalisasi spasi |
| `Back` div 1 | `meaning_id` | Bahasa Indonesia; lihat §9 |
| `Back` div 2/3 | `example` dan `example_id` | Hanya untuk M3; jangan masukkan ke MVP |
| `Back` div terakhir | `note` | Simpan sebagai catatan sumber, bukan mnemonik |
| `Tags` | `tags` | Pecah per spasi |
| `Deck` | metadata sumber | Tidak perlu di kartu; simpan di laporan impor |
| `GUID` | `source_ref` | Wajib disimpan untuk impor ulang |

Klasifikasi: **semua baris menjadi `kind = "kotoba"`**, termasuk 325 baris kana saja dan 373 baris berkanji. Ini kartu kosakata, bukan kartu kana murni atau kartu kanji. Drill kanji tetap memakai sumber kanji terpisah.

GUID kartu yang diusulkan:

```text
kotodama:kotoba:<GUID sumber>
```

Contoh: `kotodama:kotoba:ntj:hiragana:vocab.yu:id`.

Alasan:
- GUID sumber unik untuk 698 baris.
- Stabil saat berkas diperbarui.
- Tidak memakai `term:reading` karena 183 catatan mengulang term dan 75 mengulang term+arti.
- Tidak memakai urutan baris karena urutan bisa berubah.

`source_ref` dan `source_name` belum ada di skema `SPEC.md` §6.1. Menambahkannya adalah perubahan skema. Jangan lakukan tanpa keputusan.

## 5. Duplikat dan penggabungan

- **Term+arti sama (75 catatan).** Gabungkan menjadi satu kartu. Simpan contoh pertama; tambahkan contoh lain sebagai catatan jika berbeda. Satukan tag.
- **Term sama, arti beda (183 catatan).** Jangan gabungkan otomatis. Pertahankan sebagai kartu terpisah. Contoh: satu term bisa muncul di pelajaran berbeda dengan nuansa arti berbeda.
- **GUID sama.** Tidak boleh terjadi. Jika terjadi, hentikan impor dan laporkan baris.
- **Impor ulang.** Cocokkan `source_ref`. Perbarui field yang berubah; jangan membuat kartu baru. Progres pengguna tetap menempel pada GUID kartu.
- **Kartu yang hilang dari berkas baru.** Jangan hapus otomatis. Tandai `source_missing = true` dan sembunyikan dari sesi baru setelah Kautsar setuju.

## 6. Validasi

Impor gagal total jika salah satu gagal:

- Jumlah kolom setiap baris = 5.
- `GUID` tidak kosong dan unik.
- `term`, `reading_kana`, `reading_romaji`, dan arti tidak kosong.
- Term berkanji punya bacaan kana.
- Tidak ada HTML terlarang.
- Tidak ada baris yang menghasilkan dua kartu dengan GUID sama.

Laporan impor wajib memuat: jumlah baris, kartu baru, kartu digabung, kartu diperbarui, baris dilewati, dan daftar error dengan nomor baris.

## 7. Alur impor

Dua jalur, pilih satu:

**A. Pipeline build (disarankan lebih dulu).**

```bash
cargo xtask import-anki-csv --in docs/NTJ_N5_anki_id.csv --out content-src/ntj-n5.json
cargo xtask build-content
```

Kelebihan: tidak perlu file picker, bisa dites, hasil deterministik. Kekurangan: Kautsar harus menjalankan perintah build.

**B. Impor di dalam app.**

Tiga langkah:
1. Pilih berkas. Tampilkan nama, ukuran, jumlah baris.
2. Pratinjau. Tampilkan jumlah baris, kartu baru, duplikat, error, dan peringatan lisensi.
3. Hasil. Tampilkan kartu baru, duplikat digabung, baris dilewati, dan tombol "Lihat kartu".

Kontrak glue saat ini hanya punya `kd.files.pickText()` yang mengembalikan isi teks tanpa nama berkas. Untuk alur B, kontrak perlu `kd.files.pickFile()` yang mengembalikan `{ name, text }`. Perubahan kontrak harus dicatat di `ARCHITECTURE.md` §5 dan diuji di M0/M1.

Batas aman: tolak berkas > 5 MB atau > 10.000 baris. Tampilkan progres untuk berkas besar. Jangan memblokir UI.

## 8. Lisensi dan atribusi

- Lisensi `NTJ_N5_anki_id.csv` **belum diketahui**. Jangan menganggap CC, publik domain, atau bebas pakai.
- Jangan commit konten turunan ke rilis publik sebelum lisensi diverifikasi.
- Pemakaian pribadi oleh Kautsar tidak menghalangi impor lokal.
- Jika nanti dipublikasikan, About wajib menyebut sumber "Nihongo to Japan", tautan sumber, dan status izin.
- Jangan menyalin teks penjelasan ke dokumentasi publik atau materi promosi.
- Simpan berkas sumber di `content-src/` yang di-gitignore, bukan di `docs/`, jika repo dibagikan.

Pertanyaan lisensi masuk `DECISIONS.md` sebagai Q-09.

## 9. Konflik arti Indonesia (Q-01)

Kebijakan saat ini: arti default Inggris dari sumber; `meaning_id` hanya diisi manual oleh Kautsar. CSV ini berisi arti Indonesia yang sudah jadi.

Pilihan:

| Opsi | Isi | Konsekuensi |
|---|---|---|
| A | Impor sebagai `meaning_id`; `meaning_en` kosong; UI memakai `meaning_id` jika `meaning_en` kosong | Melanggar asumsi "arti default Inggris"; perlu ubah invariant |
| B | Jangan impor arti; ambil arti dari OpenJLPT | Kehilangan arti kontekstual CSV |
| C | Impor `meaning_id` dan tandai `meaning_source = "ntj"`; tampilkan badge sumber | Paling jujur, tetapi menambah field dan aturan UI |
| D | Tunda impor arti sampai Q-01 dijawab | Aman; kartu belum bisa dipakai |

Default aman: **D**. Jangan menebak.

## 10. Keputusan terkunci (27 Nov 2026)

Seluruh pertanyaan `Q-09..Q-13` sudah diputuskan oleh Kautsar (dicatat di `DECISIONS.md` §5):

| ID | Keputusan |
|---|---|
| Q-09 | Pemakaian pribadi saja; jangan dipublikasikan ke rilis publik sebelum lisensi terverifikasi. |
| Q-10 | Arti Indonesia dari CSV dipakai sebagai `meaning_id` dengan badge sumber `NTJ` (Opsi C). |
| Q-11 | Impor lewat pipeline build (`cargo xtask import-anki-csv`) lebih dulu; layar impor di dalam app menyusul. |
| Q-12 | Menjadi tambahan di samping OpenJLPT, ditandai sumber `NTJ`. |
| Q-13 | Diizinkan menambah `source_ref` dan `source_name` pada skema kartu. |

Aturan tampilan UI kartu CSV:
- Saat soal Drill: tampilkan hanya term + furigana sesuai mode (tanpa romaji dan tanpa pitch accent).
- Saat Umpan Balik & Detail Kartu: tampilkan romaji, pitch accent, contoh kalimat, dan catatan belajar; field yang kosong disembunyikan otomatis (*auto-collapse*).

## 11. Yang dilarang

- Menebak lisensi.
- Mengimpor arti hasil terjemahan mesin.
- Menggabungkan kartu hanya karena term sama.
- Mengubah GUID kartu setelah ada progres.
- Menghapus kartu otomatis saat impor ulang.
- Menaruh berkas CSV berlisensi tidak jelas di rilis publik.
