//! Речі, специфічні для Windows: автозапуск, один екземпляр, показ вікна.

pub const TITLE: &str = "RLight";

#[cfg(windows)]
mod imp {
    use super::TITLE;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    use rlight::i18n::Lang;
    use windows_sys::Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, WAIT_OBJECT_0},
        Globalization::GetUserDefaultUILanguage,
        System::Threading::{
            CreateEventW, CreateMutexW, OpenEventW, OpenMutexW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
            INFINITE,
        },
        UI::WindowsAndMessaging::{FindWindowW, SetForegroundWindow, ShowWindow, SW_HIDE, SW_RESTORE, SW_SHOW},
    };
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const OLD_NAME: &str = "Basilisk Light";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    fn registered(name: &str) -> bool {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(RUN_KEY)
            .and_then(|k| k.get_value::<String, _>(name))
            .is_ok()
    }

    pub fn autostart_enabled() -> bool {
        registered(TITLE)
    }

    pub fn set_autostart(on: bool) -> Result<(), String> {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY).map_err(|e| e.to_string())?;
        if on {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            key.set_value(TITLE, &format!("\"{}\" --tray", exe.display())).map_err(|e| e.to_string())
        } else {
            key.delete_value(TITLE).map_err(|e| e.to_string())
        }
    }

    /// Замінює автозапуск попередньої версії на новий.
    pub fn migrate_autostart() {
        if registered(OLD_NAME) && set_autostart(true).is_ok() {
            if let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY) {
                let _ = key.delete_value(OLD_NAME);
            }
        }
    }

    /// `false`, якщо програма вже запущена (тоді показуємо її вікно).
    pub fn single_instance() -> bool {
        unsafe {
            CreateMutexW(std::ptr::null(), 0, wide("Local\\RLight").as_ptr());
            if GetLastError() != ERROR_ALREADY_EXISTS {
                return true;
            }
            let hwnd = FindWindowW(std::ptr::null(), wide(TITLE).as_ptr());
            if !hwnd.is_null() {
                show(hwnd as isize);
            }
            false
        }
    }

    const QUIT_EVENT: &str = "Local\\RLightQuit";

    /// Викликає `action`, коли інсталятор або `--quit` просить програму закритись.
    pub fn on_quit_request(action: impl FnOnce() + Send + 'static) {
        let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, wide(QUIT_EVENT).as_ptr()) } as isize;
        std::thread::spawn(move || {
            if unsafe { WaitForSingleObject(event as _, INFINITE) } == WAIT_OBJECT_0 {
                action();
            }
        });
    }

    /// Просить запущену копію скинути підсвітку й вийти; чекає до 12 секунд.
    pub fn quit_running() {
        unsafe {
            let event = OpenEventW(EVENT_MODIFY_STATE, 0, wide(QUIT_EVENT).as_ptr());
            if event.is_null() {
                return;
            }
            SetEvent(event);
            CloseHandle(event);
            for _ in 0..120 {
                let mutex = OpenMutexW(SYNCHRONIZE, 0, wide("Local\\RLight").as_ptr());
                if mutex.is_null() {
                    return;
                }
                CloseHandle(mutex);
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
    }

    /// Мова, обрана в інсталяторі, інакше мова інтерфейсу Windows.
    pub fn system_language() -> Lang {
        let id = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(r"Software\LM\RLight")
            .and_then(|k| k.get_value::<String, _>("InstallerLanguage"))
            .ok()
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or_else(|| unsafe { GetUserDefaultUILanguage() });
        match id & 0x3FF {
            0x22 => Lang::Uk,
            0x07 => Lang::De,
            0x0A => Lang::Es,
            0x0C => Lang::Fr,
            0x11 => Lang::Ja,
            0x12 => Lang::Ko,
            0x16 => Lang::Pt,
            0x19 => Lang::Ru,
            0x04 if matches!(id, 0x0404 | 0x0C04 | 0x1404) => Lang::ZhTw,
            0x04 => Lang::ZhCn,
            _ => Lang::En,
        }
    }

    pub fn show(hwnd: isize) {
        unsafe {
            let hwnd = hwnd as HWND;
            ShowWindow(hwnd, SW_SHOW);
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
    }

    pub fn hide(hwnd: isize) {
        unsafe {
            ShowWindow(hwnd as HWND, SW_HIDE);
        }
    }
}

// Заглушки, щоб інтерфейс можна було збирати й переглядати поза Windows.
#[cfg(not(windows))]
mod imp {
    pub fn on_quit_request(_: impl FnOnce() + Send + 'static) {}
    pub fn quit_running() {}
    pub fn system_language() -> rlight::i18n::Lang {
        rlight::i18n::Lang::En
    }
    pub fn autostart_enabled() -> bool {
        false
    }
    pub fn set_autostart(_: bool) -> Result<(), String> {
        Err("лише Windows".into())
    }
    pub fn migrate_autostart() {}
    pub fn single_instance() -> bool {
        true
    }
    pub fn hide(_: isize) {}
}

pub use imp::*;
