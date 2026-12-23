mod dots;
mod earth;
mod orbit;
mod recording;

use earth::{distance, to_place, to_spot, Spot};
use orbit::{choose, place};
use std::fs::read_to_string;

const STATION: Spot = Spot { lat: 39.0217281, lon: -76.8268327, height: 14.636 };

fn main() {
    let recording = read_to_string("../../data/gode-cut.26o").expect("I can't find the recording");
    let sent = read_to_string("../../data/brdc3000.26n").expect("I can't find the timetables");
    let moments = recording::read(&recording);
    let timetables = orbit::read(&sent);
    println!("{} timetables", timetables.len());

    let first = &moments[0];
    for heard in &first.heard {
        let Some(table) = choose(&timetables, heard.satellite, first.time) else { continue };
        let there = place(table, first.time);
        let below = to_spot(there);
        let ours = distance(there, to_place(STATION)) / 1000.0;
        println!(
            "satellite {:2}: over {:4.0} north, {:4.0} east, {:.0} km up. We say {ours:.0} km, it heard {:.0}",
            heard.satellite, below.lat, below.lon, below.height / 1000.0, heard.distance / 1000.0
        );
    }

    // the ground under each satellite for the next hour
    let mut lines = vec![dots::dot(STATION, "the station", "#c2185b")];
    for heard in &first.heard {
        let mut track = Vec::new();
        for minute in 0..=60 {
            let time = first.time + minute as f64 * 60.0;
            let Some(table) = choose(&timetables, heard.satellite, time) else { continue };
            track.push(to_spot(place(table, time)));
        }
        lines.push(dots::line(&track, &format!("satellite {}", heard.satellite), "#125a96"));
    }
    dots::save("dots.geojson", &lines);
}
