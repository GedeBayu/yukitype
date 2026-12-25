//! Engine koreksi konservatif Bahasa Indonesia + Inggris.
//!
//! Prinsip milestone 1: lebih baik tidak mengoreksi daripada salah
//! mengoreksi. Sebuah kata hanya diubah bila ada tepat satu kandidat
//! berjarak edit 1 yang valid, atau tepat satu kandidat dari daftar kata
//! umum bawaan (kata umum mengalahkan kandidat kamus yang langka, karena
//! kamus hunspell berisi banyak kata arkais/nama yang jarang dipakai).
//! Ranking frekuensi penuh adalah milestone 2.
//!
//! Kamus hunspell berisi kata dasar + flag imbuhan, jadi bentuk turunan
//! Indonesia yang valid (membuat, menggunakan, dikerjakan, kecepatan)
//! dikenali lewat pemeriksa morfologi: imbuhan dilepas mengikuti aturan
//! asimilasi nasal (me- + buat = membuat, bukan mebuat), lalu kata
//! dasarnya dicari di kamus. Tanpa ini, kata turunan yang valid bisa
//! "dikoreksi" menjadi kata dasarnya.

use std::collections::HashSet;

/// Kata slang/singkatan yang tidak pernah diubah jadi bahasa formal.
pub const SLANG: &[&str] = &[
    "yg",
    "nggak",
    "ngga",
    "gak",
    "ga",
    "nggak",
    "banget",
    "dong",
    "sih",
    "nih",
    "tuh",
    "aja",
    "udah",
    "makasih",
    "trimakasih",
    "dll",
    "dsb",
    "dst",
    "btw",
    "fyi",
    "asap",
    "mantap",
    "keren",
    "wkwk",
    "wkwkwk",
    "haha",
    "hehe",
    "oke",
    "okay",
    "sip",
    "yuk",
    "gas",
    "bro",
    "sis",
    "kak",
    "dek",
    "bang",
    "mas",
    "mbak",
    "pak",
    "bu",
    "udah",
    "belom",
    "gimana",
    "kenapa",
    "dimana",
    "kemana",
    "kapan",
    "siapa",
    "berapa",
    "begini",
    "begitu",
    "gini",
    "gitu",
    "kayak",
    "kalo",
    "kalau",
    "tapi",
    "karena",
    "soalnya",
    "emang",
    "memang",
    "bener",
    "benar",
    "salah",
    "males",
    "capek",
    "laper",
    "haus",
    "ngantuk",
    "bosen",
    "seneng",
    "sedih",
    "marah",
    "takut",
    "bingung",
    "pusing",
    "sakit",
    "sehat",
    "kuat",
    "lemah",
    "cepat",
    "lambat",
    "pelan",
    "kencang",
];

