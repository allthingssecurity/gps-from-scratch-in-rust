// Where a satellite is, from the timetable it sends.
use crate::earth::Place;

pub const LIGHT: f64 = 299_792_458.0; // metres in one second
pub const SPIN: f64 = 7.292_115_146_7e-5; // how fast the Earth turns
const PULL: f64 = 3.986_005e14; // how strongly the Earth pulls

pub struct Timetable {
    pub satellite: u32,
    pub time: f64, // the moment it is written for
    pub healthy: bool,
    pub clock: f64,       // seconds the clock is fast at that moment
    pub clock_drift: f64, // seconds it gains every second
    pub inside: f64,      // a correction in seconds, for receivers that use one frequency
    root: f64,            // square root of the orbit's size
    stretch: f64,         // how far the orbit is from a circle
    start: f64,           // where on the orbit it is at that moment
    faster: f64,          // a small change to its speed
    low: f64,             // where the orbit comes closest to the Earth
    tilt: f64,            // how much the orbit leans
    tilt_drift: f64,
    cross: f64, // where the orbit crosses the equator
    cross_drift: f64,
    along: (f64, f64), // three pairs of small corrections
    out: (f64, f64),
    lean: (f64, f64),
}

fn number(text: &str) -> f64 {
    text.trim().replace('D', "e").parse().expect("this should be a number")
}

pub fn read(text: &str) -> Vec<Timetable> {
    let mut lines = text.lines();
    while !lines.next().expect("no end of header").contains("END OF HEADER") {}

    let mut timetables = Vec::new();
    while let Some(first) = lines.next() {
        // row 0 is the first line; every row has four boxes of 19 letters
        let mut rows = vec![first];
        for _ in 0..7 {
            rows.push(lines.next().expect("a line of the timetable"));
        }
        let get = |row: usize, column: usize| number(&rows[row][3 + 19 * column..22 + 19 * column]);

        timetables.push(Timetable {
            satellite: number(&first[0..2]) as u32,
            time: get(3, 0),
            healthy: get(6, 1) == 0.0,
            clock: get(0, 1),
            clock_drift: get(0, 2),
            inside: get(6, 2),
            root: get(2, 3),
            stretch: get(2, 1),
            start: get(1, 3),
            faster: get(1, 2),
            low: get(4, 2),
            tilt: get(4, 0),
            tilt_drift: get(5, 0),
            cross: get(3, 2),
            cross_drift: get(4, 3),
            along: (get(2, 0), get(2, 2)),
            out: (get(4, 1), get(1, 1)),
            lean: (get(3, 1), get(3, 3)),
        });
    }
    timetables
}

// The timetable written closest to this moment.
pub fn choose(timetables: &[Timetable], satellite: u32, time: f64) -> Option<&Timetable> {
    let mut best: Option<&Timetable> = None;
    for table in timetables {
        let away = (table.time - time).abs();
        if table.satellite != satellite || !table.healthy || away > 7200.0 {
            continue;
        }
        if best.is_none_or(|b| away < (b.time - time).abs()) {
            best = Some(table);
        }
    }
    best
}

// Where the satellite would be if its orbit were a circle, corrected by guessing again and again.
fn swing(table: &Timetable, time: f64) -> f64 {
    let size = table.root * table.root;
    let speed = (PULL / (size * size * size)).sqrt() + table.faster;
    let even = table.start + speed * (time - table.time);
    let mut swing = even;
    for _ in 0..20 {
        swing = even + table.stretch * swing.sin();
    }
    swing
}

pub fn place(table: &Timetable, time: f64) -> Place {
    let since = time - table.time;
    let swing = swing(table, time);
    let e = table.stretch;

    // on the flat sheet of the orbit: how far round, and how far out
    let round = ((1.0 - e * e).sqrt() * swing.sin()).atan2(swing.cos() - e) + table.low;
    let (s, c) = (2.0 * round).sin_cos();
    let along = round + table.along.0 * c + table.along.1 * s;
    let out = table.root * table.root * (1.0 - e * swing.cos())
        + table.out.0 * c + table.out.1 * s;
    let (right, up) = (out * along.cos(), out * along.sin());

    // lean the sheet over, and turn it to where the Earth is now
    let tilt = table.tilt + table.tilt_drift * since + table.lean.0 * c + table.lean.1 * s;
    let turn = table.cross + table.cross_drift * since - SPIN * time;
    Place {
        x: right * turn.cos() - up * tilt.cos() * turn.sin(),
        y: right * turn.sin() + up * tilt.cos() * turn.cos(),
        z: up * tilt.sin(),
    }
}

// Seconds the satellite's clock is fast, as its timetable says.
pub fn clock_error(table: &Timetable, time: f64) -> f64 {
    table.clock + table.clock_drift * (time - table.time)
}

// The small parts: the stretched orbit makes the clock run unevenly, and we use one frequency, not two.
pub fn small_clock_parts(table: &Timetable, time: f64) -> f64 {
    let uneven = -2.0 * PULL.sqrt() / (LIGHT * LIGHT)
        * table.stretch * table.root * swing(table, time).sin();
    uneven - table.inside
}
