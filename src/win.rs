//! Bagian khusus Windows: hook ketikan global, worker koreksi,
//! deteksi aplikasi depan + kolom password, tray, close-to-tray.
//!
//! Alur: hook callback hanya menaruh kejadian ke antrean lalu segera
//! kembali (Windows membuang hook yang lambat). Worker thread yang
//! menjalankan mesin buffer + engine dan mengirim penggantian kata.
//! Input suntikan sendiri (LLKHF_INJECTED) tidak pernah diproses ulang.
//! Saat koreksi mati, aplikasi diblokir, atau kolom password aktif,
//! hook tidak menampung ketikan sama sekali.

#![cfg(windows)]

use crate::buffer::{Action, Buffer, CorrectionRecord, Input, ReplacementKind};
use crate::engine::SkipReason;
use crate::smart::{self, Outcome, SmartContext};
use crate::state::{ForegroundInfo, PasswordState, Shared};
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

use windows::core::HSTRING;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, OpenProcess, OpenProcessToken,
    QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation, SetWinEventHook};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyboardLayout, GetKeyboardState, RegisterHotKey, SendInput, ToUnicodeEx,
    HOT_KEY_MODIFIERS, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VIRTUAL_KEY, VK_BACK,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, FindWindowW, GetForegroundWindow, GetMessageW,
    GetWindowThreadProcessId, PostMessageW, SetForegroundWindow, SetWindowsHookExW, ShowWindow,
    TranslateMessage, EVENT_OBJECT_FOCUS, EVENT_SYSTEM_FOREGROUND, KBDLLHOOKSTRUCT, LLKHF_INJECTED,
    MSG, SW_RESTORE, SW_SHOW, WH_KEYBOARD_LL, WH_MOUSE_LL, WINEVENT_OUTOFCONTEXT, WM_CLOSE,
    WM_HOTKEY, WM_KEYDOWN, WM_SYSKEYDOWN,
};

static SHARED: OnceLock<Arc<Shared>> = OnceLock::new();
static QUEUE: OnceLock<Arc<(Mutex<VecDeque<Input>>, Condvar)>> = OnceLock::new();
static FG_TX: OnceLock<Mutex<std::sync::mpsc::Sender<bool>>> = OnceLock::new();
/// Permintaan pemeriksaan ulang kolom password dari worker ke thread
/// foreground (pemilik objek UI Automation), milestone 2.
static RECHECK_TX: OnceLock<
    Mutex<std::sync::mpsc::Sender<std::sync::mpsc::Sender<PasswordState>>>,
> = OnceLock::new();

fn queue_input(input: Input) {
    if let Some(q) = QUEUE.get() {
        let (lock, cvar) = &**q;
        lock.lock().unwrap().push_back(input);
        cvar.notify_one();
    }
}

fn active(shared: &Shared) -> bool {
    shared.is_enabled() && !shared.blocked.load(Ordering::Relaxed)
}

/// Mulai semua thread Windows. Dipanggil sekali dari UI.
pub fn start(shared: Arc<Shared>) {
    let _ = SHARED.set(shared.clone());
    let queue = Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));
    let _ = QUEUE.set(queue.clone());
    let (fg_tx, fg_rx) = std::sync::mpsc::channel::<bool>();
    let _ = FG_TX.set(Mutex::new(fg_tx));
    let (recheck_tx, recheck_rx) =
        std::sync::mpsc::channel::<std::sync::mpsc::Sender<PasswordState>>();
    let _ = RECHECK_TX.set(Mutex::new(recheck_tx));

    // Worker koreksi.
    {
        let shared = shared.clone();
        let queue = queue.clone();
        std::thread::spawn(move || worker_loop(shared, queue));
    }
    // Deteksi aplikasi depan + password (COM/UI Automation di thread ini).
    {
        let shared = shared.clone();
        std::thread::spawn(move || foreground_loop(shared, fg_rx, recheck_rx));
    }
    // Hook + hotkey + WinEvent, dengan message loop sendiri.
    {
        let shared = shared.clone();
        std::thread::spawn(move || hook_thread(shared));
    }
}

