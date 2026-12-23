#[derive(Clone, Copy)]
struct Spot {
    east: f64,
    north: f64,
}

struct Sound {
    from: Spot,
    distance: f64, // as measured, with the clock error still in it
}

fn distance(a: Spot, b: Spot) -> f64 {
    let east = b.east - a.east;
    let north = b.north - a.north;
    (east * east + north * north).sqrt()
}

fn main() {
    let sounds = [
        Sound { from: Spot { east: 0.0, north: 0.0 }, distance: 1190.0 },
        Sound { from: Spot { east: 1700.0, north: 0.0 }, distance: 1530.0 },
        Sound { from: Spot { east: 1020.0, north: 1360.0 }, distance: 850.0 },
    ];
    let mut me = Spot { east: 850.0, north: 300.0 };
    let mut clock = 0.0; // metres

    for round in 0..=100 {
        let mut push = Spot { east: 0.0, north: 0.0 };
        let mut clock_push = 0.0;

        for sound in &sounds {
            let far = distance(sound.from, me);
            let miss = sound.distance - (far + clock);
            push.east += miss / 2.0 * (me.east - sound.from.east) / far;
            push.north += miss / 2.0 * (me.north - sound.from.north) / far;
            clock_push += miss / 2.0;
        }

        if [0, 1, 2, 5, 10, 20, 50, 100].contains(&round) {
            println!("round {round:4}: {:6.1} east, {:6.1} north, clock {clock:6.1}", me.east, me.north);
        }

        me.east += push.east / 3.0;
        me.north += push.north / 3.0;
        clock += clock_push / 3.0;
    }
}
