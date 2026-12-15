//! Beat maps for bundled songs: `cargo run --release --example beatmap -- id=song.raw …` (mono f32, 22,050 Hz) prints JSON.
use gematria::analysis::Analyser;
fn main() {
    let mut out = serde_json::Map::new();
    for a in std::env::args().skip(1) {
        let (id, path) = a.split_once('=').expect("id=path");
        let x: Vec<f32> = std::fs::read(path).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        out.insert(id.into(), serde_json::to_value(Analyser::new(x).finish()).unwrap());
    }
    println!("{}", serde_json::Value::Object(out));
}
