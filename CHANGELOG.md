# Changelog

## v0.1.0

- Rilis penuh pertama, dikunci dari milestone 3.1.1 **tanpa
  perubahan fitur/perilaku**: hanya nomor versi yang naik dari
  `0.1.0-milestone.3.1.1` menjadi `0.1.0` (updater, installer,
  CI). Karena rilis penuh lebih baru daripada prerelease inti yang
  sama, pengguna milestone 3.1.1 menerima v0.1.0 lewat updater dua
  klik seperti biasa; urutan versi ini dijaga unit test.
- Gerbang rilis terverifikasi di laptop pemilik pada 2026-12-27:
  layout 3.1.1 disetujui, instal dari Setup tanpa administrator ke
  `%LOCALAPPDATA%\Programs\YukiType` dengan shortcut Desktop,
  autostart menunjuk folder terpasang, kamus/frekuensi/singkatan
  `mksh`/undo utuh, lalu uninstall dengan jawaban simpan data dan
  instal ulang menemukan data lama utuh tanpa unduh kamus ulang.
- Masih belum teruji di perangkat (jujur): restart/sign-out dengan
  autostart langsung ke tray, tidak-koreksi di Valorant dan kolom
  password, serta pemeriksaan ulang kolom password di Chrome.

## v0.1.0-milestone.3.1.1

- Layout tinggi penuh: setelah 3.1 terverifikasi memakai lebar penuh
  di laptop pemilik, ruang kosong vertikal di bawah kartu (terutama
  tab Aplikasi dan Log di layar penuh) dibereskan. Semua tab kini
  mengisi tinggi penuh jendela: Status membagi tinggi ke baris atas,
  Statistik (grafik meninggi, dibatasi supaya batang tidak raksasa)
  + Pembaruan (area log pembaruan mengembang), dan Batas kemampuan
  ringkas di bawah; Kamus Pribadi kedua kolom sama tinggi dengan
  area daftar mengembang; Aplikasi dan Log kartunya mengisi tinggi
  penuh dan daftar/isi log mengembang di dalamnya saat dibuka
  (saat dilipat latar kartu tetap penuh). Padding halaman dan jarak
  antar kartu sedikit dilonggarkan supaya tidak mepet tepi.
  Jendela pendek/sempit tetap scroll tanpa teks kepotong. Hanya
  layout: perilaku dan format pengaturan tidak berubah.

## v0.1.0-milestone.3.1

- Layout grid padat responsif (pilihan A pemilik dari tiga gambaran
  desain): tab tetap di atas, kartu memakai lebar penuh jendela.
  Status: tiga kartu sejajar di layar lebar (Status koreksi termasuk
  jumlah kata kamus, Aplikasi depan, Pemantauan dengan empat toggle
  grid 2x2), Statistik + Pembaruan berdampingan, Batas kemampuan
  selebar penuh. Kamus Pribadi dua kolom (kiri kamus + singkatan,
  kanan data belajar grid multi-kolom). Aplikasi: aturan grid
  multi-kolom selebar penuh, nama exe panjang dipotong dengan hover
  nama penuh. Log selebar penuh. Jendela sempit menyusut bertahap
  jadi satu kolom tanpa teks kepotong/tumpang tindih; header + tab
  tetap di atas area scroll. Hanya layout: perilaku koreksi,
  belajar, singkatan, statistik, autostart, satu instance, updater,
  tray, hotkey, dan format pengaturan tidak berubah.

## v0.1.0-milestone.3

- Installer Inno Setup per-pengguna (`YukiType-Setup-v0.1.0-milestone.3.exe`):
  terpasang ke `%LOCALAPPDATA%\Programs\YukiType` tanpa hak
  administrator supaya updater dua klik dan autostart tetap bekerja,
  shortcut Start Menu, shortcut Desktop pilihan (default tidak
  dicentang), pilihan menjalankan langsung ke tray setelah instalasi,
  uninstaller di Settings > Apps yang menanyakan dulu sebelum
  menghapus data `%APPDATA%\YukiType` (default simpan) dan menghapus
  nilai autostart. Installer belum ditandatangani digital, jadi
  SmartScreen mungkin menampilkan peringatan (More info > Run anyway).
