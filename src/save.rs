//! Progress, kept in this browser.
use crate::maps::STEP;
use crate::gear::{self, Piece, PIECES};
use crate::notes::{self, Note, BARS, NOTES};
use crate::weekly::{seed_for, week_of, Plant};
use crate::sim::{fan_mult, fans_at, hire_cost, legacy, Crew, Tower, SLOTS};
use crate::forms::{self, Item, Luck, DRAW, ITEMS, WELCOME};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const KEY: &str = "gematria.save.v2";
/// From before shapes were collected. Left alone, but its settings, seed and weekly maps carry over.
const OLD_KEY: &str = "gematria.save.v1";

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct Rank { pub cur: u32, pub best: u32 }
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings { pub auto: bool, /// Auto leaves the price of a shape unspent
    pub keep: bool, pub chorus: bool, pub music: f64, pub sfx: f64, pub shake: f64, pub sync: f64, pub calm: bool, pub speed: u32, pub next: bool, pub tune: bool }
impl Default for Settings { fn default() -> Self { Self { auto: false, keep: false, chorus: true, music: 80.0, sfx: 45.0, shake: 60.0, sync: 0.0, calm: false, speed: 1, next: true, tune: true } } }
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Save { pub gold: f64, pub total: f64, /// followers, and times reborn
    pub fans: f64, pub tours: u32, /// maps climbed by Rebirth: every song starts on this one
    pub maps: u32, pub heart: u32, #[serde(deserialize_with = "any_size")] pub crew: Crew, pub gyro: [u8; 3], pub ranks: BTreeMap<String, Rank>, pub un: usize, pub rate: f64, pub last: f64, pub song: String, pub set: Settings, /// this player's own seed, the week's map, and maps from weeks gone by
    pub seed: u32, pub plant: Plant, pub garden: Vec<Plant>, /// how many times this browser has saved, so the account can tell which save came last
    pub n: u64, /// how many of each shape are owned, on the map or not; empty in a save from before shapes were collected
    pub own: Vec<u32>, /// the level of each circle, 0 while it is closed. The shape standing there plays at it.
    pub lv: [u32; SLOTS], /// Overtones, which pay for draws, and the state of the dice
    pub ot: u32, pub luck: Luck, /// how many of each note are owned, the bars they are written in, and the Quill's own dice
    pub notes: Vec<u32>, pub bars: [Vec<Note>; BARS], pub quill: Luck, /// Ophanim's gear, the part of the music its clef reads, and the Foundry's dice
    pub gear: Vec<u32>, pub clef: usize, pub foundry: Luck, /// the last week whose league result has been announced
    pub told: u32, /// skins unlocked, form * 3 + which, and the one each form wears, 0 for none
    pub skins: Vec<u8>, pub skin: [u8; 9], /// Overtones given by the owner that the player has been told of
    pub gifts: u32 }
/// What one of these sells for
pub fn price(tool: u8, id: u8) -> f64 { if tool == 0 { forms::worth(id) * forms::SELL } else { notes::worth(id % 8) * forms::SELL_OT as f64 } }
/// What a challenge sets aside: it starts everyone from nothing and gives it all back after
pub struct Bag { gold: f64, total: f64, fans: f64, maps: u32, heart: u32, crew: Crew, gyro: [u8; 3], lv: [u32; SLOTS] }
impl Bag { pub fn maps(&self) -> u32 { self.maps } }
impl Default for Save { fn default() -> Self { Self { gold: 0.0, total: 0.0, fans: 0.0, tours: 0, maps: 0, heart: 1, crew: [None; SLOTS], gyro: [0; 3], ranks: BTreeMap::new(), un: 0, rate: 0.0, last: 0.0, song: "dreaming".into(), set: Settings::default(), seed: 0, plant: Plant::default(), garden: vec![], n: 0, own: vec![], lv: [0; SLOTS], ot: 0, luck: Luck::default(), notes: vec![], bars: Default::default(), quill: Luck::default(), gear: vec![], clef: 1, foundry: Luck::default(), told: 0, skins: vec![], skin: [0; 9], gifts: 0 } } }

/// Saves from when a stage had fewer circles still open
fn any_size<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Crew, D::Error> { let v = Vec::<Option<Tower>>::deserialize(d)?; let mut c = [None; SLOTS]; for (a, b) in c.iter_mut().zip(v) { *a = b } Ok(c) }

