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

## Milestone 2 — engine pintar (selesai dibangun)

- Ranking kandidat memakai frekuensi kata wordfreq (typo ambigu
  dikoreksi bila satu kandidat dominan, selisih >= 50 bucket Zipf;
  jarak edit 2 untuk kata >= 8 huruf dengan syarat sama). Data
  frekuensi diunduh sekali, CC BY-SA 4.0, atribusi tersimpan.
- Belajar dari undo dan kata valid yang diketik 5 kali (kamus pribadi
  otomatis, lokal, bisa dihapus/dimatikan); prioritas kata tujuan.
- Singkatan kustom pengguna (multi-kata, validasi beralasan).
- Kapitalisasi awal kalimat + i → I (default mati).
- Statistik koreksi di tab Status (total/hari ini/undo/tersering,
  grafik 7 hari, reset).
- Jam log lokal, alasan skip tercatat tanpa kata, pemeriksaan ulang
  kolom password sebelum koreksi pertama di aplikasi yang statusnya
  belum pasti.
- Jalan otomatis saat Windows menyala (default menyala, toggle di
  Status, start ke tray; dimajukan dari milestone 3 atas permintaan
  pemilik).

## Milestone 3 — installer (selesai dibangun, menunggu tes perangkat)

- Installer Inno Setup per-pengguna ke
  `%LOCALAPPDATA%\Programs\YukiType` tanpa administrator, shortcut
  Start Menu, shortcut Desktop pilihan, jalan ke tray setelah
  instalasi, uninstaller yang menanyakan dulu soal data
  `%APPDATA%\YukiType` (default simpan) dan menghapus nilai autostart.
- Satu instance saja (mutex + event tampil): buka lagi menampilkan
  jendela yang berjalan; serah-terima updater menunggu proses lama.
- Skrip di `installer/YukiType.iss`; CI Windows mengompilasinya tiap
  push dan mengunggah Setup + SHA-256 ke rilis pada push tag v*.

## Berikutnya — kunci v0.1.0

- Setelah tes perangkat milestone 3 lolos (instal tanpa prompt admin,
  autostart dari folder baru, data utuh, buka dobel, uninstall
  menyimpan data lalu pasang lagi menemukan data utuh), kunci
  **v0.1.0** sebagai rilis penuh, bukan prerelease.
- Aturan per aplikasi yang lebih halus bila dibutuhkan dari hasil tes.
