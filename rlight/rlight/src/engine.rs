//! Фоновий потік: знаходить пристрої Razer і керує їхньою підсвіткою.

use crate::{
    effects,
    i18n::Text,
    razer::{self, Error, Model},
    settings::{Config, Mode, Settings},
};
use hidapi::{HidApi, HidDevice};
use std::{
    collections::BTreeMap,
    sync::{mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

const SCAN: Duration = Duration::from_secs(2);

#[derive(Clone, Debug)]
pub struct DeviceInfo {
    pub pid: u16,
    pub name: String,
    pub model: Option<&'static Model>,
    pub status: Option<Text>,
    /// Відсотки та чи заряджається.
    pub battery: Option<(u8, bool)>,
}

/// Те, що залежить від системи й передається застосунком.
#[derive(Clone, Copy)]
pub struct Hooks {
    pub processes: fn() -> Vec<String>,
    /// Викликається після кожного сканування, щоб оновити підказку в треї.
    pub scanned: fn(&[DeviceInfo]),
    pub low_battery: fn(&Config, &str, u8),
}

const BATTERY_EVERY: Duration = Duration::from_secs(60);
const LOW: u8 = 15;

impl DeviceInfo {
    pub fn supported(&self) -> bool {
        self.model.is_some_and(|m| m.proto.controllable())
    }
}

enum Command {
    Apply(Box<Config>),
    Shutdown(mpsc::Sender<()>),
}

#[derive(Clone)]
pub struct Engine {
    tx: mpsc::Sender<Command>,
    devices: Arc<Mutex<Vec<DeviceInfo>>>,
}

impl Engine {
    pub fn start(config: Config, hooks: Hooks) -> Self {
        let (tx, rx) = mpsc::channel();
        let devices = Arc::new(Mutex::new(Vec::new()));
        let shared = devices.clone();
        thread::spawn(move || run(config, hooks, rx, shared));
        Self { tx, devices }
    }

    pub fn apply(&self, config: Config) {
        let _ = self.tx.send(Command::Apply(Box::new(config)));
    }

    pub fn devices(&self) -> Vec<DeviceInfo> {
        self.devices.lock().unwrap().clone()
    }

    /// Повертає пристроям стокову підсвітку й чекає, поки це виконається.
    pub fn shutdown(&self) {
        let (done, wait) = mpsc::channel();
        if self.tx.send(Command::Shutdown(done)).is_ok() {
            let _ = wait.recv_timeout(Duration::from_secs(8));
        }
    }
}

#[derive(Default)]
struct State {
    model: Option<&'static Model>,
    autodetected: bool,
    /// Скільки разів не вдалося розпізнати невідомий пристрій.
    misses: u8,
    handle: Option<HidDevice>,
    applied: Option<Settings>,
    status: Option<Text>,
    battery: Option<(u8, bool)>,
    battery_read: Option<Instant>,
    warned: bool,
}

fn text(e: Error) -> Text {
    match e {
        Error::Asleep => Text::Asleep,
        Error::EffectUnsupported => Text::EffectUnsupported,
        Error::Failed => Text::Failed,
    }
}

fn apply(api: &HidApi, m: &'static Model, s: &Settings, st: &mut State) -> Result<(), Error> {
    if st.handle.is_none() {
        st.handle = Some(razer::open(api, m)?);
    }
    let dev = st.handle.as_ref().unwrap();
    // Яскравість є не в усіх, тому її помилка не скасовує ефект.
    for r in razer::brightness(m, s.brightness) {
        let _ = razer::exchange(dev, &r);
    }
    let mut effect = s.clone();
    if s.mode.is_software() && m.frame_tid.is_none() {
        // Пристрій не вміє кадрів: показуємо основний колір.
        effect.mode = Mode::Static;
    }
    let reports = razer::hardware_effect(m, &effect);
    if reports.is_empty() && !effect.mode.is_software() {
        return Err(Error::EffectUnsupported);
    }
    for r in reports {
        razer::exchange(dev, &r)?;
    }
    Ok(())
}

/// Стоковий стан Razer: спектр на повній яскравості.
fn reset(m: &'static Model, dev: &HidDevice) {
    let mut s = Settings { mode: Mode::Spectrum, brightness: 100, color: [0x44, 0xD6, 0x2C], ..Settings::default() };
    for r in razer::brightness(m, 100) {
        let _ = razer::exchange(dev, &r);
    }
    let spectrum = razer::hardware_effect(m, &s);
    if spectrum.is_empty() || spectrum.iter().any(|r| razer::exchange(dev, r).is_err()) {
        s.mode = Mode::Static; // пристрої без спектра
        for r in razer::hardware_effect(m, &s) {
            let _ = razer::exchange(dev, &r);
        }
    }
}

fn run(mut config: Config, hooks: Hooks, rx: mpsc::Receiver<Command>, shared: Arc<Mutex<Vec<DeviceInfo>>>) {
    let start = Instant::now();
    let mut states: BTreeMap<u16, State> = BTreeMap::new();
    let mut api = HidApi::new().ok();
    let mut next_scan = Instant::now();
    let mut last_static_frame = Instant::now();

    loop {
        if api.is_none() {
            api = HidApi::new().ok();
        }
        if Instant::now() >= next_scan {
            let running = if config.games.is_empty() { Vec::new() } else { (hooks.processes)() };
            let game = config.game_profile(&running).cloned();
            if let Some(api) = api.as_mut() {
                let _ = api.refresh_devices();
                let mut found = BTreeMap::new();
                for d in api.device_list().filter(|d| d.vendor_id() == razer::VID) {
                    let name = d.product_string().unwrap_or("Пристрій Razer").to_owned();
                    found.entry(d.product_id()).or_insert(name);
                }
                states.retain(|pid, _| found.contains_key(pid));
                let mut list = Vec::new();
                for (pid, usb_name) in found {
                    let st = states.entry(pid).or_default();
                    if st.model.is_none() {
                        st.model = razer::model(pid);
                    }
                    // Невідому модель пробуємо визначити кілька разів і припиняємо.
                    if st.model.is_none() && st.misses < 3 {
                        match razer::detect(api, pid) {
                            Some((m, dev)) => {
                                st.model = Some(Box::leak(Box::new(m)));
                                st.handle = Some(dev);
                                st.autodetected = true;
                            }
                            None => st.misses += 1,
                        }
                    }
                    let model = st.model;
                    let wanted = game.as_ref().unwrap_or_else(|| config.settings_for(pid));
                    match model.filter(|m| m.proto.controllable()) {
                        Some(m) if st.applied.as_ref() != Some(wanted) => match apply(api, m, wanted, st) {
                            Ok(()) => {
                                st.applied = Some(wanted.clone());
                                st.status = Some(if st.autodetected { Text::Autodetected } else { Text::Applied });
                            }
                            Err(e) => {
                                if e == Error::EffectUnsupported {
                                    // Повторювати марно: чекаємо на зміну налаштувань.
                                    st.applied = Some(wanted.clone());
                                } else {
                                    st.handle = None;
                                }
                                st.status = Some(text(e));
                            }
                        },
                        Some(_) => {}
                        None if model.is_some_and(|m| m.proto == razer::Proto::NoLight) => {
                            st.status = Some(Text::NoLighting);
                        }
                        None => st.status = Some(Text::Unsupported),
                    }
                    if let (Some(m), Some(dev)) = (model, &st.handle) {
                        if st.battery_read.is_none_or(|t| t.elapsed() >= BATTERY_EVERY) {
                            st.battery = razer::battery(dev, m);
                            st.battery_read = Some(Instant::now());
                        }
                    }
                    if let Some((percent, charging)) = st.battery {
                        // 0% зазвичай означає, що мишка спить, а не сів акумулятор.
                        if !st.warned && !charging && (1..=LOW).contains(&percent) {
                            (hooks.low_battery)(&config, model.map_or(usb_name.as_str(), |m| m.name), percent);
                            st.warned = true;
                        } else if charging || percent > LOW + 5 {
                            st.warned = false;
                        }
                    }
                    list.push(DeviceInfo {
                        battery: st.battery.filter(|b| b.0 > 0),
                        pid,
                        name: model.filter(|m| !m.name.is_empty()).map_or(usb_name.clone(), |m| m.name.to_owned()),
                        model,
                        status: st.status,
                    });
                }
                (hooks.scanned)(&list);
                *shared.lock().unwrap() = list;
            }
            next_scan = Instant::now() + SCAN;
        }

        // Анімація програмних ефектів.
        let mut animating = false;
        let refresh_zones = last_static_frame.elapsed() >= Duration::from_secs(1);
        if refresh_zones {
            last_static_frame = Instant::now();
        }
        for st in states.values_mut() {
            let (Some(m), Some(s), Some(dev)) = (st.model, &st.applied, &st.handle) else { continue };
            if !s.mode.is_software() || m.frame_tid.is_none() || (s.mode == Mode::Zones && !refresh_zones) {
                continue;
            }
            animating |= s.mode != Mode::Zones;
            let colors = effects::frame(s, start.elapsed().as_secs_f32(), m.rows, m.cols);
            if let Err(e) = razer::frame(m, &colors).iter().try_for_each(|r| razer::write(dev, r)) {
                st.status = Some(text(e));
                st.handle = None;
                st.applied = None;
            }
        }

        let wait = if animating { Duration::from_millis(40) } else { Duration::from_millis(500) };
        match rx.recv_timeout(wait) {
            Ok(mut cmd) => {
                // Чекаємо паузи, щоб під час вибору кольору не писати в пам'ять пристрою без упину.
                while let Command::Apply(_) = cmd {
                    match rx.recv_timeout(Duration::from_millis(250)) {
                        Ok(newer) => cmd = newer,
                        Err(_) => break,
                    }
                }
                match cmd {
                    Command::Apply(c) => {
                        config = *c;
                        next_scan = Instant::now();
                    }
                    Command::Shutdown(done) => {
                        for st in states.values_mut() {
                            let Some(m) = st.model.filter(|m| m.proto.controllable()) else { continue };
                            if st.handle.is_none() {
                                st.handle = api.as_ref().and_then(|api| razer::open(api, m).ok());
                            }
                            if let Some(dev) = &st.handle {
                                reset(m, dev);
                            }
                        }
                        let _ = done.send(());
                        return;
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
    }
}
