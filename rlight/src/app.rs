use crate::win;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, StrokeKind};
use rlight::{
    effects,
    engine::{DeviceInfo, Engine, Hooks},
    update,
    i18n::{Lang, Text},
    razer::Kind,
    settings::{parse_hex, to_hex, Config, GameRule, Mode, Rgb, Settings, LEDS},
};
use std::time::Duration;

pub const LOGO: &[u8] = include_bytes!("../assets/logo64.rgba");

const GREEN: Color32 = Color32::from_rgb(0x48, 0xEF, 0x2C);
const BG: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
const PANEL: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1A);
const CARD: Color32 = Color32::from_rgb(0x22, 0x22, 0x22);
const LINE: Color32 = Color32::from_rgb(0x33, 0x33, 0x33);
const MUTED: Color32 = Color32::from_rgb(0x99, 0x99, 0x99);

#[derive(Clone, Default)]
enum UpdateState {
    #[default]
    Idle,
    Checking,
    Latest,
    Failed,
    Available(String),
}

fn check_updates(state: Arc<Mutex<UpdateState>>, ctx: egui::Context) {
    let Some(repo) = update::REPO else { return };
    *state.lock().unwrap() = UpdateState::Checking;
    std::thread::spawn(move || {
        let url = format!("https://api.github.com/repos/{repo}/releases?per_page=20");
        let result = match win::fetch(&url) {
            Some(json) => update::newest(&json, update::CURRENT).map_or(UpdateState::Latest, UpdateState::Available),
            None => UpdateState::Failed,
        };
        *state.lock().unwrap() = result;
        ctx.request_repaint();
    });
}

fn battery_text(battery: (u8, bool)) -> String {
    let (percent, charging) = battery;
    format!("{percent}%{}", if charging { " ⚡" } else { "" })
}

fn tooltip(devices: &[DeviceInfo]) {
    let mut text = win::TITLE.to_owned();
    for d in devices.iter().filter_map(|d| d.battery.map(|b| (d, b))) {
        text.push_str(&format!("\n{}: {}", d.0.name.trim_start_matches("Razer "), battery_text(d.1)));
    }
    // Windows обрізає довгі підказки.
    win::set_tooltip(text.chars().take(127).collect());
}

fn low_battery(config: &Config, name: &str, percent: u8) {
    let lang = config.language.unwrap_or_else(win::system_language);
    win::notify(win::TITLE, &format!("{}: {name} ({percent}%)", lang.tr(Text::LowBattery)));
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Lighting,
    Profiles,
    Settings,
}

struct App {
    config: Config,
    engine: Engine,
    logo: egui::TextureHandle,
    #[cfg(windows)]
    tray: crate::tray::Tray,
    hwnd: isize,
    hide_after: Option<u8>,
    autostart: bool,
    tab: Tab,
    /// Обраний пристрій; `None` — усі разом.
    selected: Option<u16>,
    profile_name: String,
    selected_zone: usize,
    /// Тег новішої версії, якщо знайдено.
    update: Arc<Mutex<UpdateState>>,
    game_exe: String,
    game_profile: String,
    running: Vec<String>,
    notice: String,
    clock: std::time::Instant,
    /// Мова, позначена на екрані першого запуску.
    picked: Lang,
    /// Для чого зараз завантажені шрифти: мова та чи потрібні всі.
    fonts: Option<(Lang, bool)>,
}

fn theme(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = Color32::BLACK;
    v.selection.bg_fill = Color32::from_rgb(0x1F, 0x5C, 0x17);
    v.selection.stroke = Stroke::new(1.0_f32, GREEN);
    v.slider_trailing_fill = true;
    let radius = CornerRadius::same(3);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = radius;
    }
    v.widgets.inactive.weak_bg_fill = CARD;
    v.widgets.inactive.bg_fill = LINE;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, GREEN);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, GREEN);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.slider_width = 220.0;
    });
}

