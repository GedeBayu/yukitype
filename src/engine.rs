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
    /// true bila kamus unduhan berhasil dimuat; false = hanya kata umum bawaan.
    pub full_dictionary: bool,
}

impl Engine {
    pub fn fallback() -> Self {
        Self::default()
    }

    pub fn with_dictionaries(id_roots: HashSet<String>, en_roots: HashSet<String>) -> Self {
        let full = !id_roots.is_empty() || !en_roots.is_empty();
        Self {
            id_roots,
            en_roots,
            full_dictionary: full,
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

        let chosen: Option<(String, &'static str)> = if common.len() == 1 {
            Some((common[0].clone(), "kata umum berjarak edit 1"))
        } else if self.is_plausible(&lower) {
            // Bentuk turunan yang masuk akal dan tidak ada kandidat kata
            // umum tunggal: jangan sentuh.
            return Decision::Skipped(SkipReason::ValidWord);
        } else if candidates.len() == 1 {
            Some((candidates[0].clone(), "satu-satunya kandidat valid"))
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
    fn parse_dic_strips_flags_and_count() {
        let set = parse_hunspell_dic("3\nbuat/B0D0\nsoftware/M\nkata\tinfo morfologi\n");
        assert!(set.contains("buat"));
        assert!(set.contains("software"));
        assert!(set.contains("kata"));
        assert_eq!(set.len(), 3);
    }
}
