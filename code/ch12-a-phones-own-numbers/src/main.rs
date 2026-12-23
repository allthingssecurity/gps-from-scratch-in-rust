mod air;
mod dots;
mod earth;
mod orbit;
mod phone;
mod signals;
mod walk;

use earth::{east_north_up, to_place, to_spot, Place};
use signals::signals;
use std::fs::read_to_string;
use walk::walk;

const MIDDLE: Place = Place { x: 0.0, y: 0.0, z: 0.0 };

// How far apart two places are on the map, without the height.
fn on_the_map(from: Place, to: Place) -> f64 {
    let (east, north, _) = east_north_up(from, to);
    (east * east + north * north).sqrt()
}

fn main() {
    let log = read_to_string("../../data/phone.txt").expect("I can't find the phone's log");
    let sent = read_to_string("../../data/phone-orbits.16n").expect("I can't find the timetables");
    let moments = phone::read(&log);
    let timetables = orbit::read(&sent);
    let own = phone::own_answers(&log)[0];
    println!("{} moments, the first with {} satellites", moments.len(), moments[0].heard.len());

    let mut apart = Vec::new();
    let mut sum = Place { x: 0.0, y: 0.0, z: 0.0 };
    let mut dots = Vec::new();
    for moment in &moments {
        let Some(rough) = walk(&signals(moment, &timetables, None), MIDDLE) else { continue };
        let better = signals(moment, &timetables, Some(rough.place));
        let Some(answer) = walk(&better, rough.place) else { continue };
        let answer = answer.place;
        apart.push(on_the_map(to_place(own), answer));
        sum.x += answer.x;
        sum.y += answer.y;
        sum.z += answer.z;
        dots.push(dots::dot(to_spot(answer), "one moment", "#125a96"));
    }

    let count = apart.len() as f64;
    let average = Place { x: sum.x / count, y: sum.y / count, z: sum.z / count };
    let spot = to_spot(average);
    apart.sort_by(f64::total_cmp);
    println!("the phone says  {:.5} north, {:.5} east", own.lat, own.lon);
    println!("our average is  {:.5} north, {:.5} east", spot.lat, spot.lon);
    println!("one moment is usually {:.1} m from the phone's answer", apart[apart.len() / 2]);
    println!("our average is {:.1} m from it", on_the_map(to_place(own), average));

    dots.push(dots::dot(spot, "our average", "#c77700"));
    dots.push(dots::dot(own, "the phone's own answer", "#c2185b"));
    dots::save("dots.geojson", &dots);
}
