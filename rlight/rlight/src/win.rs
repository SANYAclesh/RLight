//! Речі, специфічні для Windows: автозапуск, один екземпляр, показ вікна.

pub const TITLE: &str = "RLight";

#[cfg(windows)]
mod imp {
    use super::TITLE;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    use rlight::i18n::Lang;
    use std::sync::{
        atomic::{AtomicIsize, Ordering},
        Mutex, OnceLock,
    };
    use windows_sys::Win32::{
        Foundation::{
            CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, INVALID_HANDLE_VALUE, LPARAM, LRESULT,
            WAIT_OBJECT_0, WPARAM,
        },
        System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
        },
        UI::Shell::{DefSubclassProc, SetWindowSubclass},
        Globalization::GetUserDefaultUILanguage,
        System::Threading::{
            CreateEventW, CreateMutexW, OpenEventW, OpenMutexW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
            INFINITE,
        },
        UI::WindowsAndMessaging::{PostMessageW, WM_APP, WM_ENDSESSION, FindWindowW, SetForegroundWindow, ShowWindow, SW_HIDE, SW_RESTORE, SW_SHOW},
    };
    use winreg::{
        enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE},
        RegKey,
    };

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

    /// Імена всіх запущених програм.
    pub fn processes() -> Vec<String> {
        let mut out = Vec::new();
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snapshot == INVALID_HANDLE_VALUE {
                return out;
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            let mut more = Process32FirstW(snapshot, &mut entry);
            while more != 0 {
                let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
                out.push(String::from_utf16_lossy(&entry.szExeFile[..len]));
                more = Process32NextW(snapshot, &mut entry);
            }
            CloseHandle(snapshot);
        }
        out
    }

    pub fn windows_version() -> String {
        RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
            .and_then(|k| k.get_value::<String, _>("CurrentBuild"))
            .map_or_else(|_| "Windows".into(), |b| format!("Windows, build {b}"))
    }

    pub fn open_url(url: &str) {
        let _ = std::process::Command::new("explorer").arg(url).spawn();
    }

    pub fn notify(title: &str, body: &str) {
        // Без власного AppUserModelID Windows підписує сповіщення як «PowerShell».
        const APP_ID: &str = "LM.RLight";
        if let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(format!(r"Software\Classes\AppUserModelId\{APP_ID}"))
        {
            let _ = key.set_value("DisplayName", &TITLE);
        }
        let _ = notify_rust::Notification::new().app_id(APP_ID).summary(title).body(body).show();
    }

    /// Повертає тіло відповіді GitHub API.
    pub fn fetch(url: &str) -> Option<String> {
        let tls = native_tls::TlsConnector::new().ok()?;
        ureq::AgentBuilder::new()
            .tls_connector(std::sync::Arc::new(tls))
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .get(url)
            .set("User-Agent", "RLight")
            .set("Accept", "application/vnd.github+json")
            .call()
            .ok()?
            .into_string()
            .ok()
    }

    const TOOLTIP_MESSAGE: u32 = WM_APP + 1;
    static WINDOW: AtomicIsize = AtomicIsize::new(0);
    static TOOLTIP: Mutex<String> = Mutex::new(String::new());
    static HOOKS: OnceLock<(Box<dyn Fn() + Send + Sync>, Box<dyn Fn(&str) + Send + Sync>)> = OnceLock::new();

    unsafe extern "system" fn subclass(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
        if let Some((ending, tooltip)) = HOOKS.get() {
            if msg == WM_ENDSESSION && w != 0 {
                ending();
            } else if msg == TOOLTIP_MESSAGE {
                if let Ok(text) = TOOLTIP.lock() {
                    tooltip(&text);
                }
            }
        }
        DefSubclassProc(hwnd, msg, w, l)
    }

    /// `ending` — Windows завершує сеанс; `tooltip` — треба оновити підказку (обидва в головному потоці).
    pub fn watch_window(
        hwnd: isize,
        ending: impl Fn() + Send + Sync + 'static,
        tooltip: impl Fn(&str) + Send + Sync + 'static,
    ) {
        let _ = HOOKS.set((Box::new(ending), Box::new(tooltip)));
        WINDOW.store(hwnd, Ordering::Relaxed);
        unsafe {
            SetWindowSubclass(hwnd as HWND, Some(subclass), 1, 0);
            // Перше сканування могло відбутись ще до цього моменту.
            PostMessageW(hwnd as HWND, TOOLTIP_MESSAGE, 0, 0);
        }
    }

    pub fn set_tooltip(text: String) {
        if let Ok(mut t) = TOOLTIP.lock() {
            if *t == text {
                return;
            }
            *t = text;
        }
        let hwnd = WINDOW.load(Ordering::Relaxed);
        if hwnd != 0 {
            unsafe {
                PostMessageW(hwnd as HWND, TOOLTIP_MESSAGE, 0, 0);
            }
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
    pub fn processes() -> Vec<String> {
        Vec::new()
    }
    pub fn windows_version() -> String {
        "не Windows".into()
    }
    pub fn open_url(_: &str) {}
    pub fn notify(_: &str, _: &str) {}
    pub fn fetch(_: &str) -> Option<String> {
        None
    }
    pub fn watch_window(_: isize, _: impl Fn() + Send + Sync + 'static, _: impl Fn(&str) + Send + Sync + 'static) {}
    pub fn set_tooltip(_: String) {}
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
