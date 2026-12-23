const LIGHT: f64 = 299_792_458.0; // metres in one second

struct Answer {
    place: f64, // metres from the first sender
    clock: f64, // metres the clock adds to every distance
}

fn find(first: f64, second: f64, whole: f64) -> Answer {
    let extra = first + second - whole;
    let clock = extra / 2.0;
    let place = first - clock;
    Answer { place, clock }
}

fn main() {
    let whole = LIGHT * 0.010;
    let first = LIGHT * 0.254;
    let second = LIGHT * 0.256;
    let phone = find(first, second, whole);

    println!("first distance, as measured: {:.0} km", first / 1000.0);
    println!("the phone's real place:      {:.0} km", phone.place / 1000.0);
    println!("the phone's clock is fast by {:.3} seconds", phone.clock / LIGHT);
}
