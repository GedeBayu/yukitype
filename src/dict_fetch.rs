//! Kamus diunduh saat pertama jalan dan disimpan di
//! %APPDATA%\YukiType\dictionaries beserta pemberitahuan lisensinya.
//! Kamus tidak dibundel di repo karena lisensinya berbeda dari kode:
//! - Indonesia: hunspell-id (LGPL-3.0), https://github.com/shuLhan/hunspell-id
//! - Inggris: hunspell en_US dari LibreOffice dictionaries, berasal dari
//!   SCOWL (lisensi permisif Kevin Atkinson), pemberitahuan ada di
//!   README_en_US.txt yang ikut diunduh.
//!
//! Data frekuensi kata (milestone 2, untuk ranking kandidat ambigu):
//! wordfreq small_id/small_en (data CC BY-SA 4.0, atribusi Robyn Speer;
//! NOTICE.md ikut diunduh dan disimpan di samping datanya).
//!
//! URL diverifikasi hidup (HTTP 200) pada 2026-12-26. Bila unduhan gagal,
//! engine memakai kata umum bawaan dan statusnya ditampilkan apa adanya
//! di UI + log, dengan tombol coba lagi. Bila hanya data frekuensi yang
//! gagal, kamus tetap jalan dan ranking nonaktif (perilaku milestone 1).

use crate::engine::{parse_hunspell_dic, parse_wordfreq_msgpack, Engine};
use crate::settings::dictionaries_dir;
use crate::state::{DictStatus, Shared};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;

pub const ID_DIC_URL: &str =
    "https://raw.githubusercontent.com/shuLhan/hunspell-id/master/id_ID.dic";
pub const ID_LICENSE_URL: &str =
    "https://raw.githubusercontent.com/shuLhan/hunspell-id/master/COPYING";
pub const EN_DIC_URL: &str =
    "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/en/en_US.dic";
pub const EN_LICENSE_URL: &str =
    "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/en/README_en_US.txt";
pub const FREQ_ID_URL: &str =
    "https://raw.githubusercontent.com/rspeer/wordfreq/master/wordfreq/data/small_id.msgpack.gz";
pub const FREQ_EN_URL: &str =
    "https://raw.githubusercontent.com/rspeer/wordfreq/master/wordfreq/data/small_en.msgpack.gz";
pub const FREQ_NOTICE_URL: &str =
    "https://raw.githubusercontent.com/rspeer/wordfreq/master/NOTICE.md";
const FREQ_NOTICE_FALLBACK: &str = "Data frekuensi kata dari wordfreq oleh Robyn Speer.\n\
Data dilisensikan CC BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/).\n\
Sumber: https://github.com/rspeer/wordfreq (lihat NOTICE.md di sana untuk\n\
atribusi lengkap, termasuk Google Books Ngrams dan sumber CC lainnya).\n";

struct DictSpec {
    file: &'static str,
    url: &'static str,
    license_file: &'static str,
    license_url: &'static str,
    license_notice: &'static str,
}

const SPECS: &[DictSpec] = &[
    DictSpec {
        file: "id_ID.dic",
        url: ID_DIC_URL,
        license_file: "id_ID-LICENSE.txt",
        license_url: ID_LICENSE_URL,
        license_notice: "Kamus Bahasa Indonesia hunspell-id, lisensi LGPL-3.0.\nSumber: https://github.com/shuLhan/hunspell-id\nTeks lisensi lengkap seharusnya ada di berkas ini hasil unduhan;\nbila unduhan lisensi gagal, lihat https://www.gnu.org/licenses/lgpl-3.0.txt\n",
    },
    DictSpec {
        file: "en_US.dic",
        url: EN_DIC_URL,
        license_file: "en_US-README.txt",
        license_url: EN_LICENSE_URL,
        license_notice: "Kamus Bahasa Inggris en_US dari LibreOffice dictionaries,\nberasal dari SCOWL (Copyright Kevin Atkinson, lisensi permisif).\nSumber: https://github.com/LibreOffice/dictionaries\nPemberitahuan hak cipta lengkap ada di README_en_US.txt di sumber tersebut.\n",
    },
];

fn dict_path(file: &str) -> Option<PathBuf> {
    dictionaries_dir().map(|d| d.join(file))
}

