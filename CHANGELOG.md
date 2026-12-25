# Changelog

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
