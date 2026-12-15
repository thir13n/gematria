//! Progress, kept in this browser.
use crate::sim::{fan_mult, Crew, Tower, SLOTS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const KEY: &str = "gematria.save.v1";
const OLD_KEY: &str = "kanade.save.v1";

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct Rank { pub cur: u32, pub best: u32 }
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings { pub auto: bool, pub chorus: bool, pub music: f64, pub sfx: f64, pub shake: f64, pub sync: f64, pub calm: bool, pub speed: u32, pub next: bool, pub tune: bool }
impl Default for Settings { fn default() -> Self { Self { auto: false, chorus: true, music: 80.0, sfx: 45.0, shake: 60.0, sync: 0.0, calm: false, speed: 1, next: true, tune: true } } }
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Save { pub gold: f64, pub total: f64, pub fans: f64, pub tours: u32, pub heart: u32, #[serde(deserialize_with = "any_size")] pub crew: Crew, pub gyro: [u8; 3], pub ranks: BTreeMap<String, Rank>, pub un: usize, pub rate: f64, pub last: f64, pub song: String, pub set: Settings }
impl Default for Save { fn default() -> Self { Self { gold: 0.0, total: 0.0, fans: 0.0, tours: 0, heart: 1, crew: [None; SLOTS], gyro: [0; 3], ranks: BTreeMap::new(), un: 0, rate: 0.0, last: 0.0, song: "dreaming".into(), set: Settings::default() } } }

/// Saves from when a stage had fewer circles still open
fn any_size<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Crew, D::Error> { let v = Vec::<Option<Tower>>::deserialize(d)?; let mut c = [None; SLOTS]; for (a, b) in c.iter_mut().zip(v) { *a = b } Ok(c) }

fn store() -> Option<web_sys::Storage> { web_sys::window()?.local_storage().ok()? }
impl Save {
    pub fn load(calm: bool) -> Self {
        let read = |k: &str| store()?.get_item(k).ok()?.and_then(|s| serde_json::from_str::<Save>(&s).ok());
        let mut s = read(KEY).or_else(|| read(OLD_KEY)).unwrap_or_else(|| Save { set: Settings { calm, ..Default::default() }, ..Default::default() });
        s.un = s.un.min(8);
        // songs added since this save: whoever has cleared the old last stage goes straight on
        if s.un == 5 && s.ranks.get("techno").is_some_and(|r| r.best > 0) { s.un = 6 }
        if ![1, 2, 4, 8].contains(&s.set.speed) { s.set.speed = 1 }
        s.heart = s.heart.max(1);
        for c in s.crew.iter_mut().flatten() { c.lvl = c.lvl.max(1); if c.tal.iter().any(|t| *t > 3) || c.tal.iter().map(|t| *t as u32).sum::<u32>() > c.points() { c.tal = [0; 3] } }
        s.gyro = s.gyro.map(|g| g.min(3));
        s
    }
    pub fn store(&mut self) {
        self.last = js_sys::Date::now();
        if let (Some(st), Ok(j)) = (store(), serde_json::to_string(self)) { let _ = st.set_item(KEY, &j); }
    }
    pub fn erase() { if let Some(s) = store() { let _ = s.remove_item(KEY); let _ = s.remove_item(OLD_KEY); } }
    pub fn rank(&mut self, id: &str) -> &mut Rank { self.ranks.entry(id.into()).or_insert(Rank { cur: 1, best: 0 }) }
    pub fn mult(&self) -> f64 { fan_mult(self.fans) }
    pub fn hired(&self) -> usize { self.crew.iter().flatten().count() }
}