// ---------------------------------------------------------------- worker

fn worker_loop(shared: Arc<Shared>, queue: Arc<(Mutex<VecDeque<Input>>, Condvar)>) {
    let mut buffer = Buffer::new();
    let mut unsaved_learning: u32 = 0;
    loop {
        let input = {
            let (lock, cvar) = &*queue;
            let mut q = lock.lock().unwrap();
            loop {
                if let Some(i) = q.pop_front() {
                    break i;
                }
                q = cvar.wait(q).unwrap();
            }
        };
        match buffer.feed(input) {
            Action::None => {}
            Action::Undo(record) => {
                let backspaces = record.corrected.chars().count() + 1;
                let text = format!("{}{}", record.original, record.delimiter);
                if send_replace(backspaces, &text) {
                    {
                        let mut s = shared.settings.lock().unwrap();
                        // Hanya undo koreksi typo yang masuk pengecualian;
                        // undo singkatan/kapitalisasi tidak.
                        if record.kind == ReplacementKind::Correction {
                            s.add_personal(&record.original);
                        }
                        s.stats.record_undo(&crate::state::local_date());
                        s.save();
                    }
                    shared.log(&format!(
                        "Undo: \"{}\" dikembalikan{}",
                        record.original,
                        if record.kind == ReplacementKind::Correction {
                            ", kata ini tidak dikoreksi lagi"
                        } else {
                            ""
                        }
                    ));
                } else {
                    shared.log("Undo gagal dikirim ke aplikasi depan");
                }
            }
            Action::Evaluate {
                word,
                delimiter,
                sentence_start,
            } => {
                // Bila ketikan berikutnya sudah masuk antrean, kursor
                // mungkin sudah berpindah; lewati daripada merusak teks.
                let pending = {
                    let (lock, _) = &*queue;
                    !lock.lock().unwrap().is_empty()
                };
                if pending {
                    shared.log("Koreksi dilewati: ketikan berikutnya sudah masuk");
                    continue;
                }
                if !active(&shared) {
                    continue;
                }
                let (personal, abbreviations, boosts, cap_on, learning_on) = {
                    let s = shared.settings.lock().unwrap();
                    (
                        s.personal_words.iter().cloned().collect::<HashSet<_>>(),
                        s.abbreviations.clone(),
                        s.correction_boosts
                            .iter()
                            .map(|(k, v)| (k.clone(), *v))
                            .collect(),
                        s.sentence_capitalization,
                        s.learning_enabled,
                    )
                };
                let outcome = {
                    let engine = shared.engine.read().unwrap();
                    smart::process(
                        &engine,
                        &word,
                        &SmartContext {
                            personal: &personal,
                            abbreviations: &abbreviations,
                            boosts: &boosts,
                            sentence_capitalization: cap_on,
                            sentence_start,
                        },
                    )
                };
                match outcome {
                    Outcome::Replace { to, kind, reason } => {
                        // Milestone 2: status password yang belum pasti
                        // diperiksa ulang tepat sebelum koreksi pertama.
                        if shared
                            .password_recheck_needed
                            .swap(false, Ordering::Relaxed)
                            && !password_recheck_ok(&shared)
                        {
                            buffer.feed(Input::Reset);
                            continue;
                        }
                        let backspaces = word.chars().count() + 1;
                        let text = format!("{to}{delimiter}");
                        if send_replace(backspaces, &text) {
                            buffer.note_correction(CorrectionRecord {
                                original: word.clone(),
                                corrected: to.clone(),
                                delimiter,
                                kind,
                            });
                            shared.undo_armed.store(true, Ordering::Relaxed);
                            shared.corrections_count.fetch_add(1, Ordering::Relaxed);
                            *shared.last_correction.lock().unwrap() =
                                Some(format!("{word} -> {to}"));
                            {
                                let mut s = shared.settings.lock().unwrap();
                                let original = (kind == ReplacementKind::Correction)
                                    .then(|| word.to_lowercase());
                                s.stats.record_correction(
                                    &crate::state::local_date(),
                                    original.as_deref(),
                                );
                                if kind == ReplacementKind::Correction {
                                    s.note_correction_boost(&to.to_lowercase());
                                }
                                s.save();
                            }
                            shared.log(&format!("Koreksi: \"{word}\" -> \"{to}\" ({reason})"));
                        } else {
                            shared.log(&format!(
                                "Koreksi \"{word}\" gagal dikirim (aplikasi depan mungkin \
                                 berjalan sebagai administrator atau menolak input)"
                            ));
                        }
                    }
                    Outcome::ValidWord => {
                        // Belajar: kata valid yang sering diketik masuk
                        // kamus pribadi setelah 5 kali.
                        if learning_on {
                            let lower = word.to_lowercase();
                            let promoted = {
                                let mut s = shared.settings.lock().unwrap();
                                let promoted = s.note_valid_word(&lower);
                                unsaved_learning += 1;
                                if promoted || unsaved_learning >= 20 {
                                    s.save();
                                    unsaved_learning = 0;
                                }
                                promoted
                            };
                            if promoted {
                                shared.log(&format!(
                                    "Belajar: \"{lower}\" sering diketik, masuk kamus pribadi"
                                ));
                            }
                        }
                    }
                    Outcome::Skipped(reason) => {
                        // Alasan skip dicatat tanpa katanya (milestone 2),
                        // kecuali yang rutin: kata valid/slang/terlalu
                        // pendek tidak membanjiri log.
                        if !matches!(
                            reason,
                            SkipReason::ValidWord
                                | SkipReason::SlangOrPersonal
                                | SkipReason::TooShort
                        ) {
                            shared.log(&format!("Dilewati: {}", reason.describe()));
                        }
                    }
                }
            }
        }
    }
}

