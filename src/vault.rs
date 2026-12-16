//! Signed in, the collection lives on the server. What happens here happens at once, is written in a list, and the list
//! is sent; the server does the same things by its own rules and answers with what is really owned. Draws are its alone.
use crate::app::{app, window, App};
use crate::board::{ask, send, Oops};
use crate::forms::{Item, Luck};
use crate::save::Save;
use crate::ui::Sheet;
use serde::{Deserialize, Serialize};
use serde_json::json;
use wasm_bindgen_futures::spawn_local;

const KEY: &str = "gematria.ledger.v1";
/// As many as go in one letter
const MOST: usize = 250;

/// Something done while signed in. The server is told; `pay` is only what it meant here.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Deed { Make { tool: u8, id: u8, used: Vec<(u8, u32)> }, Split { id: u8 }, Skin { id: u8 }, /// `n` is taken: every line is numbered
    Sell { tool: u8, id: u8, count: u32 }, Song { song: String, rank: u32, win: bool, #[serde(default)] pay: u32 }, Rebirth { to: u32, #[serde(default)] pay: u32 } }
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Line { n: u64, #[serde(flatten)] deed: Deed }
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Ledger { /// whose it is, and how many things have ever been written in it
    who: String, n: u64, lines: Vec<Line>, #[serde(skip)] busy: bool, /// the account's collection has been seen since the page opened
    #[serde(skip)] pub known: bool }
#[derive(Deserialize, Clone)]
pub struct Vault { own: Vec<u32>, notes: Vec<u32>, gear: Vec<u32>, ot: u32, #[serde(default)] gifts: u32, #[serde(default)] skins: Vec<u8>, luck: [(u32, u32, u32); 3] }
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Prize { pub week: u32, pub tier: usize, pub place: u32, pub of: u32, pub prize: u32, pub now: usize }
#[derive(Deserialize, Clone, Debug, Default)]
pub struct League { pub tier: usize, #[serde(default)] pub last: Option<Prize> }

fn storage() -> Option<web_sys::Storage> { window().local_storage().ok()? }
impl Ledger {
    pub fn load() -> Self { storage().and_then(|s| s.get_item(KEY).ok()?).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
    fn store(&self) { if let (Some(s), Ok(j)) = (storage(), serde_json::to_string(self)) { let _ = s.set_item(KEY, &j); } }
    /// A list left by somebody else is nobody's now
    pub fn belongs(&mut self, who: &str) { if self.who != who { self.lines.clear(); self.who = who.into(); self.store() } }
    pub fn forget(&mut self) { *self = Ledger { n: self.n, ..Default::default() }; self.store() }
}
/// Put the server's word in place of this device's
fn adopt(s: &mut Save, v: &Vault) {
    (s.own, s.notes, s.gear, s.ot) = (v.own.clone(), v.notes.clone(), v.gear.clone(), v.ot);
    s.skins = v.skins.clone();
    for (l, k) in [&mut s.luck, &mut s.quill, &mut s.foundry].into_iter().zip(v.luck) { *l = Luck { dice: l.dice, pulls: k.0, blue: k.1, purple: k.2 } }
}
/// Do again what the server has not heard of yet
fn redo(s: &mut Save, d: &Deed) {
    match d {
        Deed::Make { tool, id, used } => {
            let have = match tool { 0 => &mut s.own, 1 => &mut s.notes, _ => &mut s.gear };
            if used.iter().all(|(p, n)| have.get(*p as usize).is_some_and(|h| h >= n)) { for (p, n) in used { have[*p as usize] -= n } have[*id as usize] += 1 }
        }
        Deed::Split { id } => if s.own[*id as usize] > 0 { if let Some(parts) = crate::forms::split(*id) { s.own[*id as usize] -= 1; for (p, n) in parts { s.own[p as usize] += n } } },
        Deed::Skin { id } => if s.ot >= crate::forms::SKIN && !s.skins.contains(id) { s.ot -= crate::forms::SKIN; s.skins.push(*id) },
        Deed::Song { pay, .. } | Deed::Rebirth { pay, .. } => s.ot += pay,
        // the starlight for a shape was paid here, once, when it was sold
        Deed::Sell { tool, id, count } => { let gold = s.gold; s.sell(*tool, *id, *count); s.gold = gold }
    }
}

impl App {
    /// Write down something that has just been done, and send it on
    pub fn deed(&mut self, d: Deed) {
        if !self.cloud.signed_in() { return }
        self.ledger.n += 1;
        self.ledger.lines.push(Line { n: self.ledger.n, deed: d });
        self.ledger.store();
        self.vault_sync();
    }
    /// Tell the server everything new, and take its word for the rest
    pub fn vault_sync(&mut self) {
        if !self.cloud.signed_in() || self.ledger.busy || self.wiped { return }
        self.ledger.belongs(&self.cloud.meta.id);
        self.ledger.busy = true;
        let body = self.letter();
        spawn_local(async move {
            let r = ask::<Answer>("vault", body).await;
            app(|a| { a.ledger.busy = false; match r { Ok(r) => a.vault_answer(r), Err(o) if o.status == 401 => a.signed_out(), Err(_) => {} } });
        });
    }
    /// The page may be going
    pub fn vault_last(&mut self) { if self.cloud.signed_in() && !self.ledger.lines.is_empty() && self.ledger.who == self.cloud.id() { let body = self.letter(); spawn_local(async move { let _ = send::<serde_json::Value>("vault", body, true).await; }) } }
    pub fn letter(&self) -> serde_json::Value {
        let lines: Vec<&Line> = self.ledger.lines.iter().take(MOST).collect();
        // what a new account brings along; the server only looks at it once
        let bring = if self.ledger.known { json!(null) } else { let s = &self.sv; json!({ "own": s.own, "notes": s.notes, "gear": s.gear, "ot": s.ot, "luck": s.luck, "quill": s.quill, "foundry": s.foundry, "ranks": s.ranks, "maps": self.home.as_ref().map_or(s.maps, |b| b.maps()) }) };
        json!({ "device": self.cloud.meta.device, "ops": lines, "bring": bring })
    }
    fn vault_answer(&mut self, r: Answer) {
        self.ledger.lines.retain(|l| l.n > r.told);
        self.ledger.n = self.ledger.n.max(r.told);
        self.ledger.known = true;
        self.ledger.store();
        let moved = self.league.tier != r.league.tier;
        self.league = r.league;
        self.cloud.set_tier(self.league.tier);
        self.settled_in(&r.vault);
        if !self.ledger.lines.is_empty() { self.vault_sync() }
        // news of last week, once
        if let Some(p) = self.league.last.clone().filter(|p| p.week > self.sv.told) {
            self.sv.told = p.week;
            self.save();
            self.toast(&format!("{} Overtones for coming {} in {} last week.", p.prize, crate::app::nth(p.place), crate::weekly::LEAGUES[p.tier].0));
        } else if moved && self.sheet == Some(Sheet::Week) { self.week_sheet() }
    }
    /// The collection as the server has it, with anything it has yet to hear of on top
    pub fn settled_in(&mut self, v: &Vault) {
        let all = |s: &Save| (s.own.clone(), s.notes.clone(), s.gear.clone(), s.ot, s.skins.clone());
        let was = all(&self.sv);
        if v.gifts > self.sv.gifts { let n = v.gifts - self.sv.gifts; self.toast(&format!("You’ve been given {} Overtones!", crate::app::fmt(n as f64))) }
        self.sv.gifts = v.gifts;
        adopt(&mut self.sv, v);
        for l in &self.ledger.lines.clone() { redo(&mut self.sv, &l.deed) }
        if was == all(&self.sv) { return }
        self.sv.settle();
        crate::forms::wear(self.sv.skin);
        if let Some(r) = &mut self.run { if self.home.is_none() { (r.music, r.worn) = (self.sv.music(), self.sv.worn()) } }
        self.save();
        if let Some(Sheet::Studio(t)) = self.sheet { self.studio_stay(t) }
    }
    /// Draw with a tool: here for a guest, on the server for an account. `show` gets what came.
    /// `stars` pays with starlight, which this device keeps. The server only checks that it could have been earned.
    pub fn pull(&mut self, tool: u8, n: u32, stars: bool, show: fn(&mut App, Vec<Item>, Vec<bool>)) {
        if self.home.is_some() || n == 0 || (!stars && self.sv.ot < n * crate::forms::DRAW) { return }
        let price = if stars { n as f64 * crate::forms::STARS } else { 0.0 };
        if self.sv.gold < price { return }
        let could: Vec<bool> = (0..crate::forms::ITEMS as u8).map(|i| crate::forms::can(&self.sv.own, i)).collect();
        if !self.cloud.signed_in() {
            let got = match tool { 0 if stars => self.sv.buy(n), 0 => self.sv.draw(n), 1 => self.sv.quill(n), _ => self.sv.cast(n) };
            if got.is_empty() { return }
            // written down before it is shown, so there is no drawing again by reloading
            self.save();
            return show(self, got, could);
        }
        if self.ledger.busy || !self.ledger.known || !self.ledger.lines.is_empty() { self.vault_sync(); return self.toast("Catching up with your account. Try again in a moment.") }
        self.ledger.busy = true;
        // set aside now, so nothing else spends it meanwhile
        self.sv.gold -= price;
        spawn_local(async move {
            let r = ask::<Drawn>("draw", json!({ "tool": tool, "n": n, "stars": stars, "device": app(|a| a.cloud.meta.device.clone()) })).await;
            app(|a| {
                a.ledger.busy = false;
                match r {
                    Ok(d) if !d.got.is_empty() => { a.settled_in(&d.vault); a.sv.drawn(tool, &d.got); a.save(); show(a, d.got, could) }
                    Ok(d) => { a.sv.gold += price; a.settled_in(&d.vault) }
                    Err(o) => { a.sv.gold += price; a.refused(o) }
                }
                if !a.ledger.lines.is_empty() { a.vault_sync() }
            });
        });
    }
    fn refused(&mut self, o: Oops) { if o.status == 401 { return self.signed_out() } self.toast(&if o.status == 0 { "Draws need a connection while you are signed in.".into() } else { o.say() }) }
}
#[derive(Deserialize)]
struct Answer { vault: Vault, told: u64, league: League }
#[derive(Deserialize)]
struct Drawn { vault: Vault, got: Vec<u8> }
