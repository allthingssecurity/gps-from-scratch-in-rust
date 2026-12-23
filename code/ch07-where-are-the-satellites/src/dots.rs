// Writes dots and lines that a map can show.
use crate::earth::Spot;

pub fn dot(spot: Spot, name: &str, colour: &str) -> String {
    let (lon, lat) = (spot.lon, spot.lat);
    format!(
        r#"{{"type":"Feature","properties":{{"name":"{name}","colour":"{colour}"}},"geometry":{{"type":"Point","coordinates":[{lon:.7},{lat:.7}]}}}}"#
    )
}

pub fn line(spots: &[Spot], name: &str, colour: &str) -> String {
    let mut points = Vec::new();
    for spot in spots {
        points.push(format!("[{:.4},{:.4}]", spot.lon, spot.lat));
    }
    let points = points.join(",");
    format!(
        r#"{{"type":"Feature","properties":{{"name":"{name}","colour":"{colour}"}},"geometry":{{"type":"LineString","coordinates":[{points}]}}}}"#
    )
}

pub fn save(file: &str, dots: &[String]) {
    let all = dots.join(",\n");
    let text = format!("{{\"type\":\"FeatureCollection\",\"features\":[\n{all}\n]}}\n");
    std::fs::write(file, text).expect("could not write the dots");
    println!("wrote {file}");
}