/// Periksa ulang kolom password lewat thread foreground. Mengembalikan
/// false bila ternyata kolom password (koreksi harus ditahan).
fn password_recheck_ok(shared: &Arc<Shared>) -> bool {
    let Some(tx) = RECHECK_TX.get() else {
        return true;
    };
    let (reply_tx, reply_rx) = std::sync::mpsc::channel::<PasswordState>();
    if tx.lock().unwrap().send(reply_tx).is_err() {
        return true;
    }
    match reply_rx.recv_timeout(std::time::Duration::from_millis(600)) {
        Ok(PasswordState::Password) => {
            shared.log(
                "Pemeriksaan ulang: ternyata kolom password, koreksi ditahan \
                 dan ketikan tidak ditampung",
            );
            false
        }
        Ok(PasswordState::NotPassword) => {
            shared.log("Pemeriksaan ulang kolom password: bukan kolom password, koreksi jalan");
            true
        }
        Ok(_) => {
            shared.log(
                "Pemeriksaan ulang kolom password tetap tidak bisa dipastikan; \
                 koreksi tetap jalan (aplikasi kredensial tetap mati default)",
            );
            true
        }
        Err(_) => {
            shared.log("Pemeriksaan ulang kolom password tidak menjawab; koreksi tetap jalan");
            true
        }
    }
}

/// Hapus `backspaces` karakter lalu ketik `text` sebagai input Unicode.
/// Mengembalikan false bila Windows tidak menerima semua kejadian.
fn send_replace(backspaces: usize, text: &str) -> bool {
    let mut inputs: Vec<INPUT> = Vec::new();
    for _ in 0..backspaces {
        inputs.push(key_input(VK_BACK, 0, KEYBD_EVENT_FLAGS(0)));
        inputs.push(key_input(VK_BACK, 0, KEYEVENTF_KEYUP));
    }
    for unit in text.encode_utf16() {
        inputs.push(key_input(VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE));
        inputs.push(key_input(
            VIRTUAL_KEY(0),
            unit,
            KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
        ));
    }
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    sent as usize == inputs.len()
}

