fn main() {
    let radius = 6_371_000.0; // metres from the middle of the Earth
    let lat: f64 = 39.0; // degrees north
    let lon: f64 = -76.8; // degrees east, so this is west

    let (up, out) = lat.to_radians().sin_cos();
    let (east, front) = lon.to_radians().sin_cos();

    println!("x: {:.0} km", radius * out * front / 1000.0);
    println!("y: {:.0} km", radius * out * east / 1000.0);
    println!("z: {:.0} km", radius * up / 1000.0);
}
