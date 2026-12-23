const LIGHT: f64 = 299_792_458.0; // metres in one second

fn distance(speed: f64, sent: f64, heard: f64) -> f64 {
    speed * (heard - sent)
}

fn main() {
    let right = distance(LIGHT, 0.0, 0.07);

    for slip in [0.001, 0.000_001, 0.000_000_001] {
        let wrong = distance(LIGHT, 0.0, 0.07 + slip);
        let error = wrong - right;
        println!("clock fast by {slip:.9} s: wrong by {error:.1} metres");
    }
}
