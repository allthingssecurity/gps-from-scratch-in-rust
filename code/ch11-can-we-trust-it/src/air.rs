// How many metres the air adds to a distance.
use crate::{earth::Spot, orbit::LIGHT};
use std::f64::consts::PI;

// The lower air, where the weather is. `up` is the satellite's angle above the horizon.
pub fn lower(up: f64) -> f64 {
    2.4 / up.sin()
}

// The upper air: a rule all GPS receivers know, with eight numbers that the satellites send.
pub const SENT: [f64; 8] = [1.6764e-8, 0.0, -1.1921e-7, 5.9605e-8, 1.1469e5, -1.6384e4, -3.2768e5, 1.3107e5];

pub fn upper(me: Spot, up: f64, bearing: f64, time: f64) -> f64 {
    let up = up / PI;
    let away = 0.0137 / (up + 0.11) - 0.022;
    let lat = (me.lat / 180.0 + away * bearing.cos()).clamp(-0.416, 0.416);
    let lon = me.lon / 180.0 + away * bearing.sin() / (lat * PI).cos();
    let magnetic = lat + 0.064 * ((lon - 1.617) * PI).cos();
    let local = (43_200.0 * lon + time).rem_euclid(86_400.0);

    let mix = |n: &[f64]| n[0] + magnetic * (n[1] + magnetic * (n[2] + magnetic * n[3]));
    let height = mix(&SENT[0..4]).max(0.0);
    let length = mix(&SENT[4..8]).max(72_000.0);

    let x = 2.0 * PI * (local - 50_400.0) / length;
    let mut delay = 5e-9; // the night
    if x.abs() < 1.57 {
        delay += height * (1.0 - x * x / 2.0 + x * x * x * x / 24.0); // the day
    }
    let slant = 1.0 + 16.0 * (0.53 - up).powi(3);
    LIGHT * slant * delay
}
