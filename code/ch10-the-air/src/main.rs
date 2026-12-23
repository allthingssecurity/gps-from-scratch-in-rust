mod air;
mod dots;
mod earth;
mod orbit;
mod recording;
mod walk;

use earth::{distance, east_north_up, to_place, to_spot, turn, Place, Spot};
use orbit::{choose, clock_error, place, small_clock_parts, Timetable, LIGHT, SPIN};
use recording::Moment;
use std::fs::read_to_string;
use walk::{walk, Signal};

const STATION: Spot = Spot { lat: 39.0217281, lon: -76.8268327, height: 14.636 };
const MIDDLE: Place = Place { x: 0.0, y: 0.0, z: 0.0 };

// `rough` is where we think we are. The air needs to know how high each satellite stands.
fn signals(moment: &Moment, timetables: &[Timetable], rough: Option<Place>, air: u32) -> Vec<Signal> {
    let mut signals = Vec::new();
    for heard in &moment.heard {
        let Some(table) = choose(timetables, heard.satellite, moment.time) else { continue };
        let left = moment.time - heard.distance / LIGHT;
        let fast = clock_error(table, left) + small_clock_parts(table, left);
        let mut distance = heard.distance + fast * LIGHT;
        let from = turn(place(table, left - fast), SPIN * distance / LIGHT);

        if let Some(me) = rough {
            let (east, north, up) = east_north_up(me, from);
            let height = up.atan2((east * east + north * north).sqrt());
            if height.to_degrees() < 10.0 {
                continue; // too low: its signal comes through too much air
            }
            if air >= 1 {
                distance -= air::lower(height);
            }
            if air >= 2 {
                distance -= air::upper(to_spot(me), height, east.atan2(north), moment.time);
            }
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
    let mut dots = Vec::new();

    let names = ["low ones left out", "the lower air", "the upper air"];
    let mut last = String::new();
    for air in 0..=2 {
        let mut wrong = Vec::new();
        let mut on_the_map = Vec::new();
        for moment in &moments {
            let rough = walk(&signals(moment, &timetables, None, 0), MIDDLE).expect("no answer");
            let better = signals(moment, &timetables, Some(rough.place), air);
            let answer = walk(&better, rough.place).expect("no answer");
            let (east, north, _) = east_north_up(to_place(STATION), answer.place);
            wrong.push(distance(answer.place, to_place(STATION)));
            last = format!("clock {:.0} m, {} rounds", answer.clock, answer.rounds);
            on_the_map.push((east * east + north * north).sqrt());
            if air == 2 && wrong.len() % 60 == 1 {
                dots.push(dots::dot(to_spot(answer.place), "our answer", "#125a96"));
            }
        }
        wrong.sort_by(f64::total_cmp);
        on_the_map.sort_by(f64::total_cmp);
        let half = wrong.len() / 2;
        println!("{:18} {:5.1} m, on the map {:4.1} m", names[air as usize], wrong[half], on_the_map[half]);
    }
    println!("the last answer: {last}");
    dots.push(dots::dot(STATION, "the station", "#c2185b"));
    dots::save("dots.geojson", &dots);
}
