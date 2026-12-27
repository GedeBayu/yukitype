# Berkontribusi ke YukiType

Terima kasih sudah mau membantu. Beberapa aturan main:

1. **Diskusi dulu untuk fitur baru.** Buka issue dengan masalah dan
   usulan; jangan langsung PR besar.
2. **Konservatif adalah fitur.** Perubahan engine yang membuat koreksi
   lebih agresif harus disertai baterai uji kata valid yang tidak boleh
   berubah. Salah koreksi lebih buruk daripada tidak mengoreksi.
3. **Privasi tidak bisa ditawar.** Ketikan tidak boleh disimpan atau
   dikirim ke mana pun. Log hanya kata terkoreksi. Kolom password dan
   aplikasi yang diblokir tidak boleh ditampung ketikannya.
4. **Pengaturan pengguna tidak boleh ter-reset** oleh update. Field baru
   wajib punya default serde.
5. Jalankan sebelum PR:

   ```
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

   Bila menyentuh kode Windows, tambahkan clippy target Windows.
6. Kamus tidak dibundel ke repo (lisensi terpisah); jangan commit berkas
   `.dic`.
7. UI mengikuti tema Yukino Glass: navy `#0B1220`, aksen ice-blue
   `#7FD4FF`, tanpa aksen hijau, layout ringkas, tanpa nomor versi atau
   sebutan teknologi di UI, daftar/log panjang bisa dilipat dan tertutup
   secara default.
8. Versi rilis naik bersamaan di `CURRENT_VERSION`
   (`src/updater.rs`), `MyAppVersion` default di
   `installer/YukiType.iss`, dan fallback versi di CI; jaga urutan
   semver (rilis penuh > prerelease inti yang sama) dengan unit
   test updater.
9. Installer Inno Setup ada di `installer/YukiType.iss` (per-pengguna,
   tanpa admin; jangan ubah ke Program Files — updater harus bisa
   menukar exe). Nama mutex di skrip harus sama dengan `MUTEX_NAME` di
   `src/single_instance.rs`. CI Windows mengompilasinya tiap push dan
   mengunggah Setup + SHA-256 ke rilis pada push tag v*.
