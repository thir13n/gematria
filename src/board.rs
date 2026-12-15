//! The weekly leaderboard, as the game sees it. Where there is no server, as in a copy opened elsewhere, it stays quiet.
use crate::app::{app, window};
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{RequestInit, Response};

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Row { pub name: [usize; 2], pub tag: u32, pub seed: u32, pub gen: u32, pub score: f64, pub crew: Vec<u8>, pub me: bool }
#[derive(Deserialize, Clone, Debug)]
pub struct Board { pub week: u32, pub rows: Vec<Row>, pub total: u32, pub rank: Option<u32>, pub mine: Option<Row> }
#[derive(Deserialize)]
struct Begun { key: String, run: String }

/// Names come from these two lists, so nobody has to type one and nothing rude can appear
pub const FIRST: [&str; 24] = ["Golden", "Silent", "Neon", "Hollow", "Rising", "Velvet", "Electric", "Crimson", "Distant", "Humming", "Lunar", "Solar", "Spiral", "Amber", "Frozen", "Wandering", "Bright", "Gentle", "Hidden", "Infinite", "Midnight", "Radiant", "Restless", "Woven"];
pub const LAST: [&str; 24] = ["Torus", "Cube", "Lotus", "Comet", "Chorus", "Compass", "Prism", "Lantern", "Cadence", "Orbit", "Fractal", "Mandala", "Octave", "Pillar", "Raven", "Echo", "Fern", "Harp", "Moth", "Nova", "Petal", "Serpent", "Tide", "Wheel"];
pub fn called(n: [usize; 2], tag: u32) -> String { format!("{} {} {tag}", FIRST[n[0] % 24], LAST[n[1] % 24]) }

async fn ask<T: for<'a> Deserialize<'a>>(path: &str, body: serde_json::Value) -> Result<T, JsValue> {
    let o = RequestInit::new();
    o.set_method("POST");
    o.set_body(&body.to_string().into());
    let r: Response = JsFuture::from(window().fetch_with_str_and_init(&format!("/api/{path}"), &o)).await?.unchecked_into();
    let t = JsFuture::from(r.text()?).await?.as_string().unwrap_or_default();
    if !r.ok() { return Err(t.into()) }
    serde_json::from_str(&t).map_err(|e| e.to_string().into())
}
fn key() -> serde_json::Value { app(|a| a.sv.key.clone()).filter(|k| !k.is_empty()).map_or(serde_json::Value::Null, Into::into) }

/// Tell the server a run has begun; without this its score cannot count
pub fn begin(week: u32) {
    spawn_local(async move {
        let r = ask::<Begun>("start", serde_json::json!({ "key": key(), "week": week })).await;
        app(|a| if let Ok(b) = r { a.run_id = Some((week, b.run)); if a.sv.key != b.key { a.sv.key = b.key; a.save() } });
    });
}
#[derive(Serialize)]
pub struct Entry { pub week: u32, pub key: String, pub run: String, pub seed: u32, pub gen: u32, pub score: f64, pub crew: Vec<u8>, pub name: [usize; 2] }
pub fn finish(e: Entry) {
    spawn_local(async move {
        // JSON has one kind of number, but the server insists on whole ones
        let mut v = serde_json::to_value(&e).unwrap();
        v["score"] = (e.score as u64).into();
        let r = ask::<Board>("finish", v).await;
        app(|a| a.ranked(r.ok()));
    });
}
pub fn load(week: u32) {
    spawn_local(async move {
        let r = ask::<Board>("board", serde_json::json!({ "week": week, "key": key() })).await;
        app(|a| a.show_board(r.ok()));
    });
}
pub fn rename(name: [usize; 2], week: u32) {
    spawn_local(async move { if !key().is_null() { let _ = ask::<serde_json::Value>("name", serde_json::json!({ "key": key(), "name": name, "week": week })).await; } load(week) });
}
