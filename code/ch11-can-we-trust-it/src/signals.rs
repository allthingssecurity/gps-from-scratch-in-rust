// Everything from chapters 7 to 10 in one place: from what was heard to signals we can use.
use crate::air;
use crate::earth::{east_north_up, to_spot, turn, Place};
use crate::orbit::{choose, clock_error, place, small_clock_parts, Timetable, LIGHT, SPIN};
use crate::recording::Moment;
use crate::walk::Signal;

// `rough` is where we think we are. The air needs to know how high each satellite stands.
pub fn signals(moment: &Moment, timetables: &[Timetable], rough: Option<Place>) -> Vec<Signal> {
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
            distance -= air::lower(height) + air::upper(to_spot(me), height, east.atan2(north), moment.time);
        }
        signals.push(Signal { satellite: heard.satellite, from, distance });
    }
    signals
}
