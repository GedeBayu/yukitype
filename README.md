# YukiType

Engine auto koreksi system-wide untuk Windows, Bahasa Indonesia + Inggris.
Ringan, offline, dan konservatif: hanya typo yang sangat yakin yang
dikoreksi, kata slang dan kata yang sudah valid tidak diubah.

Contoh: mengetik `mmebuat ` di aplikasi apa pun langsung menjadi
`membuat `, `sofware ` menjadi `software `. Backspace tepat setelah
koreksi mengembalikan kata aslinya dan kata itu tidak dikoreksi lagi.

**Status: v0.1.0 rilis penuh** (bukan prerelease), dikunci dari
milestone 3.1.1 tanpa perubahan fitur/perilaku. Instal dari Setup,
uninstall dengan data disimpan, lalu instal ulang dengan data utuh
terverifikasi di laptop pemilik pada 2026-12-27 (autostart menunjuk
folder terpasang, kamus/singkatan/undo utuh). Pengguna milestone
3.1.1 menerima v0.1.0 lewat updater dua klik biasa, karena rilis
penuh lebih baru daripada prerelease inti yang sama.

Antarmukanya grid padat responsif: kartu memakai lebar dan tinggi
penuh jendela (tiga kartu sejajar di layar lebar, data belajar dan
aturan aplikasi grid multi-kolom, grafik statistik dan area log
mengembang mengisi ruang) dan menyusut rapi jadi satu kolom di
jendela sempit, tanpa ruang kosong terbuang.

## Instalasi

