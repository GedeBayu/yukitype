//! Baterai uji terhadap kamus hunspell asli (tidak dibundel di repo).
//! Jalankan manual dengan path kamus hasil unduhan:
//!
//!   YUKITYPE_ID_DIC=/path/id_ID.dic YUKITYPE_EN_DIC=/path/en_US.dic \
//!     cargo test --test dictionary_battery -- --ignored --nocapture

use std::collections::HashSet;
use yukitype::engine::{parse_hunspell_dic, Decision, Engine};

fn corrected(d: Decision) -> Option<String> {
    match d {
        Decision::Corrected { to, .. } => Some(to),
        Decision::Skipped(_) => None,
    }
}

#[test]
#[ignore = "butuh kamus hunspell asli lewat env YUKITYPE_ID_DIC/YUKITYPE_EN_DIC"]
fn real_dictionary_battery() {
    let id_path = std::env::var("YUKITYPE_ID_DIC").expect("YUKITYPE_ID_DIC");
    let en_path = std::env::var("YUKITYPE_EN_DIC").expect("YUKITYPE_EN_DIC");
    let id = parse_hunspell_dic(&std::fs::read_to_string(id_path).unwrap());
    let en = parse_hunspell_dic(&std::fs::read_to_string(en_path).unwrap());
    println!(
        "kamus: Indonesia {} kata, Inggris {} kata",
        id.len(),
        en.len()
    );
    assert!(id.len() > 40_000);
    assert!(en.len() > 40_000);
    let e = Engine::with_dictionaries(id, en);
    let p = HashSet::new();

    // Typo yang harus terkoreksi.
    for (typo, want) in [
        ("mmebuat", "membuat"),
        ("Mmebuat", "Membuat"),
        ("sofware", "software"),
        ("proritas", "prioritas"),
        ("mengunakan", "menggunakan"),
        ("komputr", "komputer"),
        ("apliksi", "aplikasi"),
        ("becasue", "because"),
        ("languge", "language"),
        ("keybord", "keyboard"),
        ("windwos", "windows"),
        ("exampel", "example"),
        ("somethng", "something"),
        ("koreksii", "koreksi"),
    ] {
        assert_eq!(
            corrected(e.decide(typo, &p)).as_deref(),
            Some(want),
            "{typo} harus jadi {want}"
        );
    }

    // Kata valid (termasuk turunan Indonesia) tidak boleh diubah.
    for w in [
        "membuat",
        "menggunakan",
        "dikerjakan",
        "kecepatan",
        "pembelajaran",
        "menulis",
        "menyapu",
        "mengambil",
        "memakai",
        "melakukan",
        "merasa",
        "bermain",
        "terbaik",
        "sebuah",
        "belajar",
        "pekerjaan",
        "permainan",
        "pemerintah",
        "masyarakat",
        "pendidikan",
        "kesehatan",
        "lingkungan",
        "teknologi",
        "informasi",
        "komunikasi",
        "bagaimana",
        "mengapa",
        "sebenarnya",
        "akhirnya",
        "biasanya",
        "misalnya",
        "pertanyaannya",
        "jawabannya",
        "keputusannya",
        "pengalamannya",
        "software",
        "because",
        "language",
        "people",
        "something",
        "really",
        "example",
        "keyboard",
        "windows",
        "computer",
        "settings",
        "available",
        "development",
        "government",
        "education",
        "environment",
        "technology",
        "information",
        "mantap",
        "nggak",
        "banget",
        "makasih",
        "yang",
        "dengan",
        "untuk",
        "tidak",
        "adalah",
    ] {
        assert_eq!(corrected(e.decide(w, &p)), None, "{w} tidak boleh diubah");
    }
}
