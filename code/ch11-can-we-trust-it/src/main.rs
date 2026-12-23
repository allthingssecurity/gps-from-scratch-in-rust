mod air;
mod earth;
mod orbit;
mod recording;
mod signals;
mod walk;

use earth::{distance, east_north_up, to_place, Place, Spot};
use signals::signals;
use std::fs::read_to_string;
use walk::{leftover, walk, Signal};

const STATION: Spot = Spot { lat: 39.0217281, lon: -76.8268327, height: 14.636 };
const MIDDLE: Place = Place { x: 0.0, y: 0.0, z: 0.0 };

fn only(all: &[Signal], wanted: &[u32]) -> Vec<Signal> {
    let mut some = Vec::new();
    for signal in all {
        if wanted.contains(&signal.satellite) {
            some.push(*signal);
        }
    }
    some
}

// Makes each distance 5 metres too long in turn. How far does the answer move, on average?
fn shake(signals: &[Signal]) -> f64 {
    let steady = walk(signals, to_place(STATION)).expect("no answer");
    let mut total = 0.0;
    for i in 0..signals.len() {
        let mut shaken = signals.to_vec();
        shaken[i].distance += 5.0;
        let moved = walk(&shaken, to_place(STATION)).expect("no answer");
        total += distance(steady.place, moved.place);
    }
    total / signals.len() as f64
}

fn main() {
    let recording = read_to_string("../../data/gode-cut.26o").expect("I can't find the recording");
    let sent = read_to_string("../../data/brdc3000.26n").expect("I can't find the timetables");
    let first = &recording::read(&recording)[0];
    let timetables = orbit::read(&sent);
    let rough = walk(&signals(first, &timetables, None), MIDDLE).expect("no answer");
    let mut all = signals(first, &timetables, Some(rough.place));

    for signal in &all {
        let (east, north, up) = east_north_up(to_place(STATION), signal.from);
        let bearing = east.atan2(north).to_degrees().rem_euclid(360.0);
        let height = up.atan2((east * east + north * north).sqrt()).to_degrees();
        println!("satellite {:2}: bearing {bearing:3.0}, height {height:2.0}", signal.satellite);
    }
    println!("all of them: moves {:.1} m", shake(&all));
    for four in [[7, 8, 14, 20], [14, 17, 20, 30]] {
        println!("only {four:?}: moves {:.1} m", shake(&only(&all, &four)));
    }

    // now spoil one distance, and see if we can tell which
    for signal in &mut all {
        if signal.satellite == 14 {
            signal.distance += 300.0;
        }
    }
    let spoiled = walk(&all, rough.place).expect("no answer");
    let wrong = distance(spoiled.place, to_place(STATION));
    println!("one bad distance: wrong by {wrong:.0} m, leftover {:.1} m", leftover(&all, &spoiled));
    for signal in &all {
        let mut others = all.clone();
        others.retain(|other| other.satellite != signal.satellite);
        let answer = walk(&others, rough.place).expect("no answer");
        let rest = leftover(&others, &answer);
        println!("without {:2}: leftover {:5.1} m", signal.satellite, rest);
    }
}
