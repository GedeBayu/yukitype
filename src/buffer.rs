//! Mesin keadaan buffer kata: logika murni, bisa diuji tanpa Windows.
//!
//! Huruf menumpuk jadi token. Spasi/tanda baca mengevaluasi token
//! sebelumnya. Klik mouse, pindah jendela, tombol navigasi, dan shortcut
//! me-reset buffer supaya koreksi tidak pernah menimpa teks di posisi
//! kursor yang sudah berpindah. Setelah karakter konteks email/URL/path
//! (@, /, \, :) token berikutnya ditahan (suppressed) sampai spasi,
//! supaya domain email dan path tidak ikut dikoreksi.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    /// Karakter token: huruf, angka, apostrof, tanda hubung.
    Char(char),
    /// Spasi atau tanda baca penutup kata.
    Delimiter(char),
    Backspace,
    /// Reset biasa: klik, pindah jendela/fokus, navigasi, shortcut, Enter, Tab.
    Reset,
    /// Reset + tahan evaluasi sampai spasi berikutnya (@ / \ : konteks).
    Suppress,
    /// Backspace pertama tepat setelah koreksi (sudah ditelan hook).
    Undo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    None,
    Evaluate {
        word: String,
        delimiter: char,
        /// Kata ini tepat setelah ". "/"! "/"? " (awal kalimat).
        sentence_start: bool,
    },
    Undo(CorrectionRecord),
}

/// Jenis penggantian yang diterapkan; undo memperlakukannya berbeda
/// (hanya koreksi typo yang masuk pengecualian kamus pribadi).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplacementKind {
    Correction,
    Abbreviation,
    Capitalization,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectionRecord {
    pub original: String,
    pub corrected: String,
    pub delimiter: char,
    pub kind: ReplacementKind,
}

#[derive(Debug, Default)]
pub struct Buffer {
    token: String,
    suppressed: bool,
    last_correction: Option<CorrectionRecord>,
    /// Pembatas terakhir adalah . ! ? sehingga kata berikutnya awal kalimat.
    sentence_pending: bool,
    /// Baru saja mengetik . ! ? dan menunggu spasi pembuka kalimat.
    sentence_punct: bool,
}

