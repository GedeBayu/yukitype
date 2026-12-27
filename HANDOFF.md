# HANDOFF — YukiType

Untuk agen/pengembang berikutnya. Baca ini sebelum mengubah apa pun.

## Status

**v0.1.0 rilis penuh** (bukan prerelease), dikunci dari milestone
3.1.1 tanpa perubahan fitur/perilaku — hanya nomor versi naik
(updater `CURRENT_VERSION`, installer, fallback versi CI;
Cargo.toml memang sudah `0.1.0`). Milestone 1–3.1.1 diterbitkan
dan terverifikasi di laptop pemilik: koreksi mmebuat→membuat,
sofware→software, bisah→bisa + undo, singkatan mksh, kamus ID
45.788/EN 48.213 + frekuensi 50.491 kata terunduh, update dua klik
tukar exe + buka ulang terbukti, kapitalisasi awal kalimat
dinyalakan pemilik, layout grid padat (3.1) + tinggi penuh (3.1.1)
disetujui pemilik ("sesuai dengan obrolan kita"). Gerbang kunci
v0.1.0 lolos di perangkat pada 2026-12-27: instal dari Setup
3.1.1 tanpa administrator ke `%LOCALAPPDATA%\Programs\YukiType`
(shortcut Desktop dicentang), log autostart menunjuk folder
terpasang, data utuh, lalu uninstall dengan jawaban **No**
(simpan data `%APPDATA%\YukiType`) dan instal ulang menemukan
kamus/frekuensi/singkatan mksh utuh tanpa unduh ulang. Updater
menganggap `0.1.0` lebih baru dari `0.1.0-milestone.3.1.1`
(semver penuh > prerelease; dijaga unit test di updater.rs),
jadi pengguna 3.1.1 naik ke v0.1.0 lewat dua klik biasa.

Masih pending teruji di perangkat (jangan diklaim beres):
restart/sign-out dengan autostart langsung ke tray, tidak-koreksi
di Valorant dan kolom password, pemeriksaan ulang kolom password
di Chrome.

## Arsitektur

- `src/engine.rs` — engine koreksi murni + morfologi Indonesia/Inggris +
  kata umum bawaan + slang. Unit test di file yang sama.
- `src/buffer.rs` — mesin keadaan buffer kata murni (token, pembatas,
  reset, suppress konteks email/URL/path, undo).
- `src/settings.rs` — pengaturan JSON di `%APPDATA%\YukiType`, default
  aplikasi mati, tulis atomik (tmp + rename).
- `src/state.rs` — state bersama UI/hook/worker/tray + log live.
- `src/smart.rs` — pipeline keputusan murni milestone 2: singkatan
  kustom -> kapitalisasi awal kalimat -> koreksi engine.
- `src/autostart.rs` — nilai Run HKCU "YukiType" -> exe saat ini +
  `--minimized` (start Windows ke tray, buka manual tampil jendela);
  disegarkan tiap start, dihapus bila toggle mati. Default menyala.
- `src/single_instance.rs` — mutex bernama sesi pengguna + event
  tampil: peluncuran kedua menampilkan jendela instance berjalan
  (autostart keluar diam; `--after-update` menunggu proses lama
  keluar maks 10 detik). Nama mutex sama dengan `AppMutex` installer.
- `installer/YukiType.iss` — Inno Setup per-pengguna ke
  `%LOCALAPPDATA%\Programs\YukiType`, tanpa admin; uninstaller
  menanyakan hapus data `%APPDATA%\YukiType` (default simpan) dan
  menghapus nilai Run. Wizard Inggris (Inno bawaan tanpa Bahasa
  Indonesia) + pesan kustom Indonesia. CI mengompilasi tiap push;
  push tag v* mengunggah Setup + SHA-256 ke rilis tag itu (menunggu
  rilis dibuat manual di browser, `--clobber`).
- `src/dict_fetch.rs` — unduh/muat kamus hunspell + data frekuensi
  wordfreq (msgpack.gz, parse manual di engine.rs) + lisensi/atribusi,
  fallback kata umum bawaan. URL terverifikasi HTTP 200 pada
  2026-12-26; frekuensi gabungan terparse 50.491 kata.
