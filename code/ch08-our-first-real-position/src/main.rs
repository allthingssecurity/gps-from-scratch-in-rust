mod dots;
mod earth;
mod orbit;
mod recording;
mod walk;

use earth::{distance, to_place, to_spot, Place, Spot};
use orbit::{choose, place, Timetable, LIGHT};
use recording::Moment;
use std::fs::read_to_string;
use walk::{walk, Signal};

const STATION: Spot = Spot { lat: 39.0217281, lon: -76.8268327, height: 14.636 };
const MIDDLE: Place = Place { x: 0.0, y: 0.0, z: 0.0 };

fn signals(moment: &Moment, timetables: &[Timetable]) -> Vec<Signal> {
    let mut signals = Vec::new();
    for heard in &moment.heard {
        let Some(table) = choose(timetables, heard.satellite, moment.time) else { continue };
        let left = moment.time - heard.distance / LIGHT;
        signals.push(Signal { from: place(table, left), distance: heard.distance });
    }
    signals
}

fn main() {
    let recording = read_to_string("../../data/gode-cut.26o").expect("I can't find the recording");
    let sent = read_to_string("../../data/brdc3000.26n").expect("I can't find the timetables");
    let moments = recording::read(&recording);
    let timetables = orbit::read(&sent);

    let signals = signals(&moments[0], &timetables);
    let answer = walk(&signals, MIDDLE).expect("no answer");
    let spot = to_spot(answer.place);
    println!("{} satellites, {} rounds", signals.len(), answer.rounds);
    println!("{:.4} north, {:.4} east, {:.0} km up", spot.lat, spot.lon, spot.height / 1000.0);
    println!("clock: {:.0} km", answer.clock / 1000.0);
    println!("we are wrong by {:.0} km", distance(answer.place, to_place(STATION)) / 1000.0);

    dots::save("dots.geojson", &[
        dots::dot(STATION, "the station", "#c2185b"),
        dots::dot(spot, "our answer", "#125a96"),
    ]);
}
