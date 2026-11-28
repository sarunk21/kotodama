# Kotodama Agent Rules

## 1. Gerbang Tes Internal & Checklist QA (Wajib)
- Setelah setiap perubahan fitur, perbaikan bug, atau rilis baru selesai di-build dan lulus tes otomatis, **JANGAN** langsung `git commit`, `git tag`, atau `git push` sebelum pengguna menyelesaikan tes internal di perangkat dan memberi persetujuan eksplisit (mis. "LULUS" atau perintah push langsung).
- Setiap kali menyelesaikan perubahan apa pun, **selalu sertakan Checklist Tes Internal yang ringkas dan spesifik** berisi langkah konkret apa saja yang harus diuji pengguna di perangkat (alur UI yang berubah, edge case, serta pengecekan kompatibilitas data/backup).

## 2. Sinkronisasi Desain FigCraft 1:1 dengan Aplikasi Asli
- Setiap kali memperbarui `design/build-figcraft.js`, `design/kotodama.figcraft`, hasil export PNG (`design/exports/`), atau `design/prototype/index.html`, jangan hanya mengganti token warna.
- Wajib audit langsung terhadap `crates/app/src/main.rs` dan `crates/app/src/i18n.rs` agar seluruh layar, kicker, label, versi, tombol, dan fitur cocok **1:1** dengan aplikasi yang berjalan.
- Setelah re-export PNG, wajib inspeksi visual file PNG hasilnya sebelum melaporkan selesai.
