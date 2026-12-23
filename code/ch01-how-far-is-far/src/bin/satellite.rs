const SOUND: f64 = 340.0; // metres in one second
const LIGHT: f64 = 299_792_458.0; // metres in one second

fn distance(speed: f64, sent: f64, heard: f64) -> f64 {
    speed * (heard - sent)
}

fn main() {
    let ferry = distance(SOUND, 0.0, 3.0);
    let satellite = distance(LIGHT, 0.0, 0.07);

    println!("ferry:     {ferry:.0} metres");
    println!("satellite: {:.0} kilometres", satellite / 1000.0);
}
