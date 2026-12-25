# Changelog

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
