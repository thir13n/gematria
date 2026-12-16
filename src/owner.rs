//! For the owner's account only: who is playing, and Overtones for testing. The server decides who that is.
use crate::app::{app, fmt, App};
use crate::audio::Cue;
use crate::board::ask;
use crate::studio::OT;
use crate::ui::{doc, el, esc, Sheet, CLOSE, STAR};
use serde::Deserialize;
use serde_json::json;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Element, HtmlElement, HtmlInputElement};

#[derive(Deserialize, Clone)]
pub struct Player { id: String, name: String, owner: bool, banned: bool, ot: f64, stars: f64, made: f64, at: f64, map: u32, rank: u32, perfect: u32, draws: u32 }
#[derive(Deserialize)]
struct Granted { vault: Option<crate::vault::Vault> }
#[derive(Deserialize, Clone)]
struct Players { count: u32, players: Vec<Player> }
fn day(at: f64) -> String { if at == 0.0 { return "never".into() } let d = (js_sys::Date::now() - at) / 86_400_000.0; if d < 0.04 { "just now".into() } else if d < 1.0 { format!("{:.0} h ago", d * 24.0) } else { format!("{d:.0} days ago") } }
/// How long the ban button has to be held, in seconds
const HOLD: f64 = 5.0;
fn back(to: &str, say: &str) -> String { format!(r#"<button class="x" data-a="{to}" aria-label="{say}"><svg viewBox="0 0 24 24"><path d="M15 4l-8 8 8 8" fill="none"/></svg></button>"#) }

impl App {
    /// The way in is only there for the owner, and so is any speed but one
    pub fn owner_button(&mut self) {
        let on = self.cloud.owner();
        if !on { self.sv.set.speed = 1 }
        let s = self.sv.set.speed;
        crate::ui::text("spd", &if s > 1 { format!("{s}×") } else { "Owner".into() });
        let b: Element = el("bOwn");
        let _ = b.class_list().toggle_with_force("fast", s > 1);
        crate::ui::shown("bOwn", on);
    }
    pub fn set_speed(&mut self, v: u32) {
        if ![1, 2, 4, 8].contains(&v) { return }
        self.sv.set.speed = v;
        self.owner_button();
    }
    pub fn owner_sheet(&mut self) {
        if !self.cloud.owner() { return }
        if self.playing && !self.paused { self.paused = true; let _ = self.audio.el.pause(); }
        let held = doc().get_element_by_id("gnum").map(|e| e.unchecked_into::<HtmlInputElement>().value()).unwrap_or("1000".into());
        let speeds: String = [1, 2, 4, 8].map(|n| format!(r#"<button data-a="speed" data-n="{n}" aria-pressed="{}">{n}×</button>"#, n == self.sv.set.speed)).concat();
        self.show(Sheet::Owner, &format!(r#"<div class="hd"><h2>Owner</h2><span class="otv num">{OT}<span id="own-ot">{}</span></span>{CLOSE}</div><p>Only your account sees this.</p><h3>Game speed</h3><div class="tabs" role="group" aria-label="Game speed">{speeds}</div><h3>Add Overtones</h3><div class="give"><label class="field" for="gnum">Amount<input id="gnum" type="number" inputmode="numeric" min="1" max="1000000" step="1" value="{}"></label><button class="btn gold" data-a="grant">Add</button></div><h3>Players</h3><button class="btn alt wide" data-a="players">View player list</button>"#, fmt(self.sv.ot as f64), esc(&held)));
    }
    /// Add what is in the box. The server says yes or no, and adds them to what the account holds.
    pub fn grant(&mut self) {
        let typed = el::<HtmlInputElement>("gnum").value();
        let Some(n) = typed.trim().parse::<u32>().ok().filter(|n| (1..=1_000_000).contains(n)) else { return self.toast("Pick an amount from 1 to 1,000,000.") };
        spawn_local(async move {
            let r = ask::<Granted>("grant", json!({ "n": n })).await;
            app(|a| match r {
                Ok(g) => { if let Some(v) = g.vault { a.settled_in(&v) } if a.sheet == Some(Sheet::Owner) { crate::ui::text("own-ot", &fmt(a.sv.ot as f64)) } a.toast(&format!("{} Overtones added.", fmt(n as f64))) }
                Err(o) => a.toast(&o.say()),
            });
        });
    }
    // ---- players ----
    pub fn players_sheet(&mut self) {
        if !self.cloud.owner() { return }
        self.show(Sheet::Players, &format!(r#"<div class="hd">{}<h2>Players</h2>{CLOSE}</div><div id="plist"><p>Loading…</p></div>"#, back("owner", "Back to the owner page")));
        self.ask_players("owner", json!({}), "");
    }
    /// Ask the server for the list, or for a change to someone on it, and show what comes back
    fn ask_players(&mut self, path: &'static str, body: serde_json::Value, done: &str) {
        let done = done.to_string();
        spawn_local(async move {
            let r = ask::<Players>(path, body).await;
            app(|a| match r {
                Ok(p) => { a.players = p.players; a.list_players(p.count); if !done.is_empty() { a.toast(&done) } }
                Err(o) => { if a.players.is_empty() { if let Some(at) = doc().get_element_by_id("plist") { at.set_inner_html(&format!("<p>{}</p>", esc(&o.say()))) } } a.toast(&o.say()) }
            });
        });
    }
    fn list_players(&mut self, count: u32) {
        if self.sheet != Some(Sheet::Players) { return }
        let Some(at) = doc().get_element_by_id("plist") else { return };
        let rows: String = self.players.iter().enumerate().map(|(i, p)| {
            let b = |a: &str, class: &str, t: &str| format!(r#"<button class="btn {class}" data-a="{a}" data-i="{i}" aria-label="{t}: {}">{t}</button>"#, esc(&p.name));
            let tag = if p.owner { "<i>You</i>" } else if p.banned { r#"<i class="out">Banned</i>"# } else { "" };
            let does = b("p-name", "alt", "Rename") + &b("p-gift", "alt", "Gift 500") + &if p.owner { String::new() } else if p.banned { b("p-unban", "alt", "Unban") } else { b("p-ban", "bad", "Ban") };
            format!(r#"<li><div class="pn"><b>{}</b>{tag}</div><span>Map {}, rank {}</span><span class="cur num"><span aria-label="Overtones">{OT}{}</span><span aria-label="Starlight">{STAR}{}</span></span><small>{} of 9 perfect, {} draws. Joined {}, last saved {}.</small><div class="does">{does}</div></li>"#, esc(&p.name), p.map, p.rank, fmt(p.ot), fmt(p.stars), p.perfect, p.draws, day(p.made), day(p.at))
        }).collect();
        let sheet: Element = el("sheet");
        let y = sheet.scroll_top();
        at.set_inner_html(&format!(r#"<p><b>{count}</b> account{}{}. Guests are not listed.</p><ul class="plist">{rows}</ul>"#, if count == 1 { "" } else { "s" }, if count as usize > self.players.len() { format!(", showing the {} who saved last", self.players.len()) } else { String::new() }));
        sheet.set_scroll_top(y);
    }
    /// A button beside someone on the list
    pub fn player_action(&mut self, what: &str, i: usize) {
        let Some(p) = self.players.get(i).cloned() else { return };
        let (how, done) = match what {
            "p-name" => ("rename", format!("{} has a new name.", p.name)),
            "p-gift" => ("gift", format!("500 Overtones sent to {}.", p.name)),
            "p-unban" => ("unban", format!("{} can sign in again.", p.name)),
            _ => return self.ban_sheet(p),
        };
        self.ask_players("player", json!({ "id": p.id, "do": how }), &done);
    }
    fn ban_sheet(&mut self, p: Player) {
        self.held = None;
        self.show(Sheet::Ban, &format!(r#"<div class="hd">{}<h2>Ban player?</h2>{CLOSE}</div><p><b>{}</b> will be banned. They are signed out on every device, taken off this week’s leaderboard, and can’t sign back in. Their progress is kept, so you can undo this from the player list.</p><button class="btn bad wide hold" id="hold"><i></i><span id="holdt">Hold for 5 seconds to ban</span></button><button class="btn alt wide" data-a="players">Cancel</button>"#, back("players", "Back to the player list"), esc(&p.name)));
        self.target = Some(p);
    }
    pub fn hold_start(&mut self) { if self.sheet == Some(Sheet::Ban) && self.target.is_some() { self.held = Some(0.0) } }
    pub fn hold_stop(&mut self) { if self.held.take().is_some() && self.sheet == Some(Sheet::Ban) { self.hold_show(0.0, "Hold for 5 seconds to ban") } }
    fn hold_show(&mut self, part: f64, say: &str) {
        let b: HtmlElement = el("hold");
        let _ = b.style().set_property("--h", &format!("{part:.3}"));
        self.put("holdt", say.to_string());
    }
    /// Every frame: only an unbroken five seconds counts
    pub fn hold_tick(&mut self, dt: f64) {
        let Some(t) = self.held else { return };
        if self.sheet != Some(Sheet::Ban) { self.held = None; return }
        let t = t + dt;
        if t < HOLD { self.held = Some(t); return self.hold_show(t / HOLD, &format!("Keep holding: {:.0}", (HOLD - t).ceil())) }
        self.held = None;
        let Some(p) = self.target.take() else { return };
        self.cue(Cue::Buy, -3);
        self.players_sheet();
        self.ask_players("player", json!({ "id": p.id, "do": "ban" }), &format!("{} is banned.", p.name));
    }
}