- `src/win.rs` — khusus Windows: hook `WH_KEYBOARD_LL` + `WH_MOUSE_LL`,
  worker koreksi (SendInput Unicode), deteksi aplikasi depan + kolom
  password (UI Automation `CurrentIsPassword`, di thread sendiri, tidak
  pernah di dalam hook callback), hotkey Ctrl+Alt+Y, tray, close-to-tray.
- `src/updater.rs` — updater GitHub Releases (adaptasi YukiSurf 1.1):
  cek API + fallback Atom, cache hasil <1 menit di shell, unduh
  `YukiType.exe` + `.sha256`, verifikasi sebelum tukar exe, buka ulang,
  bersihkan `.exe.old` saat start. `CURRENT_VERSION` naik bersama tag
  rilis; versi hanya tampil di bagian Pembaruan tab Status.
- `src/app.rs` + `src/theme.rs` — UI egui Yukino Glass, termasuk bagian
  Pembaruan (dua tombol, progres, catatan rilis lipat, log live).
  Layout grid padat responsif (3.1) + tinggi penuh (3.1.1): lebar
  dan tinggi kartu eksplisit per baris/kolom (`card` menerima
  `outer_h`, `row_widths`/`cols_for` di app.rs), tab di atas,
  header + tab beku di atas area scroll, daftar entri grid
  multi-kolom dengan sel terkunci dan label dipotong + hover.
  Tinggi area konten di bawah header dibagikan ke tiap tab supaya
  tidak ada panel menggantung; yang mengembang adalah grafik
  statistik (dibatasi 380px, sisa ruang dibagi rata), log
  pembaruan, dan area daftar/log. Estimasi tinggi isi non-fleksibel
  ada di app.rs — bila label/teks berubah, cek lagi screenshot
  supaya total tidak meluber. Screenshot verifikasi tiap tab
  1920x1080 + 900x700 + 1200x600 di `docs/layout-3.1.1/`
  (3.1 di `docs/layout-3.1/`).
- `tests/dictionary_battery.rs` — baterai uji kamus asli (ignored,
  butuh env `YUKITYPE_ID_DIC`/`YUKITYPE_EN_DIC`).

## Keputusan penting (jangan dibalik tanpa alasan)

1. **Konservatif di atas segalanya.** Kandidat tunggal, satu kandidat
   kata umum, atau satu kandidat dominan secara frekuensi (selisih
   >= 50 bucket wordfreq, skor terbaik harus dikenal). Ambigu dengan
   selisih tipis = tidak dikoreksi. Jarak edit 2 hanya kata >= 8
   huruf, dari kosakata frekuensi + kata umum, wajib dominan. Tanpa
   data frekuensi perilaku = milestone 1.
2. **Morfologi Indonesia wajib.** Kamus hunspell-id berisi kata dasar +
   flag; `membuat` tidak ada di kamus (dasarnya `buat`). Tanpa pemeriksa
   imbuhan dengan asimilasi nasal, kata turunan valid akan "dikoreksi"
   dan `mmebuat` tidak akan terkoreksi (`mebuat` harus tidak valid).
3. **Kata turunan yang masuk akal tidak disentuh**, kecuali ada tepat
   satu kandidat kata umum (kasus `mengunakan` → `menggunakan`, yang
   secara morfologi terbaca meng- + kuna + -kan).
4. **Hook callback hanya mengantre.** Pekerjaan berat di worker thread.
   Input suntikan sendiri (`LLKHF_INJECTED`) diabaikan. Saat mati/
   diblokir/password, ketikan tidak ditampung sama sekali.
5. **Undo ditelan di hook.** Backspace pertama setelah koreksi ditelan
   (`undo_armed`) supaya aplikasi tidak ikut menghapus pembatas; worker
   memulihkan kata asli dan menambahkannya ke pengecualian.
6. **Enter/Tab bukan pemicu koreksi** (di Discord Enter mengirim pesan);
   keduanya me-reset buffer. Klik, pindah jendela/fokus, navigasi, dan
   shortcut juga me-reset. Karakter `@ / \ :` dan simbol kode menahan
   evaluasi sampai spasi (konteks email/URL/path).
7. **Koreksi dilewati bila ketikan berikutnya sudah masuk antrean**,
   supaya backspace pengganti tidak memakan karakter yang baru diketik.
