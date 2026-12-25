//! Kamus diunduh saat pertama jalan dan disimpan di
//! %APPDATA%\YukiType\dictionaries beserta pemberitahuan lisensinya.
//! Kamus tidak dibundel di repo karena lisensinya berbeda dari kode:
//! - Indonesia: hunspell-id (LGPL-3.0), https://github.com/shuLhan/hunspell-id
//! - Inggris: hunspell en_US dari LibreOffice dictionaries, berasal dari
//!   SCOWL (lisensi permisif Kevin Atkinson), pemberitahuan ada di
//!   README_en_US.txt yang ikut diunduh.
//!
//! URL diverifikasi hidup (HTTP 200) pada 2026-12-26. Bila unduhan gagal,
//! engine memakai kata umum bawaan dan statusnya ditampilkan apa adanya
//! di UI + log, dengan tombol coba lagi.

use crate::engine::{parse_hunspell_dic, Engine};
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

fn http_get(url: &str) -> Result<String, String> {
    // Penyedia TLS ring harus terpasang sebelum ureq membuat koneksi
    // (pola yang sama dengan FerraTune; aws-lc gagal cross-compile).
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(30)))
        .build()
        .into();
    let mut resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("unduhan gagal: {e}"))?;
    resp.body_mut()
        .read_to_string()
        .map_err(|e| format!("membaca unduhan gagal: {e}"))
}

/// Muat kamus dari disk bila sudah ada. Mengembalikan true bila kedua
/// kamus terbaca dan masuk akal jumlah katanya.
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
    *shared.engine.write().unwrap() = Engine::with_dictionaries(id, en);
    *shared.dict_status.lock().unwrap() = DictStatus::Ready { id_count, en_count };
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

/// Jalankan pemuatan kamus di thread latar: dari disk bila ada, kalau
/// tidak unduh. Aman dipanggil ulang untuk tombol "Coba unduh lagi".
pub fn spawn_load(shared: Arc<Shared>, force_download: bool) {
    if shared.dict_downloading.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(move || {
        let result = if !force_download && load_from_disk(&shared) {
            Ok(())
        } else {
            *shared.dict_status.lock().unwrap() = DictStatus::Downloading;
            match download_all(&shared) {
                Ok(()) => {
                    if load_from_disk(&shared) {
                        Ok(())
                    } else {
                        Err("kamus terunduh tetapi gagal dimuat".to_string())
                    }
                }
                Err(e) => Err(e),
            }
        };
        if let Err(reason) = result {
            *shared.dict_status.lock().unwrap() = DictStatus::Fallback {
                reason: reason.clone(),
            };
            shared.log(&format!(
                "Kamus lengkap tidak tersedia ({reason}); memakai kata umum bawaan. \
                 Koreksi tetap jalan untuk kata umum, tombol coba lagi ada di tab Status."
            ));
        }
        shared.dict_downloading.store(false, Ordering::Relaxed);
    });
}
