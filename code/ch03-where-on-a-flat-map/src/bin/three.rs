#[derive(Clone, Copy)]
struct Spot {
    east: f64,
    north: f64,
}

const HORN: Spot = Spot { east: 0.0, north: 0.0 };
const BELL: Spot = Spot { east: 1700.0, north: 0.0 };
const FERRY: Spot = Spot { east: 1092.0, north: -84.0 };

fn distance(a: Spot, b: Spot) -> f64 {
    let east = b.east - a.east;
    let north = b.north - a.north;
    (east * east + north * north).sqrt()
}

fn miss(spot: Spot) -> f64 {
    let horn = (distance(spot, HORN) - 1020.0).abs();
    let bell = (distance(spot, BELL) - 1360.0).abs();
    let ferry = (distance(spot, FERRY) - 1020.0).abs();
    horn + bell + ferry
}

fn main() {
    let mut best = HORN;

    for east in 0..=1700 {
        for north in -1000..=1000 {
            let spot = Spot { east: east as f64, north: north as f64 };
            if miss(spot) < miss(best) {
                best = spot;
            }
        }
    }

    println!("best spot: {} east, {} north", best.east, best.north);
    println!("the rings miss it by {:.1} metres", miss(best));
}
