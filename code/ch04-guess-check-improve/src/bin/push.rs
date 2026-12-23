#[derive(Clone, Copy)]
struct Spot {
    east: f64,
    north: f64,
}

struct Sound {
    from: Spot,
    distance: f64, // as measured
}

fn distance(a: Spot, b: Spot) -> f64 {
    let east = b.east - a.east;
    let north = b.north - a.north;
    (east * east + north * north).sqrt()
}

fn main() {
    let sounds = [
        Sound { from: Spot { east: 0.0, north: 0.0 }, distance: 1020.0 },
        Sound { from: Spot { east: 1700.0, north: 0.0 }, distance: 1360.0 },
        Sound { from: Spot { east: 1020.0, north: 1360.0 }, distance: 680.0 },
    ];
    let mut me = Spot { east: 850.0, north: 300.0 };

    for round in 0..=20 {
        let mut push = Spot { east: 0.0, north: 0.0 };

        for sound in &sounds {
            let far = distance(sound.from, me);
            let miss = sound.distance - far;
            push.east += miss * (me.east - sound.from.east) / far;
            push.north += miss * (me.north - sound.from.north) / far;
        }

        if [0, 1, 2, 5, 10, 20].contains(&round) {
            println!("round {round:4}: {:6.1} east, {:6.1} north", me.east, me.north);
        }

        me.east += push.east / 3.0;
        me.north += push.north / 3.0;
    }
}