fn key_input(vk: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

// ------------------------------------------------------------------ hook

fn hook_thread(shared: Arc<Shared>) {
    unsafe {
        let hinstance = GetModuleHandleW(None)
            .map(|h| windows::Win32::Foundation::HINSTANCE(h.0))
            .ok();
        let kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hinstance, 0);
        let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hinstance, 0);
        match &kb {
            Ok(_) => {
                *shared.hook_status.lock().unwrap() = "Pemantauan ketikan: aktif".into();
                shared.log("Pemantauan ketikan global terpasang");
            }
            Err(e) => {
                *shared.hook_status.lock().unwrap() =
                    format!("Pemantauan ketikan: GAGAL dipasang ({e})");
                shared.log(&format!("Pemantauan ketikan GAGAL dipasang: {e}"));
            }
        }
        if mouse.is_err() {
            shared.log("Pemantauan klik mouse gagal dipasang; reset buffer klik tidak jalan");
        }
        // Hotkey Ctrl+Alt+Y (VK_Y = 0x59).
        let hotkey = RegisterHotKey(
            None,
            1,
            HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0 | MOD_NOREPEAT.0),
            0x59,
        );
        match hotkey {
            Ok(()) => shared.log("Hotkey Ctrl+Alt+Y terdaftar"),
            Err(e) => shared.log(&format!(
                "Hotkey Ctrl+Alt+Y gagal didaftarkan (mungkin dipakai aplikasi lain): {e}"
            )),
        }
        // Perubahan jendela depan + fokus (untuk aturan aplikasi & password).
        let _ = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(winevent_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        let _ = SetWinEventHook(
            EVENT_OBJECT_FOCUS,
            EVENT_OBJECT_FOCUS,
            None,
            Some(winevent_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        // Picu pemeriksaan awal.
        if let Some(tx) = FG_TX.get() {
            let _ = tx.lock().unwrap().send(false);
        }

        let mut msg = MSG::default();
        loop {
            let ret = GetMessageW(&mut msg, None, 0, 0);
            if ret.0 <= 0 {
                break;
            }
            if msg.message == WM_HOTKEY {
                let on = !shared.is_enabled();
                shared.set_enabled(on);
                shared.log(&format!(
                    "Hotkey Ctrl+Alt+Y: koreksi {}",
                    if on { "aktif" } else { "mati" }
                ));
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn winevent_proc(
    _hook: windows::Win32::UI::Accessibility::HWINEVENTHOOK,
    event: u32,
    _hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    // Hanya kirim sinyal; pekerjaan berat di thread foreground.
    if let Some(tx) = FG_TX.get() {
        if let Ok(tx) = tx.try_lock() {
            let _ = tx.send(event == EVENT_OBJECT_FOCUS);
        }
    }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        // WM_LBUTTONDOWN/RBUTTONDOWN/MBUTTONDOWN/XBUTTONDOWN
        if matches!(wparam.0 as u32, 0x0201 | 0x0204 | 0x0207 | 0x020B) {
            if let Some(shared) = SHARED.get() {
                shared.undo_armed.store(false, Ordering::Relaxed);
                if active(shared) {
                    queue_input(Input::Reset);
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let msg = wparam.0 as u32;
    if msg != WM_KEYDOWN && msg != WM_SYSKEYDOWN {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
    if info.flags.contains(LLKHF_INJECTED) {
        // Input suntikan sendiri tidak pernah diproses ulang.
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let Some(shared) = SHARED.get() else {
        return CallNextHookEx(None, code, wparam, lparam);
    };
    let vk = info.vkCode;

    // Backspace pertama tepat setelah koreksi = undo, ditelan di sini
    // supaya aplikasi tidak ikut menghapus pembatas kata.
    if vk == VK_BACK.0 as u32 {
        if shared.undo_armed.swap(false, Ordering::Relaxed) && shared.is_enabled() {
            queue_input(Input::Undo);
            return LRESULT(1);
        }
        if active(shared) {
            queue_input(Input::Backspace);
        }
        return CallNextHookEx(None, code, wparam, lparam);
    }

    // Tombol modifier sendiri: abaikan, jangan batalkan undo.
    if matches!(
        vk,
        0x10 | 0x11
            | 0x12
            | 0x5B
            | 0x5C
            | 0xA0
            | 0xA1
            | 0xA2
            | 0xA3
            | 0xA4
            | 0xA5
            | 0x14
            | 0x90
            | 0x91
    ) {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    // Navigasi / Enter / Tab / Esc / fungsi: kursor bisa berpindah.
    if matches!(
        vk,
        0x0D | 0x09 | 0x1B | 0x21..=0x28 | 0x2D | 0x2E | 0x70..=0x87
    ) {
        shared.undo_armed.store(false, Ordering::Relaxed);
        if active(shared) {
            queue_input(Input::Reset);
        }
        return CallNextHookEx(None, code, wparam, lparam);
    }

    // Shortcut Ctrl/Alt/Win: bukan teks.
    let shortcut = [0x11, 0x12, 0x5B, 0x5C]
        .iter()
        .any(|m| GetAsyncKeyState(*m) & (0x8000u16 as i16) != 0);
    if shortcut {
        shared.undo_armed.store(false, Ordering::Relaxed);
        if active(shared) {
            queue_input(Input::Reset);
        }
        return CallNextHookEx(None, code, wparam, lparam);
    }

    if !active(shared) {
        // Mati/diblokir: ketikan tidak ditampung sama sekali.
        return CallNextHookEx(None, code, wparam, lparam);
    }
    shared.undo_armed.store(false, Ordering::Relaxed);

    match key_to_char(vk, info.scanCode) {
        KeyChar::Char(c) => {
            if c.is_alphanumeric() || c == '\'' || c == '-' {
                queue_input(Input::Char(c));
            } else if matches!(c, ' ' | '.' | ',' | '!' | '?' | ';' | ')' | ']' | '}' | '"') {
                queue_input(Input::Delimiter(c));
            } else if matches!(c, '(' | '[' | '{') {
                queue_input(Input::Reset);
            } else {
                // @ / \ : dan simbol lain: konteks email/URL/path/kode.
                queue_input(Input::Suppress);
            }
        }
        KeyChar::DeadKey => queue_input(Input::Suppress),
        KeyChar::None => queue_input(Input::Reset),
    }
    CallNextHookEx(None, code, wparam, lparam)
}

enum KeyChar {
    Char(char),
    DeadKey,
    None,
}

/// Ubah tombol menjadi karakter mengikuti layout + shift/caps aplikasi
/// depan. Flag 4 = jangan ubah state keyboard (dead key tidak tertelan).
unsafe fn key_to_char(vk: u32, scan: u32) -> KeyChar {
    let mut state = [0u8; 256];
    if GetKeyboardState(&mut state).is_err() {
        return KeyChar::None;
    }
    // GetKeyboardState di thread hook belum tentu mencerminkan modifier
    // fisik; lengkapi dari GetAsyncKeyState.
    let pressed = |m: i32| GetAsyncKeyState(m) & (0x8000u16 as i16) != 0;
    if pressed(0x10) {
        state[0x10] = 0x80;
    }
    if pressed(0xA0) {
        state[0xA0] = 0x80;
    }
    if pressed(0xA1) {
        state[0xA1] = 0x80;
    }
    if GetAsyncKeyState(0x14) & 1 != 0 {
        state[0x14] |= 1; // CapsLock menyala
    }
    let fg = GetForegroundWindow();
    let thread_id = GetWindowThreadProcessId(fg, None);
    let layout = GetKeyboardLayout(thread_id);
    let mut buf = [0u16; 8];
    let n = ToUnicodeEx(vk, scan, &state, &mut buf, 4, Some(layout));
    if n < 0 {
        return KeyChar::DeadKey;
    }
    if n == 0 {
        return KeyChar::None;
    }
    let s = String::from_utf16_lossy(&buf[..n as usize]);
    match s.chars().next() {
        Some(c) if s.chars().count() == 1 => KeyChar::Char(c),
        _ => KeyChar::None,
    }
}

// ------------------------------------------------------------ foreground

fn check_password(automation: &Option<IUIAutomation>) -> PasswordState {
    match automation {
        Some(auto) => unsafe {
            match auto.GetFocusedElement() {
                Ok(el) => match el.CurrentIsPassword() {
                    Ok(b) if b.as_bool() => PasswordState::Password,
                    Ok(_) => PasswordState::NotPassword,
                    Err(_) => PasswordState::Undetermined,
                },
                Err(_) => PasswordState::Undetermined,
            }
        },
        None => PasswordState::Undetermined,
    }
}

fn foreground_loop(
    shared: Arc<Shared>,
    rx: std::sync::mpsc::Receiver<bool>,
    recheck_rx: std::sync::mpsc::Receiver<std::sync::mpsc::Sender<PasswordState>>,
) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let automation: Option<IUIAutomation> =
        unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok() };
    if automation.is_none() {
        shared.log(
            "Pemeriksaan kolom password tidak tersedia; koreksi tetap jalan \
             kecuali aplikasi kredensial yang mati default",
        );
    }
    let self_elevated = process_elevated(None);
    let mut last_exe = String::new();
    let mut last_password = PasswordState::Unknown;
    let mut logged_undetermined: HashSet<String> = HashSet::new();
    let mut logged_elevated: HashSet<String> = HashSet::new();

    loop {
        // Tunggu kejadian fokus, tapi tetap melayani permintaan
        // pemeriksaan ulang dari worker (milestone 2).
        match rx.recv_timeout(std::time::Duration::from_millis(200)) {
            Ok(_) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                while let Ok(reply) = recheck_rx.try_recv() {
                    let state = check_password(&automation);
                    if state == PasswordState::Password {
                        shared.blocked.store(true, Ordering::Relaxed);
                        shared.undo_armed.store(false, Ordering::Relaxed);
                        queue_input(Input::Reset);
                        let mut fg = shared.foreground.lock().unwrap();
                        fg.password = PasswordState::Password;
                        fg.correction_allowed = false;
                        fg.reason = "kolom password".into();
                    }
                    let _ = reply.send(state);
                }
                continue;
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
        // Gabungkan rentetan kejadian fokus menjadi pemeriksaan terakhir.
        while rx.try_recv().is_ok() {}

        let (exe, pid) = foreground_exe();
        let mut allowed = true;
        let mut reason = String::new();
        if pid == unsafe { GetCurrentProcessId() } {
            allowed = false;
            reason = "jendela YukiType sendiri".into();
        } else if !exe.is_empty() && !shared.settings.lock().unwrap().app_enabled(&exe) {
            allowed = false;
            reason = "aturan aplikasi: koreksi mati di aplikasi ini".into();
        } else if !exe.is_empty() && !self_elevated && process_elevated(Some(pid)) {
            allowed = false;
            reason = "aplikasi berjalan sebagai administrator, input koreksi akan ditolak Windows"
                .into();
            if logged_elevated.insert(exe.clone()) {
                shared.log(&format!(
                    "Koreksi ditahan di {exe}: aplikasi berjalan sebagai administrator \
                     sedangkan YukiType tidak"
                ));
            }
        }

        // Kolom password lewat UI Automation, di luar hook callback.
        let password = check_password(&automation);
        if password == PasswordState::Undetermined
            && !exe.is_empty()
            && logged_undetermined.insert(exe.clone())
        {
            shared.log(&format!(
                "Status kolom password di {exe} tidak bisa dipastikan; koreksi tetap jalan \
                 (aplikasi kredensial Windows tetap mati default)"
            ));
        }
        if password == PasswordState::Password && last_exe != exe {
            shared.log("Kolom password terdeteksi: ketikan tidak ditampung, koreksi ditahan");
        }

        let blocked = !allowed || password == PasswordState::Password;
        shared.blocked.store(blocked, Ordering::Relaxed);
        // Status belum pasti di aplikasi yang boleh dikoreksi:
        // worker memeriksa ulang sebelum koreksi pertama (milestone 2).
        if password == PasswordState::Undetermined
            && allowed
            && (exe != last_exe || last_password != PasswordState::Undetermined)
        {
            shared
                .password_recheck_needed
                .store(true, Ordering::Relaxed);
        } else if password != PasswordState::Undetermined {
            shared
                .password_recheck_needed
                .store(false, Ordering::Relaxed);
        }
        last_password = password;
        shared.undo_armed.store(false, Ordering::Relaxed);
        queue_input(Input::Reset);
        if exe != last_exe && !allowed && !exe.is_empty() {
            shared.log(&format!("Koreksi mati di {exe} ({reason})"));
        }
        last_exe = exe.clone();
        *shared.foreground.lock().unwrap() = ForegroundInfo {
            exe,
            correction_allowed: allowed && password != PasswordState::Password,
            reason: if password == PasswordState::Password {
                "kolom password".into()
            } else {
                reason
            },
            password,
        };
    }
}

fn foreground_exe() -> (String, u32) {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid() {
            return (String::new(), 0);
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return (String::new(), 0);
        }
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return (String::new(), pid);
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok {
            return (String::new(), pid);
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        let exe = path.rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
        (exe, pid)
    }
}

/// Apakah proses (None = proses sendiri) berjalan dengan token admin?
/// Bila token tidak bisa dibuka karena proses lain lebih tinggi
/// haknya, dianggap elevated (jujur: koreksi memang akan ditolak).
fn process_elevated(pid: Option<u32>) -> bool {
    unsafe {
        let handle = match pid {
            None => GetCurrentProcess(),
            Some(p) => match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, p) {
                Ok(h) => h,
                Err(_) => return true,
            },
        };
        let mut token = windows::Win32::Foundation::HANDLE::default();
        if OpenProcessToken(handle, TOKEN_QUERY, &mut token).is_err() {
            if pid.is_some() {
                let _ = CloseHandle(handle);
            }
            return pid.is_some();
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut core::ffi::c_void),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(token);
        if pid.is_some() {
            let _ = CloseHandle(handle);
        }
        ok && elevation.TokenIsElevated != 0
    }
}

// ------------------------------------------------- jendela, tray, clipboard

pub static ALLOW_CLOSE: AtomicBool = AtomicBool::new(false);
static ORIGINAL_WNDPROC: AtomicIsize = AtomicIsize::new(0);

pub fn show_main_window() {
    unsafe {
        if let Ok(hwnd) = FindWindowW(None, &HSTRING::from("YukiType")) {
            if !hwnd.is_invalid() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
            }
        }
    }
}

pub fn quit_app(shared: &Shared) {
    shared.settings.lock().unwrap().save();
    shared.quit.store(true, Ordering::Relaxed);
    ALLOW_CLOSE.store(true, Ordering::Relaxed);
    unsafe {
        if let Ok(hwnd) = FindWindowW(None, &HSTRING::from("YukiType")) {
            if !hwnd.is_invalid() {
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                return;
            }
        }
    }
    std::process::exit(0);
}

unsafe extern "system" fn close_to_tray_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, ShowWindow, SW_HIDE, WM_ENDSESSION, WM_QUERYENDSESSION, WNDPROC,
    };
    // Windows mau mematikan sesi (shutdown/logoff) atau installer
    // meminta aplikasi tutup lewat Restart Manager: izinkan tutup
    // sungguhan, jangan sembunyi ke tray dan menahan sesi/installer.
    if msg == WM_QUERYENDSESSION {
        return LRESULT(1);
    }
    if msg == WM_ENDSESSION && wparam.0 != 0 {
        ALLOW_CLOSE.store(true, Ordering::Relaxed);
    }
    if msg == WM_CLOSE && !ALLOW_CLOSE.load(Ordering::Relaxed) {
        let _ = ShowWindow(hwnd, SW_HIDE);
        return LRESULT(0);
    }
    let original = ORIGINAL_WNDPROC.load(Ordering::Relaxed);
    let proc_: WNDPROC = std::mem::transmute(original);
    CallWindowProcW(proc_, hwnd, msg, wparam, lparam)
}

/// Pasang subclass sekali supaya tombol X menyembunyikan ke tray di
/// level native, tidak bergantung loop UI.
pub fn install_close_to_tray() {
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowLongPtrW, GWLP_WNDPROC};
    if ORIGINAL_WNDPROC.load(Ordering::Relaxed) != 0 {
        return;
    }
    unsafe {
        if let Ok(hwnd) = FindWindowW(None, &HSTRING::from("YukiType")) {
            if !hwnd.is_invalid() {
                let prev = SetWindowLongPtrW(
                    hwnd,
                    GWLP_WNDPROC,
                    close_to_tray_wndproc as *const () as isize,
                );
                ORIGINAL_WNDPROC.store(prev, Ordering::Relaxed);
            }
        }
    }
}

/// Salin teks ke clipboard Windows secara native (egui copy_text kurang
/// andal di build ini, pola yang sama dengan FerraTune).
pub fn copy_to_clipboard(text: &str) -> bool {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    const CF_UNICODETEXT: u32 = 13;
    unsafe {
        if OpenClipboard(None).is_err() {
            return false;
        }
        let _ = EmptyClipboard();
        let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
        let bytes = wide.len() * 2;
        let Ok(mem) = GlobalAlloc(GMEM_MOVEABLE, bytes) else {
            let _ = CloseClipboard();
            return false;
        };
        let ptr = GlobalLock(mem) as *mut u16;
        if ptr.is_null() {
            let _ = CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        let _ = GlobalUnlock(mem);
        let ok = SetClipboardData(CF_UNICODETEXT, Some(HANDLE(mem.0))).is_ok();
        let _ = CloseClipboard();
        ok
    }
}

pub struct Tray {
    _icon: tray_icon::TrayIcon,
    status: tray_icon::menu::MenuItem,
    toggle: tray_icon::menu::MenuItem,
    last_synced: std::cell::Cell<Option<bool>>,
}

impl Tray {
    pub fn new(shared: Arc<Shared>, ctx: eframe::egui::Context) -> Option<Self> {
        use tray_icon::menu::{Menu, MenuEvent, MenuItem};
        use tray_icon::{Icon, TrayIconBuilder, TrayIconEvent};

        let img = image::load_from_memory(include_bytes!("../assets/yukitype.png"))
            .ok()?
            .resize(32, 32, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        let (w, h) = (img.width(), img.height());
        let icon = Icon::from_rgba(img.into_raw(), w, h).ok()?;
        let menu = Menu::new();
        let status = MenuItem::new("YukiType: aktif", false, None);
        let show = MenuItem::new("Tampilkan YukiType", true, None);
        let toggle = MenuItem::new("Matikan koreksi", true, None);
        let quit = MenuItem::new("Keluar", true, None);
        let show_id = show.id().clone();
        let toggle_id = toggle.id().clone();
        let quit_id = quit.id().clone();
        menu.append_items(&[&status, &show, &toggle, &quit]).ok()?;

        // Aksi tray dijalankan langsung di handler: saat jendela
        // tersembunyi loop UI bisa berhenti, jadi tidak boleh bergantung
        // padanya. Teks menu disinkronkan UI lewat Tray::sync (MenuItem
        // tidak bisa dibawa ke handler yang wajib Send+Sync).
        let shared_handler = shared.clone();
        let ctx2 = ctx.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            if event.id == show_id {
                show_main_window();
            } else if event.id == toggle_id {
                let on = !shared_handler.is_enabled();
                shared_handler.set_enabled(on);
            } else if event.id == quit_id {
                quit_app(&shared_handler);
            }
            ctx2.request_repaint();
        }));
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if matches!(event, TrayIconEvent::DoubleClick { .. }) {
                show_main_window();
            }
            ctx.request_repaint();
        }));
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("YukiType — auto koreksi Indonesia + Inggris")
            .with_icon(icon)
            .build()
            .ok()?;
        Some(Self {
            _icon: tray,
            status,
            toggle,
            last_synced: std::cell::Cell::new(None),
        })
    }

    /// Sinkronkan teks menu dengan state terbaru (dari UI/hotkey).
    pub fn sync(&self, enabled: bool) {
        if self.last_synced.get() == Some(enabled) {
            return;
        }
        self.last_synced.set(Some(enabled));
        self.status.set_text(if enabled {
            "YukiType: aktif"
        } else {
            "YukiType: mati"
        });
        self.toggle.set_text(if enabled {
            "Matikan koreksi"
        } else {
            "Aktifkan koreksi"
        });
    }
}
