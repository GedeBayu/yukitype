//! Pipeline keputusan milestone 2 (murni, bisa diuji tanpa Windows):
//! singkatan kustom -> kapitalisasi awal kalimat -> koreksi engine.
//! Worker di win.rs hanya menjalankan hasil keputusan ini.

use crate::buffer::ReplacementKind;
use crate::engine::{Decision, Engine, SkipReason};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Ganti kata yang diketik dengan teks ini (tanpa pembatas).
    Replace {
        to: String,
        kind: ReplacementKind,
        reason: &'static str,
    },
    /// Kata sudah valid; boleh dihitung untuk belajar.
    ValidWord,
    /// Dilewati; alasan dicatat di log tanpa katanya.
    Skipped(SkipReason),
}

pub struct SmartContext<'a> {
    pub personal: &'a HashSet<String>,
    pub abbreviations: &'a BTreeMap<String, String>,
    pub boosts: &'a HashMap<String, u32>,
    pub sentence_capitalization: bool,
    pub sentence_start: bool,
}

fn capitalize_first(s: &str) -> String {
    let mut cs = s.chars();
    match cs.next() {
        Some(first) => first.to_uppercase().collect::<String>() + cs.as_str(),
        None => String::new(),
    }
}

fn is_capitalized(word: &str) -> bool {
    let mut cs = word.chars();
    match cs.next() {
        Some(first) => first.is_uppercase() && cs.all(|c| !c.is_uppercase()),
        None => false,
    }
}

fn is_all_lower(word: &str) -> bool {
    word.chars().all(|c| !c.is_uppercase())
}

