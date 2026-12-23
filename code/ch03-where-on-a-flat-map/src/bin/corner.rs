fn main() {
    let east: f64 = 300.0;
    let north: f64 = 400.0;

    let distance = (east * east + north * north).sqrt();

    println!("straight across: {distance} metres");
}
