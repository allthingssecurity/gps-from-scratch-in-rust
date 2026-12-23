const SOUND: f64 = 340.0; // metres in one second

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
    let horn = SOUND * 3.0;
    let bell = SOUND * 4.0;
    let maya = find(horn, bell, 1700.0);

    println!("Maya is {} metres from the horn", maya.place);
    println!("her watch adds {} metres to each distance", maya.clock);
    println!("so it is fast by {} seconds", maya.clock / SOUND);
}