/// Відображає файл у пам'ять замість читання: шрифти великі (десятки МБ), а egui
/// ще й копіює прочитані. Так у RAM потрапляють лише сторінки з потрібними знаками.
fn map_font(path: std::path::PathBuf) -> Option<&'static [u8]> {
    static MAPS: Mutex<BTreeMap<std::path::PathBuf, &'static [u8]>> = Mutex::new(BTreeMap::new());
    let mut maps = MAPS.lock().unwrap();
    if let Some(bytes) = maps.get(&path) {
        return Some(bytes);
    }
    let file = std::fs::File::open(&path).ok()?;
    // SAFETY: системні шрифти не змінюються під час роботи програми.
    let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
    let bytes: &'static [u8] = Box::leak(Box::new(map)); // по одному разу на шрифт
    maps.insert(path, bytes);
    Some(bytes)
}

/// Стандартні шрифти egui не мають ієрогліфів, тому беремо системні з Windows.
/// Усі чотири потрібні лише там, де видно назви мов, інакше тільки свій.
fn load_fonts(ctx: &egui::Context, lang: Lang, all: bool) {
    let mut cjk = [
        (Lang::ZhCn, "msyh.ttc"),
        (Lang::ZhTw, "msjh.ttc"),
        (Lang::Ja, "meiryo.ttc"),
        (Lang::Ko, "malgun.ttf"),
    ];
    cjk.sort_by_key(|(l, _)| *l != lang); // свій шрифт першим: у нього правильні форми знаків
    let dir = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
    let mut fonts = egui::FontDefinitions::default();
    for (l, file) in cjk {
        if !all && l != lang {
            continue;
        }
        let Some(bytes) = map_font(dir.join(file)) else { continue };
        fonts.font_data.insert(file.into(), std::sync::Arc::new(egui::FontData::from_static(bytes)));
        for family in fonts.families.values_mut() {
            family.push(file.into());
        }
    }
    ctx.set_fonts(fonts);
}

fn caption(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(12.0).color(GREEN).strong());
}

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

/// Плитка з двома рядками тексту; обрана — з зеленою рамкою.
fn tile(ui: &mut egui::Ui, size: egui::Vec2, active: bool, title: &str, sub: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let stroke = if active || resp.hovered() { GREEN } else { LINE };
    let p = ui.painter().with_clip_rect(rect);
    p.rect(rect, 3.0, if active { Color32::from_rgb(0x17, 0x2B, 0x14) } else { CARD }, Stroke::new(1.0_f32, stroke), StrokeKind::Inside);
    let color = if active { GREEN } else { Color32::WHITE };
    let font = egui::FontId::proportional(13.0);
    if sub.is_empty() {
        p.text(rect.center(), egui::Align2::CENTER_CENTER, title, font, color);
    } else {
        p.text(rect.left_top() + egui::vec2(10.0, 8.0), egui::Align2::LEFT_TOP, title, font, color);
        p.text(rect.left_bottom() + egui::vec2(10.0, -8.0), egui::Align2::LEFT_BOTTOM, sub, egui::FontId::proportional(11.0), MUTED);
    }
    resp.on_hover_text(title).clicked()
}