- Satu instance saja: membuka YukiType lagi menampilkan jendela
  instance yang berjalan (tercatat di log), bukan memasang hook kedua
  yang mengoreksi dobel. Peluncuran autostart saat instance sudah
  berjalan keluar diam; instance hasil update menunggu proses lama
  keluar. Installer memakai mutex yang sama untuk meminta YukiType
  yang berjalan (termasuk salinan lama di Downloads) tutup dulu.
- Pengaturan, kamus pribadi, singkatan, dan statistik milestone 1–2
  tetap utuh; autostart otomatis menunjuk folder terpasang.

## v0.1.0-milestone.2

- Engine pintar: ranking kandidat memakai frekuensi kata wordfreq
  (Indonesia + Inggris, data CC BY-SA 4.0 diunduh sekali dan disimpan
  terpisah beserta atribusinya). Typo ambigu dikoreksi bila satu
  kandidat dominan; kata panjang (>= 8 huruf) bisa dikoreksi jarak
  edit 2 dengan syarat yang sama. Tanpa data frekuensi, perilaku
  kembali seperti milestone 1.
- Belajar dari kebiasaan (default menyala, bisa dimatikan): kata valid
  yang diketik 5 kali masuk kamus pribadi otomatis, kata tujuan
  koreksi naik prioritasnya. Data belajar tampil di tab Kamus Pribadi,
  bisa dihapus per kata atau semua.
- Singkatan kustom pengguna (multi-kata boleh), mengembang saat spasi,
  undo Backspace mengembalikan singkatannya. Validasi input menampilkan
  alasan penolakan di UI dan log.
- Kapitalisasi awal kalimat + i → I (default mati, toggle di Status).
- Statistik koreksi di tab Status: total, hari ini, undo, kata paling
  sering dikoreksi, grafik 7 hari, tombol reset.
- Jalan otomatis saat Windows menyala (default menyala, toggle di
  Status, start langsung ke tray; dimajukan dari milestone 3).
- Jam log memakai jam lokal laptop, bukan UTC. Alasan kata dilewati
  dicatat di log tanpa katanya. Status kolom password yang belum pasti
  diperiksa ulang sebelum koreksi pertama di aplikasi tersebut.
- Pengaturan milestone 1/1.1 tetap terbaca dan utuh.

## v0.1.0-milestone.1.1

- Updater dalam aplikasi dua klik di tab Status: "Periksa pembaruan"
  lalu "Unduh dan pasang", lengkap catatan rilis dan log pembaruan
  live yang bisa disalin/dibersihkan.
- Pemeriksaan GitHub Releases termasuk prerelease dengan fallback
  Atom feed saat API kena rate limit; verifikasi SHA-256 sebelum
  pemasangan, exe lama tidak disentuh bila verifikasi gagal.
- Cek pembaruan otomatis saat aplikasi dibuka (bisa dimatikan,
  tersimpan; pengaturan milestone 1 tetap terbaca dan utuh).
- Sekali ini saja unduh manual dan timpa exe lama; update berikutnya
  cukup dua klik dari dalam YukiType.

## v0.1.0-milestone.1

- Rilis pertama: engine auto koreksi system-wide Bahasa Indonesia +
  Inggris untuk Windows.
- Koreksi typo konservatif jarak edit 1 dengan morfologi imbuhan
  Indonesia; kapitalisasi mengikuti pola ketikan.
- Undo Backspace tepat setelah koreksi, masuk pengecualian kamus pribadi.
- Kamus hunspell diunduh saat pertama jalan beserta lisensinya;
  fallback kata umum bawaan bila unduhan gagal.
- Koreksi mati default di Valorant, terminal/konsol, aplikasi
  kredensial, AutoCAD, dan Revit; kolom password tidak ditampung.
- Hotkey Ctrl+Alt+Y, tray, close-to-tray, log diagnostik live,
  pengaturan persisten, antarmuka Yukino Glass (Status, Kamus Pribadi,
  Aplikasi, Log).