8. **Jendela YukiType sendiri tidak dikoreksi** (pengguna mengetik kata
   pengecualian di sana). Ini disengaja, bukan bug seperti KeyRemapper
   FerraTune.
9. **Kamus diunduh, tidak dibundel** (lisensi hunspell-id LGPL-3.0).
   Lisensi disimpan di samping kamus. Fallback kata umum bawaan harus
   tetap mengoreksi `mmebuat` dan `sofware`.
10. **Log hanya kata terkoreksi**, tidak pernah isi ketikan utuh. Alasan
    skip dicatat tanpa katanya (kecuali rutin valid/slang/terlalu
    pendek supaya log tidak banjir). Jam log = jam lokal laptop
    (GetLocalTime di Windows).
13. **Belajar hanya kata + hitungan.** Kata valid 5x -> kamus pribadi;
    prioritas kata tujuan koreksi. Tampil di Kamus Pribadi, bisa
    dihapus/dimatikan. Undo singkatan/kapitalisasi tidak masuk
    pengecualian; hanya undo koreksi typo.
14. **Pemeriksaan ulang password.** Status UIA tidak pasti di aplikasi
    yang boleh dikoreksi -> worker meminta thread foreground memeriksa
    ulang sebelum penggantian pertama; ternyata password = tahan +
    blokir + log. Masih tidak pasti = jalan + log (keputusan lama).
11. Pengaturan tidak pernah di-reset diam-diam; semua field serde
    default. Reset aturan aplikasi = kembali ke default bawaan.
15. **Satu instance, mutex sama dengan installer.** Dua hook =
    koreksi dobel. Updater membuka exe baru dengan `--after-update`
    sebelum proses lama keluar; instance baru menunggu mutex bebas.
    Instal per-pengguna wajib supaya updater bisa menukar exe tanpa
    admin. Data `%APPDATA%\YukiType` tidak pernah dihapus diam-diam,
    termasuk oleh uninstaller (tanya dulu, default simpan).
    WM_QUERYENDSESSION/WM_ENDSESSION mengizinkan tutup sungguhan
    supaya shutdown/logoff/Restart Manager installer tidak ditahan
    close-to-tray.
12. **Updater tidak pernah diam-diam.** Unduh/pasang hanya setelah klik
    "Unduh dan pasang"; SHA-256 wajib cocok sebelum exe disentuh;
    kegagalan di tahap mana pun tercatat di log pembaruan + jalur unduh
    manual. Data `%APPDATA%\YukiType` tidak disentuh updater.

## Batas yang diketahui

- Status kolom password yang tetap tidak bisa dipastikan setelah
  pemeriksaan ulang: koreksi tetap jalan kecuali aplikasi kredensial;
  dicatat di log dan ditampilkan di tab Status.
- Aplikasi elevated: koreksi ditahan bila YukiType tidak elevated
  (UIPI menolak SendInput); dicatat di log.
- Dead key: buffer ditahan sampai spasi supaya huruf beraksen hasil
  komposisi tidak merusak token.
- Perilaku di tiap aplikasi Windows tidak bisa diuji dari Linux; tes
  perangkat pemilik adalah gerbang milestone berikutnya.

## Build & rilis

Pola sama dengan FerraTune/YukiSurf: egui 0.37, cross-compile dari Linux
dengan cargo-xwin (`x86_64-pc-windows-msvc`), ikon lewat build.rs
(llvm-rc saat cross-compile). Rilis berisi zip + exe + Setup +
SHA-256 masing-masing (milestone = prerelease; v0.1.0 = rilis
penuh). Naikkan versi bersamaan di `CURRENT_VERSION`
(src/updater.rs), `MyAppVersion` default installer, dan fallback
versi CI; Cargo.toml mengikuti inti semver. Package lokal di
`dist/`: `YukiType-v<versi>-windows-x64.zip` (isi YukiType.exe),
`YukiType.exe`, masing-masing + `.sha256`; Setup dibuat CI dari
tag. Update pengguna selalu dua klik dari dalam aplikasi. CI GitHub Windows: fmt, clippy, test,
build, kompilasi installer; push tag v* mengunggah Setup + SHA-256 ke
rilis tag itu setelah rilisnya dibuat. Installer belum ditandatangani
digital (SmartScreen: More info > Run anyway; disebut di README).

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo test
cargo xwin build --release --target x86_64-pc-windows-msvc
```
