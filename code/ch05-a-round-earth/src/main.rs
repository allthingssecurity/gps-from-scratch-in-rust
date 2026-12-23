mod dots;
mod earth;

use earth::{distance, to_place, to_spot, Place, Spot};

fn main() {
    let station = Spot {
        lat: 39.0 + 1.0 / 60.0 + 18.22127 / 3600.0,
        lon: -(76.0 + 49.0 / 60.0 + 36.59772 / 3600.0),
        height: 14.636,
    };
    let ours = to_place(station);
    println!("x {:.3}  y {:.3}  z {:.3}", ours.x, ours.y, ours.z);

    let published = Place { x: 1_130_773.546, y: -4_831_253.686, z: 3_994_200.553 };
    println!("we differ by {:.4} metres", distance(ours, published));

    let back = to_spot(ours);
    println!("and back: {:.7} north, {:.7} east, {:.3} up", back.lat, back.lon, back.height);

    dots::save("dots.geojson", &[dots::dot(back, "the station", "#c2185b")]);
}