fn http_agent() -> ureq::Agent {
    // Penyedia TLS ring harus terpasang sebelum ureq membuat koneksi
    // (pola yang sama dengan FerraTune; aws-lc gagal cross-compile).
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(30)))
        .build()
        .into()
}

fn http_get(url: &str) -> Result<String, String> {
    let agent = http_agent();
    let mut resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("unduhan gagal: {e}"))?;
    resp.body_mut()
        .read_to_string()
        .map_err(|e| format!("membaca unduhan gagal: {e}"))
}

fn http_get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let agent = http_agent();
    let mut resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("unduhan gagal: {e}"))?;
    resp.body_mut()
        .read_to_vec()
        .map_err(|e| format!("membaca unduhan gagal: {e}"))
}

/// Dekompresi gzip data frekuensi lalu parse msgpack wordfreq.
fn parse_freq_gz(bytes: &[u8]) -> Option<std::collections::HashMap<String, u16>> {
    use std::io::Read;
    let mut decoder = flate2::read::GzDecoder::new(bytes);
    let mut raw = Vec::new();
    decoder.read_to_end(&mut raw).ok()?;
    parse_wordfreq_msgpack(&raw)
}

const FREQ_FILES: &[(&str, &str)] = &[
    ("freq_id.msgpack.gz", FREQ_ID_URL),
    ("freq_en.msgpack.gz", FREQ_EN_URL),
];

/// Muat data frekuensi dari disk ke engine. Mengembalikan jumlah kata
/// frekuensi (0 bila tidak tersedia/rusak).
fn load_freq_from_disk(shared: &Arc<Shared>) -> usize {
    let mut merged: std::collections::HashMap<String, u16> = std::collections::HashMap::new();
    for (file, _) in FREQ_FILES {
        let Some(path) = dict_path(file) else {
            return 0;
        };
        let Ok(bytes) = std::fs::read(&path) else {
            return 0;
        };
        let Some(map) = parse_freq_gz(&bytes) else {
            shared.log(&format!("Data frekuensi {file} di disk rusak"));
            return 0;
        };
        if map.len() < 1000 {
            shared.log(&format!(
                "Data frekuensi {file} hanya {} kata, dianggap rusak",
                map.len()
            ));
            return 0;
        }
        for (word, bucket) in map {
            let entry = merged.entry(word).or_insert(bucket);
            *entry = (*entry).min(bucket);
        }
    }
    let count = merged.len();
    shared.engine.write().unwrap().set_frequency(merged);
    count
}

fn download_freq(shared: &Arc<Shared>) -> Result<usize, String> {
    let dir = dictionaries_dir().ok_or("folder data aplikasi tidak ditemukan")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("membuat folder kamus gagal: {e}"))?;
    for (file, url) in FREQ_FILES {
        shared.log(&format!("Mengunduh data frekuensi {file}…"));
        let bytes = http_get_bytes(url)?;
        let map = parse_freq_gz(&bytes)
            .filter(|m| m.len() >= 1000)
            .ok_or_else(|| format!("data frekuensi {file} tidak terbaca"))?;
        std::fs::write(dir.join(file), &bytes)
            .map_err(|e| format!("menyimpan {file} gagal: {e}"))?;
        shared.log(&format!(
            "Data frekuensi {file} tersimpan ({} kata)",
            map.len()
        ));
    }
    // Atribusi wordfreq (CC BY-SA) ikut disimpan di samping data.
    let notice = http_get(FREQ_NOTICE_URL).unwrap_or_else(|_| FREQ_NOTICE_FALLBACK.to_string());
    let _ = std::fs::write(dir.join("wordfreq-NOTICE.md"), notice);
    Ok(load_freq_from_disk(shared))
}