/// Kata umum Indonesia + Inggris. Berfungsi ganda:
/// 1. kamus cadangan bila unduhan kamus gagal (contoh mmebuat dan
///    sofware tetap terkoreksi),
/// 2. tier "kata umum" yang mengalahkan kandidat langka dari kamus besar.
pub const COMMON: &[&str] = &[
    // Indonesia — kata fungsi & umum
    "yang",
    "dengan",
    "untuk",
    "tidak",
    "adalah",
    "saya",
    "kamu",
    "dia",
    "kami",
    "kita",
    "mereka",
    "ini",
    "itu",
    "dan",
    "atau",
    "juga",
    "sudah",
    "belum",
    "akan",
    "bisa",
    "harus",
    "ingin",
    "perlu",
    "mau",
    "ada",
    "dari",
    "pada",
    "dalam",
    "luar",
    "atas",
    "bawah",
    "antara",
    "tentang",
    "seperti",
    "karena",
    "tetapi",
    "namun",
    "jadi",
    "kalau",
    "jika",
    "maka",
    "agar",
    "supaya",
    "ketika",
    "saat",
    "sebelum",
    "sesudah",
    "setelah",
    "selama",
    "hingga",
    "sampai",
    "sejak",
    "oleh",
    "bagi",
    "kepada",
    "daripada",
    "terhadap",
    "melalui",
    "menurut",
    "berdasarkan",
    "semua",
    "setiap",
    "beberapa",
    "banyak",
    "sedikit",
    "lebih",
    "kurang",
    "sangat",
    "paling",
    "terlalu",
    "cukup",
    "hampir",
    "selalu",
    "sering",
    "kadang",
    "pernah",
    "mungkin",
    "pasti",
    "tentu",
    "sebenarnya",
    "akhirnya",
    "biasanya",
    "misalnya",
    "contohnya",
    "artinya",
    "maksudnya",
    "caranya",
    "hasilnya",
    "masalahnya",
    "bagaimana",
    "mengapa",
    "apakah",
    "siapa",
    "kapan",
    "dimana",
    "berapa",
    "mana",
    "apa",
    "kenapa",
    // Indonesia — kata kerja & turunan umum
    "membuat",
    "menggunakan",
    "melakukan",
    "memberikan",
    "mendapatkan",
    "mengetahui",
    "memiliki",
    "menjadi",
    "bermain",
    "belajar",
    "bekerja",
    "berjalan",
    "berbicara",
    "mendengar",
    "melihat",
    "membaca",
    "menulis",
    "mengirim",
    "menerima",
    "membeli",
    "menjual",
    "membuka",
    "menutup",
    "memulai",
    "mengakhiri",
    "mencoba",
    "berhasil",
    "gagal",
    "menang",
    "kalah",
    "datang",
    "pergi",
    "pulang",
    "kembali",
    "masuk",
    "keluar",
    "naik",
    "turun",
    "duduk",
    "berdiri",
    "tidur",
    "bangun",
    "makan",
    "minum",
    "memasak",
    "mencuci",
    "membersihkan",
    "memperbaiki",
    "membangun",
    "mengembangkan",
    "meningkatkan",
    "mengurangi",
    "menambah",
    "mengubah",
    "mengganti",
    "memilih",
    "memutuskan",
    "menentukan",
    "menjelaskan",
    "menunjukkan",
    "mengatakan",
    "menanyakan",
    "menjawab",
    "meminta",
    "memberi",
    "mengambil",
    "menaruh",
    "meletakkan",
    "menyimpan",
    "menghapus",
    "menyalin",
    "memindahkan",
    "mengunduh",
    "mengunggah",
    "memasang",
    "menjalankan",
    "menghentikan",
    "melanjutkan",
    "menyelesaikan",
    "mempersiapkan",
    "merencanakan",
    "mengatur",
    "mengelola",
    "mengendalikan",
    "memeriksa",
    "menguji",
    "mencari",
    "menemukan",
    "kehilangan",
    "menunggu",
    "mengikuti",
    "menghubungi",
    "mengunjungi",
    "bertemu",
    "berkumpul",
    "berdiskusi",
    "berlatih",
    "berolahraga",
    "beristirahat",
    "berlibur",
    "bekerja",
    "terima",
    "kasih",
    "tolong",
    "maaf",
    "permisi",
    "selamat",
    "pagi",
    "siang",
    "sore",
    "malam",
    "hari",
    "besok",
    "kemarin",
    "sekarang",
    "nanti",
    "waktu",
    "tahun",
    "bulan",
    "minggu",
    "jam",
    "menit",
    "detik",
    "tanggal",
    "jadwal",
    "rencana",
    "tujuan",
    "hasil",
    "masalah",
    "pertanyaan",
    "jawaban",
    "keputusan",
    "pengalaman",
    "pengetahuan",
    "kemampuan",
    "kesempatan",
    "keberhasilan",
    "kegagalan",
    "perubahan",
    "perkembangan",
    "pemerintah",
    "masyarakat",
    "pendidikan",
    "kesehatan",
    "lingkungan",
    "teknologi",
    "informasi",
    "komunikasi",
    "transportasi",
    "ekonomi",
    "politik",
    "budaya",
    "sejarah",
    "bahasa",
    "indonesia",
    "inggris",
    "prioritas",
    "koreksi",
    "otomatis",
    "aplikasi",
    "komputer",
    "program",
    "sistem",
    "data",
    "berkas",
    "folder",
    "jaringan",
    "internet",
    "situs",
    "halaman",
    "tombol",
    "layar",
    "gambar",
    "video",
    "musik",
    "lagu",
    "buku",
    "cerita",
    "film",
    "permainan",
    "pemain",
    "tim",
    "pertandingan",
    "sekolah",
    "universitas",
    "kantor",
    "rumah",
    "kamar",
    "dapur",
    "jalan",
    "kota",
    "desa",
    "negara",
    "dunia",
    "orang",
    "anak",
    "teman",
    "keluarga",
    "ayah",
    "ibu",
    "kakak",
    "adik",
    "guru",
    "murid",
    "dokter",
    "pasien",
    "petani",
    "pedagang",
    "pekerja",
    "karyawan",
    "atasan",
    "bawahan",
    "pelanggan",
    "pengguna",
    "pengunjung",
    "pembaca",
    "penulis",
    "penonton",
    "kecepatan",
    "kualitas",
    "kuantitas",
    "jumlah",
    "harga",
    "biaya",
    "uang",
    "bank",
    "pasar",
    "toko",
    "warung",
    "restoran",
    "hotel",
    "bandara",
    "stasiun",
    "pelabuhan",
    "kendaraan",
    "mobil",
    "motor",
    "sepeda",
    "kereta",
    "pesawat",
    "kapal",
    "bus",
    "truk",
    "makanan",
    "minuman",
    "nasi",
    "roti",
    "kopi",
    "teh",
    "susu",
    "gula",
    "garam",
    "buah",
    "sayur",
    "daging",
    "ikan",
    "ayam",
    "telur",
    "beras",
    "tepung",
    "minyak",
    "air",
    "api",
    "tanah",
    "udara",
    "langit",
    "matahari",
    "bulan",
    "bintang",
    "hujan",
    "angin",
    "awan",
    "gunung",
    "sungai",
    "laut",
    "pantai",
    "hutan",
    "pohon",
    "bunga",
    "daun",
    "hewan",
    "kucing",
    "anjing",
    "burung",
    "kuda",
    "sapi",
    "kambing",
    "bebek",
    "ular",
    "ikan",
    // Inggris — umum
    "the",
    "and",
    "for",
    "with",
    "that",
    "this",
    "from",
    "have",
    "will",
    "would",
    "there",
    "their",
    "what",
    "when",
    "where",
    "which",
    "while",
    "about",
    "because",
    "before",
    "after",
    "should",
    "could",
    "really",
    "something",
    "anything",
    "everything",
    "nothing",
    "someone",
    "everyone",
    "people",
    "example",
    "language",
    "software",
    "hardware",
    "computer",
    "keyboard",
    "mouse",
    "screen",
    "window",
    "windows",
    "program",
    "system",
    "engine",
    "correction",
    "automatic",
    "settings",
    "setting",
    "update",
    "download",
    "upload",
    "install",
    "file",
    "folder",
    "data",
    "memory",
    "processor",
    "graphics",
    "display",
    "battery",
    "charger",
    "laptop",
    "phone",
    "camera",
    "speaker",
    "headphone",
    "monitor",
    "printer",
    "network",
    "security",
    "privacy",
    "account",
    "profile",
    "message",
    "notification",
    "calendar",
    "schedule",
    "meeting",
    "project",
    "deadline",
    "budget",
    "payment",
    "customer",
    "service",
    "support",
    "quality",
    "design",
    "development",
    "testing",
    "release",
    "version",
    "feature",
    "error",
    "warning",
    "success",
    "failed",
    "loading",
    "processing",
    "completed",
    "cancelled",
    "deleted",
    "created",
    "updated",
    "saved",
    "opened",
    "closed",
    "started",
    "stopped",
    "paused",
    "finished",
    "ready",
    "available",
    "unavailable",
    "online",
    "offline",
    "connected",
    "disconnected",
    "please",
    "thank",
    "thanks",
    "sorry",
    "hello",
    "welcome",
    "goodbye",
    "morning",
    "afternoon",
    "evening",
    "night",
    "today",
    "tomorrow",
    "yesterday",
    "always",
    "never",
    "sometimes",
    "often",
    "usually",
    "maybe",
    "probably",
    "certainly",
    "actually",
    "finally",
    "recently",
    "currently",
    "already",
    "still",
    "just",
    "also",
    "only",
    "even",
    "very",
    "much",
    "many",
    "more",
    "most",
    "less",
    "least",
    "better",
    "best",
    "worse",
    "worst",
    "first",
    "second",
    "third",
    "last",
    "next",
    "other",
    "another",
    "same",
    "different",
    "new",
    "old",
    "young",
    "big",
    "small",
    "large",
    "little",
    "long",
    "short",
    "high",
    "low",
    "good",
    "bad",
    "great",
    "important",
    "possible",
    "necessary",
    "available",
    "free",
    "open",
    "close",
    "start",
    "stop",
    "begin",
    "end",
    "work",
    "play",
    "game",
    "games",
    "player",
    "team",
    "match",
    "school",
    "office",
    "home",
    "house",
    "room",
    "city",
    "country",
    "world",
    "time",
    "year",
    "month",
    "week",
    "hour",
    "minute",
    "second",
    "day",
    "night",
    "man",
    "woman",
    "child",
    "friend",
    "family",
    "mother",
    "father",
    "brother",
    "sister",
    "teacher",
    "student",
    "doctor",
    "money",
    "price",
    "market",
    "store",
    "shop",
    "food",
    "water",
    "coffee",
    "tea",
    "book",
    "story",
    "music",
    "song",
    "movie",
    "video",
    "picture",
    "photo",
    "question",
    "answer",
    "problem",
    "result",
    "change",
    "development",
    "government",
    "education",
    "health",
    "environment",
    "technology",
    "information",
    "communication",
    "history",
    "culture",
    "science",
    "mathematics",
    "physics",
    "chemistry",
    "biology",
    "english",
    "indonesian",
    "priority",
    "correct",
    "wrong",
    "right",
    "left",
    "true",
    "false",
    "yes",
    "no",
    "okay",
    "sure",
    "well",
    "make",
    "makes",
    "made",
    "take",
    "takes",
    "took",
    "get",
    "gets",
    "got",
    "give",
    "gives",
    "gave",
    "see",
    "sees",
    "saw",
    "know",
    "knows",
    "knew",
    "think",
    "thinks",
    "thought",
    "want",
    "wants",
    "wanted",
    "need",
    "needs",
    "needed",
    "use",
    "uses",
    "used",
    "using",
    "try",
    "tries",
    "tried",
    "ask",
    "asks",
    "asked",
    "tell",
    "tells",
    "told",
    "call",
    "calls",
    "called",
    "find",
    "finds",
    "found",
    "keep",
    "keeps",
    "kept",
    "let",
    "lets",
    "put",
    "puts",
    "mean",
    "means",
    "meant",
    "become",
    "becomes",
    "became",
    "leave",
    "leaves",
    "left",
    "feel",
    "feels",
    "felt",
    "bring",
    "brings",
    "brought",
    "write",
    "writes",
    "wrote",
    "sit",
    "sits",
    "sat",
    "stand",
    "stands",
    "stood",
    "hear",
    "hears",
    "heard",
    "run",
    "runs",
    "ran",
    "move",
    "moves",
    "moved",
    "live",
    "lives",
    "lived",
    "believe",
    "believes",
    "believed",
    "hold",
    "holds",
    "held",
    "happen",
    "happens",
    "happened",
    "provide",
    "provides",
    "provided",
    "include",
    "includes",
    "included",
    "continue",
    "continues",
    "continued",
    "learn",
    "learns",
    "learned",
    "change",
    "changes",
    "changed",
    "lead",
    "leads",
    "led",
    "understand",
    "understands",
    "understood",
    "watch",
    "watches",
    "watched",
    "follow",
    "follows",
    "followed",
    "create",
    "creates",
    "created",
    "speak",
    "speaks",
    "spoke",
    "allow",
    "allows",
    "allowed",
    "add",
    "adds",
    "added",
    "spend",
    "spends",
    "spent",
    "grow",
    "grows",
    "grew",
    "open",
    "opens",
    "opened",
    "walk",
    "walks",
    "walked",
    "win",
    "wins",
    "won",
    "offer",
    "offers",
    "offered",
    "remember",
    "remembers",
    "remembered",
    "love",
    "loves",
    "loved",
    "consider",
    "considers",
    "considered",
    "appear",
    "appears",
    "appeared",
    "buy",
    "buys",
    "bought",
    "wait",
    "waits",
    "waited",
    "serve",
    "serves",
    "served",
    "send",
    "sends",
    "sent",
    "build",
    "builds",
    "built",
    "stay",
    "stays",
    "stayed",
    "fall",
    "falls",
    "fell",
    "cut",
    "cuts",
    "reach",
    "reaches",
    "reached",
    "kill",
    "kills",
    "killed",
    "remain",
    "remains",
    "remained",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Corrected { to: String, reason: &'static str },
    Skipped(SkipReason),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    TooShort,
    TooLong,
    NotPlainLetters,
    AllCaps,
    CamelCase,
    ValidWord,
    SlangOrPersonal,
    Ambiguous(usize),
    NoCandidate,
}

impl SkipReason {
    pub fn describe(&self) -> String {
        match self {
            SkipReason::TooShort => "kata terlalu pendek".into(),
            SkipReason::TooLong => "kata terlalu panjang".into(),
            SkipReason::NotPlainLetters => "mengandung angka/simbol".into(),
            SkipReason::AllCaps => "huruf kapital semua".into(),
            SkipReason::CamelCase => "pola CamelCase".into(),
            SkipReason::ValidWord => "kata sudah valid".into(),
            SkipReason::SlangOrPersonal => "slang/kamus pribadi".into(),
            SkipReason::Ambiguous(n) => format!("{n} kandidat, ambigu"),
            SkipReason::NoCandidate => "tidak ada kandidat yakin".into(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Engine {
    pub id_roots: HashSet<String>,
    pub en_roots: HashSet<String>,
    /// Frekuensi kata wordfreq (milestone 2): kata -> bucket 0..=600,
    /// makin kecil makin umum dipakai. Kosong bila unduhan frekuensi
    /// belum tersedia; engine kembali ke perilaku milestone 1.
    pub freq: std::collections::HashMap<String, u16>,
    /// true bila kamus unduhan berhasil dimuat; false = hanya kata umum bawaan.
    pub full_dictionary: bool,
}

/// Selisih bucket minimum agar satu kandidat dianggap dominan
/// (50 bucket = 0,5 skala Zipf ≈ 3,2x lebih sering dipakai).
pub const DOMINANCE_MARGIN: i32 = 50;
/// Skor kandidat tanpa data frekuensi dan bukan kata umum.
const UNKNOWN_SCORE: i32 = 601;
/// Skor kata umum bawaan tanpa data frekuensi.
const COMMON_SCORE: i32 = 320;

impl Engine {
    pub fn fallback() -> Self {
        Self::default()
    }

    pub fn with_dictionaries(id_roots: HashSet<String>, en_roots: HashSet<String>) -> Self {
        let full = !id_roots.is_empty() || !en_roots.is_empty();
        Self {
            id_roots,
            en_roots,
            freq: std::collections::HashMap::new(),
            full_dictionary: full,
        }
    }

    pub fn set_frequency(&mut self, freq: std::collections::HashMap<String, u16>) {
        self.freq = freq;
    }

    /// Skor ranking kandidat: bucket frekuensi (kecil = umum), kata
    /// umum bawaan dapat skor menengah, prioritas belajar mengurangi
    /// skor. None bila tidak ada data sama sekali.
    fn candidate_score(&self, cand: &str, boosts: &std::collections::HashMap<String, u32>) -> i32 {
        let base = match self.freq.get(cand) {
            Some(bucket) => *bucket as i32,
            None if Self::is_common(cand) => COMMON_SCORE,
            None => UNKNOWN_SCORE,
        };
        let boost = boosts.get(cand).copied().unwrap_or(0).min(20) as i32 * 5;
        base - boost
    }

    /// Pilih kandidat dominan dari daftar: skor terbaik harus dikenal
    /// (bukan UNKNOWN) dan unggul >= DOMINANCE_MARGIN dari pesaing.
    fn dominant<'a>(
        &self,
        candidates: &[&'a String],
        boosts: &std::collections::HashMap<String, u32>,
    ) -> Option<&'a String> {
        let mut scored: Vec<(i32, &String)> = candidates
            .iter()
            .map(|c| (self.candidate_score(c, boosts), *c))
            .collect();
        scored.sort_by_key(|(s, _)| *s);
        let (best_score, best) = scored.first()?;
        if *best_score >= UNKNOWN_SCORE {
            return None;
        }
        match scored.get(1) {
            None => Some(best),
            Some((second, _)) if second - best_score >= DOMINANCE_MARGIN => Some(best),
            _ => None,
        }
    }

    fn is_common(word: &str) -> bool {
        COMMON.contains(&word)
    }

    fn is_slang(word: &str) -> bool {
        SLANG.contains(&word)
    }

    /// Kata persis ada di kamus/kata umum/slang (huruf kecil).
    fn is_exact(&self, lower: &str) -> bool {
        Self::is_common(lower)
            || Self::is_slang(lower)
            || self.id_roots.contains(lower)
            || self.en_roots.contains(lower)
    }

    /// Bentuk turunan yang kanonis menurut morfologi ID/EN.
    fn is_canonical(&self, lower: &str) -> bool {
        self.is_exact(lower) || self.id_canonical(lower, 0) || self.en_canonical(lower)
    }

    /// Bentuk turunan yang masuk akal (kanonis + awalan percakapan nge-/ng-).
    /// Kata yang masuk akal tidak pernah dikoreksi, kecuali ada tepat satu
    /// kandidat kata umum berjarak edit 1 (mis. mengunakan -> menggunakan,
    /// yang secara morfologi bisa terbaca meng- + kuna + -kan padahal
    /// maksudnya hampir pasti menggunakan).
    fn is_plausible(&self, lower: &str) -> bool {
        if self.is_canonical(lower) {
            return true;
        }
        for pre in ["nge", "ng"] {
            if let Some(rest) = lower.strip_prefix(pre) {
                if rest.len() >= 3 && self.is_canonical(rest) {
                    return true;
                }
            }
        }
        false
    }

    fn id_canonical(&self, w: &str, depth: u8) -> bool {
        if self.id_roots.contains(w) || Self::is_common(w) {
            return true;
        }
        if depth >= 3 || w.len() < 4 {
            return false;
        }
        // Partikel/klitik di akhir: -nya, -lah, -kah, -pun, -ku, -mu.
        for suf in ["nya", "lah", "kah", "pun", "ku", "mu"] {
            if let Some(base) = w.strip_suffix(suf) {
                if base.len() >= 3 && self.id_canonical(base, depth + 1) {
                    return true;
                }
            }
        }
        // Akhiran -kan, -i, -an. -i tidak ditempel ke dasar berakhiran i
        // (koreksii bukan bentuk valid dari koreksi).
        for suf in ["kan", "an", "i"] {
            if let Some(base) = w.strip_suffix(suf) {
                if base.len() < 3 {
                    continue;
                }
                if suf == "i" && base.ends_with('i') {
                    continue;
                }
                if self.id_canonical(base, depth + 1) {
                    return true;
                }
            }
        }
        // Awalan dengan asimilasi nasal. Setiap awalan hanya menerima
        // bunyi awal dasar yang memang menghasilkan bentuk itu, supaya
        // mebuat tidak dianggap valid (yang benar membuat).
        type NasalRule = (&'static str, fn(&str) -> Vec<String>);
        let nasal: &[NasalRule] = &[
            ("meng", |r| {
                if r.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    vec![r.to_string(), format!("k{r}")]
                } else if r.starts_with(['g', 'h']) {
                    vec![r.to_string()]
                } else {
                    vec![]
                }
            }),
            ("meny", |r| {
                if r.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    vec![format!("s{r}")]
                } else {
                    vec![]
                }
            }),
            ("men", |r| {
                if r.starts_with(['d', 'j', 'c', 'z']) {
                    vec![r.to_string()]
                } else if r.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    vec![format!("t{r}")]
                } else {
                    vec![]
                }
            }),
            ("mem", |r| {
                if r.starts_with(['b', 'f', 'v']) {
                    vec![r.to_string()]
                } else if r.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    vec![format!("p{r}")]
                } else {
                    vec![]
                }
            }),
            ("me", |r| {
                if r.starts_with(['l', 'r', 'm', 'n', 'w', 'y']) {
                    vec![r.to_string()]
                } else {
                    vec![]
                }
            }),
            ("peng", |r| {
                if r.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    vec![r.to_string(), format!("k{r}")]
                } else if r.starts_with(['g', 'h']) {
                    vec![r.to_string()]
                } else {
                    vec![]
                }
            }),
            ("peny", |r| {
                if r.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    vec![format!("s{r}")]
                } else {
                    vec![]
                }
            }),
            ("pen", |r| {
                if r.starts_with(['d', 'j', 'c', 'z']) {
                    vec![r.to_string()]
                } else if r.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    vec![format!("t{r}")]
                } else {
                    vec![]
                }
            }),
            ("pem", |r| {
                if r.starts_with(['b', 'f', 'v']) {
                    vec![r.to_string()]
                } else if r.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    vec![format!("p{r}")]
                } else {
                    vec![]
                }
            }),
            ("pe", |r| {
                if r.starts_with(['l', 'r', 'm', 'n', 'w', 'y']) {
                    vec![r.to_string()]
                } else {
                    vec![]
                }
            }),
        ];
        for (pre, rule) in nasal {
            if let Some(rest) = w.strip_prefix(pre) {
                if rest.len() < 3 {
                    continue;
                }
                for cand in rule(rest) {
                    if self.id_canonical(&cand, depth + 1) {
                        return true;
                    }
                }
            }
        }
        // Awalan sederhana.
        for pre in ["ber", "bel", "ter", "per", "pel", "di", "ke", "se"] {
            if let Some(rest) = w.strip_prefix(pre) {
                if rest.len() >= 3 && self.id_canonical(rest, depth + 1) {
                    return true;
                }
            }
        }
        // be- hanya sebelum k (bekerja).
        if let Some(rest) = w.strip_prefix("be") {
            if rest.starts_with('k') && rest.len() >= 3 && self.id_canonical(rest, depth + 1) {
                return true;
            }
        }
        false
    }

    fn en_canonical(&self, w: &str) -> bool {
        if self.en_roots.contains(w) || Self::is_common(w) {
            return true;
        }
        // Akhiran infleksi umum.
        for suf in [
            "'s", "ness", "ments", "ment", "ity", "ies", "ied", "ier", "iest", "ily", "ing", "ers",
            "est", "ed", "es", "er", "ly", "s",
        ] {
            if let Some(base) = w.strip_suffix(suf) {
                if base.len() < 3 {
                    continue;
                }
                let mut cands = vec![base.to_string(), format!("{base}e")];
                if matches!(suf, "ies" | "ied" | "ier" | "iest" | "ily") {
                    cands.push(format!("{base}y"));
                }
                let bytes = base.as_bytes();
                if bytes.len() >= 2 && bytes[bytes.len() - 1] == bytes[bytes.len() - 2] {
                    cands.push(base[..base.len() - 1].to_string());
                }
                if cands
                    .iter()
                    .any(|c| self.en_roots.contains(c) || Self::is_common(c))
                {
                    return true;
                }
            }
        }
        for pre in [
            "un", "re", "dis", "pre", "over", "under", "out", "sub", "anti", "non", "im", "in",
        ] {
            if let Some(rest) = w.strip_prefix(pre) {
                if rest.len() >= 4 && (self.en_roots.contains(rest) || Self::is_common(rest)) {
                    return true;
                }
            }
        }
        false
    }

    /// Semua varian berjarak edit 1 (hapus, tukar, ganti, sisip a-z).
    fn edits1(word: &str) -> HashSet<String> {
        let chars: Vec<char> = word.chars().collect();
        let n = chars.len();
        let mut out = HashSet::new();
        let build = |v: &[char]| -> String { v.iter().collect() };
        for i in 0..n {
            let mut v = chars.clone();
            v.remove(i);
            out.insert(build(&v));
        }
        for i in 0..n.saturating_sub(1) {
            let mut v = chars.clone();
            v.swap(i, i + 1);
            out.insert(build(&v));
        }
        for i in 0..n {
            for c in 'a'..='z' {
                if c == chars[i] {
                    continue;
                }
                let mut v = chars.clone();
                v[i] = c;
                out.insert(build(&v));
            }
        }
        for i in 0..=n {
            for c in 'a'..='z' {
                let mut v = chars.clone();
                v.insert(i, c);
                out.insert(build(&v));
            }
        }
        out.remove(word);
        out
    }

    /// Putuskan koreksi untuk satu kata yang baru selesai diketik.
    /// `personal` adalah kamus pribadi + pengecualian pengguna (huruf kecil).
    pub fn decide(&self, word: &str, personal: &HashSet<String>) -> Decision {
        self.decide_with_boosts(word, personal, &std::collections::HashMap::new())
    }

    /// Seperti decide, dengan prioritas belajar per kata tujuan.
    pub fn decide_with_boosts(
        &self,
        word: &str,
        personal: &HashSet<String>,
        boosts: &std::collections::HashMap<String, u32>,
    ) -> Decision {
        let chars: Vec<char> = word.chars().collect();
        if chars.len() < 4 {
            return Decision::Skipped(SkipReason::TooShort);
        }
        if chars.len() > 32 {
            return Decision::Skipped(SkipReason::TooLong);
        }
        if !chars.iter().all(|c| c.is_alphabetic()) {
            return Decision::Skipped(SkipReason::NotPlainLetters);
        }
        let upper: Vec<bool> = chars.iter().map(|c| c.is_uppercase()).collect();
        if upper.iter().all(|u| *u) {
            return Decision::Skipped(SkipReason::AllCaps);
        }
        let capitalized = upper[0] && upper[1..].iter().all(|u| !*u);
        let all_lower = upper.iter().all(|u| !*u);
        if !capitalized && !all_lower {
            return Decision::Skipped(SkipReason::CamelCase);
        }
        let lower = word.to_lowercase();
        if Self::is_slang(&lower) || personal.contains(&lower) {
            return Decision::Skipped(SkipReason::SlangOrPersonal);
        }
        if self.is_exact(&lower) {
            return Decision::Skipped(SkipReason::ValidWord);
        }

        let mut candidates: Vec<String> = Self::edits1(&lower)
            .into_iter()
            .filter(|v| v.len() >= 3 && self.is_canonical(v))
            .collect();
        candidates.sort();
        candidates.dedup();
        let common: Vec<&String> = candidates.iter().filter(|c| Self::is_common(c)).collect();
        let all_refs: Vec<&String> = candidates.iter().collect();

        let chosen: Option<(String, &'static str)> = if common.len() == 1 {
            Some((common[0].clone(), "kata umum berjarak edit 1"))
        } else if self.is_plausible(&lower) {
            // Bentuk turunan yang masuk akal: hanya kandidat kata umum
            // yang dominan secara frekuensi yang boleh mengalahkannya.
            match self.dominant(&common, boosts) {
                Some(c) => Some((c.clone(), "kata umum dominan (frekuensi)")),
                None => return Decision::Skipped(SkipReason::ValidWord),
            }
        } else if candidates.len() == 1 {
            Some((candidates[0].clone(), "satu-satunya kandidat valid"))
        } else if let Some(c) = self.dominant(&all_refs, boosts) {
            // Milestone 2: typo ambigu dikoreksi bila satu kandidat
            // jauh lebih umum dipakai daripada pesaingnya.
            Some((c.clone(), "kandidat dominan (frekuensi)"))
        } else if chars.len() >= 8 {
            // Kata panjang tanpa kandidat jarak 1 yang yakin: coba
            // jarak edit 2 dari kosakata frekuensi + kata umum.
            match self.distance2_candidate(&lower, boosts) {
                Some(c) => Some((c, "kandidat dominan jarak edit 2")),
                None if candidates.is_empty() => return Decision::Skipped(SkipReason::NoCandidate),
                None => return Decision::Skipped(SkipReason::Ambiguous(candidates.len())),
            }
        } else if candidates.is_empty() {
            return Decision::Skipped(SkipReason::NoCandidate);
        } else {
            return Decision::Skipped(SkipReason::Ambiguous(candidates.len()));
        };

        let (mut to, reason) = chosen.expect("chosen set above");
        if capitalized {
            let mut cs = to.chars();
            if let Some(first) = cs.next() {
                to = first.to_uppercase().collect::<String>() + cs.as_str();
            }
        }
        Decision::Corrected { to, reason }
    }
}

