//! Кадри для програмних ефектів.

use crate::settings::{Mode, Rgb, Settings, LEDS};

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t) as u8)
}

/// Кольори сітки `rows × cols` у момент `t` (секунди), рядок за рядком.
pub fn frame(s: &Settings, t: f32, rows: u8, cols: u8) -> Vec<Rgb> {
    let speed = f32::from(s.speed.clamp(1, 3));
    let t = if s.reverse { -t } else { t };
    let mut out = Vec::with_capacity(usize::from(rows) * usize::from(cols));
    for row in 0..rows {
        for col in 0..cols {
            let pos = f32::from(col) / f32::from(cols);
            out.push(match s.mode {
                Mode::Gradient => {
                    let phase = (pos + t * 0.2 * speed).rem_euclid(1.0);
                    mix(s.color, s.color2, 1.0 - (phase * 2.0 - 1.0).abs())
                }
                Mode::Fire => {
                    let x = t * speed * 4.0;
                    let i = f32::from(col) + f32::from(row) * 3.3;
                    let flicker = (x + i * 1.7).sin() * (x * 1.9 + i * 4.1).sin();
                    mix([255, 30, 0], [255, 160, 0], flicker * 0.5 + 0.5)
                }
                Mode::Zones => s.zones[usize::from(col) * LEDS / usize::from(cols)],
                Mode::Off => [0; 3],
                _ => s.color,
            });
        }
    }
    out
}
