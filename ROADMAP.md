# ROADMAP — YukiType

Satu milestone selesai dan teruji di perangkat pemilik sebelum milestone
berikutnya dimulai. Daftar tertunda milestone berjalan ditutup dulu.

## Milestone 1 — fondasi + koreksi inti (selesai dibangun)

- Shell Yukino Glass ringkas: Status, Kamus Pribadi, Aplikasi, Log.
- Hook ketikan global + worker koreksi, undo Backspace, hotkey
  Ctrl+Alt+Y, tray, close-to-tray.
- Engine konservatif Indonesia + Inggris dengan morfologi imbuhan,
  kamus unduhan pertama jalan + fallback kata umum bawaan.
- Aturan per aplikasi (mati default: Valorant, terminal, kredensial,
  AutoCAD, Revit), kolom password tidak ditampung.
- Log diagnostik live, pengaturan persisten.

## Milestone 1.1 — updater dua klik (selesai dibangun)

- Bagian Pembaruan di tab Status: "Periksa pembaruan" lalu "Unduh dan
  pasang", catatan rilis terbaca, log pembaruan live salin/bersihkan.
- Cek GitHub Releases termasuk prerelease, fallback Atom feed bila API
  kena rate limit, hasil cek <1 menit dipakai ulang dari cache.
- Verifikasi SHA-256 sebelum exe ditukar; gagal = exe lama utuh.
  Pengaturan/kamus pribadi/aturan per aplikasi tidak disentuh.
- Cek otomatis saat aplikasi dibuka (default menyala, bisa dimatikan,
  tersimpan; file pengaturan milestone 1 tetap terbaca).
- Updater dimajukan dari milestone 3 atas permintaan pemilik supaya
  update berikutnya tidak perlu unduh manual dari GitHub.

## Milestone 2 — engine pintar

- Ranking kandidat memakai frekuensi kata (typo ambigu yang sekarang
  dibiarkan bisa dikoreksi bila satu kandidat jauh lebih umum).
- Belajar dari undo dan dari kata yang sering diketik pengguna
  (kamus pribadi otomatis, tetap lokal dan bisa dihapus).
- Singkatan kustom (mis. `mksh` → `makasih`) yang diatur pengguna.
- Kapitalisasi awal kalimat.
- Statistik koreksi (jumlah, kata tersering dikoreksi) di tab Status.

## Milestone 3 — harian

- Jalan otomatis saat Windows menyala (bisa dimatikan).
- Installer per-pengguna.
- Aturan per aplikasi yang lebih halus bila dibutuhkan dari hasil tes.
