//! Progress, kept in this browser.
use crate::maps::STEP;
use crate::weekly::{seed_for, week_of, Plant};
use crate::sim::{fan_mult, fans_at, legacy, Crew, Tower, SLOTS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const KEY: &str = "gematria.save.v1";
const OLD_KEY: &str = "kanade.save.v1";

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct Rank { pub cur: u32, pub best: u32 }
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings { pub auto: bool, pub chorus: bool, pub music: f64, pub sfx: f64, pub shake: f64, pub sync: f64, pub calm: bool, pub speed: u32, pub next: bool, pub tune: bool, /// shows the speed button, which is only for trying things out
    pub testing: bool }
impl Default for Settings { fn default() -> Self { Self { auto: false, chorus: true, music: 80.0, sfx: 45.0, shake: 60.0, sync: 0.0, calm: false, speed: 1, next: true, tune: true, testing: false } } }
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Save { pub gold: f64, pub total: f64, /// followers, and times reborn
    pub fans: f64, pub tours: u32, /// maps climbed by Rebirth: every song starts on this one
    pub maps: u32, pub heart: u32, #[serde(deserialize_with = "any_size")] pub crew: Crew, pub gyro: [u8; 3], pub ranks: BTreeMap<String, Rank>, pub un: usize, pub rate: f64, pub last: f64, pub song: String, pub set: Settings, /// this player's own seed, the week's map, and maps from weeks gone by
    pub seed: u32, pub plant: Plant, pub garden: Vec<Plant>, /// how many times this browser has saved, so the account can tell which save came last
    pub n: u64 }
/// What a challenge sets aside: it starts everyone from nothing and gives it all back after
pub struct Bag { gold: f64, total: f64, fans: f64, maps: u32, heart: u32, crew: Crew, gyro: [u8; 3] }
impl Default for Save { fn default() -> Self { Self { gold: 0.0, total: 0.0, fans: 0.0, tours: 0, maps: 0, heart: 1, crew: [None; SLOTS], gyro: [0; 3], ranks: BTreeMap::new(), un: 0, rate: 0.0, last: 0.0, song: "dreaming".into(), set: Settings::default(), seed: 0, plant: Plant::default(), garden: vec![], n: 0 } } }

/// Saves from when a stage had fewer circles still open
fn any_size<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Crew, D::Error> { let v = Vec::<Option<Tower>>::deserialize(d)?; let mut c = [None; SLOTS]; for (a, b) in c.iter_mut().zip(v) { *a = b } Ok(c) }

fn store() -> Option<web_sys::Storage> { web_sys::window()?.local_storage().ok()? }
impl Save {
    pub fn load(calm: bool) -> Self {
        let read = |k: &str| store()?.get_item(k).ok()?.and_then(|s| serde_json::from_str::<Save>(&s).ok());
        read(KEY).or_else(|| read(OLD_KEY)).unwrap_or_else(|| Save { set: Settings { calm, ..Default::default() }, ..Default::default() }).tidy()
    }
    /// Bring a save from anywhere, or any time, up to date
    pub fn tidy(mut self) -> Self {
        let s = &mut self;
        s.un = s.un.min(8);
        // songs added since this save: whoever has cleared the old last stage goes straight on
        if s.un == 5 && s.ranks.get("techno").is_some_and(|r| r.best > 0) { s.un = 6 }
        if !s.set.testing || ![1, 2, 4, 8].contains(&s.set.speed) { s.set.speed = 1 }
        s.heart = s.heart.max(1);
        for c in s.crew.iter_mut().flatten() { c.lvl = c.lvl.max(1); if c.tal.iter().any(|t| *t > 3) || c.tal.iter().map(|t| *t as u32).sum::<u32>() > c.points() { c.tal = [0; 3] } }
        s.gyro = s.gyro.map(|g| g.min(3));
        while s.seed == 0 { s.seed = (js_sys::Math::random() * u32::MAX as f64) as u32 }
        s.season();
        self
    }
    pub fn store(&mut self) {
        self.last = js_sys::Date::now();
        self.n += 1;
        self.keep()
    }
    /// Write it down as it is
    pub fn keep(&self) { if let (Some(st), Ok(j)) = (store(), serde_json::to_string(self)) { let _ = st.set_item(KEY, &j); } }
    /// Nothing worth keeping yet
    pub fn blank(&self) -> bool { self.total == 0.0 && self.tours == 0 && self.plant.tries == 0 && self.garden.is_empty() }
    /// Sound and display settings suit a device, not a person, so they stay behind
    pub fn for_cloud(&self) -> serde_json::Value { serde_json::to_value(Save { set: Settings::default(), ..self.clone() }).unwrap_or_default() }
    /// When the week turns, last week's map goes to the garden and a new seed is planted
    pub fn season(&mut self) {
        let w = week_of(js_sys::Date::now());
        if self.plant.week == w { return }
        if self.plant.tries > 0 { self.garden.insert(0, self.plant.clone()); self.garden.truncate(52) }
        self.plant = Plant { week: w, seed: seed_for(self.seed, w), ..Default::default() };
    }
    pub fn swap(&mut self, b: &mut Bag) {
        use std::mem::swap;
        swap(&mut self.gold, &mut b.gold); swap(&mut self.total, &mut b.total); swap(&mut self.fans, &mut b.fans); swap(&mut self.maps, &mut b.maps);
        swap(&mut self.heart, &mut b.heart); swap(&mut self.crew, &mut b.crew); swap(&mut self.gyro, &mut b.gyro);
    }
    pub fn fresh_bag(gold: f64) -> Bag { Bag { gold, total: 0.0, fans: 0.0, maps: 0, heart: 1, crew: [None; SLOTS], gyro: [0; 3] } }
    pub fn erase() { if let Some(s) = store() { let _ = s.remove_item(KEY); let _ = s.remove_item(OLD_KEY); } }
    pub fn rank(&mut self, id: &str) -> &mut Rank { let cur = self.first_rank(); self.ranks.entry(id.into()).or_insert(Rank { cur, best: 0 }) }
    /// Where every song on the current map begins
    pub fn first_rank(&self) -> u32 { self.maps * STEP + 1 }
    /// The map a Rebirth would lead to, once a trial beyond this one has been cleared
    pub fn ready(&self) -> Option<u32> { let k = self.ranks.values().map(|r| r.best / STEP).max().unwrap_or(0); (k > self.maps).then_some(k) }
    /// What a Rebirth would bring: followers gained, and damage after it
    pub fn rebirth_gain(&self, to: u32) -> (f64, f64) { let f = fans_at(to) - fans_at(self.maps); (f, fan_mult(self.fans + f)) }
    /// Let go of everything built, and start the next map far stronger. `pay` is the first song's.
    pub fn reborn(&mut self, to: u32, pay: f64) {
        let (f, mult) = self.rebirth_gain(to);
        self.fans += f;
        self.tours += 1;
        self.maps = to;
        (self.gold, self.total, self.rate, self.heart, self.crew, self.gyro) = (legacy(to, pay, mult), 0.0, 0.0, 1, [None; SLOTS], [0; 3]);
        let first = self.first_rank();
        for r in self.ranks.values_mut() { r.cur = first }
    }
    pub fn mult(&self) -> f64 { fan_mult(self.fans) }
    pub fn hired(&self) -> usize { self.crew.iter().flatten().count() }
}
