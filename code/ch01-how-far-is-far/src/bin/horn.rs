fn main() {
    let speed = 340.0; // metres in one second
    let sent = 0.0; // the horn sounds
    let heard = 3.0; // Maya hears it

    let travelled = heard - sent;
    let distance = speed * travelled;

    println!("the sound travelled for {travelled} seconds");
    println!("the ferry is {distance} metres away");
}
