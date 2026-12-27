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

## Milestone 3 — installer (selesai, terverifikasi di perangkat)

- Installer Inno Setup per-pengguna ke
  `%LOCALAPPDATA%\Programs\YukiType` tanpa administrator, shortcut
  Start Menu, shortcut Desktop pilihan, jalan ke tray setelah
  instalasi, uninstaller yang menanyakan dulu soal data
  `%APPDATA%\YukiType` (default simpan) dan menghapus nilai autostart.
- Satu instance saja (mutex + event tampil): buka lagi menampilkan
  jendela yang berjalan; serah-terima updater menunggu proses lama.
- Skrip di `installer/YukiType.iss`; CI Windows mengompilasinya tiap
  push dan mengunggah Setup + SHA-256 ke rilis pada push tag v*.

## Milestone 3.1 — layout grid padat responsif (selesai dibangun)

- Pilihan A pemilik dari tiga gambaran desain setelah screenshot
  layar penuh menunjukkan kartu Kamus Pribadi/Log hanya memakai
  separuh kiri, data belajar satu kolom, kartu Status renggang.
- Tab tetap di atas; kartu lebar penuh, berkolom banyak saat lebar
  (Status 3 kartu sejajar + Statistik/Pembaruan berdampingan,
  Kamus Pribadi dua kolom dengan data belajar grid multi-kolom,
  Aplikasi grid multi-kolom, Log selebar penuh), menyusut bertahap
  jadi satu kolom saat sempit. Hanya layout, tanpa perubahan
  perilaku/format pengaturan. Screenshot tiap tab lebar + sempit di
  `docs/layout-3.1/`.

## Milestone 3.1.1 — layout tinggi penuh (selesai dibangun)

- 3.1 terverifikasi di laptop pemilik (lebar penuh, data utuh),
  tetapi tinggi masih kosong: kartu Aplikasi/Log menggantung di
  atas, Status menyisakan ruang besar di bawah, kolom Kamus
  Pribadi tidak seimbang tingginya.
- Semua tab mengisi tinggi penuh jendela; elemen yang mengembang
  adalah area isi nyata (grafik statistik, log pembaruan, daftar
  belajar/aturan, isi log), bukan padding kosong. Jendela
  pendek/sempit scroll dengan anggun. Hanya layout. Screenshot
  tiap tab 1920x1080 + 900x700 + 1200x600 di `docs/layout-3.1.1/`.

## v0.1.0 — rilis penuh (dikunci 2026-12-27)

- Tes perangkat lolos pada 2026-12-27: layout 3.1.1 disetujui
  pemilik, instal dari Setup tanpa prompt admin ke folder
  terpasang, autostart menunjuk folder baru, data utuh, uninstall
  menyimpan data lalu pasang lagi menemukan data utuh.
- v0.1.0 dikunci dari milestone 3.1.1 tanpa perubahan
  fitur/perilaku, sebagai rilis penuh bukan prerelease; pengguna
  3.1.1 naik lewat updater dua klik (penuh > prerelease).
- Masih pending teruji di perangkat: restart/sign-out autostart
  ke tray, tidak-koreksi di Valorant/kolom password, pemeriksaan
  ulang kolom password di Chrome.
- Berikutnya hanya bila pemilik minta: aturan per aplikasi yang
  lebih halus dari hasil tes.