impl Buffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    /// Catat koreksi yang baru diterapkan supaya Backspace berikutnya
    /// menjadi undo.
    pub fn note_correction(&mut self, record: CorrectionRecord) {
        self.last_correction = Some(record);
        self.token.clear();
    }

    pub fn feed(&mut self, input: Input) -> Action {
        match input {
            Input::Undo => match self.last_correction.take() {
                Some(record) => {
                    self.token.clear();
                    self.suppressed = false;
                    self.sentence_pending = false;
                    self.sentence_punct = matches!(record.delimiter, '.' | '!' | '?');
                    Action::Undo(record)
                }
                None => Action::None,
            },
            Input::Reset => {
                self.token.clear();
                self.suppressed = false;
                self.last_correction = None;
                self.sentence_pending = false;
                self.sentence_punct = false;
                Action::None
            }
            Input::Suppress => {
                self.token.clear();
                self.suppressed = true;
                self.last_correction = None;
                self.sentence_pending = false;
                self.sentence_punct = false;
                Action::None
            }
            Input::Backspace => {
                // Backspace biasa (bukan undo): pengguna mengedit token.
                self.last_correction = None;
                self.token.pop();
                Action::None
            }
            Input::Char(c) => {
                self.last_correction = None;
                if !self.suppressed {
                    self.token.push(c);
                    if self.token.chars().count() > 64 {
                        // Token sangat panjang bukan kata; berhenti menumpuk.
                        self.token.clear();
                        self.suppressed = true;
                    }
                }
                Action::None
            }
            Input::Delimiter(d) => {
                self.last_correction = None;
                let sentence_start = self.sentence_pending;
                // Hanya ". " / "! " / "? " (dengan spasi) yang membuka
                // kalimat baru; "file.txt" tidak.
                if matches!(d, '.' | '!' | '?') {
                    self.sentence_punct = true;
                    self.sentence_pending = false;
                } else if d == ' ' && self.token.is_empty() && self.sentence_punct {
                    self.sentence_pending = true;
                    self.sentence_punct = false;
                } else {
                    self.sentence_pending = false;
                    if d != ' ' {
                        self.sentence_punct = false;
                    }
                }
                if self.suppressed {
                    if d == ' ' {
                        self.suppressed = false;
                    }
                    self.token.clear();
                    return Action::None;
                }
                if self.token.is_empty() {
                    return Action::None;
                }
                let word = std::mem::take(&mut self.token);
                Action::Evaluate {
                    word,
                    delimiter: d,
                    sentence_start,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_word(b: &mut Buffer, word: &str) -> Action {
        let mut action = Action::None;
        for c in word.chars() {
            action = b.feed(Input::Char(c));
        }
        action
    }

    #[test]
    fn delimiter_evaluates_word() {
        let mut b = Buffer::new();
        type_word(&mut b, "mmebuat");
        assert_eq!(
            b.feed(Input::Delimiter(' ')),
            Action::Evaluate {
                word: "mmebuat".into(),
                delimiter: ' ',
                sentence_start: false
            }
        );
        assert_eq!(b.token(), "");
    }

    #[test]
    fn punctuation_delimiter_kept() {
        let mut b = Buffer::new();
        type_word(&mut b, "sofware");
        assert_eq!(
            b.feed(Input::Delimiter('.')),
            Action::Evaluate {
                word: "sofware".into(),
                delimiter: '.',
                sentence_start: false
            }
        );
    }

    #[test]
    fn reset_prevents_evaluation() {
        let mut b = Buffer::new();
        type_word(&mut b, "mmebuat");
        b.feed(Input::Reset); // klik mouse / pindah jendela / panah
        assert_eq!(b.feed(Input::Delimiter(' ')), Action::None);
    }

    #[test]
    fn backspace_edits_token() {
        let mut b = Buffer::new();
        type_word(&mut b, "mmebuatt");
        b.feed(Input::Backspace);
        assert_eq!(
            b.feed(Input::Delimiter(' ')),
            Action::Evaluate {
                word: "mmebuat".into(),
                delimiter: ' ',
                sentence_start: false
            }
        );
    }

    #[test]
    fn suppress_after_at_sign_until_space() {
        let mut b = Buffer::new();
        type_word(&mut b, "user");
        b.feed(Input::Suppress); // '@'
        type_word(&mut b, "gmail");
        assert_eq!(b.feed(Input::Delimiter('.')), Action::None);
        type_word(&mut b, "com");
        assert_eq!(b.feed(Input::Delimiter(' ')), Action::None);
        // Setelah spasi, kata berikutnya normal lagi.
        type_word(&mut b, "mmebuat");
        assert!(matches!(
            b.feed(Input::Delimiter(' ')),
            Action::Evaluate { .. }
        ));
    }

    #[test]
    fn undo_only_immediately_after_correction() {
        let mut b = Buffer::new();
        let record = CorrectionRecord {
            original: "mmebuat".into(),
            corrected: "membuat".into(),
            delimiter: ' ',
            kind: ReplacementKind::Correction,
        };
        b.note_correction(record.clone());
        assert_eq!(b.feed(Input::Undo), Action::Undo(record));

        // Ketikan lain membatalkan undo.
        let record2 = CorrectionRecord {
            original: "sofware".into(),
            corrected: "software".into(),
            delimiter: ' ',
            kind: ReplacementKind::Correction,
        };
        b.note_correction(record2);
        b.feed(Input::Char('x'));
        assert_eq!(b.feed(Input::Undo), Action::None);
    }

    #[test]
    fn sentence_start_after_period_space() {
        let mut b = Buffer::new();
        type_word(&mut b, "halo");
        assert!(matches!(
            b.feed(Input::Delimiter('.')),
            Action::Evaluate {
                sentence_start: false,
                ..
            }
        ));
        assert_eq!(b.feed(Input::Delimiter(' ')), Action::None);
        type_word(&mut b, "dunia");
        assert!(matches!(
            b.feed(Input::Delimiter(' ')),
            Action::Evaluate {
                sentence_start: true,
                ..
            }
        ));
        // Tanpa spasi setelah titik bukan awal kalimat (file.txt).
        type_word(&mut b, "file");
        b.feed(Input::Delimiter('.'));
        type_word(&mut b, "txt");
        assert!(matches!(
            b.feed(Input::Delimiter(' ')),
            Action::Evaluate {
                sentence_start: false,
                ..
            }
        ));
    }

    #[test]
    fn empty_delimiter_is_none() {
        let mut b = Buffer::new();
        assert_eq!(b.feed(Input::Delimiter(' ')), Action::None);
        assert_eq!(b.feed(Input::Delimiter(' ')), Action::None);
    }
}