Unduh `YukiType-Setup-v<versi>.exe` dari
[GitHub Releases](https://github.com/GedeBayu/yukitype/releases) lalu
jalankan. Installer memasang per-pengguna ke
`%LOCALAPPDATA%\Programs\YukiType` **tanpa hak administrator** (supaya
updater dua klik dan autostart tetap bekerja), membuat shortcut Start
Menu, dan menawarkan shortcut Desktop serta menjalankan YukiType
langsung ke tray setelah instalasi. Uninstaller tersedia di
Settings > Apps; saat uninstall ditanyakan dulu apakah data di
`%APPDATA%\YukiType` (pengaturan, kamus pribadi, singkatan, statistik,
kamus unduhan) ikut dihapus — default-nya disimpan.

Installer belum ditandatangani digital (sertifikat berbayar), jadi
Windows SmartScreen mungkin menampilkan peringatan "Windows protected
your PC" saat pertama jalan. Klik **More info**, lalu **Run anyway**.
Berkas `.sha256` pendamping di rilis bisa dipakai memverifikasi unduhan.

Sudah menjalankan YukiType dari folder Downloads (milestone 1–2)
atau milestone 3.1.1?
Pasang saja installer-nya: pengaturan dan kamus tetap utuh karena
sudah di `%APPDATA%\YukiType`, dan autostart otomatis menunjuk folder
baru saat YukiType terpasang pertama jalan (cek baris "Autostart
menyala" di log). Setelah itu exe lama di Downloads aman dihapus.
YukiType hanya berjalan satu instance; membuka lagi cukup menampilkan
jendela instance yang sudah berjalan.

Alternatif tanpa installer: zip/exe portabel tetap diterbitkan di
setiap rilis, dan update berikutnya cukup dua klik dari dalam aplikasi.

## Fitur

- Koreksi typo jarak edit 1 (huruf dobel, kurang, kelebihan, tertukar,
  salah huruf) untuk Bahasa Indonesia dan Inggris, kapitalisasi mengikuti
  pola ketikan (`Mmebuat` → `Membuat`). Typo ambigu dikoreksi bila satu
  kandidat jauh lebih umum dipakai (ranking frekuensi wordfreq); kata
  panjang juga bisa dikoreksi pada jarak edit 2 bila kandidatnya dominan.
- Morfologi Indonesia: bentuk turunan yang valid (membuat, menggunakan,
  dikerjakan, kecepatan, pembelajaran) dikenali dan tidak diubah.
- Undo dengan Backspace tepat setelah koreksi; kata hasil undo masuk
  kamus pribadi/pengecualian dan bisa dihapus lagi dari UI.
- Kamus pribadi dan aturan per aplikasi, tersimpan permanen antar-update.
- **Belajar dari kebiasaan** (bisa dimatikan): kata valid yang diketik
  5 kali masuk kamus pribadi otomatis, kata tujuan koreksi naik
  prioritasnya. Hanya kata + hitungan yang disimpan lokal, tampil di tab
  Kamus Pribadi dan bisa dihapus.
- **Singkatan kustom** buatan pengguna (mis. `mksh` → `makasih`,
  `otw` → `on the way`), mengembang saat spasi, undo Backspace tetap
  bekerja. Tidak ada singkatan bawaan.
- **Kapitalisasi awal kalimat** (default mati, toggle di tab Status),
  termasuk `i` → `I`.
- **Statistik koreksi** di tab Status: total, hari ini, undo, kata
  paling sering dikoreksi, grafik 7 hari; bisa direset.
- Koreksi mati default di Valorant, terminal/konsol, aplikasi kredensial
  Windows, AutoCAD, dan Revit. Kolom password tidak ditampung sama sekali.
- Hotkey Ctrl+Alt+Y, ikon tray (tampilkan, aktif/matikan, keluar),
  tombol X menyembunyikan ke tray. Hanya satu instance berjalan;
  membuka YukiType lagi menampilkan jendela yang sudah ada.
- **Jalan otomatis saat Windows menyala** (default menyala, toggle di
  tab Status): start langsung ke tray tanpa jendela; buka manual tetap
  menampilkan jendela. Tanpa hak admin.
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

Data frekuensi kata untuk ranking kandidat juga diunduh sekali:
[wordfreq](https://github.com/rspeer/wordfreq) small_id/small_en oleh
Robyn Speer, data berlisensi CC BY-SA 4.0 (atribusi lengkap di
`wordfreq-NOTICE.md` yang ikut tersimpan).

Semuanya disimpan di `%APPDATA%\YukiType\dictionaries` beserta
pemberitahuan lisensinya. Bila unduhan gagal, koreksi tetap jalan dengan
kata umum bawaan dan statusnya ditampilkan apa adanya di tab Status,
dengan tombol coba lagi. Koreksi sendiri selalu offline; tidak ada teks
yang dikirim ke mana pun.

## Batas kemampuan (jujur)

- Hanya kandidat yang yakin yang dikoreksi: kandidat tunggal, atau satu
  kandidat yang jauh lebih umum daripada pesaingnya. Typo ambigu dengan
  selisih frekuensi tipis tetap dibiarkan. Tanpa data frekuensi (unduhan
  gagal), perilaku kembali seperti milestone 1.
- Bila status kolom password tidak bisa dipastikan oleh Windows, status
  itu diperiksa ulang tepat sebelum koreksi pertama di aplikasi tersebut;
  bila ternyata kolom password, koreksi ditahan. Bila tetap tidak bisa
  dipastikan, koreksi jalan kecuali aplikasi kredensial yang mati
  default. Kejadian ini dicatat di log.
- Aplikasi yang berjalan sebagai administrator tidak bisa dikoreksi
  kecuali YukiType juga dijalankan sebagai administrator; koreksi
  ditahan dan dicatat di log.
- Program pemantau ketikan seperti ini bisa dicurigai antivirus. Kode
  sumbernya terbuka supaya bisa diperiksa: ketikan hanya ditampung per
  kata di memori, tidak disimpan, tidak dikirim.

## Pengaturan

`%APPDATA%\YukiType\settings.json` — status aktif, aturan per aplikasi,
kamus pribadi, singkatan kustom, data belajar (kata + hitungan),
statistik, log on/off, kapitalisasi awal kalimat, belajar on/off, cek
pembaruan otomatis, dan state buka/tutup bagian UI. Pengaturan tidak
pernah di-reset diam-diam saat update; file versi lama tetap terbaca.

## Lisensi

Kode: Unlicense (lihat `LICENSE`). Kamus dan data frekuensi adalah unduhan terpisah dengan
lisensinya masing-masing, disimpan di samping berkasnya.
