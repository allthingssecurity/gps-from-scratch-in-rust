// Reads the station's recording.

pub struct Heard {
    pub satellite: u32,
    pub distance: f64, // metres, as measured
}

pub struct Moment {
    pub time: f64, // seconds since Sunday midnight, on the receiver's clock
    pub heard: Vec<Heard>,
}

pub fn number(text: &str) -> f64 {
    text.trim().parse().expect("this should be a number")
}

pub fn read(text: &str) -> Vec<Moment> {
    let mut lines = text.lines();
    while !lines.next().expect("no end of header").contains("END OF HEADER") {}

    let mut moments = Vec::new();
    while let Some(line) = lines.next() {
        let days = number(&line[6..9]) - 25.0; // Sunday was the 25th
        let hours = days * 24.0 + number(&line[9..12]);
        let minutes = hours * 60.0 + number(&line[12..15]);
        let time = minutes * 60.0 + number(&line[15..26]);
        let count = number(&line[29..32]) as usize;

        let mut names = line[32..].to_string();
        if count > 12 {
            names += lines.next().expect("more names").trim();
        }

        let mut heard = Vec::new();
        for i in 0..count {
            let satellite = number(&names[3 * i + 1..3 * i + 3]) as u32;
            let distance = number(lines.next().expect("a distance"));
            heard.push(Heard { satellite, distance });
        }
        moments.push(Moment { time, heard });
    }
    moments
}