/// Muat kamus dari disk bila sudah ada. Mengembalikan true bila kedua
/// kamus terbaca dan masuk akal jumlah katanya. Data frekuensi yang
/// sudah termuat di engine tidak hilang saat kamus diganti.
fn load_from_disk(shared: &Arc<Shared>) -> bool {
    let mut sets = Vec::new();
    for spec in SPECS {
        let Some(path) = dict_path(spec.file) else {
            return false;
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            return false;
        };
        let set = parse_hunspell_dic(&text);
        if set.len() < 1000 {
            shared.log(&format!(
                "Kamus {} di disk hanya {} kata, dianggap rusak",
                spec.file,
                set.len()
            ));
            return false;
        }
        sets.push(set);
    }
    let en = sets.pop().unwrap_or_default();
    let id = sets.pop().unwrap_or_default();
    let (id_count, en_count) = (id.len(), en.len());
    let freq_count = {
        let mut engine = shared.engine.write().unwrap();
        let freq = std::mem::take(&mut engine.freq);
        *engine = Engine::with_dictionaries(id, en);
        let count = freq.len();
        engine.set_frequency(freq);
        count
    };
    *shared.dict_status.lock().unwrap() = DictStatus::Ready {
        id_count,
        en_count,
        freq_count,
    };
    shared.log(&format!(
        "Kamus dimuat dari disk: Indonesia {id_count} kata, Inggris {en_count} kata"
    ));
    true
}

fn download_all(shared: &Arc<Shared>) -> Result<(), String> {
    let dir = dictionaries_dir().ok_or("folder data aplikasi tidak ditemukan")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("membuat folder kamus gagal: {e}"))?;
    for spec in SPECS {
        shared.log(&format!("Mengunduh kamus {}…", spec.file));
        let text = http_get(spec.url)?;
        let set = parse_hunspell_dic(&text);
        if set.len() < 1000 {
            return Err(format!(
                "kamus {} hanya terbaca {} kata, unduhan dianggap gagal",
                spec.file,
                set.len()
            ));
        }
        std::fs::write(dir.join(spec.file), &text)
            .map_err(|e| format!("menyimpan {} gagal: {e}", spec.file))?;
        // Lisensi ikut disimpan di samping kamus. Bila unduhan lisensi
        // gagal, tulis pemberitahuan singkat dengan sumbernya.
        let license_text =
            http_get(spec.license_url).unwrap_or_else(|_| spec.license_notice.to_string());
        let _ = std::fs::write(dir.join(spec.license_file), license_text);
        shared.log(&format!(
            "Kamus {} tersimpan ({} kata) beserta lisensinya",
            spec.file,
            set.len()
        ));
    }
    Ok(())
}

/// Jalankan pemuatan kamus + frekuensi di thread latar: dari disk bila
/// ada, unduh hanya bagian yang belum ada. Aman dipanggil ulang untuk
/// tombol "Coba unduh lagi".
pub fn spawn_load(shared: Arc<Shared>, force_download: bool) {
    if shared.dict_downloading.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(move || {
        // Frekuensi dulu dari disk supaya tidak hilang saat kamus diganti.
        let freq_count = if force_download {
            0
        } else {
            load_freq_from_disk(&shared)
        };
        let dict_ok = if !force_download && load_from_disk(&shared) {
            true
        } else {
            *shared.dict_status.lock().unwrap() = DictStatus::Downloading;
            match download_all(&shared) {
                Ok(()) => load_from_disk(&shared),
                Err(reason) => {
                    *shared.dict_status.lock().unwrap() = DictStatus::Fallback {
                        reason: reason.clone(),
                    };
                    shared.log(&format!(
                        "Kamus lengkap tidak tersedia ({reason}); memakai kata umum bawaan. \
                         Koreksi tetap jalan untuk kata umum, tombol coba lagi ada di tab Status."
                    ));
                    false
                }
            }
        };
        if freq_count == 0 {
            match download_freq(&shared) {
                Ok(count) => {
                    shared.log(&format!(
                        "Data frekuensi dimuat: {count} kata (ranking kandidat aktif)"
                    ));
                }
                Err(reason) => {
                    shared.log(&format!(
                        "Data frekuensi tidak tersedia ({reason}); ranking kandidat \
                         nonaktif, koreksi tetap seperti sebelumnya."
                    ));
                }
            }
        } else {
            shared.log(&format!(
                "Data frekuensi dimuat dari disk: {freq_count} kata"
            ));
        }
        // Segarkan status supaya jumlah frekuensi tampil di UI.
        if dict_ok {
            load_from_disk(&shared);
        }
        shared.dict_downloading.store(false, Ordering::Relaxed);
    });
}
