use crate::i18n::{Lang, Text};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};

pub const LEDS: usize = 11;
pub type Rgb = [u8; 3];

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Mode {
    Static,
    Breathing,
    Spectrum,
    Wave,
    Reactive,
    Starlight,
    Gradient,
    Fire,
    Zones,
    Off,
}

impl Mode {
    pub const ALL: [Mode; 10] = [
        Mode::Static, Mode::Breathing, Mode::Spectrum, Mode::Wave, Mode::Reactive,
        Mode::Starlight, Mode::Gradient, Mode::Fire, Mode::Zones, Mode::Off,
    ];

    pub fn text(self) -> Text {
        match self {
            Mode::Static => Text::Static,
            Mode::Breathing => Text::Breathing,
            Mode::Spectrum => Text::Spectrum,
            Mode::Wave => Text::Wave,
            Mode::Reactive => Text::Reactive,
            Mode::Starlight => Text::Starlight,
            Mode::Gradient => Text::Gradient,
            Mode::Fire => Text::Fire,
            Mode::Zones => Text::Zones,
            Mode::Off => Text::Off,
        }
    }

    /// Програмні ефекти малює сама програма, тому вони живуть, поки вона запущена.
    pub fn is_software(self) -> bool {
        matches!(self, Mode::Gradient | Mode::Fire | Mode::Zones)
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub mode: Mode,
    pub color: Rgb,
    pub color2: Rgb,
    pub speed: u8,
    pub reverse: bool,
    pub brightness: u8,
    pub zones: [Rgb; LEDS],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Static,
            color: [0x44, 0xD6, 0x2C],
            color2: [0x00, 0x66, 0xFF],
            speed: 2,
            reverse: false,
            brightness: 100,
            zones: [[0x44, 0xD6, 0x2C]; LEDS],
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// `None` — ще не обрано (перший запуск).
    pub language: Option<Lang>,
    /// `true` — один набір налаштувань на всі пристрої.
    pub sync: bool,
    pub current: Settings,
    /// Окремі налаштування пристроїв, ключ — PID.
    pub devices: BTreeMap<u16, Settings>,
    pub profiles: BTreeMap<String, Settings>,
    /// Повертати стокову підсвітку при вимкненні ПК.
    pub reset_on_shutdown: bool,
    pub check_updates: bool,
    /// Перше правило, чия програма запущена, перемагає.
    pub games: Vec<GameRule>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GameRule {
    pub exe: String,
    pub profile: String,
}

impl Default for Config {
    fn default() -> Self {
        Self { language: None, sync: true, current: Settings::default(), devices: BTreeMap::new(), profiles: BTreeMap::new(), reset_on_shutdown: false, check_updates: true, games: Vec::new() }
    }
}

impl Config {
    fn path_in(folder: &str) -> Option<PathBuf> {
        std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join(folder).join("config.json"))
    }

    fn path() -> Option<PathBuf> {
        Self::path_in("RLight")
    }

    pub fn settings_for(&self, pid: u16) -> &Settings {
        match self.devices.get(&pid) {
            Some(s) if !self.sync => s,
            _ => &self.current,
        }
    }

    pub fn load() -> Self {
        // Друга адреса — налаштування попередньої версії (Basilisk Light).
        [Self::path(), Self::path_in("BasiliskLight")]
            .into_iter()
            .flatten()
            .find_map(|p| fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::path().ok_or("немає APPDATA")?;
        fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }
}

impl Config {
    /// Профіль гри, яка зараз запущена.
    pub fn game_profile(&self, running: &[String]) -> Option<&Settings> {
        self.games
            .iter()
            .filter(|g| running.iter().any(|p| p.eq_ignore_ascii_case(&g.exe)))
            .find_map(|g| self.profiles.get(&g.profile))
    }
}

pub fn to_hex([r, g, b]: Rgb) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// Приймає `#RRGGBB`, `RRGGBB` або коротке `#RGB`.
pub fn parse_hex(text: &str) -> Option<Rgb> {
    let s = text.trim().trim_start_matches('#');
    if !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let full: String = match s.len() {
        3 => s.chars().flat_map(|c| [c, c]).collect(),
        6 => s.into(),
        _ => return None,
    };
    let n = u32::from_str_radix(&full, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_config_still_loads() {
        let c: Config = serde_json::from_str(r#"{"current":{"mode":"Fire"},"profiles":{}}"#).unwrap();
        assert!(c.sync && c.current.mode == Mode::Fire);
    }

    #[test]
    fn game_profile_matches_running_exe() {
        let mut c = Config::default();
        c.profiles.insert("red".into(), Settings { color: [255, 0, 0], ..Settings::default() });
        c.games.push(GameRule { exe: "Game.exe".into(), profile: "red".into() });
        assert!(c.game_profile(&["explorer.exe".into()]).is_none());
        assert_eq!(c.game_profile(&["game.EXE".into()]).unwrap().color, [255, 0, 0]);
    }

    #[test]
    fn hex_codes() {
        assert_eq!(parse_hex("#44D62C"), Some([0x44, 0xD6, 0x2C]));
        assert_eq!(parse_hex("f00"), Some([255, 0, 0]));
        assert_eq!(parse_hex("#12345"), None);
        assert_eq!(parse_hex("+12345"), None);
        assert_eq!(parse_hex("ґґ"), None);
        assert_eq!(to_hex([255, 0, 16]), "#FF0010");
    }
}
