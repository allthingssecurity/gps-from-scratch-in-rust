mod dots;
mod earth;
mod orbit;
mod recording;
mod walk;

use earth::{distance, to_place, to_spot, turn, Place, Spot};
use orbit::{choose, clock_error, place, small_clock_parts, Timetable, LIGHT, SPIN};
use recording::Moment;
use std::fs::read_to_string;
use walk::{walk, Signal};

const STATION: Spot = Spot { lat: 39.0217281, lon: -76.8268327, height: 14.636 };
const MIDDLE: Place = Place { x: 0.0, y: 0.0, z: 0.0 };

fn signals(moment: &Moment, timetables: &[Timetable], fixes: u32) -> Vec<Signal> {
    let mut signals = Vec::new();
    for heard in &moment.heard {
        let Some(table) = choose(timetables, heard.satellite, moment.time) else { continue };
        let mut distance = heard.distance;
        let mut left = moment.time - heard.distance / LIGHT;
        if fixes >= 1 {
            let fast = clock_error(table, left);
            distance += fast * LIGHT;
            left -= fast;
        }
        if fixes >= 3 {
            distance += small_clock_parts(table, left) * LIGHT;
        }
        let mut from = place(table, left);
        if fixes >= 2 {
            from = turn(from, SPIN * distance / LIGHT);
        }
        signals.push(Signal { from, distance });
    }
    signals
}

fn main() {
    let recording = read_to_string("../../data/gode-cut.26o").expect("I can't find the recording");
    let sent = read_to_string("../../data/brdc3000.26n").expect("I can't find the timetables");
    let moments = recording::read(&recording);
    let timetables = orbit::read(&sent);
    let mut dots = vec![dots::dot(STATION, "the station", "#c2185b")];

    let names = ["as in chapter 8", "satellite clocks", "the turning Earth", "small clock parts"];
    let colours = ["", "#c77700", "#1f6b45", "#125a96"];
    let mut last = String::new();
    for fixes in 0..=3 {
        let mut wrong = Vec::new();
        for moment in &moments {
            let signals = signals(moment, &timetables, fixes);
            let answer = walk(&signals, MIDDLE).expect("no answer");
            wrong.push(distance(answer.place, to_place(STATION)));
            last = format!("clock {:.0} m, {} rounds", answer.clock, answer.rounds);
            if fixes > 0 && wrong.len() % 60 == 1 {
                let name = names[fixes as usize];
                dots.push(dots::dot(to_spot(answer.place), name, colours[fixes as usize]));
            }
        }
        let first = wrong[0];
        wrong.sort_by(f64::total_cmp);
        let middle = wrong[wrong.len() / 2];
        println!("{:18} first {first:9.1} m, whole day {middle:9.1} m", names[fixes as usize]);
    }
    println!("the last answer: {last}");
    dots::save("dots.geojson", &dots);
}
