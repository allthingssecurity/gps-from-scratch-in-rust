#[derive(Clone, Copy)]
struct Spot {
    east: f64,
    north: f64,
}

const HORN: Spot = Spot { east: 0.0, north: 0.0 };
const BELL: Spot = Spot { east: 1700.0, north: 0.0 };

fn distance(a: Spot, b: Spot) -> f64 {
    let east = b.east - a.east;
    let north = b.north - a.north;
    (east * east + north * north).sqrt()
}

fn main() {
    for east in 0..=1700 {
        for north in -1000..=1000 {
            let spot = Spot { east: east as f64, north: north as f64 };
            let horn_miss = (distance(spot, HORN) - 1020.0).abs();
            let bell_miss = (distance(spot, BELL) - 1360.0).abs();
            if horn_miss + bell_miss < 0.5 {
                println!("fits: {} east, {} north", spot.east, spot.north);
            }
        }
    }
}