/// Вибір кольору мишею або кодом.
fn color_row(ui: &mut egui::Ui, label: &str, color: &mut Rgb) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(label);
        changed |= ui.color_edit_button_srgb(color).changed();
        let id = ui.make_persistent_id(label);
        let editing = ui.memory(|m| m.has_focus(id));
        let mut text = ui
            .data_mut(|d| d.get_temp::<String>(id))
            .filter(|_| editing)
            .unwrap_or_else(|| to_hex(*color));
        if ui.add(egui::TextEdit::singleline(&mut text).id(id).desired_width(80.0)).changed() {
            if let Some(c) = parse_hex(&text) {
                *color = c;
                changed = true;
            }
        }
        ui.data_mut(|d| d.insert_temp(id, text));
        for preset in [[0x48, 0xEF, 0x2C], [255, 0, 0], [0, 90, 255], [180, 0, 255], [255, 120, 0], [255, 255, 255]] {
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
            ui.painter().circle_filled(rect.center(), 8.0, Color32::from_rgb(preset[0], preset[1], preset[2]));
            if resp.clicked() {
                *color = preset;
                changed = true;
            }
        }
    });
    changed
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, start_hidden: bool) -> Self {
        theme(&cc.egui_ctx);
        let config = Config::load();
        let hooks = Hooks { processes: win::processes, scanned: tooltip, low_battery };
        let engine = Engine::start(config.clone(), hooks);
        #[cfg(windows)]
        let hwnd = crate::tray::window_handle(cc);
        #[cfg(not(windows))]
        let hwnd = 0;
        win::migrate_autostart();
        let picked = config.language.unwrap_or_else(win::system_language);
        let (quit_engine, quit_ctx) = (engine.clone(), cc.egui_ctx.clone());
        win::on_quit_request(move || {
            quit_engine.shutdown();
            quit_ctx.request_repaint();
            std::process::exit(0);
        });
        // Значення прапорця читаємо з файлу в момент вимкнення.
        let ending_engine = engine.clone();
        let update_state = Arc::new(Mutex::new(UpdateState::Idle));
        if config.check_updates {
            check_updates(update_state.clone(), cc.egui_ctx.clone());
        }
        let logo = cc.egui_ctx.load_texture(
            "logo",
            egui::ColorImage::from_rgba_unmultiplied([64, 64], LOGO),
            egui::TextureOptions::LINEAR,
        );
        let app = Self {
            #[cfg(windows)]
            tray: crate::tray::build(&cc.egui_ctx, hwnd, engine.clone(), picked),
            // Поки мову не обрано, вікно не ховаємо.
            hide_after: (start_hidden && config.language.is_some()).then_some(2),
            picked,
            fonts: None,
            engine,
            config,
            logo,
            hwnd,
            autostart: win::autostart_enabled(),
            tab: Tab::Lighting,
            selected: None,
            profile_name: String::new(),
            selected_zone: 0,
            update: update_state,
            game_exe: String::new(),
            game_profile: String::new(),
            running: Vec::new(),
            notice: String::new(),
            clock: std::time::Instant::now(),
        };
        // Після створення трею: підписуємось на повідомлення вікна.
        win::watch_window(
            app.hwnd,
            move || {
                if Config::load().reset_on_shutdown {
                    ending_engine.shutdown();
                }
            },
            |text| {
                #[cfg(windows)]
                crate::tray::set_tooltip(text);
                #[cfg(not(windows))]
                let _ = text;
            },
        );
        app
    }

    fn lang(&self) -> Lang {
        self.config.language.unwrap_or(self.picked)
    }

    fn t(&self, text: Text) -> &'static str {
        self.lang().tr(text)
    }

    fn set_language(&mut self, lang: Lang) {
        self.picked = lang;
        self.config.language = Some(lang);
        #[cfg(windows)]
        self.tray.set_language(lang);
        self.notice.clear();
        self.save();
    }

    fn first_run(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(24.0);
            ui.add(egui::Image::new((self.logo.id(), egui::vec2(64.0, 64.0))));
            ui.label(RichText::new("RLIGHT").size(28.0).color(Color32::WHITE).strong());
            ui.label(RichText::new(self.picked.tr(Text::Language)).color(GREEN));
            ui.add_space(8.0);
            for (lang, name) in Lang::ALL {
                if tile(ui, egui::vec2(260.0, 30.0), self.picked == lang, name, "") {
                    self.picked = lang;
                }
            }
            ui.add_space(8.0);
            if tile(ui, egui::vec2(260.0, 38.0), true, self.picked.tr(Text::Continue), "") {
                self.set_language(self.picked);
            }
        });
    }

    /// Налаштування того, що зараз обрано в списку пристроїв.
    fn settings(&self) -> &Settings {
        match self.selected {
            Some(pid) => self.config.devices.get(&pid).unwrap_or(&self.config.current),
            None => &self.config.current,
        }
    }

    fn store(&mut self, s: Settings) {
        match self.selected {
            Some(pid) => {
                self.config.devices.insert(pid, s);
            }
            None => self.config.current = s,
        }
        self.engine.apply(self.config.clone());
        self.save();
    }

    fn save(&mut self) {
        if let Err(e) = self.config.save() {
            self.notice = format!("{}: {e}", self.t(Text::SaveFailed));
        }
    }

    /// `None` — спільна підсвітка; інакше кожен пристрій світиться по-своєму.
    fn select(&mut self, target: Option<u16>, devices: &[DeviceInfo]) {
        self.selected = target;
        self.selected_zone = 0;
        let sync = target.is_none();
        if self.config.sync != sync {
            if !sync {
                // Щоб інші пристрої не змінились, копіюємо їм спільні налаштування.
                for d in devices {
                    self.config.devices.insert(d.pid, self.config.current.clone());
                }
            }
            self.config.sync = sync;
            self.engine.apply(self.config.clone());
            self.save();
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(egui::Image::new((self.logo.id(), egui::vec2(28.0, 28.0))));
            ui.label(RichText::new("RLIGHT").size(20.0).color(Color32::WHITE).strong());
            ui.add_space(24.0);
            for (tab, name) in [(Tab::Lighting, Text::Lighting), (Tab::Profiles, Text::Profiles), (Tab::Settings, Text::Settings)] {
                let text = RichText::new(self.t(name)).size(13.0).strong().color(if self.tab == tab { GREEN } else { MUTED });
                if ui.add(egui::Label::new(text).sense(egui::Sense::click())).clicked() {
                    self.tab = tab;
                }
                ui.add_space(12.0);
            }
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, devices: &[DeviceInfo]) {
        let lang = self.lang();
        caption(ui, lang.tr(Text::Devices));
        let size = egui::vec2(ui.available_width(), 46.0);
        let count = format!("{}: {}", lang.tr(Text::Connected), devices.len());
        if tile(ui, size, self.selected.is_none(), lang.tr(Text::AllTogether), &count) {
            self.select(None, devices);
        }
        for d in devices {
            let kind = match d.model.map(|m| m.kind) {
                Some(Kind::Keyboard) => Text::Keyboard,
                Some(Kind::Mouse) => Text::Mouse,
                Some(Kind::Headset) => Text::Headset,
                Some(Kind::Accessory) => Text::Accessory,
                Some(Kind::Other) | None => Text::Unknown,
            };
            let kind = lang.tr(kind);
            let sub = if d.supported() { kind.to_owned() } else { format!("{kind} · {}", lang.tr(Text::NoControl)) };
            let name = d.name.trim_start_matches("Razer ");
            let sub = match d.battery {
                Some(b) => format!("{sub} · {}", battery_text(b)),
                None => sub,
            };
            if tile(ui, size, self.selected == Some(d.pid), name, &sub) && d.supported() {
                self.select(Some(d.pid), devices);
            }
        }
        let found = self.update.lock().unwrap().clone();
        if let UpdateState::Available(tag) = found {
            if tile(ui, size, true, lang.tr(Text::UpdateAvailable), &tag) {
                if let Some(repo) = update::REPO {
                    win::open_url(&format!("https://github.com/{repo}/releases"));
                }
            }
        }
        if devices.is_empty() {
            ui.label(RichText::new(lang.tr(Text::NoDevices)).color(MUTED));
        }
    }

    /// Смужка попереднього перегляду; у режимі «Зони» — вибір зони.
    fn preview(&mut self, ui: &mut egui::Ui) {
        let s = self.settings().clone();
        let zone_word = self.t(Text::Zone);
        let colors = effects::frame(&s, self.clock.elapsed().as_secs_f32(), 1, LEDS as u8);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let width = (ui.available_width() - 4.0 * (LEDS as f32 - 1.0)) / LEDS as f32;
            for (i, [r, g, b]) in colors.into_iter().enumerate() {
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 34.0), egui::Sense::click());
                ui.painter().rect_filled(rect, 3.0, Color32::from_rgb(r, g, b));
                if s.mode == Mode::Zones && i == self.selected_zone {
                    ui.painter().rect_stroke(rect, 3.0, Stroke::new(2.0_f32, Color32::WHITE), StrokeKind::Inside);
                }
                if resp.on_hover_text(format!("{zone_word} {}", i + 1)).clicked() {
                    self.selected_zone = i;
                }
            }
        });
    }

    fn lighting(&mut self, ui: &mut egui::Ui, devices: &[DeviceInfo]) {
        let current = self.selected.and_then(|p| devices.iter().find(|d| d.pid == p));
        let lang = self.lang();
        let title = current.map_or(lang.tr(Text::AllDevices), |d| d.name.as_str());
        ui.label(RichText::new(title).size(22.0).color(Color32::WHITE));
        if let Some(d) = current {
            ui.label(RichText::new(d.status.map_or("", |t| lang.tr(t))).color(MUTED));
        }
        self.preview(ui);

        let mut s = self.settings().clone();
        let zone = self.selected_zone;
        let mut changed = false;
        card(ui, |ui| {
            caption(ui, lang.tr(Text::Effect));
            ui.horizontal_wrapped(|ui| {
                for mode in Mode::ALL {
                    if tile(ui, egui::vec2(130.0, 34.0), s.mode == mode, lang.tr(mode.text()), "") && s.mode != mode {
                        s.mode = mode;
                        changed = true;
                    }
                }
            });
        });
        card(ui, |ui| {
            use Mode::*;
            caption(ui, lang.tr(Text::Parameters));
            if matches!(s.mode, Static | Breathing | Reactive | Starlight | Gradient) {
                changed |= color_row(ui, lang.tr(Text::Color), &mut s.color);
            }
            if s.mode == Gradient {
                changed |= color_row(ui, lang.tr(Text::Color2), &mut s.color2);
            }
            if s.mode == Zones {
                changed |= color_row(ui, &format!("{} {}", lang.tr(Text::Zone), zone + 1), &mut s.zones[zone]);
                if ui.button(lang.tr(Text::ColorAllZones)).clicked() {
                    s.zones = [s.zones[zone]; LEDS];
                    changed = true;
                }
            }
            if matches!(s.mode, Wave | Reactive | Starlight | Gradient | Fire) {
                changed |= ui.add(egui::Slider::new(&mut s.speed, 1..=3).text(lang.tr(Text::Speed))).changed();
            }
            if matches!(s.mode, Wave | Gradient) {
                changed |= ui.checkbox(&mut s.reverse, lang.tr(Text::Reverse)).changed();
            }
            let slider = ui.add(egui::Slider::new(&mut s.brightness, 0..=100).text(lang.tr(Text::Brightness)));
            changed |= slider.changed();
        });
        if changed {
            self.store(s);
        }
    }

    fn profiles(&mut self, ui: &mut egui::Ui) {
        let mut load = None;
        let mut delete = None;
        let mut save = false;
        let lang = self.lang();
        card(ui, |ui| {
            caption(ui, lang.tr(Text::Profiles));
            ui.label(RichText::new(lang.tr(Text::ProfilesHint)).color(MUTED));
            for (name, s) in &self.config.profiles {
                ui.horizontal(|ui| {
                    if tile(ui, egui::vec2(240.0, 32.0), false, name, "") {
                        load = Some(s.clone());
                    }
                    if ui.button("✖").clicked() {
                        delete = Some(name.clone());
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.profile_name).hint_text(lang.tr(Text::Name)).desired_width(240.0));
                save = ui.button(lang.tr(Text::SaveProfile)).clicked() && !self.profile_name.trim().is_empty();
            });
        });
        if save {
            let name = self.profile_name.trim().to_owned();
            self.config.profiles.insert(name, self.settings().clone());
            self.profile_name.clear();
            self.engine.apply(self.config.clone());
            self.save();
        }
        if let Some(name) = delete {
            self.config.profiles.remove(&name);
            self.config.games.retain(|g| g.profile != name);
            self.engine.apply(self.config.clone());
            self.save();
        }
        if let Some(s) = load {
            self.store(s);
        }
        self.games(ui);
    }

    fn games(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang();
        let mut remove = None;
        let mut add = false;
        card(ui, |ui| {
            caption(ui, lang.tr(Text::Games));
            ui.label(RichText::new(lang.tr(Text::GamesHint)).color(MUTED));
            for (i, g) in self.config.games.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{}  —  {}", g.exe, g.profile));
                    if ui.button("✖").clicked() {
                        remove = Some(i);
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.game_exe).hint_text("game.exe").desired_width(160.0));
                let combo = egui::ComboBox::from_id_salt("running").selected_text(lang.tr(Text::Running)).show_ui(ui, |ui| {
                    for exe in &self.running {
                        if ui.selectable_label(false, exe).clicked() {
                            self.game_exe = exe.clone();
                        }
                    }
                });
                if combo.response.clicked() {
                    self.running = win::processes();
                    self.running.sort_by_key(|s| s.to_lowercase());
                    self.running.dedup();
                }
                egui::ComboBox::from_id_salt("profile")
                    .selected_text(if self.game_profile.is_empty() { lang.tr(Text::Profiles) } else { &self.game_profile })
                    .show_ui(ui, |ui| {
                        for name in self.config.profiles.keys() {
                            ui.selectable_value(&mut self.game_profile, name.clone(), name);
                        }
                    });
                let ready = !self.game_exe.trim().is_empty() && self.config.profiles.contains_key(&self.game_profile);
                add = ui.add_enabled(ready, egui::Button::new(lang.tr(Text::Add))).clicked();
            });
        });
        if add {
            let exe = self.game_exe.trim().to_owned();
            self.config.games.retain(|g| !g.exe.eq_ignore_ascii_case(&exe));
            self.config.games.push(GameRule { exe, profile: self.game_profile.clone() });
            self.game_exe.clear();
        }
        if let Some(i) = remove {
            self.config.games.remove(i);
        }
        if add || remove.is_some() {
            self.engine.apply(self.config.clone());
            self.save();
        }
    }

    /// Текст для повідомлення про помилку. Серійних номерів тут немає.
    fn report(&self) -> String {
        let mut out = format!("RLight {}\n{}\n", update::CURRENT, win::windows_version());
        let api = hidapi::HidApi::new().ok();
        for d in self.engine.devices() {
            let proto = d.model.map(|m| format!("{:?}", m.proto)).unwrap_or_else(|| "?".into());
            let status = d.status.map_or("-", |t| Lang::En.tr(t));
            out.push_str(&format!("\n{} [1532:{:04X}] proto={proto} status={status}\n", d.name, d.pid));
            for i in api.iter().flat_map(|a| a.device_list()) {
                if i.vendor_id() == rlight::razer::VID && i.product_id() == d.pid {
                    out.push_str(&format!(
                        "  interface={} usage={:04X}:{:04X}\n",
                        i.interface_number(),
                        i.usage_page(),
                        i.usage()
                    ));
                }
            }
        }
        out
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang();
        let mut new_lang = lang;
        card(ui, |ui| {
            caption(ui, lang.tr(Text::Language));
            ui.horizontal_wrapped(|ui| {
                for (l, name) in Lang::ALL {
                    if tile(ui, egui::vec2(150.0, 30.0), l == lang, name, "") {
                        new_lang = l;
                    }
                }
            });
        });
        if new_lang != lang {
            self.set_language(new_lang);
        }
        let mut save = false;
        card(ui, |ui| {
            caption(ui, lang.tr(Text::System));
            if ui.checkbox(&mut self.autostart, lang.tr(Text::Autostart)).changed() {
                if let Err(e) = win::set_autostart(self.autostart) {
                    self.notice = format!("{}: {e}", lang.tr(Text::AutostartError));
                    self.autostart = win::autostart_enabled();
                }
            }
            ui.label(RichText::new(lang.tr(Text::CloseHint)).color(MUTED));
            if ui.checkbox(&mut self.config.reset_on_shutdown, lang.tr(Text::ResetOnShutdown)).changed() {
                save = true;
            }
        });
        card(ui, |ui| {
            caption(ui, lang.tr(Text::Updates));
            if update::REPO.is_none() {
                ui.label(RichText::new(lang.tr(Text::NoRepo)).color(MUTED));
            } else {
                save |= ui.checkbox(&mut self.config.check_updates, lang.tr(Text::CheckOnStart)).changed();
                let state = self.update.lock().unwrap().clone();
                ui.horizontal(|ui| {
                    if ui.button(lang.tr(Text::CheckNow)).clicked() {
                        check_updates(self.update.clone(), ui.ctx().clone());
                    }
                    ui.label(match state {
                        UpdateState::Idle => String::new(),
                        UpdateState::Checking => "…".into(),
                        UpdateState::Latest => lang.tr(Text::Latest).into(),
                        UpdateState::Failed => lang.tr(Text::Failed).into(),
                        UpdateState::Available(tag) => format!("{}: {tag}", lang.tr(Text::UpdateAvailable)),
                    });
                });
            }
        });
        card(ui, |ui| {
            caption(ui, lang.tr(Text::Report));
            ui.horizontal(|ui| {
                if ui.button(lang.tr(Text::CopyReport)).clicked() {
                    ui.ctx().copy_text(self.report());
                    self.notice = lang.tr(Text::Copied).into();
                }
                if let Some(repo) = update::REPO {
                    if ui.button("GitHub Issues").clicked() {
                        win::open_url(&format!("https://github.com/{repo}/issues/new"));
                    }
                }
            });
            ui.label(RichText::new(concat!("RLight ", env!("CARGO_PKG_VERSION"), " · LM")).color(MUTED));
        });
        if save {
            self.save();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        // Хрестик ховає вікно в трей, а не закриває програму.
        if cfg!(windows) && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            win::hide(self.hwnd);
        }
        if let Some(n) = self.hide_after {
            if n == 0 {
                win::hide(self.hwnd);
                self.hide_after = None;
            } else {
                self.hide_after = Some(n - 1);
                ctx.request_repaint();
            }
        }

        let wanted = (self.lang(), self.config.language.is_none() || self.tab == Tab::Settings);
        if self.fonts != Some(wanted) {
            load_fonts(ctx, wanted.0, wanted.1);
            self.fonts = Some(wanted);
            ctx.request_repaint();
            return; // нові шрифти діють із наступного кадру
        }

        if self.config.language.is_none() {
            let frame = egui::Frame::new().fill(BG).inner_margin(16);
            egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.first_run(ui));
            });
            ctx.request_repaint_after(Duration::from_millis(50));
            return;
        }

        let devices = self.engine.devices();
        // Обраний пристрій від'єднали — повертаємось до спільного режиму.
        if self.selected.is_some_and(|p| !devices.iter().any(|d| d.pid == p)) {
            self.selected = None;
        }

        let bar = egui::Frame::new().fill(Color32::BLACK).inner_margin(10);
        egui::TopBottomPanel::top("top").frame(bar).show(ctx, |ui| self.top_bar(ui));
        let side = egui::Frame::new().fill(PANEL).inner_margin(10);
        egui::SidePanel::left("devices").exact_width(220.0).resizable(false).frame(side).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.sidebar(ui, &devices));
        });
        let main = egui::Frame::new().fill(BG).inner_margin(16);
        egui::CentralPanel::default().frame(main).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.tab {
                    Tab::Lighting => self.lighting(ui, &devices),
                    Tab::Profiles => self.profiles(ui),
                    Tab::Settings => self.settings_tab(ui),
                }
                ui.label(&self.notice);
            });
        });
        ctx.request_repaint_after(Duration::from_millis(50));
    }
}

pub fn run() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--quit") {
        win::quit_running();
        return Ok(());
    }
    if !win::single_instance() {
        return Ok(());
    }
    let start_hidden = std::env::args().any(|a| a == "--tray");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(win::TITLE)
            .with_inner_size([960.0, 660.0])
            .with_min_inner_size([760.0, 480.0])
            .with_icon(egui::IconData { rgba: LOGO.to_vec(), width: 64, height: 64 }),
        ..Default::default()
    };
    eframe::run_native(win::TITLE, options, Box::new(move |cc| Ok(Box::new(App::new(cc, start_hidden)))))
}
