# HANDOFF — YukiType

Untuk agen/pengembang berikutnya. Baca ini sebelum mengubah apa pun.

## Status

Milestone 1 selesai dibangun dan dipaketkan (belum tentu sudah diterbitkan;
cek tab Releases). Berikutnya milestone 2 (lihat ROADMAP.md), dan hanya
setelah pemilik menguji milestone 1 di laptop Windows-nya.

## Arsitektur

- `src/engine.rs` — engine koreksi murni + morfologi Indonesia/Inggris +
  kata umum bawaan + slang. Unit test di file yang sama.
- `src/buffer.rs` — mesin keadaan buffer kata murni (token, pembatas,
  reset, suppress konteks email/URL/path, undo).
- `src/settings.rs` — pengaturan JSON di `%APPDATA%\YukiType`, default
  aplikasi mati, tulis atomik (tmp + rename).
- `src/state.rs` — state bersama UI/hook/worker/tray + log live.
- `src/dict_fetch.rs` — unduh/muat kamus hunspell + lisensi, fallback
  kata umum bawaan. URL terverifikasi HTTP 200 pada 2026-12-26.
- `src/win.rs` — khusus Windows: hook `WH_KEYBOARD_LL` + `WH_MOUSE_LL`,
  worker koreksi (SendInput Unicode), deteksi aplikasi depan + kolom
  password (UI Automation `CurrentIsPassword`, di thread sendiri, tidak
  pernah di dalam hook callback), hotkey Ctrl+Alt+Y, tray, close-to-tray.
- `src/app.rs` + `src/theme.rs` — UI egui Yukino Glass.
- `tests/dictionary_battery.rs` — baterai uji kamus asli (ignored,
  butuh env `YUKITYPE_ID_DIC`/`YUKITYPE_EN_DIC`).

## Keputusan penting (jangan dibalik tanpa alasan)

1. **Konservatif di atas segalanya.** Hanya satu kandidat valid berjarak
   edit 1, atau tepat satu kandidat kata umum bawaan. Ambigu = tidak
   dikoreksi. Ranking frekuensi penuh = milestone 2.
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
    skip per kata hanya bila env `YUKITYPE_DEBUG_LOG` diset, dan itu pun
    hanya alasannya, tanpa katanya.
11. Pengaturan tidak pernah di-reset diam-diam; semua field serde
    default. Reset aturan aplikasi = kembali ke default bawaan.

## Batas yang diketahui

- Status kolom password yang tidak bisa dipastikan (UI Automation
  gagal): koreksi tetap jalan kecuali aplikasi kredensial; dicatat
  sekali per aplikasi di log dan ditampilkan di tab Status.
- Aplikasi elevated: koreksi ditahan bila YukiType tidak elevated
  (UIPI menolak SendInput); dicatat di log.
- Dead key: buffer ditahan sampai spasi supaya huruf beraksen hasil
  komposisi tidak merusak token.
- Timestamp log memakai UTC (tanpa crate zona waktu); urut dan jujur.
- Perilaku di tiap aplikasi Windows tidak bisa diuji dari Linux; tes
  perangkat pemilik adalah gerbang milestone berikutnya.

## Build & rilis

Pola sama dengan FerraTune/YukiSurf: egui 0.37, cross-compile dari Linux
dengan cargo-xwin (`x86_64-pc-windows-msvc`), ikon lewat build.rs
(llvm-rc saat cross-compile), prerelease per milestone berisi zip + exe
+ SHA-256 masing-masing. CI GitHub Windows: fmt, clippy, test, build.

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo test
cargo xwin build --release --target x86_64-pc-windows-msvc
```
