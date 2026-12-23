// Shows a file of dots on a street map, in your own browser.
//     cargo run -q -- ../ch05-a-round-earth/dots.geojson
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::{env, fs};

const PAGE: &str = include_str!("page.html");

fn main() {
    let file = env::args().nth(1).expect("tell me which file of dots to show");
    fs::metadata(&file).expect("I can't find that file");
    let door = TcpListener::bind("127.0.0.1:8080").expect("port 8080 is busy: close the other map first");
    println!("open http://localhost:8080 in your browser, and press Ctrl+C here to stop");

    for visitor in door.incoming() {
        let Ok(mut visitor) = visitor else { continue };
        let mut asked = String::new();
        if BufReader::new(&visitor).read_line(&mut asked).is_err() {
            continue;
        }
        let (kind, body) = if asked.starts_with("GET /dots.geojson ") {
            ("application/json", fs::read_to_string(&file).unwrap_or_default())
        } else {
            ("text/html; charset=utf-8", PAGE.to_string())
        };
        let head = format!("HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
        let _ = visitor.write_all(head.as_bytes());
        let _ = visitor.write_all(body.as_bytes());
    }
}
