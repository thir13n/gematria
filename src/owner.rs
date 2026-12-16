//! For the owner's account only: who is playing, and Overtones for testing. The server decides who that is.
use crate::app::{app, fmt, App};
use crate::board::ask;
use crate::studio::OT;
use crate::ui::{doc, esc, Sheet, CLOSE};
use serde::Deserialize;
use serde_json::json;
use wasm_bindgen_futures::spawn_local;

#[derive(Deserialize, Clone)]
struct Player { name: String, made: f64, at: f64, map: u32, rank: u32, perfect: u32, draws: u32 }
#[derive(Deserialize)]
struct Granted { vault: Option<crate::vault::Vault> }
#[derive(Deserialize, Clone)]
struct Players { count: u32, players: Vec<Player> }
fn day(at: f64) -> String { if at == 0.0 { return "never".into() } let d = (js_sys::Date::now() - at) / 86_400_000.0; if d < 0.04 { "just now".into() } else if d < 1.0 { format!("{:.0} h ago", d * 24.0) } else { format!("{d:.0} days ago") } }

impl App {
    pub fn owner_sheet(&mut self) {
        self.show(Sheet::Owner, &format!(r#"<div class="hd"><h2>Owner</h2><span class="otv num">{OT}<span id="own-ot">{}</span></span>{CLOSE}</div><p>Only your account sees this.</p><h3>Add Overtones</h3><div class="row">{}</div><h3>Players</h3><div id="plist"><p>Counting…</p></div>"#, fmt(self.sv.ot as f64), [100, 1000, 10_000].map(|n| format!(r#"<button class="btn alt" data-a="grant" data-n="{n}">+{}</button>"#, fmt(n as f64))).concat()));
        spawn_local(async {
            let r = ask::<Players>("owner", json!({})).await;
            let Some(at) = doc().get_element_by_id("plist") else { return };
            at.set_inner_html(&match r {
                Err(o) => format!("<p>{}</p>", esc(&o.say())),
                Ok(p) => format!(r#"<p><b>{}</b> account{}. Guests who never made one are not counted.</p><ul class="plist">{}</ul>"#, p.count, if p.count == 1 { "" } else { "s" }, p.players.iter().map(|p| format!(r#"<li><b>{}</b><span>Map {}, rank {}, {} perfect, {} draws</span><small>Joined {}. Last saved {}.</small></li>"#, esc(&p.name), p.map, p.rank, p.perfect, p.draws, day(p.made), day(p.at))).collect::<String>()),
            });
        });
    }
    /// The server says yes or no, and adds them to what the account holds
    pub fn grant(&mut self, n: u32) {
        spawn_local(async move {
            let r = ask::<Granted>("grant", json!({ "n": n })).await;
            app(|a| match r {
                Ok(g) => { if let Some(v) = g.vault { a.settled_in(&v) } crate::ui::text("own-ot", &fmt(a.sv.ot as f64)); a.toast(&format!("{} Overtones added.", fmt(n as f64))) }
                Err(o) => a.toast(&o.say()),
            });
        });
    }
}
