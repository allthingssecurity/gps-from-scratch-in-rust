use std::fs;

fn ring(east: f64, north: f64, distance: f64, colour: &str) -> String {
    let down = 1500.0 - north;
    let line = format!("fill='none' stroke='{colour}' stroke-width='6'");
    format!("<circle cx='{east}' cy='{down}' r='{distance}' {line}/>\n")
}

fn dot(east: f64, north: f64, colour: &str) -> String {
    let down = 1500.0 - north;
    format!("<circle cx='{east}' cy='{down}' r='24' fill='{colour}'/>\n")
}

fn main() {
    let mut picture = String::from("<svg xmlns='http://www.w3.org/2000/svg' viewBox='-1100 0 4300 3000'>\n");
    picture += "<rect x='-1100' y='0' width='4300' height='1500' fill='#e8f3ec'/>\n";
    picture += "<rect x='-1100' y='1500' width='4300' height='1500' fill='#e6f1fa'/>\n";

    picture += &ring(0.0, 0.0, 1020.0, "#125a96");
    picture += &ring(1700.0, 0.0, 1360.0, "#1f6b45");
    picture += &ring(1092.0, -84.0, 1020.0, "#17322a");

    picture += &dot(0.0, 0.0, "#125a96");
    picture += &dot(1700.0, 0.0, "#1f6b45");
    picture += &dot(1092.0, -84.0, "#17322a");
    picture += &dot(612.0, 816.0, "#c2185b");

    picture += "</svg>\n";
    fs::write("map.svg", picture).expect("could not write map.svg");
    println!("wrote map.svg");
}
