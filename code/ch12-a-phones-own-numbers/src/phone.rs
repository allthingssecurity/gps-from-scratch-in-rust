// Reads the raw log of an Android phone.
use crate::earth::Spot;
use crate::orbit::LIGHT;

pub struct Heard {
    pub satellite: u32,
    pub distance: f64, // metres, as measured
}

pub struct Moment {
    pub time: f64, // seconds since Sunday midnight, on the phone's clock
    pub heard: Vec<Heard>,
}

const WEEK: i64 = 604_800_000_000_000; // billionths of a second in a week

fn whole(text: &str) -> i64 {
    text.trim().parse().expect("this should be a whole number")
}

fn number(text: &str) -> f64 {
    text.trim().parse().expect("this should be a number")
}

pub fn read(text: &str) -> Vec<Moment> {
    let mut moments: Vec<Moment> = Vec::new();
    let mut last = 0;

    for line in text.lines() {
        let parts: Vec<&str> = line.split(',').collect();
        if parts[0] != "Raw" || parts[28] != "1" || whole(parts[15]) > 50 {
            continue; // not a signal, not from GPS, or the phone is unsure of it
        }
        let ticks = whole(parts[2]);
        let arrived = (ticks - whole(parts[5])) % WEEK;
        let left = whole(parts[14]);

        if ticks != last {
            moments.push(Moment { time: arrived as f64 / 1e9, heard: Vec::new() });
            last = ticks;
        }
        let travelled = (arrived - left) as f64 - number(parts[6]); // billionths of a second
        let distance = travelled / 1e9 * LIGHT;
        let heard = Heard { satellite: whole(parts[11]) as u32, distance };
        moments.last_mut().expect("no moment").heard.push(heard);
    }
    moments
}

// The places that the phone worked out by itself.
pub fn own_answers(text: &str) -> Vec<Spot> {
    let mut spots = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split(',').collect();
        if parts[0] == "Fix" {
            spots.push(Spot { lat: number(parts[2]), lon: number(parts[3]), height: number(parts[4]) });
        }
    }
    spots
}
