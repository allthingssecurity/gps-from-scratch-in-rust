// Guess, check, improve: the walk from chapter 4, now with x, y and z.
use crate::earth::{distance, Place};

#[derive(Clone, Copy)]
pub struct Signal {
    pub satellite: u32,
    pub from: Place,
    pub distance: f64, // metres, as measured
}

pub struct Answer {
    pub place: Place,
    pub clock: f64, // metres
}

pub fn walk(signals: &[Signal], first_guess: Place) -> Option<Answer> {
    if signals.len() < 4 {
        return None; // four unknowns need four signals
    }
    let count = signals.len() as f64;
    let mut me = first_guess;
    let mut clock = 0.0;

    for _ in 0..100_000 {
        let mut push = Place { x: 0.0, y: 0.0, z: 0.0 };
        let mut clock_push = 0.0;
        for signal in signals {
            let far = distance(signal.from, me);
            let miss = signal.distance - (far + clock);
            push.x += miss / 2.0 * (me.x - signal.from.x) / far;
            push.y += miss / 2.0 * (me.y - signal.from.y) / far;
            push.z += miss / 2.0 * (me.z - signal.from.z) / far;
            clock_push += miss / 2.0;
        }
        me.x += push.x / count;
        me.y += push.y / count;
        me.z += push.z / count;
        clock += clock_push / count;

        let step = push.x.abs() + push.y.abs() + push.z.abs() + clock_push.abs();
        if step / count < 0.0001 {
            return Some(Answer { place: me, clock });
        }
    }
    None
}

// How badly the distances fit the answer, on average, in metres.
pub fn leftover(signals: &[Signal], answer: &Answer) -> f64 {
    let mut total = 0.0;
    for signal in signals {
        let miss = signal.distance - distance(signal.from, answer.place) - answer.clock;
        total += miss.abs();
    }
    total / signals.len() as f64
}
