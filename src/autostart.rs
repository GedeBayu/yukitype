//! Jalan otomatis saat Windows menyala (milestone 2, dimajukan dari
//! milestone 3 atas permintaan pemilik).
//!
//! Mekanisme: nilai "YukiType" di
//! HKCU\Software\Microsoft\Windows\CurrentVersion\Run yang menunjuk exe
//! saat ini dengan argumen --minimized, jadi start dari Windows langsung
//! ke tray sedangkan buka manual menampilkan jendela. Tanpa admin.
//! Setiap start, nilai disegarkan ke path exe saat ini (tahan exe
//! dipindah/diganti updater); bila toggle mati, nilai dihapus.

use std::path::Path;

/// Argumen penanda start dari autostart: jendela tidak ditampilkan.
pub const MINIMIZED_ARG: &str = "--minimized";

/// Perintah yang disimpan di nilai Run: path exe dikutip + --minimized.
pub fn run_command(exe_path: &Path) -> String {
    format!("\"{}\" {MINIMIZED_ARG}", exe_path.display())
}

/// Apakah proses ini diluncurkan dengan --minimized?
pub fn wants_minimized<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|a| a.as_ref() == MINIMIZED_ARG)
}

/// Terapkan state autostart ke registry. Ok berisi pesan log jujur,
/// Err berisi alasan gagal (pengaturan tetap tersimpan dan dicoba lagi
/// saat start berikutnya).
#[cfg(windows)]
pub fn apply(enabled: bool) -> Result<String, String> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run"
        .encode_utf16()
        .chain([0])
        .collect();
    let value_name: Vec<u16> = "YukiType".encode_utf16().chain([0]).collect();
    let mut key = HKEY::default();
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            None,
            KEY_SET_VALUE,
            &mut key,
        )
    };
    if opened != ERROR_SUCCESS {
        return Err(format!(
            "Autostart: gagal membuka kunci Run registry (kode {})",
            opened.0
        ));
    }
    let result = if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Autostart: path exe tidak terbaca: {e}"))?;
        let command = run_command(&exe);
        let wide: Vec<u16> = command.encode_utf16().chain([0]).collect();
        let bytes: Vec<u8> = wide.iter().flat_map(|u| u.to_le_bytes()).collect();
        let set =
            unsafe { RegSetValueExW(key, PCWSTR(value_name.as_ptr()), None, REG_SZ, Some(&bytes)) };
        if set == ERROR_SUCCESS {
            Ok(format!(
                "Autostart menyala: jalan otomatis saat Windows menyala ({command})"
            ))
        } else {
            Err(format!(
                "Autostart: gagal menulis nilai Run registry (kode {})",
                set.0
            ))
        }
    } else {
        let deleted = unsafe { RegDeleteValueW(key, PCWSTR(value_name.as_ptr())) };
        if deleted == ERROR_SUCCESS {
            Ok("Autostart mati: nilai Run registry dihapus".to_string())
        } else if deleted == ERROR_FILE_NOT_FOUND {
            Ok("Autostart mati: nilai Run registry memang tidak ada".to_string())
        } else {
            Err(format!(
                "Autostart: gagal menghapus nilai Run registry (kode {})",
                deleted.0
            ))
        }
    };
    unsafe {
        let _ = RegCloseKey(key);
    }
    result
}

/// Di luar Windows tidak ada registry; jujur saja.
#[cfg(not(windows))]
pub fn apply(_enabled: bool) -> Result<String, String> {
    Err("Autostart: tidak tersedia di sistem ini".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn run_command_quotes_path_and_minimizes() {
        let cmd = run_command(&PathBuf::from(r"C:\Users\Gede\My Apps\YukiType.exe"));
        assert_eq!(cmd, r#""C:\Users\Gede\My Apps\YukiType.exe" --minimized"#);
    }

    #[test]
    fn minimized_arg_detected() {
        assert!(wants_minimized(["YukiType.exe", "--minimized"]));
        assert!(!wants_minimized(["YukiType.exe"]));
        assert!(!wants_minimized(["YukiType.exe", "--minimizedx"]));
    }
}
