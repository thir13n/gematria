//! The weekly leaderboard, as the game sees it. Where there is no server, as in a copy opened elsewhere, it stays quiet.
use crate::app::{app, window};
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{RequestInit, Response};

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Row { pub name: String, pub seed: u32, pub gen: u32, pub score: f64, pub crew: Vec<u8>, pub me: bool, /// plays, but takes no place
    #[serde(default)] pub out: bool }
#[derive(Deserialize, Clone, Debug)]
pub struct Board { pub week: u32, pub rows: Vec<Row>, pub total: u32, pub rank: Option<u32>, pub mine: Option<Row>, pub league: crate::vault::League }
#[derive(Deserialize)]
struct Begun { run: String }

/// Why a request failed: the server's answer, or 0 when there was none
pub struct Oops { pub status: u16, pub body: String }
impl Oops {
    /// In words for the player
    pub fn say(&self) -> String {
        #[derive(Deserialize)]
        struct E { error: String }
        serde_json::from_str::<E>(&self.body).map_or_else(|_| "The server could not be reached. Check your connection and try again.".into(), |e| e.error)
    }
    /// There is no server here at all, only the game's files
    pub fn nowhere(&self) -> bool { serde_json::from_str::<serde_json::Value>(&self.body).is_err() }
}
impl From<JsValue> for Oops { fn from(_: JsValue) -> Self { Oops { status: 0, body: String::new() } } }

pub async fn ask<T: for<'a> Deserialize<'a>>(path: &str, body: serde_json::Value) -> Result<T, Oops> { send(path, body, false).await }
/// `last` lets the request outlive the page
pub async fn send<T: for<'a> Deserialize<'a>>(path: &str, body: serde_json::Value, last: bool) -> Result<T, Oops> {
    let o = RequestInit::new();
    o.set_method("POST");
    o.set_body(&body.to_string().into());
    if last { let _ = js_sys::Reflect::set(&o, &"keepalive".into(), &true.into()); }
    let r: Response = JsFuture::from(window().fetch_with_str_and_init(&format!("/api/{path}"), &o)).await?.unchecked_into();
    let body = JsFuture::from(r.text()?).await?.as_string().unwrap_or_default();
    if r.ok() { if let Ok(v) = serde_json::from_str(&body) { return Ok(v) } }
    Err(Oops { status: r.status(), body })
}

/// Tell the server a run has begun; without this its score cannot count
pub fn begin(week: u32) {
    spawn_local(async move { if let Ok(b) = ask::<Begun>("start", serde_json::json!({ "week": week })).await { app(|a| a.run_id = Some((week, b.run))); } });
}
#[derive(Serialize, Clone)]
pub struct Entry { pub week: u32, pub run: String, pub seed: u32, pub gen: u32, pub score: f64, pub crew: Vec<u8>, pub tier: usize }
pub async fn enter(e: &Entry) -> Result<Board, Oops> {
    // JSON has one kind of number, but the server insists on whole ones
    let mut v = serde_json::to_value(e).unwrap_or_default();
    v["score"] = (e.score as u64).into();
    ask("finish", v).await
}
pub fn finish(e: Entry) {
    spawn_local(async move {
        let r = enter(&e).await;
        app(|a| { if r.as_ref().is_err_and(|r| r.status == 401) { a.signed_out(); a.cloud.waiting = Some(e) } a.ranked(r.ok()) });
    });
}
pub fn load(week: u32) {
    spawn_local(async move { let r = ask::<Board>("board", serde_json::json!({ "week": week })).await; app(|a| a.show_board(r.ok())); });
}
