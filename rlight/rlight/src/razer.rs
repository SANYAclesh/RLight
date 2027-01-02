//! Протоколи підсвітки Razer (за даними проєкту OpenRazer).

use crate::settings::{Mode, Rgb, Settings};
use hidapi::{HidApi, HidDevice};
use std::{thread, time::Duration};

pub const VID: u16 = 0x1532;
const LEN: usize = 90;
const STORE: u8 = 0x01; // зберегти в пам'яті пристрою

/// Повний буфер для HID: перший байт — report ID (0 — feature, 4 — пам'ять Kraken).
pub type Report = Vec<u8>;
const KRAKEN_ID: u8 = 0x04;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Keyboard,
    Mouse,
    Accessory,
    Headset,
    Other,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Proto {
    Extended,
    Standard,
    /// Naga Chroma, Naga Hex V2.
    MouseExt,
    /// Старі пристрої з окремими світлодіодами (RGB та одноколірні).
    Led,
    LedMono,
    Trinity,
    Mobile,
    Kraken,
    KrakenMono,
    NoLight,
    Unsupported,
}

impl Proto {
    pub fn controllable(self) -> bool {
        !matches!(self, Proto::NoLight | Proto::Unsupported)
    }

    fn is_kraken(self) -> bool {
        matches!(self, Proto::Kraken | Proto::KrakenMono)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Brightness {
    None,
    Extended(u8, u8), // led, transaction id
    Standard(u8, u8),
    Blade(u8),
}

#[derive(Debug)]
pub struct Model {
    pub pid: u16,
    pub name: &'static str,
    pub kind: Kind,
    pub proto: Proto,
    /// Transaction id; для Kraken — адреса кольору.
    pub tid: u16,
    pub leds: &'static [u8],
    pub brightness: Brightness,
    pub frame_tid: Option<u8>,
    pub rows: u8,
    pub cols: u8,
    /// Transaction id для запиту батареї; 0 — батареї немає.
    pub battery: u8,
}

pub fn model(pid: u16) -> Option<&'static Model> {
    crate::devices::MODELS.iter().find(|m| m.pid == pid)
}

fn report(tid: impl Into<u16>, class: u8, cmd: u8, args: &[u8]) -> Report {
    let tid = tid.into() as u8;
    let mut r = [0u8; LEN];
    r[1] = tid;
    r[5] = args.len() as u8;
    r[6] = class;
    r[7] = cmd;
    r[8..8 + args.len()].copy_from_slice(args);
    r[88] = r[2..88].iter().fold(0, |crc, b| crc ^ b);
    let mut out = vec![0u8];
    out.extend_from_slice(&r);
    out
}

/// Запис (0x40) або читання (0x00) пам'яті гарнітури Kraken.
fn kraken(destination: u8, address: u16, data: &[u8]) -> Report {
    let mut r = vec![0u8; 37];
    r[..5].copy_from_slice(&[KRAKEN_ID, destination, data.len() as u8, (address >> 8) as u8, address as u8]);
    r[5..5 + data.len()].copy_from_slice(data);
    r
}

/// Апаратний ефект (по звіту на кожну зону). Для програмних режимів — порожньо.
pub fn hardware_effect(m: &Model, s: &Settings) -> Vec<Report> {
    if s.mode.is_software() {
        return Vec::new();
    }
    let [r, g, b] = s.color;
    let speed = s.speed.clamp(1, 3);
    let dir = if s.reverse { 2 } else { 1 };
    match m.proto {
        Proto::NoLight | Proto::Unsupported => Vec::new(),
        Proto::Led | Proto::LedMono => m.leds.iter().flat_map(|&led| classic_led(m, led, s)).collect(),
        Proto::MouseExt => m
            .leds
            .iter()
            .filter_map(|&led| {
                let args: Vec<u8> = match s.mode {
                    Mode::Static => vec![STORE, led, 0x06, r, g, b],
                    Mode::Breathing => vec![STORE, led, 0x03, 0x01, r, g, b, 0, 0, 0],
                    Mode::Spectrum => vec![STORE, led, 0x04],
                    Mode::Reactive => vec![STORE, led, 0x02, speed, r, g, b],
                    Mode::Off => vec![STORE, led, 0x00],
                    _ => return None,
                };
                Some(report(m.tid, 0x03, 0x0D, &args))
            })
            .collect(),
        Proto::Trinity | Proto::Mobile => {
            let (r, g, b) = match s.mode {
                Mode::Static => (r, g, b),
                Mode::Off => (0, 0, 0),
                _ => return Vec::new(),
            };
            // Перед кольором ці мишки треба перемкнути в потрібний режим.
            let switch = report(m.tid, 0x0F, 0x02, &[0, 0, 0x08, 0, 0, 0]);
            let color = if m.proto == Proto::Trinity {
                report(m.tid, 0x0F, 0x03, &[0, 0, 0, 0, 0x02, r, g, b, r, g, b, r, g, b])
            } else {
                report(m.tid, 0x0F, 0x03, &[0, 0, 0, 0, 0x01, r, g, b, r, g, b])
            };
            vec![switch, color]
        }
        Proto::Kraken | Proto::KrakenMono => {
            let mode = if m.tid == 0x1741 { 0x172D } else { 0x1008 };
            let effect = match s.mode {
                Mode::Off => 0x00,
                Mode::Static => 0x01,
                Mode::Breathing if m.proto == Proto::Kraken => 0x0B,
                Mode::Spectrum if m.proto == Proto::Kraken => 0x05,
                _ => return Vec::new(),
            };
            let mut out = Vec::new();
            if m.proto == Proto::Kraken && matches!(s.mode, Mode::Static | Mode::Breathing) {
                out.push(kraken(0x40, m.tid, &[r, g, b]));
            }
            out.push(kraken(0x40, mode, &[effect]));
            out
        }
        Proto::Extended => m
            .leds
            .iter()
            .map(|&led| {
                let args: Vec<u8> = match s.mode {
                    Mode::Static => vec![STORE, led, 0x01, 0, 0, 1, r, g, b],
                    Mode::Breathing => vec![STORE, led, 0x02, 1, 0, 1, r, g, b],
                    Mode::Spectrum => vec![STORE, led, 0x03, 0, 0, 0],
                    Mode::Wave => {
                        let delay = [0x50, 0x28, 0x14][usize::from(speed - 1)];
                        vec![STORE, led, 0x04, dir, delay, 0]
                    }
                    Mode::Reactive => vec![STORE, led, 0x05, 0, speed, 1, r, g, b],
                    Mode::Starlight => vec![STORE, led, 0x07, 0, speed, 1, r, g, b],
                    _ => vec![STORE, led, 0x00, 0, 0, 0],
                };
                report(m.tid, 0x0F, 0x02, &args)
            })
            .collect(),
        Proto::Standard => {
            let args: Vec<u8> = match s.mode {
                Mode::Static => vec![0x06, r, g, b],
                Mode::Breathing => vec![0x03, 0x01, r, g, b, 0, 0, 0],
                Mode::Spectrum => vec![0x04],
                Mode::Wave => vec![0x01, dir],
                Mode::Reactive => vec![0x02, speed, r, g, b],
                Mode::Starlight => vec![0x19, 0x01, speed, r, g, b, 0, 0, 0],
                _ => vec![0x00],
            };
            vec![report(m.tid, 0x03, 0x0A, &args)]
        }
    }
}

/// Старий протокол: стан, колір і ефект кожного світлодіода окремими командами.
fn classic_led(m: &Model, led: u8, s: &Settings) -> Vec<Report> {
    let effect = match s.mode {
        Mode::Off => return vec![report(m.tid, 0x03, 0x00, &[STORE, led, 0])],
        Mode::Static => 0x00,
        Mode::Breathing => 0x02,
        Mode::Spectrum if m.proto == Proto::Led => 0x04,
        _ => return Vec::new(),
    };
    let mut out = vec![report(m.tid, 0x03, 0x00, &[STORE, led, 1])];
    if m.proto == Proto::Led {
        let [r, g, b] = s.color;
        out.push(report(m.tid, 0x03, 0x01, &[STORE, led, r, g, b]));
    }
    out.push(report(m.tid, 0x03, 0x02, &[STORE, led, effect]));
    out
}

/// Звіти яскравості; у пристроїв з кількома зонами — на кожну зону.
pub fn brightness(m: &Model, percent: u8) -> Vec<Report> {
    let level = (u16::from(percent.min(100)) * 255 / 100) as u8;
    let zones = |first: u8| if m.leds.len() > 1 { m.leds.to_vec() } else { vec![first] };
    match m.brightness {
        Brightness::None => Vec::new(),
        Brightness::Extended(led, tid) => {
            zones(led).iter().map(|&l| report(tid, 0x0F, 0x04, &[STORE, l, level])).collect()
        }
        Brightness::Standard(led, tid) => {
            zones(led).iter().map(|&l| report(tid, 0x03, 0x03, &[STORE, l, level])).collect()
        }
        Brightness::Blade(tid) => vec![report(tid, 0x0E, 0x04, &[STORE, level])],
    }
}

/// Кадр `rows × cols` кольорів і команда його показати.
pub fn frame(m: &Model, colors: &[Rgb]) -> Vec<Report> {
    let Some(tid) = m.frame_tid else { return Vec::new() };
    let mut out = Vec::new();
    for (row, line) in colors.chunks(usize::from(m.cols)).enumerate() {
        let last = line.len() as u8 - 1;
        let mut args = Vec::with_capacity(0x50);
        match m.proto {
            Proto::Extended => {
                args.extend([0, 0, row as u8, 0, last]);
                args.extend_from_slice(line.as_flattened());
                args.resize(args.len().max(0x47), 0);
                out.push(report(tid, 0x0F, 0x03, &args));
            }
            Proto::Standard => {
                args.extend([0xFF, row as u8, 0, last]);
                args.extend_from_slice(line.as_flattened());
                args.resize(args.len().max(0x46), 0);
                out.push(report(tid, 0x03, 0x0B, &args));
            }
            _ => {}
        }
    }
    out.push(match m.proto {
        Proto::Standard => report(tid, 0x03, 0x0A, &[0x05, 0x00]),
        _ => report(tid, 0x0F, 0x02, &[0, 0, 0x08, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
    });
    out
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Error {
    Asleep,
    EffectUnsupported,
    Failed,
}

/// Надсилає звіт, не читаючи відповідь (для анімації).
pub fn write(dev: &HidDevice, r: &Report) -> Result<(), Error> {
    if r[0] == KRAKEN_ID {
        dev.write(r).map_err(|_| Error::Failed)?;
        thread::sleep(Duration::from_millis(20 + 15 * u64::from(r[2])));
    } else {
        dev.send_feature_report(r).map_err(|_| Error::Failed)?;
        thread::sleep(Duration::from_millis(2));
    }
    Ok(())
}

/// Надсилає звіт і чекає на «успішно» (0x02); «зайнятий» (0x01) — читаємо ще раз.
/// Kraken відповіді не надсилає.
pub fn exchange(dev: &HidDevice, r: &Report) -> Result<(), Error> {
    write(dev, r)?;
    if r[0] == KRAKEN_ID {
        return Ok(());
    }
    let mut status = 0;
    for _ in 0..4 {
        thread::sleep(Duration::from_millis(60));
        let mut reply = [0u8; LEN + 1];
        dev.get_feature_report(&mut reply).map_err(|_| Error::Failed)?;
        status = reply[1];
        match status {
            0x02 => return Ok(()),
            0x01 => continue,
            _ => break,
        }
    }
    Err(match status {
        0x04 => Error::Asleep,
        0x05 => Error::EffectUnsupported,
        _ => Error::Failed,
    })
}

/// Заряд у відсотках і чи заряджається.
pub fn battery(dev: &HidDevice, m: &Model) -> Option<(u8, bool)> {
    if m.battery == 0 {
        return None;
    }
    let query = |cmd: u8| -> Option<u8> {
        exchange(dev, &report(m.battery, 0x07, cmd, &[0, 0])).ok()?;
        let mut reply = [0u8; LEN + 1];
        dev.get_feature_report(&mut reply).ok()?;
        Some(reply[10]) // arguments[1]
    };
    let percent = (u32::from(query(0x80)?) * 100 + 127) / 255;
    Some((percent as u8, query(0x84).unwrap_or(0) == 1))
}

/// Пристрій має кілька HID-інтерфейсів: шукаємо той, що відповідає на команди.
pub fn open(api: &HidApi, m: &Model) -> Result<HidDevice, Error> {
    let probe = if m.proto.is_kraken() {
        kraken(0x00, 0x1008, &[0])
    } else {
        report(m.tid, 0x00, 0x82, &[0; 0x16]) // запит серійного номера
    };
    let mut last = Error::Failed;
    for info in api.device_list().filter(|d| d.vendor_id() == VID && d.product_id() == m.pid) {
        match info.open_device(api) {
            Ok(dev) => match exchange(&dev, &probe) {
                Ok(()) => return Ok(dev),
                Err(e) => last = e,
            },
            Err(_) => last = Error::Failed,
        }
    }
    Err(last)
}

/// Модель, якої немає в базі: пробуємо сучасний протокол з різними transaction id.
pub fn detect(api: &HidApi, pid: u16) -> Option<(Model, HidDevice)> {
    [0x1F, 0x3F, 0xFF].into_iter().find_map(|tid: u8| {
        let m = Model {
            pid,
            name: "",
            kind: Kind::Other,
            proto: Proto::Extended,
            tid: tid.into(),
            leds: &[0],
            brightness: Brightness::Extended(0, tid),
            frame_tid: None,
            rows: 1,
            cols: 1,
            battery: 0,
        };
        open(api, &m).ok().map(|dev| (m, dev))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basilisk_static_red() {
        let s = Settings { color: [255, 0, 0], ..Settings::default() };
        let full = hardware_effect(model(0x0099).unwrap(), &s)[0].clone();
        let r = &full[1..];
        assert_eq!(&r[..2], &[0, 0x1F]);
        assert_eq!(&r[5..8], &[0x09, 0x0F, 0x02]);
        assert_eq!(&r[8..17], &[1, 0, 1, 0, 0, 1, 255, 0, 0]);
        assert_eq!(r[88], r[2..88].iter().fold(0, |c, b| c ^ b));
    }

    #[test]
    fn lancehead_brightness_reaches_every_zone() {
        assert_eq!(brightness(model(0x0060).unwrap(), 50).len(), 4);
    }

    #[test]
    fn kraken_report_layout() {
        let s = Settings { color: [9, 8, 7], ..Settings::default() };
        let r = hardware_effect(model(0x0527).unwrap(), &s);
        assert_eq!(&r[0][..8], &[4, 0x40, 3, 0x17, 0x41, 9, 8, 7]);
        assert_eq!(&r[1][..6], &[4, 0x40, 1, 0x17, 0x2D, 1]);
    }

    #[test]
    fn every_supported_model_builds_reports() {
        for m in crate::devices::MODELS.iter().filter(|m| m.proto.controllable()) {
            for mode in Mode::ALL {
                let s = Settings { mode, ..Settings::default() };
                let reports = hardware_effect(m, &s);
                if mode.is_software() {
                    assert!(reports.is_empty(), "{}", m.name);
                } else if matches!(mode, Mode::Static | Mode::Off) {
                    assert!(!reports.is_empty(), "{}", m.name);
                }
            }
            if m.frame_tid.is_some() {
                let colors = vec![[1, 2, 3]; usize::from(m.rows) * usize::from(m.cols)];
                assert_eq!(frame(m, &colors).len(), usize::from(m.rows) + 1, "{}", m.name);
            }
        }
    }
}
