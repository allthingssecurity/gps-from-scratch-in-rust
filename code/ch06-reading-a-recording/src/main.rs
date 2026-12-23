mod recording;

fn main() {
    let text = std::fs::read_to_string("../../data/gode-cut.26o").expect("I can't find the recording");
    let moments = recording::read(&text);
    println!("{} moments", moments.len());

    let first = &moments[0];
    println!("the first, {} seconds after Sunday midnight:", first.time);
    for heard in &first.heard {
        println!("  satellite {:2}: {:6.0} km", heard.satellite, heard.distance / 1000.0);
    }

    let mut fewest = first.heard.len();
    let mut most = first.heard.len();
    for moment in &moments {
        fewest = fewest.min(moment.heard.len());
        most = most.max(moment.heard.len());
    }
    println!("never fewer than {fewest} satellites, never more than {most}");
}