impl Engine {
    /// Kandidat jarak edit 2 untuk kata panjang, dicari dari kosakata
    /// frekuensi + kata umum (terbatas, hanya saat jarak 1 gagal).
    /// Wajib dominan secara frekuensi dan bentuknya kanonis.
    fn distance2_candidate(
        &self,
        lower: &str,
        boosts: &std::collections::HashMap<String, u32>,
    ) -> Option<String> {
        if self.freq.is_empty() {
            return None;
        }
        let mut found: Vec<String> = Vec::new();
        for cand in self.freq.keys() {
            if cand.len().abs_diff(lower.len()) > 2 || cand == lower {
                continue;
            }
            if !cand.chars().all(|c| c.is_ascii_lowercase()) {
                continue;
            }
            if levenshtein_at_most(lower, cand, 2) == Some(2) && self.is_canonical(cand) {
                found.push(cand.clone());
            }
        }
        for cand in COMMON {
            if cand.len().abs_diff(lower.len()) <= 2
                && levenshtein_at_most(lower, cand, 2) == Some(2)
                && !found.iter().any(|f| f == cand)
            {
                found.push(cand.to_string());
            }
        }
        let refs: Vec<&String> = found.iter().collect();
        self.dominant(&refs, boosts).cloned()
    }
}

/// Jarak Levenshtein dengan batas atas; None bila melebihi batas.
/// Transposisi dua huruf bersebelahan dihitung 1 (Damerau sederhana
/// lewat pemeriksaan khusus untuk jarak 2 hasil dua transposisi tidak
/// ditangani; cukup untuk kandidat dominan).
pub fn levenshtein_at_most(a: &str, b: &str, max: usize) -> Option<usize> {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len().abs_diff(b.len()) > max {
        return None;
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        let mut row_min = cur[0];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
            row_min = row_min.min(cur[j]);
        }
        if row_min > max {
            return None;
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    let d = prev[b.len()];
    (d <= max).then_some(d)
}

/// Parse data frekuensi wordfreq format "cB" (msgpack, sudah
/// didekompresi gzip oleh pemanggil): array 601 elemen, elemen 0
/// metadata, elemen i (1..=600) daftar kata di bucket i (makin kecil
/// makin umum). Mengembalikan kata -> bucket.
pub fn parse_wordfreq_msgpack(bytes: &[u8]) -> Option<std::collections::HashMap<String, u16>> {
    let mut pos = 0usize;
    let top = msgpack_array_len(bytes, &mut pos)?;
    if top < 2 {
        return None;
    }
    // Lewati metadata (map format/version).
    msgpack_skip(bytes, &mut pos)?;
    let mut out = std::collections::HashMap::new();
    for bucket in 1..top {
        let n = msgpack_array_len(bytes, &mut pos)?;
        for _ in 0..n {
            let word = msgpack_string(bytes, &mut pos)?;
            if word.len() >= 2 && word.chars().all(|c| c.is_ascii_lowercase()) {
                out.entry(word).or_insert(bucket as u16);
            }
        }
    }
    Some(out)
}

fn msgpack_array_len(bytes: &[u8], pos: &mut usize) -> Option<usize> {
    let b = *bytes.get(*pos)?;
    *pos += 1;
    match b {
        0x90..=0x9f => Some((b & 0x0f) as usize),
        0xdc => {
            let n = u16::from_be_bytes([*bytes.get(*pos)?, *bytes.get(*pos + 1)?]);
            *pos += 2;
            Some(n as usize)
        }
        0xdd => {
            let n = u32::from_be_bytes([
                *bytes.get(*pos)?,
                *bytes.get(*pos + 1)?,
                *bytes.get(*pos + 2)?,
                *bytes.get(*pos + 3)?,
            ]);
            *pos += 4;
            Some(n as usize)
        }
        _ => None,
    }
}

fn msgpack_string(bytes: &[u8], pos: &mut usize) -> Option<String> {
    let b = *bytes.get(*pos)?;
    *pos += 1;
    let len = match b {
        0xa0..=0xbf => (b & 0x1f) as usize,
        0xd9 => {
            let n = *bytes.get(*pos)? as usize;
            *pos += 1;
            n
        }
        0xda => {
            let n = u16::from_be_bytes([*bytes.get(*pos)?, *bytes.get(*pos + 1)?]) as usize;
            *pos += 2;
            n
        }
        0xdb => {
            let n = u32::from_be_bytes([
                *bytes.get(*pos)?,
                *bytes.get(*pos + 1)?,
                *bytes.get(*pos + 2)?,
                *bytes.get(*pos + 3)?,
            ]) as usize;
            *pos += 4;
            n
        }
        _ => return None,
    };
    let end = pos.checked_add(len)?;
    let s = std::str::from_utf8(bytes.get(*pos..end)?).ok()?.to_string();
    *pos = end;
    Some(s)
}

/// Lewati satu nilai msgpack (untuk metadata wordfreq).
fn msgpack_skip(bytes: &[u8], pos: &mut usize) -> Option<()> {
    let b = *bytes.get(*pos)?;
    match b {
        0x00..=0x7f | 0xe0..=0xff => {
            *pos += 1;
            Some(())
        }
        0x80..=0x8f => {
            *pos += 1;
            for _ in 0..(b & 0x0f) {
                msgpack_skip(bytes, pos)?;
                msgpack_skip(bytes, pos)?;
            }
            Some(())
        }
        0x90..=0x9f | 0xdc | 0xdd => {
            let n = msgpack_array_len(bytes, pos)?;
            for _ in 0..n {
                msgpack_skip(bytes, pos)?;
            }
            Some(())
        }
        0xa0..=0xbf | 0xd9..=0xdb => {
            msgpack_string(bytes, pos)?;
            Some(())
        }
        0xde => {
            *pos += 1;
            let n = u16::from_be_bytes([*bytes.get(*pos)?, *bytes.get(*pos + 1)?]);
            *pos += 2;
            for _ in 0..n {
                msgpack_skip(bytes, pos)?;
                msgpack_skip(bytes, pos)?;
            }
            Some(())
        }
        0xcc | 0xd0 => {
            *pos += 2;
            Some(())
        }
        0xcd | 0xd1 => {
            *pos += 3;
            Some(())
        }
        0xce | 0xd2 | 0xca => {
            *pos += 5;
            Some(())
        }
        0xcf | 0xd3 | 0xcb => {
            *pos += 9;
            Some(())
        }
        0xc0 | 0xc2 | 0xc3 => {
            *pos += 1;
            Some(())
        }
        _ => None,
    }
}

/// Parse format kamus hunspell .dic: baris pertama jumlah kata (dilewati
/// bila numerik), tiap baris `kata/flag` atau `kata<TAB>info`.
pub fn parse_hunspell_dic(text: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if i == 0 && line.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let word = line
            .split(['/', '\t', ' '])
            .next()
            .unwrap_or("")
            .trim()
            .to_lowercase();
        if word.len() >= 2
            && word
                .chars()
                .all(|c| c.is_alphabetic() || c == '\'' || c == '-')
        {
            out.insert(word);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine_with(id: &[&str], en: &[&str]) -> Engine {
        Engine::with_dictionaries(
            id.iter().map(|s| s.to_string()).collect(),
            en.iter().map(|s| s.to_string()).collect(),
        )
    }

    fn corrected(d: Decision) -> Option<String> {
        match d {
            Decision::Corrected { to, .. } => Some(to),
            Decision::Skipped(_) => None,
        }
    }

    #[test]
    fn fallback_corrects_examples() {
        let e = Engine::fallback();
        let p = HashSet::new();
        assert_eq!(
            corrected(e.decide("mmebuat", &p)).as_deref(),
            Some("membuat")
        );
        assert_eq!(
            corrected(e.decide("sofware", &p)).as_deref(),
            Some("software")
        );
    }

    #[test]
    fn capitalization_follows_typed_pattern() {
        let e = Engine::fallback();
        let p = HashSet::new();
        assert_eq!(
            corrected(e.decide("Mmebuat", &p)).as_deref(),
            Some("Membuat")
        );
        assert_eq!(
            corrected(e.decide("Sofware", &p)).as_deref(),
            Some("Software")
        );
    }

    #[test]
    fn valid_id_and_en_words_untouched() {
        // Kamus dasar saja: bentuk turunan harus dikenali morfologi.
        let e = engine_with(
            &[
                "buat", "guna", "kerja", "cepat", "ajar", "tulis", "sapu", "ambil", "pakai",
                "laku", "rasa", "main", "baik", "buah",
            ],
            &["software", "because", "language", "people"],
        );
        let p = HashSet::new();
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
            "software",
            "because",
            "language",
            "people",
        ] {
            assert_eq!(corrected(e.decide(w, &p)), None, "{w} tidak boleh diubah");
        }
    }

    #[test]
    fn slang_untouched() {
        let e = Engine::fallback();
        let p = HashSet::new();
        for w in ["nggak", "mantap", "banget", "makasih"] {
            assert_eq!(corrected(e.decide(w, &p)), None, "{w}");
        }
    }

    #[test]
    fn ambiguous_no_correction() {
        // "bosa" bisa jadi "bisa" atau "basa" (keduanya kata umum di
        // daftar bawaan? bisa ya, basa tidak) — pakai kamus sintetis
        // tanpa kata umum: "kota" dan "kita" sama-sama kandidat "keta".
        let e = engine_with(&["kota", "kita"], &[]);
        let p = HashSet::new();
        // kota/kita ada di COMMON, jadi tier kata umum punya 2 kandidat.
        assert_eq!(corrected(e.decide("keta", &p)), None);
    }

    #[test]
    fn digits_url_and_caps_skipped() {
        let e = Engine::fallback();
        let p = HashSet::new();
        assert_eq!(corrected(e.decide("abc123", &p)), None);
        assert_eq!(corrected(e.decide("www", &p)), None);
        assert_eq!(corrected(e.decide("MMEBUAT", &p)), None);
        assert_eq!(corrected(e.decide("mmeBuat", &p)), None);
        assert_eq!(corrected(e.decide("don't", &p)), None);
        assert_eq!(corrected(e.decide("auto-koreksi", &p)), None);
    }

    #[test]
    fn personal_word_never_corrected() {
        let e = Engine::fallback();
        let mut p = HashSet::new();
        p.insert("mmebuat".to_string());
        assert_eq!(corrected(e.decide("mmebuat", &p)), None);
    }

    #[test]
    fn common_candidate_beats_obscure() {
        // prioritas (umum) melawan prorita/prorivas (langka di kamus).
        let e = engine_with(&["prioritas", "prorita", "prorivas"], &[]);
        let p = HashSet::new();
        assert_eq!(
            corrected(e.decide("proritas", &p)).as_deref(),
            Some("prioritas")
        );
    }

    #[test]
    fn derived_looking_typo_corrected_to_common() {
        let e = engine_with(&["guna", "kuna"], &[]);
        let p = HashSet::new();
        assert_eq!(
            corrected(e.decide("mengunakan", &p)).as_deref(),
            Some("menggunakan")
        );
    }

    #[test]
    fn frequency_dominant_candidate_wins_ambiguous() {
        // keta: kandidat kita (bucket 226) vs kota (299) — dominan.
        let mut e = engine_with(&["kota", "kita"], &[]);
        e.set_frequency(
            [("kita".to_string(), 226), ("kota".to_string(), 299)]
                .into_iter()
                .collect(),
        );
        let p = HashSet::new();
        assert_eq!(corrected(e.decide("keta", &p)).as_deref(), Some("kita"));
    }

    #[test]
    fn frequency_small_margin_still_ambiguous() {
        let mut e = engine_with(&["kota", "kita"], &[]);
        e.set_frequency(
            [("kita".to_string(), 280), ("kota".to_string(), 299)]
                .into_iter()
                .collect(),
        );
        let p = HashSet::new();
        assert_eq!(corrected(e.decide("keta", &p)), None);
    }

    #[test]
    fn learning_boost_can_tip_ranking() {
        let mut e = engine_with(&["kota", "kita"], &[]);
        e.set_frequency(
            [("kita".to_string(), 280), ("kota".to_string(), 299)]
                .into_iter()
                .collect(),
        );
        let p = HashSet::new();
        let boosts = [("kota".to_string(), 20)].into_iter().collect();
        assert_eq!(
            corrected(e.decide_with_boosts("keta", &p, &boosts)).as_deref(),
            Some("kota")
        );
    }

    #[test]
    fn distance2_long_word_dominant() {
        // "komputerrr" (10) -> komputer jarak 2 (hapus r, r).
        let mut e = engine_with(&["komputer"], &[]);
        e.set_frequency([("komputer".to_string(), 350)].into_iter().collect());
        let p = HashSet::new();
        assert_eq!(
            corrected(e.decide("komputerrr", &p)).as_deref(),
            Some("komputer")
        );
        // Tanpa data frekuensi, jarak 2 tidak dipakai.
        let e2 = engine_with(&["komputer"], &[]);
        assert_eq!(corrected(e2.decide("komputerrr", &p)), None);
    }

    #[test]
    fn parse_wordfreq_buckets() {
        // Array 4: metadata map, bucket1 [yang], bucket2 [], bucket3 [kota, kita]
        let bytes: Vec<u8> = vec![
            0x94, // array 4
            0x81, 0xa6, b'f', b'o', b'r', b'm', b'a', b't', 0xa2, b'c', b'B', // metadata
            0x91, 0xa4, b'y', b'a', b'n', b'g', // bucket 1
            0x90, // bucket 2 kosong
            0x92, 0xa4, b'k', b'o', b't', b'a', 0xa4, b'k', b'i', b't', b'a', // bucket 3
        ];
        let freq = parse_wordfreq_msgpack(&bytes).unwrap();
        assert_eq!(freq.get("yang"), Some(&1));
        assert_eq!(freq.get("kota"), Some(&3));
        assert_eq!(freq.get("kita"), Some(&3));
        assert_eq!(freq.len(), 3);
    }

    #[test]
    fn parse_dic_strips_flags_and_count() {
        let set = parse_hunspell_dic("3\nbuat/B0D0\nsoftware/M\nkata\tinfo morfologi\n");
        assert!(set.contains("buat"));
        assert!(set.contains("software"));
        assert!(set.contains("kata"));
        assert_eq!(set.len(), 3);
    }
}
