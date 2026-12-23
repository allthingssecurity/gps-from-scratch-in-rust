// Places on and above the Earth.

#[derive(Clone, Copy)]
pub struct Place {
    pub x: f64, // metres from the middle of the Earth
    pub y: f64,
    pub z: f64,
}

#[derive(Clone, Copy)]
pub struct Spot {
    pub lat: f64,    // degrees north
    pub lon: f64,    // degrees east
    pub height: f64, // metres
}

const WIDE: f64 = 6_378_137.0; // metres from the middle to the equator
const SQUASH: f64 = 0.006_694_379_990_14; // how far from a perfect ball

pub fn distance(a: Place, b: Place) -> f64 {
    let x = b.x - a.x;
    let y = b.y - a.y;
    let z = b.z - a.z;
    (x * x + y * y + z * z).sqrt()
}

pub fn to_place(spot: Spot) -> Place {
    let (up, out) = spot.lat.to_radians().sin_cos();
    let (east, front) = spot.lon.to_radians().sin_cos();
    let radius = WIDE / (1.0 - SQUASH * up * up).sqrt();
    Place {
        x: (radius + spot.height) * out * front,
        y: (radius + spot.height) * out * east,
        z: (radius * (1.0 - SQUASH) + spot.height) * up,
    }
}

pub fn to_spot(place: Place) -> Spot {
    let across = (place.x * place.x + place.y * place.y).sqrt();
    let mut lat = place.z.atan2(across);
    let mut radius = WIDE;
    for _ in 0..10 {
        radius = WIDE / (1.0 - SQUASH * lat.sin() * lat.sin()).sqrt();
        lat = (place.z + SQUASH * radius * lat.sin()).atan2(across);
    }
    Spot {
        lat: lat.to_degrees(),
        lon: place.y.atan2(place.x).to_degrees(),
        height: across / lat.cos() - radius,
    }
}

// Turns a place round the Earth's axis, as the Earth turns.
pub fn turn(place: Place, angle: f64) -> Place {
    let (s, c) = angle.sin_cos();
    Place { x: place.x * c + place.y * s, y: place.y * c - place.x * s, z: place.z }
}

// How far `to` is east, north and up from `from`, for somebody standing at `from`.
pub fn east_north_up(from: Place, to: Place) -> (f64, f64, f64) {
    let spot = to_spot(from);
    let (up, out) = spot.lat.to_radians().sin_cos();
    let (east, front) = spot.lon.to_radians().sin_cos();
    let (x, y, z) = (to.x - from.x, to.y - from.y, to.z - from.z);
    (
        front * y - east * x,
        out * z - up * front * x - up * east * y,
        out * front * x + out * east * y + up * z,
    )
}
