# YukiType

Engine auto koreksi system-wide untuk Windows, Bahasa Indonesia + Inggris.
Ringan, offline, dan konservatif: hanya typo yang sangat yakin yang
dikoreksi, kata slang dan kata yang sudah valid tidak diubah.

Contoh: mengetik `mmebuat ` di aplikasi apa pun langsung menjadi
`membuat `, `sofware ` menjadi `software `. Backspace tepat setelah
koreksi mengembalikan kata aslinya dan kata itu tidak dikoreksi lagi.

## Fitur

- Koreksi typo jarak edit 1 (huruf dobel, kurang, kelebihan, tertukar,
  salah huruf) untuk Bahasa Indonesia dan Inggris, kapitalisasi mengikuti
  pola ketikan (`Mmebuat` → `Membuat`).
- Morfologi Indonesia: bentuk turunan yang valid (membuat, menggunakan,
  dikerjakan, kecepatan, pembelajaran) dikenali dan tidak diubah.
- Undo dengan Backspace tepat setelah koreksi; kata hasil undo masuk
  kamus pribadi/pengecualian dan bisa dihapus lagi dari UI.
- Kamus pribadi dan aturan per aplikasi, tersimpan permanen antar-update.
- Koreksi mati default di Valorant, terminal/konsol, aplikasi kredensial
  Windows, AutoCAD, dan Revit. Kolom password tidak ditampung sama sekali.
- Hotkey Ctrl+Alt+Y, ikon tray (tampilkan, aktif/matikan, keluar),
  tombol X menyembunyikan ke tray.
- Log diagnostik live yang bisa disalin/dibersihkan dan dimatikan.
  Log hanya mencatat kata yang dikoreksi, tidak pernah isi ketikan utuh.
- Antarmuka Yukino Glass yang ringkas: Status, Kamus Pribadi, Aplikasi, Log.
- **Pembaruan dua klik** di tab Status: "Periksa pembaruan", lalu
  "Unduh dan pasang". Catatan rilis tampil terbaca, unduhan diverifikasi
  SHA-256 sebelum dipasang (gagal cocok = dibatalkan, exe lama utuh),
  log pembaruan live bisa disalin/dibersihkan, dan pemeriksaan otomatis
  saat aplikasi dibuka bisa dimatikan. Tidak ada pembaruan diam-diam;
  pengaturan dan kamus pribadi tidak disentuh updater.

## Kamus

Kamus tidak dibundel di repo. Saat pertama jalan, YukiType mengunduh:

- Bahasa Indonesia: [hunspell-id](https://github.com/shuLhan/hunspell-id)
  (LGPL-3.0, ±46.905 kata dasar)
- Bahasa Inggris: hunspell en_US dari
  [LibreOffice dictionaries](https://github.com/LibreOffice/dictionaries),
  berasal dari SCOWL (lisensi permisif)

Keduanya disimpan di `%APPDATA%\YukiType\dictionaries` beserta
pemberitahuan lisensinya. Bila unduhan gagal, koreksi tetap jalan dengan
kata umum bawaan dan statusnya ditampilkan apa adanya di tab Status,
dengan tombol coba lagi. Koreksi sendiri selalu offline; tidak ada teks
yang dikirim ke mana pun.

## Batas kemampuan (jujur)

- Hanya kandidat tunggal yang yakin yang dikoreksi. Typo dengan beberapa
  kandidat masuk akal dibiarkan; ranking frekuensi adalah milestone 2.
- Bila status kolom password tidak bisa dipastikan oleh Windows, koreksi
  tetap jalan, kecuali aplikasi kredensial yang memang mati default.
  Kejadian ini dicatat sekali per aplikasi di log.
- Aplikasi yang berjalan sebagai administrator tidak bisa dikoreksi
  kecuali YukiType juga dijalankan sebagai administrator; koreksi
  ditahan dan dicatat di log.
- Program pemantau ketikan seperti ini bisa dicurigai antivirus. Kode
  sumbernya terbuka supaya bisa diperiksa: ketikan hanya ditampung per
  kata di memori, tidak disimpan, tidak dikirim.

## Pengaturan

`%APPDATA%\YukiType\settings.json` — status aktif, aturan per aplikasi,
kamus pribadi, log on/off, cek pembaruan otomatis, dan state buka/tutup
bagian UI. Pengaturan tidak pernah di-reset diam-diam saat update.

## Lisensi

Kode: Unlicense (lihat `LICENSE`). Kamus adalah unduhan terpisah dengan
lisensinya masing-masing, disimpan di samping berkas kamusnya.
