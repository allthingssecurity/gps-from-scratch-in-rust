fn main() {
    let east: f64 = 300.0; // our guess, from the horn
    let north: f64 = 400.0;
    let measured = 550.0; // what the sound told us

    let far = (east * east + north * north).sqrt();
    let miss = measured - far;
    let step_east = miss * east / far;
    let step_north = miss * north / far;

    println!("the guess is {far} metres from the horn, so we miss by {miss}");
    println!("step {step_east} east and {step_north} north");
}