/// Putuskan nasib satu kata yang baru selesai diketik.
pub fn process(engine: &Engine, word: &str, ctx: &SmartContext) -> Outcome {
    let lower = word.to_lowercase();

    // 1. Singkatan kustom pengguna (tidak ada singkatan bawaan).
    if let Some(expansion) = ctx.abbreviations.get(&lower) {
        if is_all_lower(word) {
            return Outcome::Replace {
                to: expansion.clone(),
                kind: ReplacementKind::Abbreviation,
                reason: "singkatan kustom",
            };
        }
        if is_capitalized(word) {
            return Outcome::Replace {
                to: capitalize_first(expansion),
                kind: ReplacementKind::Abbreviation,
                reason: "singkatan kustom",
            };
        }
        // Pola kapital lain (ALL-CAPS/CamelCase) tidak disentuh.
        return Outcome::Skipped(SkipReason::CamelCase);
    }

    // 2. Kapitalisasi: "i" -> "I" dan awal kalimat (bila toggle menyala).
    if ctx.sentence_capitalization {
        if word == "i" {
            return Outcome::Replace {
                to: "I".into(),
                kind: ReplacementKind::Capitalization,
                reason: "kata ganti I",
            };
        }
        if ctx.sentence_start
            && is_all_lower(word)
            && word.chars().count() >= 2
            && word.chars().all(|c| c.is_alphabetic())
        {
            // Bila kata ini juga typo yang yakin, koreksi sekalian
            // dengan huruf kapital di awal.
            if let Decision::Corrected { to, .. } =
                engine.decide_with_boosts(word, ctx.personal, ctx.boosts)
            {
                return Outcome::Replace {
                    to: capitalize_first(&to),
                    kind: ReplacementKind::Correction,
                    reason: "koreksi + awal kalimat",
                };
            }
            return Outcome::Replace {
                to: capitalize_first(word),
                kind: ReplacementKind::Capitalization,
                reason: "awal kalimat",
            };
        }
    }

    // 3. Koreksi typo biasa.
    match engine.decide_with_boosts(word, ctx.personal, ctx.boosts) {
        Decision::Corrected { to, reason } => Outcome::Replace {
            to,
            kind: ReplacementKind::Correction,
            reason,
        },
        Decision::Skipped(SkipReason::ValidWord) => Outcome::ValidWord,
        Decision::Skipped(reason) => Outcome::Skipped(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn ctx<'a>(
        personal: &'a HashSet<String>,
        abbr: &'a BTreeMap<String, String>,
        boosts: &'a HashMap<String, u32>,
        cap: bool,
        start: bool,
    ) -> SmartContext<'a> {
        SmartContext {
            personal,
            abbreviations: abbr,
            boosts,
            sentence_capitalization: cap,
            sentence_start: start,
        }
    }

    fn replaced(o: Outcome) -> Option<(String, ReplacementKind)> {
        match o {
            Outcome::Replace { to, kind, .. } => Some((to, kind)),
            _ => None,
        }
    }

    #[test]
    fn abbreviation_expands_multiword_and_capitalized() {
        let e = Engine::fallback();
        let p = HashSet::new();
        let mut abbr = BTreeMap::new();
        abbr.insert("mksh".to_string(), "makasih".to_string());
        abbr.insert("otw".to_string(), "on the way".to_string());
        let boosts = HashMap::new();
        assert_eq!(
            replaced(process(&e, "mksh", &ctx(&p, &abbr, &boosts, false, false))),
            Some(("makasih".into(), ReplacementKind::Abbreviation))
        );
        assert_eq!(
            replaced(process(&e, "otw", &ctx(&p, &abbr, &boosts, false, false))),
            Some(("on the way".into(), ReplacementKind::Abbreviation))
        );
        assert_eq!(
            replaced(process(&e, "Mksh", &ctx(&p, &abbr, &boosts, false, false))),
            Some(("Makasih".into(), ReplacementKind::Abbreviation))
        );
        // Tanpa singkatan terdaftar, slang tidak diubah.
        let empty = BTreeMap::new();
        assert_eq!(
            replaced(process(&e, "mksh", &ctx(&p, &empty, &boosts, false, false))),
            None
        );
    }

    #[test]
    fn abbreviation_validation_reasons() {
        let mut s = Settings::default();
        assert!(s.add_abbreviation("x", "satu").is_err());
        assert!(s.add_abbreviation("mksh", "").is_err());
        assert!(s.add_abbreviation("mksh", "mksh").is_err());
        assert!(s.add_abbreviation("mk sh", "makasih").is_err());
        assert!(s.add_abbreviation("mksh", "makasih").is_ok());
        assert!(s.add_abbreviation("mksh", "terima kasih").is_err());
        assert!(s.add_abbreviation("otw", "on the way").is_ok());
    }

    #[test]
    fn sentence_capitalization_on_off() {
        let e = Engine::fallback();
        let p = HashSet::new();
        let abbr = BTreeMap::new();
        let boosts = HashMap::new();
        // Toggle mati: tidak ada kapitalisasi.
        assert_eq!(
            replaced(process(
                &e,
                "membuat",
                &ctx(&p, &abbr, &boosts, false, true)
            )),
            None
        );
        // Toggle menyala + awal kalimat: kapital.
        assert_eq!(
            replaced(process(&e, "membuat", &ctx(&p, &abbr, &boosts, true, true))),
            Some(("Membuat".into(), ReplacementKind::Capitalization))
        );
        // Toggle menyala tapi bukan awal kalimat: tidak.
        assert_eq!(
            replaced(process(
                &e,
                "membuat",
                &ctx(&p, &abbr, &boosts, true, false)
            )),
            None
        );
        // i -> I hanya bila toggle menyala.
        assert_eq!(
            replaced(process(&e, "i", &ctx(&p, &abbr, &boosts, true, false))),
            Some(("I".into(), ReplacementKind::Capitalization))
        );
        assert_eq!(
            replaced(process(&e, "i", &ctx(&p, &abbr, &boosts, false, false))),
            None
        );
        // Typo di awal kalimat: dikoreksi sekalian kapital.
        assert_eq!(
            replaced(process(&e, "mmebuat", &ctx(&p, &abbr, &boosts, true, true))),
            Some(("Membuat".into(), ReplacementKind::Correction))
        );
    }

    #[test]
    fn valid_word_reported_for_learning() {
        let e = Engine::fallback();
        let p = HashSet::new();
        let abbr = BTreeMap::new();
        let boosts = HashMap::new();
        assert_eq!(
            process(&e, "membuat", &ctx(&p, &abbr, &boosts, false, false)),
            Outcome::ValidWord
        );
    }
}