// the browser's clock, dice and storage, with stand-ins so the rules can be tested anywhere
#[cfg(target_arch = "wasm32")]
mod here {
    pub fn clock() -> f64 { js_sys::Date::now() }
    pub fn chance() -> f64 { js_sys::Math::random() }
    fn store() -> Option<web_sys::Storage> { web_sys::window()?.local_storage().ok()? }
    pub fn read(k: &str) -> Option<String> { store()?.get_item(k).ok()? }
    pub fn write(k: &str, v: &str) { if let Some(s) = store() { let _ = s.set_item(k, v); } }
    pub fn forget(k: &str) { if let Some(s) = store() { let _ = s.remove_item(k); } }
}
#[cfg(not(target_arch = "wasm32"))]
mod here {
    pub fn clock() -> f64 { 1.8e12 }
    pub fn chance() -> f64 { 0.37 }
    pub fn read(_: &str) -> Option<String> { None }
    pub fn write(_: &str, _: &str) {}
    pub fn forget(_: &str) {}
}
use here::*;
impl Save {
    pub fn load(calm: bool) -> Self {
        let read = |k: &str| read(k).and_then(|s| serde_json::from_str::<Save>(&s).ok());
        read(KEY).or_else(|| read(OLD_KEY)).unwrap_or_else(|| Save { set: Settings { calm, ..Default::default() }, ..Default::default() }).tidy()
    }
    /// Bring a save from anywhere, or any time, up to date
    pub fn tidy(mut self) -> Self {
        let s = &mut self;
        s.un = s.un.min(8);
        // songs added since this save: whoever has cleared the old last stage goes straight on
        if s.un == 5 && s.ranks.get("techno").is_some_and(|r| r.best > 0) { s.un = 6 }
        // only the owner can change it, and only until the page is closed
        s.set.speed = 1;
        s.heart = s.heart.max(1);
        s.gyro = s.gyro.map(|g| g.min(3));
        if s.own.len() != ITEMS || s.own.iter().all(|n| *n == 0) { s.start_over() }
        if s.luck.dice == 0 { s.luck.dice = (chance() * u32::MAX as f64) as u32 | 1 }
        if s.notes.len() != NOTES || s.notes.iter().all(|n| *n == 0) { s.first_note() }
        if s.gear.len() != PIECES { s.gear = vec![0; PIECES] }
        s.clef = s.clef.min(2);
        if s.foundry.dice == 0 { s.foundry.dice = (chance() * u32::MAX as f64) as u32 | 1 }
        if s.quill.dice == 0 { s.quill.dice = (chance() * u32::MAX as f64) as u32 | 1 }
        s.settle();
        while s.seed == 0 { s.seed = (chance() * u32::MAX as f64) as u32 }
        // scores from before leagues cannot be compared with those since
        if !s.plant.own { s.plant = Plant { week: s.plant.week, seed: s.plant.seed, own: true, ..Default::default() } }
        s.season();
        self
    }
    pub fn store(&mut self) {
        self.last = clock();
        self.n += 1;
        self.keep()
    }
    /// Write it down as it is
    pub fn keep(&self) { if let Ok(j) = serde_json::to_string(self) { write(KEY, &j) } }
    /// Nothing worth keeping yet
    pub fn blank(&self) -> bool { self.total == 0.0 && self.luck.pulls == 0 && self.tours == 0 && self.plant.tries == 0 && self.garden.is_empty() }
    /// Sound and display settings suit a device, not a person, so they stay behind
    pub fn for_cloud(&self) -> serde_json::Value { serde_json::to_value(Save { set: Settings::default(), ..self.clone() }).unwrap_or_default() }
    /// When the week turns, last week's map goes to the garden and a new seed is planted
    pub fn season(&mut self) {
        let w = week_of(clock());
        if self.plant.week == w { return }
        if self.plant.tries > 0 { self.garden.insert(0, self.plant.clone()); self.garden.truncate(52) }
        self.plant = Plant { week: w, seed: seed_for(self.seed, w), own: true, ..Default::default() };
    }
    pub fn swap(&mut self, b: &mut Bag) {
        use std::mem::swap;
        swap(&mut self.gold, &mut b.gold); swap(&mut self.total, &mut b.total); swap(&mut self.fans, &mut b.fans); swap(&mut self.maps, &mut b.maps);
        swap(&mut self.heart, &mut b.heart); swap(&mut self.crew, &mut b.crew); swap(&mut self.gyro, &mut b.gyro); swap(&mut self.lv, &mut b.lv);
    }
    pub fn fresh_bag(gold: f64) -> Bag { Bag { gold, total: 0.0, fans: 0.0, maps: 0, heart: 1, crew: [None; SLOTS], gyro: [0; 3], lv: [0; SLOTS] } }
    pub fn erase() { forget(KEY); forget(OLD_KEY) }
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
        (self.gold, self.total, self.rate, self.heart, self.crew, self.gyro, self.lv) = (legacy(to, pay, mult), 0.0, 0.0, 1, [None; SLOTS], [0; 3], [0; SLOTS]);
        self.ot += REBIRTH_OT;
        let first = self.first_rank();
        for r in self.ranks.values_mut() { r.cur = first }
    }
    pub fn mult(&self) -> f64 { fan_mult(self.fans) }
    /// Circles open, with or without a shape on them
    pub fn hired(&self) -> usize { self.lv.iter().filter(|l| **l > 0).count() }

    // ---- the collection ----
    /// Begin again with one grey Circle and a welcome of draws, keeping only what was never progress
    pub fn start_over(&mut self) {
        let o = std::mem::take(self);
        *self = Save { set: o.set, seed: o.seed, plant: o.plant, garden: o.garden, n: o.n, last: 0.0, ot: WELCOME, own: vec![0; ITEMS], gear: vec![0; PIECES], ..Default::default() };
        self.own[forms::FIRST as usize] = 1;
        self.first_note();
    }
    // ---- gear ----
    pub fn worn(&self) -> gear::Worn { gear::worn(&self.gear) }
    pub fn can_forge(&self, p: Piece) -> bool { self.gear.len() == PIECES && notes::spend_of(gear::SLOTS as u8, &self.gear, &gear::busy(&self.gear), p, true).is_some() }
    pub fn forgeable(&self) -> usize { (0..PIECES as Piece).filter(|p| self.can_forge(*p)).count() }
    /// Raise a piece. What is worn may go into a better one of itself, never into another.
    pub fn forge(&mut self, p: Piece) -> bool {
        let Some(cost) = notes::spend_of(gear::SLOTS as u8, &self.gear, &gear::busy(&self.gear), p, true) else { return false };
        for (q, k) in cost { self.gear[q as usize] -= k }
        self.gear[p as usize] += 1;
        true
    }
    pub fn forge_all(&mut self) -> u32 { let mut k = 0; while let Some(p) = (0..PIECES as Piece).filter(|p| self.can_forge(*p)).min_by_key(|p| gear::grade(*p)) { if !self.forge(p) { break } k += 1 } k }
    pub fn cast(&mut self, n: u32) -> Vec<Piece> {
        if self.ot < n * DRAW { return vec![] }
        self.ot -= n * DRAW;
        let out: Vec<Piece> = (0..n).map(|_| gear::draw(&mut self.foundry)).collect();
        for p in &out { self.gear[*p as usize] += 1 }
        out
    }
    /// What the server drew has been added already: find places for it
    pub fn drawn(&mut self, tool: u8, got: &[u8]) { match tool { 0 => { self.fill(); } 1 => for i in got { for b in 0..notes::open(self.maps) { if self.write(b, *i) { break } } }, _ => {} } }
    /// Starlight earned in this many seconds away
    pub fn away(&self, secs: f64) -> f64 { let o = self.worn()[gear::OSTINATO]; self.rate * 0.2 * (1.0 + o.map_or(0.0, gear::value)) * secs.clamp(0.0, if o.is_some_and(gear::gold) { 57600.0 } else { 28800.0 }) }
    /// One grey quarter, already written down
    fn first_note(&mut self) { (self.notes, self.bars) = (vec![0; NOTES], Default::default()); self.notes[notes::FIRST as usize] = 1; self.bars[0].push(notes::FIRST) }
    /// How many of each note are written in a bar
    pub fn written(&self) -> Vec<u32> { let mut b = vec![0; NOTES]; for n in self.bars.iter().flatten() { b[*n as usize] += 1 } b }
    /// The bars that can be played on this map
    pub fn music(&self) -> Vec<Vec<Note>> { self.bars[..notes::open(self.maps)].to_vec() }
    /// Put a spare note at the end of a bar, if there is room
    pub fn write(&mut self, bar: usize, n: Note) -> bool {
        if bar >= notes::open(self.maps) || self.notes[n as usize] <= self.written()[n as usize] || notes::used(&self.bars[bar]) + notes::beats(n) > notes::BEATS { return false }
        self.bars[bar].push(n);
        true
    }
    pub fn unwrite(&mut self, bar: usize, at: usize) { if bar < BARS && at < self.bars[bar].len() { self.bars[bar].remove(at); } }
    /// Fill the bars with the strongest notes, the long ones first so that they fit
    pub fn compose(&mut self) {
        let mut all: Vec<Note> = (0..NOTES).flat_map(|i| std::iter::repeat_n(i as Note, self.notes[i] as usize)).collect();
        all.sort_by_key(|n| (std::cmp::Reverse(notes::grade(*n)), std::cmp::Reverse(notes::beats(*n))));
        self.bars = Default::default();
        for n in all { for b in 0..notes::open(self.maps) { if self.write(b, n) { break } } }
    }
    /// Raise a note. One taken out of a bar leaves its place to the new one, which is just as long.
    pub fn merge(&mut self, n: Note, keep: bool) -> bool {
        let Some(cost) = notes::spend(&self.notes, &self.written(), n, keep) else { return false };
        let mut place = None;
        for (p, k) in cost {
            self.notes[p as usize] -= k;
            while self.written()[p as usize] > self.notes[p as usize] {
                let (b, i) = (0..BARS).rev().find_map(|b| self.bars[b].iter().rposition(|x| *x == p).map(|i| (b, i))).unwrap();
                if p == n - 1 && place.is_none() { self.bars[b][i] = n; place = Some(b) } else { self.bars[b].remove(i); }
            }
        }
        self.notes[n as usize] += 1;
        if place.is_none() { for b in 0..notes::open(self.maps) { if self.write(b, n) { break } } }
        true
    }
    /// Every raise there is to make, the lowest first. Returns how many.
    pub fn merge_all(&mut self) -> u32 { let mut k = 0; while let Some(n) = { let w = self.written(); (0..NOTES as Note).filter(|n| notes::can(&self.notes, &w, *n)).min_by_key(|n| notes::grade(*n)) } { if !self.merge(n, true) { break } k += 1 } k }
    /// The lowest raise there is to make, and what it uses
    pub fn next_merge(&self) -> Option<(Note, Vec<(Note, u32)>)> { let w = self.written(); (0..NOTES as Note).filter_map(|n| Some((n, notes::spend(&self.notes, &w, n, true)?))).min_by_key(|n| notes::grade(n.0)) }
    pub fn forge_cost(&self, p: Piece) -> Option<Vec<(Piece, u32)>> { notes::spend_of(gear::SLOTS as u8, &self.gear, &gear::busy(&self.gear), p, true) }
    pub fn next_forge(&self) -> Option<(Piece, Vec<(Piece, u32)>)> { (0..PIECES as Piece).filter_map(|p| Some((p, self.forge_cost(p)?))).min_by_key(|p| gear::grade(p.0)) }
    pub fn mergeable(&self) -> usize { let w = self.written(); (0..NOTES as Note).filter(|n| notes::can(&self.notes, &w, *n)).count() }
    pub fn quill(&mut self, n: u32) -> Vec<Note> {
        if self.ot < n * DRAW { return vec![] }
        self.ot -= n * DRAW;
        let out: Vec<Note> = (0..n).map(|_| notes::draw(&mut self.quill)).collect();
        for i in &out {
            self.notes[*i as usize] += 1;
            // an empty place is always worth filling
            for b in 0..notes::open(self.maps) { if self.write(b, *i) { break } }
        }
        out
    }
    /// Make the map agree with what is owned and how far its circles have come
    pub fn settle(&mut self) {
        for (i, k) in self.skin.iter_mut().enumerate() { if *k > 3 || (*k > 0 && !self.skins.contains(&(i as u8 * 3 + *k - 1))) { *k = 0 } }
        let mut have = self.notes.clone();
        have.resize(NOTES, 0);
        for b in &mut self.bars { let mut room = notes::BEATS as i32; b.retain(|n| { let ok = (*n as usize) < NOTES && have[*n as usize] > 0 && room >= notes::beats(*n) as i32; if ok { have[*n as usize] -= 1; room -= notes::beats(*n) as i32 } ok }) }
        let mut left = self.own.clone();
        for (c, l) in self.crew.iter_mut().zip(&mut self.lv) {
            let Some(t) = c else { continue };
            if t.item as usize >= ITEMS || left[t.item as usize] == 0 { *c = None; continue }
            left[t.item as usize] -= 1;
            *l = (*l).max(1);
            (t.id, t.lvl) = (forms::shape(t.item), *l);
            if t.tal.iter().any(|t| *t > 3) || t.tal.iter().map(|t| *t as u32).sum::<u32>() > t.points() { t.tal = [0; 3] }
        }
    }
    /// How many of each shape stand on the map
    pub fn busy(&self) -> Vec<u32> { let mut b = vec![0; ITEMS]; for c in self.crew.iter().flatten() { b[c.item as usize] += 1 } b }
    pub fn spare(&self, i: Item) -> u32 { self.own[i as usize].saturating_sub(self.busy()[i as usize]) }
    /// The spare shape that would do most
    fn best_spare(&self) -> Option<Item> { let b = self.busy(); (0..ITEMS).filter(|i| self.own[*i] > b[*i]).max_by(|a, b| forms::power(*a as Item).total_cmp(&forms::power(*b as Item))).map(|i| i as Item) }
    /// Put a spare shape on an open circle
    pub fn place(&mut self, slot: usize, item: Item) { if self.lv[slot] > 0 && self.spare(item) > 0 { self.crew[slot] = Some(Tower::of(item, self.lv[slot])) } }
    /// Give every empty open circle the best shape to spare; returns which were filled
    pub fn fill(&mut self) -> Vec<usize> {
        let mut out = vec![];
        for i in self.by_level() { if self.crew[i].is_none() { if let Some(b) = self.best_spare() { self.place(i, b); out.push(i) } } }
        out
    }
    fn by_level(&self) -> Vec<usize> { let mut v: Vec<usize> = (0..SLOTS).filter(|i| self.lv[*i] > 0).collect(); v.sort_by_key(|i| std::cmp::Reverse(self.lv[*i])); v }
    /// The strongest shapes owned, strongest on the highest circles. Returns the circles that changed.
    pub fn place_best(&mut self) -> Vec<usize> {
        let mut all: Vec<Item> = (0..ITEMS).flat_map(|i| std::iter::repeat_n(i as Item, self.own[i] as usize)).collect();
        all.sort_by(|a, b| forms::power(*b).total_cmp(&forms::power(*a)));
        let was = self.crew;
        let mut old: Vec<Tower> = was.iter().flatten().copied().collect();
        self.crew = [None; SLOTS];
        for (i, item) in self.by_level().into_iter().zip(all) {
            // one already in the right place keeps its talents, as does one that only moves
            let k = old.iter().position(|t| t.item == item && was[i].is_some_and(|w| w == *t)).or_else(|| old.iter().position(|t| t.item == item));
            let mut t = k.map_or(Tower::of(item, 1), |k| old.remove(k));
            t.lvl = self.lv[i];
            self.crew[i] = Some(t);
        }
        self.settle();
        (0..SLOTS).filter(|i| self.crew[*i].map(|c| c.item) != was[*i].map(|c| c.item)).collect()
    }
    /// What would be used up to make this, spares first
    pub fn cost(&self, i: Item) -> Option<Vec<(Item, u32)>> { forms::spend(&self.own, &self.busy(), i) }
    /// Use up the parts and own the result. Parts taken off the map leave it their best circle.
    pub fn combine(&mut self, i: Item) -> bool {
        let Some(cost) = self.cost(i) else { return false };
        let mut freed = vec![];
        for (p, n) in cost {
            self.own[p as usize] -= n;
            while self.busy()[p as usize] > self.own[p as usize] {
                // the lowest circles give theirs up first
                let s = (0..SLOTS).filter(|s| self.crew[*s].is_some_and(|c| c.item == p)).min_by_key(|s| self.lv[*s]).unwrap();
                self.crew[s] = None;
                freed.push(s);
            }
        }
        self.own[i as usize] += 1;
        let weakest = || (0..SLOTS).filter(|s| self.crew[*s].is_some_and(|c| forms::power(c.item) < forms::power(i))).min_by(|a, b| forms::power(self.crew[*a].unwrap().item).total_cmp(&forms::power(self.crew[*b].unwrap().item)).then(self.lv[*b].cmp(&self.lv[*a])));
        // with nothing taken off the map it stands in for the weakest shape there
        if let Some(s) = freed.into_iter().max_by_key(|s| self.lv[*s]).or_else(|| if self.lv.iter().zip(&self.crew).any(|(l, c)| *l > 0 && c.is_none()) { None } else { weakest() }) { self.place(s, i) }
        self.fill();
        true
    }
    /// Break a shape back down into what it was made from. One taken off the map leaves its circle to the best of them.
    pub fn split(&mut self, i: Item) -> bool {
        let Some(parts) = forms::split(i).filter(|_| self.own[i as usize] > 0) else { return false };
        self.own[i as usize] -= 1;
        let off = (self.busy()[i as usize] > self.own[i as usize]).then(|| (0..SLOTS).filter(|s| self.crew[*s].is_some_and(|c| c.item == i)).min_by_key(|s| self.lv[*s])).flatten();
        for (p, n) in &parts { self.own[*p as usize] += n }
        if let Some(s) = off { self.crew[s] = None; let best = parts.iter().map(|p| p.0).max_by(|a, b| forms::power(*a).total_cmp(&forms::power(*b))); if let Some(b) = best { self.place(s, b) } }
        self.fill();
        true
    }
    pub fn plan(&self, i: Item) -> Option<Vec<Item>> { forms::plan(&self.own, &self.busy(), i) }
    /// Anything at all that could be made from shapes to spare
    pub fn makeable(&self) -> bool { let b = self.busy(); let free: Vec<u32> = self.own.iter().zip(&b).map(|(a, b)| a.saturating_sub(*b)).collect(); (0..ITEMS).any(|i| forms::can(&free, i as Item)) }
    /// Draw this many shapes, if there are Overtones for them
    pub fn draw(&mut self, n: u32) -> Vec<Item> {
        if self.ot < n * DRAW { return vec![] }
        self.ot -= n * DRAW;
        let out: Vec<Item> = (0..n).map(|_| self.luck.draw()).collect();
        for i in &out { self.own[*i as usize] += 1 }
        self.fill();
        out
    }
    /// Buy this many with starlight instead
    pub fn buy(&mut self, n: u32) -> Vec<Item> {
        if self.gold < n as f64 * forms::STARS { return vec![] }
        self.gold -= n as f64 * forms::STARS;
        self.ot += n * DRAW;
        self.draw(n)
    }
    /// What can be let go of each thing a tool makes: all but what is on the map, written in a bar or worn
    pub fn spares(&self, tool: u8) -> Vec<u32> {
        let (own, used) = match tool { 0 => (&self.own, self.busy()), 1 => (&self.notes, self.written()), _ => (&self.gear, gear::busy(&self.gear)) };
        let mut v: Vec<u32> = own.iter().zip(&used).map(|(a, b)| a.saturating_sub(*b)).collect();
        // with nothing on the map yet, the best shape is not a spare
        if tool == 0 && used.iter().all(|n| *n == 0) { if let Some(i) = (0..v.len()).filter(|i| v[*i] > 0).max_by(|a, b| forms::power(*a as Item).total_cmp(&forms::power(*b as Item))) { v[i] -= 1 } }
        v
    }
    /// Sell this many. Shapes pay starlight, notes and gear Overtones, and what they paid comes back.
    pub fn sell(&mut self, tool: u8, id: u8, n: u32) -> Option<f64> {
        if n == 0 || *self.spares(tool).get(id as usize)? < n { return None }
        let own = match tool { 0 => &mut self.own, 1 => &mut self.notes, _ => &mut self.gear };
        own[id as usize] -= n;
        let pay = price(tool, id) * n as f64;
        if tool == 0 { self.gold += pay } else { self.ot = self.ot.saturating_add(pay as u32) }
        Some(pay)
    }
    /// Starlight that Auto leaves alone
    pub fn kept(&self) -> f64 { if self.set.keep { forms::STARS } else { 0.0 } }
    /// Open a circle and put something on it
    pub fn open(&mut self, slot: usize) -> bool {
        let q = hire_cost(self.hired());
        if self.lv[slot] > 0 || self.gold < q { return false }
        self.gold -= q;
        self.lv[slot] = 1;
        true
    }
    /// Trade two circles' shapes. Levels stay with the circles, except that a closed one takes the other's place.
    pub fn trade(&mut self, a: usize, b: usize) {
        self.crew.swap(a, b);
        if self.lv[a] == 0 || self.lv[b] == 0 { self.lv.swap(a, b) }
        self.settle();
    }
    pub fn perfects(&self) -> usize { self.own.iter().skip(forms::GOLD as usize).filter(|n| **n > 0).count() }
}
/// Overtones for finishing any song, for a rank never cleared before, for a trial never cleared before, and for Rebirth
pub const SONG_OT: u32 = 10;
pub const RANK_OT: u32 = 10;
pub const TRIAL_OT: u32 = 50;
pub const REBIRTH_OT: u32 = 200;
