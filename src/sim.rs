//! The rules of the game. No drawing, no audio, no browser: driven only by song time, so whole songs can be replayed in tests.
use crate::gear;
use crate::notes::{self, Note};
use crate::analysis::BeatMap;
use serde::{Deserialize, Serialize};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FoeKind { Stray, Sharp, Discord, Flat, Cacophony }
pub struct FoeSpec { pub plural: &'static str, pub band: i32, pub cost: f64, pub hp: f64, pub beats: f64, pub r: f64, pub dmg: f64 }
impl FoeKind {
    pub fn spec(self) -> &'static FoeSpec {
        const F: [FoeSpec; 5] = [
            FoeSpec { plural: "Strays", band: -1, cost: 1.0, hp: 10.0, beats: 30.0, r: 20.0, dmg: 1.0 },
            FoeSpec { plural: "Sharps", band: 2, cost: 1.5, hp: 11.0, beats: 19.0, r: 20.0, dmg: 1.0 },
            FoeSpec { plural: "Discords", band: 1, cost: 2.6, hp: 30.0, beats: 28.0, r: 27.0, dmg: 2.0 },
            FoeSpec { plural: "Flats", band: 0, cost: 4.2, hp: 66.0, beats: 42.0, r: 36.0, dmg: 3.0 },
            FoeSpec { plural: "Cacophony", band: -1, cost: 26.0, hp: 430.0, beats: 52.0, r: 64.0, dmg: 8.0 },
        ];
        &F[self as usize]
    }
}

/// Names in old saves are kept as aliases.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    #[serde(alias = "ren")] Merkaba,
    #[serde(alias = "yuzu")] Spiral,
    #[serde(alias = "nagi")] Vesica,
    #[serde(alias = "hotaru")] Sri,
    #[serde(alias = "suzu")] Flower,
    #[serde(alias = "kuro")] Metatron,
    Torus,
    Dodeca,
    Tree,
    // the simple ones
    Circle,
    Line,
    Triangle,
    Square,
    Pentagon,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Attack { Splash, Shot, Pierce, Chain, Nova, /// drags everything in range back down the staff
    Pull, /// one heavy shot at the toughest note in range
    Heavy, Tap }
pub struct ShapeSpec { pub name: &'static str, pub sub: &'static str, pub band: usize, pub range: f64, pub dmg: f64, pub attack: Attack, pub col: u32, pub rhythm: &'static str, pub what: &'static str }
impl Shape {
    pub const ALL: [Shape; 9] = [Shape::Merkaba, Shape::Spiral, Shape::Vesica, Shape::Sri, Shape::Flower, Shape::Metatron, Shape::Torus, Shape::Dodeca, Shape::Tree];
    pub fn spec(self) -> &'static ShapeSpec {
        const S: [ShapeSpec; 14] = [
            ShapeSpec { name: "Merkaba", sub: "Two spinning tetrahedra", band: 0, range: 250.0, dmg: 8.6, attack: Attack::Splash, col: 0xffb52e, rhythm: "Every beat", what: "Splash around the target" },
            ShapeSpec { name: "Golden Spiral", sub: "Seeds at the golden angle", band: 1, range: 290.0, dmg: 6.2, attack: Attack::Shot, col: 0xf6ff5c, rhythm: "Every half beat", what: "Fast single shots" },
            ShapeSpec { name: "Vesica Piscis", sub: "Two circles, one eye", band: 1, range: 370.0, dmg: 18.0, attack: Attack::Pierce, col: 0x4fb4ff, rhythm: "Every 2 beats", what: "Beam that pierces the whole line" },
            ShapeSpec { name: "Sri Yantra", sub: "Nine interlocking triangles", band: 2, range: 300.0, dmg: 8.0, attack: Attack::Chain, col: 0x4dffb0, rhythm: "Off-beats", what: "Leaps between 4 notes" },
            ShapeSpec { name: "Flower of Life", sub: "Nineteen circles in bloom", band: 2, range: 275.0, dmg: 18.0, attack: Attack::Nova, col: 0xffffff, rhythm: "First beat of the bar", what: "Hits everything near and slows it" },
            ShapeSpec { name: "Metatron\u{2019}s Cube", sub: "Thirteen circles, every line", band: 0, range: 260.0, dmg: 4.1, attack: Attack::Shot, col: 0xb58cff, rhythm: "Faster as the song gets louder", what: "Rapid shots, best at the peaks" },
            ShapeSpec { name: "Torus", sub: "A ring that breathes itself in", band: 0, range: 265.0, dmg: 13.0, attack: Attack::Pull, col: 0x35e8ff, rhythm: "Third beat of the bar", what: "Hits everything near and drags it back" },
            ShapeSpec { name: "Dodecahedron", sub: "Twelve pentagons, the fifth solid", band: 2, range: 350.0, dmg: 30.0, attack: Attack::Heavy, col: 0xff9e7a, rhythm: "Beats 2 and 4", what: "Heavy blow to the toughest note in range" },
            ShapeSpec { name: "Tree of Life", sub: "Ten spheres, twenty-two paths", band: 1, range: 375.0, dmg: 9.0, attack: Attack::Shot, col: 0xb9ff6a, rhythm: "Every 2 beats", what: "Strengthens the shapes around it" },
            ShapeSpec { name: "Circle", sub: "One line with no end", band: 1, range: 285.0, dmg: 15.0, attack: Attack::Shot, col: 0xd8d2ec, rhythm: "Every beat", what: "Steady single shots" },
            ShapeSpec { name: "Line", sub: "The shortest way between two points", band: 2, range: 330.0, dmg: 14.0, attack: Attack::Pierce, col: 0xd8d2ec, rhythm: "Every 2 beats", what: "Pierces a row of notes" },
            ShapeSpec { name: "Triangle", sub: "The first shape that holds", band: 0, range: 265.0, dmg: 33.0, attack: Attack::Splash, col: 0xd8d2ec, rhythm: "Beats 2 and 4", what: "Slow, heavy hits" },
            ShapeSpec { name: "Square", sub: "Four equal sides, going nowhere", band: 0, range: 275.0, dmg: 20.0, attack: Attack::Shot, col: 0xd8d2ec, rhythm: "Every 2 beats", what: "Slows whatever it hits" },
            ShapeSpec { name: "Pentagon", sub: "The golden ratio, five times over", band: 1, range: 290.0, dmg: 24.0, attack: Attack::Heavy, col: 0xd8d2ec, rhythm: "Every 2 beats", what: "Hits the toughest note, and big ones harder" },
        ];
        &S[self as usize]
    }
    /// Does this shape play on sixteenth `s` of the bar, at energy `e`?
    pub fn plays(self, s: i64, e: f64) -> bool {
        match self {
            Shape::Merkaba => s % 4 == 0,
            Shape::Spiral => s % 2 == 0,
            Shape::Vesica => s % 8 == 0,
            Shape::Sri => s % 4 == 2,
            Shape::Flower => s % 16 == 0,
            Shape::Torus => s % 16 == 8,
            Shape::Dodeca => s % 8 == 4,
            Shape::Tree => s % 8 == 2,
            Shape::Circle => s % 4 == 0,
            Shape::Line | Shape::Square => s % 8 == 0,
            Shape::Triangle => s % 8 == 4,
            Shape::Pentagon => s % 8 == 6,
            Shape::Metatron => e > 0.62 || if e > 0.3 { s % 2 == 0 } else { s % 4 == 0 },
        }
    }
}

pub const SLOTS: usize = 18;
/// How much a Tree of Life at this level adds to each neighbour's damage
pub fn aura(l: u32) -> f64 { (0.24 + 0.01 * l as f64).min(0.75) }
fn trees<'a>(crew: &'a Crew, lay: &'a Layout, slot: usize) -> impl Iterator<Item = &'a Tower> {
    let (x, y) = lay.slots[slot];
    crew.iter().enumerate().take(lay.slots.len()).filter_map(move |(j, c)| c.as_ref().filter(|c| j != slot && c.id == Shape::Tree && (lay.slots[j].0 - x).hypot(lay.slots[j].1 - y) < c.lends_to()))
}
/// The total damage lent to one circle by the trees around it
pub fn blessing(crew: &Crew, lay: &Layout, slot: usize) -> f64 { trees(crew, lay, slot).map(|c| c.lends()).sum() }
fn harvest(crew: &Crew, lay: &Layout, slot: usize) -> f64 { trees(crew, lay, slot).map(|c| [0.0, 0.15, 0.3, 0.5][c.rank(2)]).fold(0.0, f64::max) }
const HOP: f64 = 0.11;
/// Beats a perfect note takes to run the whole staff
const PERFECT_BEATS: f64 = 16.0;
pub fn lvl_dmg(l: u32) -> f64 { (1.0 + 0.22 * (l as f64 - 1.0)) * 1.6f64.powi((l / 10) as i32) }
pub fn lvl_cost(l: u32) -> f64 { (9.0 * 1.17f64.powi(l as i32 - 1)).ceil() }
pub fn hire_cost(n: usize) -> f64 { if n == 0 { 0.0 } else { (15.0 * 2.75f64.powi(n.min(8) as i32 - 1) * 1.8f64.powi(n.saturating_sub(8) as i32)).ceil() } }
pub fn heart_cost(l: u32) -> f64 { (60.0 * 1.9f64.powi(l as i32 - 1)).ceil() }
pub fn fan_mult(f: f64) -> f64 { 1.0 + 0.04 * f }
/// How many times stronger each Rebirth leaves you
pub const REBORN: f64 = 10.0;
/// How much tougher each new map is than its ranks alone would make it: steep at first, then settling
pub const WALL: f64 = 2.0;
pub const WALL0: f64 = 18.0;
pub const FADE: f64 = 0.66;
fn wall(step: u32) -> f64 { (0..step).map(|j| WALL + WALL0 * FADE.powi(j as i32)).product() }
/// The last rank on each map is its trial
pub const TRIAL: f64 = 9.0;
pub fn is_trial(rank: u32) -> bool { rank > 0 && rank % crate::maps::STEP == 0 }
/// Followers earned in all by someone reborn `maps` maps up. Each adds 4% damage, so every map multiplies it by REBORN.
pub fn fans_at(maps: u32) -> f64 { (25.0 * (REBORN.powi(maps as i32) - 1.0)).round() }
/// Toughness and reward at a rank
pub fn grit(rank: u32) -> f64 { 1.5f64.powi(rank as i32 - 1) * wall(crate::maps::step(rank)) * if is_trial(rank) { TRIAL } else { 1.0 } }
/// Starlight to begin a new life with: about what `LEGACY` notes would pay at the first rank of the new map
pub const LEGACY: f64 = 900.0;
pub fn legacy(maps: u32, pay: f64, mult: f64) -> f64 { if maps == 0 { 0.0 } else { (LEGACY * pay * purse(maps * crate::maps::STEP + 1) * mult.sqrt()).round() } }
pub fn purse(rank: u32) -> f64 { 1.45f64.powi(rank as i32 - 1) * if is_trial(rank) { 1.5 } else { 1.0 } }

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub struct Tower { pub id: Shape, pub lvl: u32, /// ranks taken in each talent branch, 0 to 3
    #[serde(default)] pub tal: [u8; 3], /// which form of it this is
    #[serde(default = "whole")] pub item: crate::forms::Item }
fn whole() -> crate::forms::Item { u8::MAX }
impl Tower {
    pub fn new(id: Shape, lvl: u32) -> Self { Self { id, lvl, tal: [0; 3], item: crate::forms::gold_of(id) } }
    pub fn of(item: crate::forms::Item, lvl: u32) -> Self { Self { id: crate::forms::shape(item), lvl, tal: [0; 3], item } }
    /// Strength beside a perfect form of the same level
    pub fn power(&self) -> f64 { if crate::forms::perfect(self.item) { 1.0 } else { crate::forms::power(self.item) } }
    pub fn might(&self) -> f64 { lvl_dmg(self.lvl) * self.power() }
    pub fn points(&self) -> u32 { if !crate::forms::perfect(self.item) { return 0 } (self.lvl / crate::talents::LEVELS_PER_POINT).min(9) }
    pub fn unspent(&self) -> u32 { self.points().saturating_sub(self.tal.iter().map(|t| *t as u32).sum()) }
    fn rank(&self, b: usize) -> usize { self.tal[b].min(3) as usize }
    /// How far this shape sees
    pub fn reach(&self) -> f64 {
        self.id.spec().range * match self.id {
            Shape::Vesica => 1.0 + 0.15 * self.rank(0) as f64,
            Shape::Flower => 1.0 + 0.12 * self.rank(0) as f64,
            Shape::Tree => [1.0, 1.2, 1.4, 1.4][self.rank(1)],
            _ => 1.0,
        }
    }
    /// How far a Tree of Life lends its strength
    pub fn lends_to(&self) -> f64 { if self.rank(1) == 3 { f64::MAX } else { self.reach() } }
    pub fn lends(&self) -> f64 { (aura(self.lvl) + [0.0, 0.1, 0.2, 0.35][self.rank(0)]) * self.power() }
}
pub type Crew = [Option<Tower>; SLOTS];

/// Small and repeatable, so a seed always grows the same thing
pub struct Rng(i32);
impl Rng {
    pub fn new(seed: u32) -> Self { Self(seed as i32) }
    pub fn next(&mut self) -> f64 {
        let mut s = self.0;
        s = (s ^ ((s as u32 >> 15) as i32)).wrapping_mul(s | 1);
        s ^= s.wrapping_add((s ^ ((s as u32 >> 7) as i32)).wrapping_mul(s | 61));
        self.0 = s;
        (s ^ ((s as u32 >> 14) as i32)) as u32 as f64 / 4294967296.0
    }
}

#[derive(Clone, Debug)]
pub struct Wave { pub i: usize, pub from: usize, pub to: usize, pub e: f64, pub band: usize, pub rise: f64, pub boss: bool, pub mix: [u32; 5] }
impl Wave {
    /// The kind that gives this wave its character
    pub fn lead(&self) -> FoeKind {
        let mut best = (1, FoeKind::Stray);
        for k in [FoeKind::Flat, FoeKind::Discord, FoeKind::Sharp] {
            if self.mix[k as usize] > best.0 { best = (self.mix[k as usize], k) }
        }
        best.1
    }
}
pub struct Plan { pub waves: Vec<Wave>, pub spawns: Vec<(f64, FoeKind)>, pub e: Vec<f64>, pub bands: [Vec<f64>; 3] }

fn ranks(a: &[f64]) -> Vec<f64> {
    let mut s = a.to_vec();
    s.sort_by(f64::total_cmp);
    a.iter().map(|v| s.partition_point(|x| x < v) as f64 / s.len() as f64).collect()
}
fn argmax(v: [f64; 3]) -> usize { let mut k = 0; for i in 1..3 { if v[i] > v[k] { k = i } } k }

/// Read the beat map into waves and a spawn list. Each `step` brings more notes, and every other one a further Cacophony.
/// A trial is thicker still, and ends on one.
pub fn plan(map: &BeatMap, step: u32, trial: bool) -> Plan {
    let thick = (1.0 + 0.15 * step.min(12) as f64) * if trial { 1.2 } else { 1.0 };
    let n = map.e.len() as i64;
    let e: Vec<f64> = map.e.iter().map(|v| v / 99.0).collect();
    let bands = [ranks(&map.l), ranks(&map.m), ranks(&map.h)];
    let mut rng = Rng::new(7);
    let t = |i: i64| map.beats[(i.max(0) as usize).min(map.beats.len() - 1)] / 1000.0;
    let down = map.down as i64;
    let mut last = n - 1;
    while last > 8 && t(last) > map.dur - 9.0 { last -= 1 }
    let av = |a: &[f64], i: i64, j: i64| {
        let (i, j) = (i.max(0), j.min(n));
        if j <= i { 0.0 } else { a[i as usize..j as usize].iter().sum::<f64>() / (j - i) as f64 }
    };
    // cut waves where the energy changes most, on bar lines, 24 to 56 beats long
    let mut cuts = vec![0i64];
    while *cuts.last().unwrap() < last - 30 {
        let c = *cuts.last().unwrap();
        let (mut b, mut bi) = (-1.0, c + 40);
        for k in c + 24..=c + 56 {
            if k >= last - 12 { break }
            if (k - down) % 4 == 0 {
                let d = (av(&e, k, k + 8) - av(&e, k - 8, k)).abs() + if (k - down) % 16 == 0 { 0.06 } else { 0.0 };
                if d > b { b = d; bi = k }
            }
        }
        if bi >= last - 12 { break }
        cuts.push(bi);
    }
    let mut waves: Vec<Wave> = cuts.iter().enumerate().map(|(i, &c)| {
        let z = cuts.get(i + 1).copied().unwrap_or(last);
        let en = av(&e, c, z);
        Wave { i, from: c as usize, to: z as usize, e: en, band: argmax([av(&bands[0], c, z), av(&bands[1], c, z), av(&bands[2], c, z)]),
            rise: if i > 0 { en - av(&e, cuts[i - 1], c) } else { 0.0 }, boss: false, mix: [0; 5] }
    }).collect();
    // bosses: the biggest lift in energy, and the loudest late passage
    let nw = waves.len();
    let mut drop = None;
    for i in 1..nw.saturating_sub(1) { if drop.map_or(true, |d: usize| waves[i].rise > waves[d].rise) { drop = Some(i) } }
    if let Some(d) = drop { if nw > 3 { waves[d].boss = true } }
    let score = |w: &Wave| w.e + w.i as f64 * 0.04;
    let mut loud: Option<usize> = None;
    for w in &waves {
        if w.i as f64 >= nw as f64 / 2.0 && w.to as i64 <= last && t(w.from as i64) < map.dur - 32.0 && loud.map_or(true, |l| score(w) > score(&waves[l])) { loud = Some(w.i) }
    }
    if let Some(l) = loud { if drop.map_or(true, |d| l.abs_diff(d) > 1) { waves[l].boss = true } }

    for _ in 0..step / 2 {
        // the loudest passage that has none yet, and not the opening one
        let Some(i) = waves.iter().filter(|w| !w.boss && w.i > 0 && t(w.from as i64) < map.dur - 32.0).max_by(|a, b| score(a).total_cmp(&score(b))).map(|w| w.i) else { break };
        waves[i].boss = true;
    }

    if trial { if let Some(w) = waves.iter_mut().rev().find(|w| !w.boss && t(w.from as i64) < map.dur - 32.0) { w.boss = true } }

    let mut spawns = vec![];
    let mut budget = 0.0;
    let mut want: Option<FoeKind> = None;
    for w in &waves {
        if w.boss { spawns.push((w.from as f64 + 2.0, FoeKind::Cacophony)) }
        for b in w.from + if w.i > 0 { 3 } else { 4 }..w.to {
            let v = e[b];
            budget = f64::min(budget + (0.3 + 1.25 * v.powf(1.35)) * thick, 9.0);
            // the strongest band picks the note; heavy ones wait until the music has paid for them
            let kind = *want.get_or_insert_with(|| {
                let k = argmax([bands[0][b], bands[1][b] * 0.97, bands[2][b] * 0.96]);
                if v < 0.22 || rng.next() < 0.34 { FoeKind::Stray } else { [FoeKind::Flat, FoeKind::Discord, FoeKind::Sharp][if rng.next() < 0.75 { k } else { w.band }] }
            });
            let cost = kind.spec().cost;
            // once the waves are thick, three can share a beat
            let most = if step > 3 { 3 } else { 2 };
            for c in 0..most {
                if budget < cost { break }
                spawns.push((b as f64 + c as f64 / most as f64, kind));
                budget -= cost;
                if matches!(kind, FoeKind::Flat | FoeKind::Discord) || c == most - 1 || budget < cost { want = None; break }
            }
        }
    }
    spawns.sort_by(|a, b| a.0.total_cmp(&b.0));
    for w in &mut waves { for s in &spawns { if s.0 >= w.from as f64 && s.0 < w.to as f64 { w.mix[s.1 as usize] += 1 } } }
    Plan { waves, spawns, e, bands }
}

// ---- the staff the notes travel: one track, or several ----
#[derive(Clone, Copy, Debug)]
pub struct TrackPoint { pub x: f64, pub y: f64, pub nx: f64, pub ny: f64, /// 1 on the straights, easing to .22 in the turns
    pub calm: f64 }
pub struct Layout { pub w: f64, pub h: f64, pub tracks: Vec<Vec<TrackPoint>>, /// open circles, then the ones still to come
    pub slots: Vec<(f64, f64)>, pub shut: Vec<(f64, f64)>, pub heart: (f64, f64), /// radius of the figure drawn beneath the staff, 0 for none
    pub under: f64, pub ease: f64, /// how many times longer the staff takes to walk than on a small map
    pub pace: f64, /// what each circle does for the shape on it, and the places that act on passing notes
    pub gifts: Vec<Option<Gift>>, pub marks: Vec<Mark>, at: (f64, f64) }
/// Some circles help whoever stands on them
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gift { Lens, Amplifier, Echo }
impl Gift {
    pub fn name(self) -> &'static str { match self { Gift::Lens => "Lens", Gift::Amplifier => "Amplifier", Gift::Echo => "Echo" } }
    pub fn what(self) -> &'static str { match self { Gift::Lens => "sees 30% further", Gift::Amplifier => "hits 50% harder", Gift::Echo => "repeats every shot at half strength" } }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarkKind { /// notes linger here
    Fermata, /// notes rush here, but pay more if caught
    Accent }
#[derive(Clone, Copy, Debug)]
pub struct Mark { pub x: f64, pub y: f64, pub r: f64, pub kind: MarkKind }
pub const TRACK_N: usize = 640;

impl Layout {
    pub fn at(&self, track: usize, d: f64) -> (f64, f64) {
        let pts = &self.tracks[track.min(self.tracks.len() - 1)];
        let f = d.clamp(0.0, 1.0) * TRACK_N as f64;
        let i = (f as usize).min(TRACK_N - 1);
        let (u, a, b) = (f - i as f64, &pts[i], &pts[i + 1]);
        (a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u)
    }
    /// Points may be given round any centre; the world is cut to fit them
    pub fn new(tracks: Vec<Vec<(f64, f64)>>, slots: Vec<(f64, f64)>, open: usize, heart: (f64, f64), under: f64, ease: f64, pace: f64) -> Rc<Self> {
        let mut tracks: Vec<Vec<TrackPoint>> = tracks.iter().map(|t| Self::track(t)).collect();
        let mut b = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        let mut grow = |x: f64, y: f64, side: f64, below: f64| { b = (b.0.min(x - side), b.1.min(y - side), b.2.max(x + side), b.3.max(y + below)) };
        for t in &tracks { for (i, p) in t.iter().enumerate() { let m = 62.0 * (i as f64 / 24.0).min(1.0); grow(p.x, p.y, m, m) } }
        for s in &slots { grow(s.0, s.1, 98.0, 108.0) }
        grow(heart.0, heart.1, 162.0, 162.0);
        for p in tracks.iter_mut().flatten() { p.x -= b.0; p.y -= b.1 }
        let mv = |p: (f64, f64)| (p.0 - b.0, p.1 - b.1);
        let mut slots: Vec<(f64, f64)> = slots.into_iter().map(mv).collect();
        let shut = slots.split_off(open.min(slots.len()));
        Rc::new(Self { w: b.2 - b.0, h: b.3 - b.1, tracks, slots, shut, heart: mv(heart), under, ease, pace, gifts: vec![], marks: vec![], at: (b.0, b.1) })
    }
    /// Add gifts, one per circle, and marks, placed in the same coordinates as the tracks
    pub fn with(self: Rc<Self>, gifts: Vec<Option<Gift>>, marks: Vec<Mark>) -> Rc<Self> {
        let mut l = Rc::try_unwrap(self).ok().expect("a layout just made");
        l.gifts = gifts;
        l.marks = marks.into_iter().map(|m| Mark { x: m.x - l.at.0, y: m.y - l.at.1, ..m }).collect();
        Rc::new(l)
    }
    pub fn gift(&self, slot: usize) -> Option<Gift> { self.gifts.get(slot).copied().flatten() }
    /// How far a shape sees from this circle
    pub fn reach(&self, slot: usize, c: &Tower) -> f64 { c.reach() * if self.gift(slot) == Some(Gift::Lens) { 1.3 } else { 1.0 } }
    fn mark(&self, x: f64, y: f64) -> Option<MarkKind> { self.marks.iter().find(|m| (m.x - x).hypot(m.y - y) < m.r).map(|m| m.kind) }
    fn track(t: &[(f64, f64)]) -> Vec<TrackPoint> {
        let walk = |p: &[(f64, f64)], n: usize| -> Vec<(f64, f64)> {
            let mut l = vec![0.0];
            for i in 1..p.len() { l.push(l[i - 1] + (p[i].0 - p[i - 1].0).hypot(p[i].1 - p[i - 1].1)) }
            let total = l[l.len() - 1];
            let mut j = 0;
            (0..=n).map(|i| {
                let s = total * i as f64 / n as f64;
                while j < l.len() - 2 && l[j + 1] < s { j += 1 }
                let d = l[j + 1] - l[j];
                let u = (s - l[j]) / if d == 0.0 { 1.0 } else { d };
                (p[j].0 + (p[j + 1].0 - p[j].0) * u, p[j].1 + (p[j + 1].1 - p[j].1) * u)
            }).collect()
        };
        let total: f64 = t.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
        // ease every corner: average each point with its neighbours, twice
        let mut p = walk(t, (total / 5.0) as usize);
        for _ in 0..2 {
            let q = p.clone();
            for i in 0..p.len() { let w = 8.min(i).min(p.len() - 1 - i); let n = (2 * w + 1) as f64; let s = q[i - w..=i + w].iter().fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1)); p[i] = (s.0 / n, s.1 / n) }
        }
        let mut pts: Vec<TrackPoint> = walk(&p, TRACK_N).into_iter().map(|(x, y)| TrackPoint { x, y, nx: 0.0, ny: 0.0, calm: 1.0 }).collect();
        for i in 0..=TRACK_N {
            let (a, b) = (pts[i.saturating_sub(1)], pts[(i + 1).min(TRACK_N)]);
            let n = (b.x - a.x).hypot(b.y - a.y);
            pts[i].nx = -(b.y - a.y) / n;
            pts[i].ny = (b.x - a.x) / n;
        }
        // a bend is judged over the same stretch of staff however long the track is
        let gap = (pts[1].x - pts[0].x).hypot(pts[1].y - pts[0].y).max(1.0);
        let near = (90.0 / gap).round().max(2.0) as i64;
        for i in 0..=TRACK_N as i64 {
            let g = |k: i64| pts[(i + k).clamp(0, TRACK_N as i64) as usize];
            let c = (-near..=near).filter(|&k| { let (a, b) = (g(k), g(k + 1)); (a.nx * b.ny - a.ny * b.nx).abs() > 0.001 * gap }).count();
            pts[i as usize].calm = 1.0 - 0.78 * (c as f64 / near as f64).min(1.0);
        }
        pts
    }
}

// ---- one play of one song ----
#[derive(Clone, Debug)]
pub struct Foe { pub id: u32, pub kind: FoeKind, pub track: usize, pub hp: f64, pub max: f64, pub d: f64, /// seconds of slowness left, and how slow
    pub slow: f64, pub drag: f64, /// seconds held still
    pub hold: f64, pub off: f64, pub flash: f64, pub x: f64, pub y: f64, pub dead: bool }
struct Hit { t: f64, foe: u32, d: f64, band: i32, slot: Option<usize>, attack: Attack, by: Option<Tower> }
/// A clean note from the Ophanim, running the staff backwards. It spends its power on whatever it meets.
#[derive(Clone, Debug)]
pub struct Perfect { pub id: u32, pub track: usize, pub d: f64, pub x: f64, pub y: f64, pub power: f64, pub max: f64, /// which of the player's notes it is; none in a challenge
    pub note: Option<Note>, /// enemies already run through or silenced, and beats it has stood still
    met: Vec<u32>, stood: f64 }
#[derive(Clone, Debug)]
pub enum GameEvent {
    /// One of the player's notes set out: what, and which step of the scale it sounds
    March { note: Note, pitch: i32, first: bool },
    /// Ophanim plucks one note of its arpeggio at an enemy
    Pluck { x: f64, y: f64, pitch: i32 },
    /// A piece of gear does its work: which slot
    Gear(usize),
    /// A golden sixteenth burst
    Burst { x: f64, y: f64, r: f64 },
    /// `r` is the reach or blast radius after talents; `both` sends a beam each way
    Fire { slot: usize, shape: Shape, to: Vec<(u32, f64, f64)>, r: f64, both: bool },
    Perfect, Clash { x: f64, y: f64, spent: bool },
    Hit { x: f64, y: f64, r: f64, dmg: f64, strong: bool, attack: Attack, slot: Option<usize> },
    Kill { x: f64, y: f64, kind: FoeKind, pay: f64 },
    Leak, Broken, Chorus, Wave(usize),
}
pub struct RunConfig { pub map: Rc<BeatMap>, pub layout: Rc<Layout>, pub rank: u32, pub base: f64, pub pay: f64, pub mult: f64, pub heart: u32, pub gyro: [u8; 3], /// the main game, where shapes are collected; a challenge hands everyone perfect ones
    pub collect: bool }
/// Damage in the main game is shown this many times larger, so that a grey Circle still does something
pub const SHOWN: f64 = 64.0;
/// How much more each map's notes hurt Ophanim
const LEAK: f64 = 1.5;
/// Damage in one beat of a golden note, beside a level 1 shape
const NOTE: f64 = 90.0;
/// How strong a collection the notes at a rank are made for, beside a full set of perfect forms
/// On later maps this eases for a while, because the first few perfect forms take longest to come.
pub fn expected(rank: u32) -> f64 {
    let map = crate::maps::step(rank);
    0.3 * 1.08f64.powi(rank as i32 - 1).min(3.3) * 1.05f64.powi((rank.min(LEVEL * crate::maps::STEP) as i32 - 17).max(0)) / [1.0, 1.0, 3.0, 5.0, 8.0, 10.0][map.min(5) as usize] * level(map)
}
/// From this map on, notes toughen exactly as fast as Rebirth and the starlight it leaves strengthen a player.
/// Any fixed rate drifts in the end: too easy, or a wall nobody could get past.
pub const LEVEL: u32 = 9;
fn level(map: u32) -> f64 {
    if map <= LEVEL { return 1.0 }
    // damage at the levels this map's first starlight buys, shared between eighteen circles
    let start = |m: u32| { let l = 1.0 + (legacy(m, 5.0, fan_mult(fans_at(m))) / 18.0 * 0.17 / 9.0).ln() / 1.17f64.ln(); (1.0 + 0.22 * (l - 1.0)) * 1.6f64.powf(l / 10.0) };
    let gain = REBORN.powi((map - LEVEL) as i32) * start(map) / start(LEVEL);
    let tough = 1.5f64.powi(((map - LEVEL) * crate::maps::STEP) as i32) * wall(map) / wall(LEVEL);
    // and the collection goes on growing for a while, until it is all gold
    gain / tough * (1.0 + 2.5 * (1.0 - 0.9f64.powi((map - LEVEL) as i32)))
}
/// Within a map the ranks climb steadily to the trial, so there is always a next one just out of reach
fn climb_in(rank: u32) -> f64 { 1.8f64.powi(((rank - 1) % crate::maps::STEP) as i32) / if is_trial(rank) { 12.0 } else { 1.0 } }
pub struct Run {
    /// how much tougher each wave is than the one before, 1 outside challenges; and points scored
    pub climb: f64, pub score: f64, pub quick_chorus: bool, /// the bars the Chorus sends out, and what is on its way: beat due, note, strength, pitch, first part, lane
    pub music: Vec<Vec<Note>>, /// what Ophanim wears, the band its clef reads, and how much of it is used up
    pub worn: gear::Worn, pub clef: usize, held: Option<usize>, returns: u32, risen: bool, collect: bool, march: Vec<(f64, Note, f64, i32, bool, usize)>, sent_bars: usize,
    pub map: Rc<BeatMap>, pub plan: Plan, pub lay: Rc<Layout>, pub rank: u32, mult: f64, /// damage as shown
    big: f64, /// starlight a second that comes in whatever happens, and how much of `earned` was that
    pub steady: f64, hp_k: f64, pay_k: f64,
    pub hp: f64, pub max_hp: f64, pub foes: Vec<Foe>, hits: Vec<Hit>, /// seconds and beats into the song, as heard
    pub t: f64, pub bi: usize, pub pos: f64,
    /// Fast-forward. The song keeps its pace; the stage lives `speed` seconds and beats to each one heard,
    /// and every wave comes round that many times within its own passage of music.
    pub speed: u32, pub clock: f64, pub beat: f64, at: f64, pub step: i64,
    pub events: Vec<GameEvent>, pub kills: u32, pub earned: f64, pub meter: f64, pub chorus: u32, pub auto_chorus: bool, pub broken: bool, pub next_id: u32, lane: usize, sent: usize,
    pub wave: Option<usize>, combo: u32, pub best: u32, pub dealt: [f64; SLOTS], last_tap: f64,
    pub gyro: [u8; 3], pub perfects: Vec<Perfect>, due: Vec<f64>, filled: f64, pub by_gyro: f64, streak: [(u32, u32); SLOTS], shots: [u32; SLOTS],
}
impl Run {
    pub fn new(c: RunConfig) -> Self {
        let hp = 20.0 + 6.0 * (c.heart as f64 - 1.0);
        let big = if c.collect { SHOWN } else { 1.0 };
        Self { music: vec![], worn: [None; gear::SLOTS], clef: 1, held: None, returns: 0, risen: false, collect: c.collect, march: vec![], sent_bars: 0, big, steady: if c.collect { crate::forms::steady(crate::maps::step(c.rank) + 1, c.rank) } else { 0.0 }, climb: 1.0, score: 0.0, quick_chorus: false, plan: plan(&c.map, crate::maps::step(c.rank), is_trial(c.rank)), map: c.map, rank: c.rank, mult: c.mult, hp_k: c.base * c.layout.ease * grit(c.rank) * if c.collect { SHOWN * expected(c.rank) * climb_in(c.rank) } else { 1.0 }, lay: c.layout, pay_k: c.pay * purse(c.rank) * if c.collect { 0.5 } else { 1.0 },
            hp, max_hp: hp, foes: vec![], hits: vec![], t: 0.0, bi: 0, pos: 0.0, speed: 1, clock: 0.0, beat: 0.0, at: -1.0, step: -1, events: vec![], kills: 0, earned: 0.0, meter: 0.0, chorus: 0, auto_chorus: true, broken: false,
            next_id: 0, lane: 0, sent: 0, wave: None, combo: 0, best: 0, dealt: [0.0; SLOTS], last_tap: -1.0, gyro: c.gyro, perfects: vec![], due: vec![], filled: 0.0, by_gyro: 0.0, streak: [(0, 0); SLOTS], shots: [0; SLOTS] }
    }
    fn gear(&self, s: usize) -> f64 { self.worn[s].map_or(0.0, gear::value) }
    fn golden(&self, s: usize) -> bool { self.worn[s].is_some_and(gear::gold) }
    /// How far through the song it is, 0 to 1
    fn along(&self) -> f64 { (self.pos / self.plan.e.len() as f64).clamp(0.0, 1.0) }
    pub fn energy(&self) -> f64 { self.plan.e[self.bi.min(self.plan.e.len() - 1)] }
    pub fn band(&self, b: usize) -> f64 { self.plan.bands[b].get(self.bi).copied().unwrap_or(0.0) }
    fn beat_at(&mut self, t: f64) -> f64 {
        let (b, ms) = (&self.map.beats, t * 1000.0);
        while self.bi < b.len() - 2 && b[self.bi + 1] <= ms { self.bi += 1 }
        while self.bi > 0 && b[self.bi] > ms { self.bi -= 1 }
        self.bi as f64 + (ms - b[self.bi]) / (b[self.bi + 1] - b[self.bi])
    }
    /// In a challenge the notes toughen all the way through the song, and pays better
    fn ramp(&self, k: f64) -> f64 { if self.climb > 1.0 { k.powf(10.0 * self.pos / self.plan.e.len() as f64) } else { 1.0 } }
    fn emit(&mut self, e: GameEvent) { if self.events.len() < 400 { self.events.push(e) } }
    /// Where the staff divides, the notes take turns
    pub fn spawn(&mut self, kind: FoeKind, d: f64) { self.lane = (self.lane + 1) % self.lay.tracks.len(); self.spawn_on(kind, d, self.lane) }
    fn spawn_on(&mut self, kind: FoeKind, d: f64, track: usize) {
        self.next_id += 1;
        let hp = kind.spec().hp * self.hp_k * self.ramp(self.climb);
        let (x, y) = self.lay.at(track, d);
        self.foes.push(Foe { id: self.next_id, kind, track, hp, max: hp, d, slow: 0.0, drag: 0.5, hold: 0.0, off: ((self.next_id * 37 % 7) as f64 - 3.0) * 7.0, flash: 0.0, x, y, dead: false });
    }
    /// Change the fast-forward without replaying or skipping a shot
    pub fn pace(&mut self, speed: u32) {
        if speed == self.speed { return }
        self.speed = speed;
        if self.step < 0 { return }
        self.beat = self.pos * speed as f64;
        self.step = (self.beat * 4.0).floor() as i64;
        self.at = self.round(self.pos).0;
    }
    /// Where the stage is in its wave list at music beat `p`, and which wave that is
    fn round(&self, p: f64) -> (f64, Option<usize>) {
        let w = self.plan.waves.iter().position(|w| p >= w.from as f64 && p < w.to as f64);
        (w.map_or(p, |i| { let w = &self.plan.waves[i]; let from = w.from as f64; from + ((p - from) * self.speed as f64).rem_euclid((w.to - w.from) as f64) }), w)
    }
    /// Run on to `t` seconds into the song
    pub fn advance(&mut self, crew: &Crew, t: f64) { while self.t < t - 1e-6 { let dt = f64::min(1.0 / 60.0 / self.speed as f64, t - self.t); self.t += dt; self.earned += self.steady * dt; self.tick(crew, dt * self.speed as f64) } }
    fn tick(&mut self, crew: &Crew, dt: f64) {
        self.clock += dt;
        let p = self.beat_at(self.t);
        self.pos = p;
        self.beat = p * self.speed as f64;
        let st = (self.beat * 4.0).floor() as i64;
        let (at, w) = self.round(p);
        let bl = (self.map.beats[self.bi + 1] - self.map.beats[self.bi]) / 1000.0;
        let ph = self.beat - self.beat.floor();
        // everything the wave list passed since the last tick; on a new wave or a new round, the tail of the old one first
        let due: Vec<FoeKind> = {
            let old = self.wave.map(|i| &self.plan.waves[i]);
            let start = w.map_or(0.0, |i| self.plan.waves[i].from as f64);
            let s = &self.plan.spawns;
            let cut = |v: f64| s.partition_point(|x| x.0 <= v);
            let fresh = w != self.wave || at < self.at;
            let tail = if fresh { old.map_or(0..0, |o| { let a = cut(self.at); a..s.partition_point(|x| x.0 < o.to as f64).max(a) }) } else { 0..0 };
            let head = if fresh { s.partition_point(|x| x.0 < start) } else { cut(self.at) };
            let reach = if w.is_some() { cut(at).max(head) } else { head };
            s[tail].iter().chain(&s[head..reach]).map(|x| x.1).collect()
        };
        self.at = at;
        for k in due { self.spawn(k, 0.0) }
        if w.is_some() && w != self.wave { self.wave = w; self.emit(GameEvent::Wave(w.unwrap())) }
        // the notes surge forward on each beat
        let pulse = 0.45 + 1.65 * (-ph * 3.0).exp();
        let lay = self.lay.clone();
        let mut leaks = vec![];
        let could = (self.gear(gear::DAL_SEGNO) as u32).saturating_sub(self.returns);
        let (mut sent_back, mut turned) = (could, false);
        let walls: Vec<(usize, f64)> = self.perfects.iter().filter(|p| p.note.is_some_and(|n| notes::kind(n) == notes::WHOLE)).map(|p| (p.track, p.d)).collect();
        let safe = self.perfects.iter().any(|p| p.note.is_some_and(|n| notes::kind(n) == notes::WHOLE && notes::gold(n)));
        for f in &mut self.foes {
            f.slow = (f.slow - dt).max(0.0);
            f.flash = (f.flash - dt * 6.0).max(0.0);
            f.hold = (f.hold - dt).max(0.0);
            let was = f.d;
            f.d += dt / (f.kind.spec().beats * lay.pace * bl) * pulse * match lay.mark(f.x, f.y) { Some(MarkKind::Fermata) => 0.6, Some(MarkKind::Accent) => 1.5, None => 1.0 } * if f.hold > 0.0 { 0.0 } else if f.slow > 0.0 { f.drag } else { 1.0 };
            // a whole note on the path lets nothing by
            if let Some(w) = walls.iter().filter(|w| w.0 == f.track && w.1 > was).map(|w| w.1).reduce(f64::min) { f.d = f.d.min(w - 0.006).max(was.min(f.d)) }
            (f.x, f.y) = lay.at(f.track, f.d);
            if f.d >= 1.0 && sent_back > 0 && !self.broken { sent_back -= 1; f.d = 0.5; (f.x, f.y) = lay.at(f.track, f.d); turned = true; continue }
            if f.d >= 1.0 { f.dead = true; leaks.push(f.kind.spec().dmg) }
        }
        self.returns += could - sent_back;
        if turned { self.emit(GameEvent::Gear(gear::DAL_SEGNO)) }
        // a fermata holds everything the first time a wave comes close
        if self.worn[gear::FERMATA].is_some() && !self.broken && self.held != self.wave && self.foes.iter().any(|f| !f.dead && f.d > 0.86) {
            self.held = self.wave;
            let (secs, all) = (self.gear(gear::FERMATA), self.golden(gear::FERMATA));
            for f in &mut self.foes { if all || f.kind != FoeKind::Cacophony { f.hold = f.hold.max(secs) } }
            self.emit(GameEvent::Gear(gear::FERMATA));
        }
        for d in leaks {
            if self.broken { continue }
            if safe { self.emit(GameEvent::Leak); continue }
            // health bought with starlight keeps its worth, but never outgrows what is coming
            self.hp -= d * if self.collect { 1.0 + LEAK * crate::maps::step(self.rank) as f64 } else { 1.0 };
            self.combo = 0;
            self.emit(GameEvent::Leak);
            if self.hp <= 0.0 && self.worn[gear::DA_CAPO].is_some() && !self.risen {
                self.risen = true;
                self.hp = (self.max_hp * self.gear(gear::DA_CAPO)).max(1.0);
                for f in &mut self.foes { f.d *= 0.06 }
                self.emit(GameEvent::Gear(gear::DA_CAPO));
                break;
            }
            if self.hp <= 0.0 { self.hp = 0.0; self.broken = true; self.emit(GameEvent::Broken) }
        }
        if self.collect { self.parade(crew, dt, dt / (PERFECT_BEATS * lay.pace * bl), bl) } else { self.duel(crew, dt / (PERFECT_BEATS * lay.pace * bl), bl) }
        while self.step < st { self.step += 1; if self.step >= 0 { self.play(crew, (at * 4.0).floor() as i64) } }
        let (due, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.hits).into_iter().partition(|h| h.t <= self.clock);
        self.hits = rest;
        for h in due { self.land(h, crew) }
        self.foes.retain(|f| !f.dead);
    }
    fn play(&mut self, crew: &Crew, g: i64) {
        let s = (g - self.map.down as i64 * 4).rem_euclid(16);
        let e = self.energy();
        if g % 4 == 0 {
            self.chorus = self.chorus.saturating_sub(1);
            if self.auto_chorus && self.meter >= 100.0 && self.chorus == 0 && (e > 0.6 || self.foes.len() > 9) { self.start_chorus(); }
        }
        let bl = (self.map.beats[self.bi + 1] - self.map.beats[self.bi]) / 1000.0;
        // the arpeggio: a run of shots spread over four beats
        if self.worn[gear::ARPEGGIO].is_some() && (!self.broken || self.golden(gear::ARPEGGIO)) {
            let p = self.worn[gear::ARPEGGIO].unwrap_or(0);
            let n = self.gear(gear::ARPEGGIO) as i64;
            if let Some(k) = (0..n).find(|k| k * 16 / n == s) {
                let top = crew.iter().flatten().map(|c| c.lvl).max().unwrap_or(1);
                // each shot of the run takes the next enemy along
                let mut near: Vec<(u32, f64, f64, f64)> = self.foes.iter().filter(|f| !f.dead && f.d > 0.02).map(|f| (f.id, f.d, f.x, f.y)).collect();
                near.sort_by(|a, b| b.1.total_cmp(&a.1));
                if let Some(&(id, _, x, y)) = near.get(k as usize % near.len().max(1)) {
                    self.hits.push(Hit { t: self.clock + HOP, foe: id, d: 80.0 * self.big * notes::power(gear::grade(p)) * lvl_dmg(top) * self.mult, band: -2, slot: None, attack: Attack::Tap, by: None });
                    self.emit(GameEvent::Pluck { x, y, pitch: 5 + k as i32 });
                }
            }
        }
        let clef = self.gear(gear::CLEF);
        let others = if self.golden(gear::CLEF) { clef / 2.0 } else { 0.0 };
        for (i, c) in crew.iter().enumerate().take(self.lay.slots.len()) {
            let Some(c) = c else { continue };
            let k = c.id.spec();
            let heard = if c.id == Shape::Metatron { e + [0.0, 0.18, 0.36, 1.0][c.rank(0)] } else { e };
            let mut force = 1.0;
            let mut on = c.id.plays(s, heard) || (self.chorus > 0 && c.id.plays((s + if c.id == Shape::Spiral { 1 } else { 2 }) % 16, heard));
            if c.id == Shape::Flower && s == 8 && c.rank(2) > 0 && !on { on = true; force = [0.0, 0.35, 0.6, 1.0][c.rank(2)] }
            if self.lay.gift(i) == Some(Gift::Echo) { let back = c.id.plays((s + 14) % 16, heard); if on && back { force *= 1.25 } else if back { on = true; force = 0.5 } }
            if self.lay.gift(i) == Some(Gift::Amplifier) { force *= 1.5 }
            if !on { continue }
            let (sx, sy) = self.lay.slots[i];
            let reach = self.lay.reach(i, c);
            let mut near: Vec<usize> = (0..self.foes.len()).filter(|&j| { let f = &self.foes[j]; !f.dead && f.d > 0.005 && (f.x - sx).powi(2) + (f.y - sy).powi(2) < reach * reach }).collect();
            if near.is_empty() { continue }
            near.sort_by(|&a, &b| self.foes[b].d.total_cmp(&self.foes[a].d));
            let d = k.dmg * self.big * c.might() * self.mult * (1.0 + blessing(crew, &self.lay, i)) * (0.75 + 0.6 * self.band(k.band)) * if self.chorus > 0 { 2.0 } else { 1.0 } * force * (1.0 + if k.band == self.clef { clef } else { others });
            self.shots[i] += 1;
            let shot = self.shots[i];
            let now = self.clock;
            let mut new = vec![];
            let mut hit = |f: &Foe, m: f64, delay: f64| new.push(Hit { t: now + delay, foe: f.id, d: d * m, band: k.band as i32, slot: Some(i), attack: k.attack, by: Some(*c) });
            let pick = if k.attack == Attack::Heavy { *near.iter().max_by(|&&a, &&b| self.foes[a].hp.total_cmp(&self.foes[b].hp)).unwrap() } else { near[0] };
            let target = self.foes[pick].clone();
            let mark = |f: &Foe| (f.id, f.x, f.y);
            let gap = |a: &Foe, b: &Foe| (a.x - b.x).hypot(a.y - b.y);
            let mut to = vec![mark(&target)];
            let mut r = reach;
            let mut both = false;
            match c.id {
                Shape::Merkaba => {
                    r = 105.0 * (1.0 + 0.2 * c.rank(0) as f64);
                    let mut blast = |at: &Foe, m: f64, delay: f64| for f in &self.foes { if !f.dead && gap(f, at) < r { hit(f, m * if f.id == at.id { 1.0 } else { 0.65 }, delay) } };
                    blast(&target, 1.0, HOP);
                    if c.rank(0) == 3 { blast(&target, 0.6, HOP + bl * 0.5) }
                    // the counter-rotating half looks for a note outside the first blast
                    if c.rank(1) > 0 { if let Some(&j) = near.iter().find(|&&j| gap(&self.foes[j], &target) >= r).or(near.get(1)) { let o = &self.foes[j]; to.push(mark(o)); blast(o, [0.0, 0.4, 0.7, 1.0][c.rank(1)], HOP) } }
                }
                Shape::Spiral => {
                    let st = &mut self.streak[i];
                    *st = if st.0 == target.id { (target.id, (st.1 + 1).min(8)) } else { (target.id, 0) };
                    let ramp = 1.0 + [0.0, 0.08, 0.14, 0.22][c.rank(0)] * st.1 as f64;
                    let crit = if c.rank(2) > 0 && shot % [8, 8, 5, 3][c.rank(2)] == 0 { 2.618 } else { 1.0 };
                    hit(&target, ramp * crit, HOP);
                    for &j in near.iter().skip(1).take(c.rank(1)) { hit(&self.foes[j], 0.4 * crit, HOP); to.push(mark(&self.foes[j])) }
                }
                Shape::Vesica => {
                    r = reach * 1.45;
                    both = c.rank(0) == 3;
                    let a = (target.y - sy).atan2(target.x - sx);
                    let (cy, cx) = a.sin_cos();
                    let wide = 38.0 * [1.0, 1.5, 2.0, 2.5][c.rank(1)];
                    let grow = [0.0, 0.3, 0.6, 1.0][c.rank(2)];
                    for way in if both { &[1.0, -1.0][..] } else { &[1.0][..] } {
                        let mut line: Vec<(f64, &Foe)> = self.foes.iter().filter(|f| !f.dead).filter_map(|f| {
                            let (dx, dy) = ((f.x - sx) * way, (f.y - sy) * way);
                            let al = dx * cx + dy * cy;
                            (al > 0.0 && al < r && (dx * cy - dy * cx).abs() < wide + f.kind.spec().r * 0.5).then_some((al, f))
                        }).collect();
                        line.sort_by(|a, b| a.0.total_cmp(&b.0));
                        for (n, (al, f)) in line.into_iter().enumerate() { hit(f, (1.0 + grow * n.min(6) as f64) * if c.rank(1) == 3 { 1.25 } else { 1.0 }, 0.05 + al / 2600.0) }
                    }
                }
                Shape::Sri => {
                    let leaps = 4 + 2 * c.rank(1);
                    let far = 190.0 * if c.rank(2) > 0 { 1.25 } else { 1.0 };
                    let mut path = vec![target.clone()];
                    while path.len() < leaps {
                        let cur = path.last().unwrap();
                        let step = |fresh: bool| self.foes.iter().filter(|f| !f.dead && f.id != cur.id && gap(f, cur) < far && (!fresh || !path.iter().any(|p| p.id == f.id))).min_by(|a, b| gap(a, cur).total_cmp(&gap(b, cur)));
                        // with the second branch, leaps may double back once fresh notes run out
                        let Some(b) = step(true).or_else(|| if c.rank(1) > 0 { step(false) } else { None }) else { break };
                        path.push(b.clone());
                    }
                    let end = path.len() - 1;
                    for (n, f) in path.iter().enumerate() {
                        let fade = if n == 0 { 1.0 } else { match c.rank(2) { 0 => 0.85, 1 => 1.0, 2 => 1.0 + 0.12 * n as f64, _ => 1.0 + 0.25 * n as f64 } };
                        hit(f, fade * if n == end { [1.0, 1.6, 2.4, 3.5][c.rank(0)] } else { 1.0 }, HOP + n as f64 * 0.05);
                        if n > 0 { to.push(mark(f)) }
                    }
                }
                Shape::Flower => {
                    for &j in &near { let f = &self.foes[j]; hit(f, if c.rank(0) == 3 { 1.25 } else { 1.0 }, 0.05 + (f.x - sx).hypot(f.y - sy) / 1600.0) }
                    for &j in &near { let f = &mut self.foes[j]; f.slow = f.slow.max([1.6, 2.4, 3.2, 3.6][c.rank(1)]); f.drag = if c.rank(1) == 3 { 0.25 } else { f.drag.min(0.5) } }
                }
                Shape::Metatron => {
                    let lift = if c.rank(2) == 3 { 1.2 } else { 1.0 };
                    if c.rank(1) > 0 && shot % 13 == 0 { for (n, &j) in near.iter().enumerate() { let f = &self.foes[j]; hit(f, lift * [0.0, 1.0, 2.0, 3.5][c.rank(1)], HOP); if n > 0 { to.push(mark(f)) } } } else { hit(&target, lift, HOP) }
                }
                Shape::Torus => {
                    for &j in &near { let f = &self.foes[j]; hit(f, 1.0, 0.05 + (f.x - sx).hypot(f.y - sy) / 1600.0) }
                    // heavy notes are harder to move
                    for &j in &near { let f = &mut self.foes[j]; let w = (f.kind.spec().cost + 1.0).sqrt(); f.d = (f.d - 0.05 / self.lay.pace * [1.0, 1.5, 2.0, 2.8][c.rank(0)] / w).max(0.006); f.hold = f.hold.max([0.0, 0.7, 1.2, 1.8][c.rank(1)] / w) }
                }
                Shape::Dodeca => {
                    hit(&target, 1.0, HOP);
                    if c.rank(1) > 0 { for f in &self.foes { if !f.dead && f.id != target.id && gap(f, &target) < 120.0 { hit(f, [0.0, 0.3, 0.5, 0.8][c.rank(1)], HOP + 0.05) } } }
                }
                Shape::Tree | Shape::Circle | Shape::Triangle | Shape::Pentagon => hit(&target, 1.0, HOP),
                Shape::Square => { hit(&target, 1.0, HOP); let f = &mut self.foes[pick]; f.slow = f.slow.max(1.1); f.drag = f.drag.min(0.6) }
                Shape::Line => {
                    r = reach * 1.2;
                    let (cy, cx) = (target.y - sy).atan2(target.x - sx).sin_cos();
                    for f in self.foes.iter().filter(|f| !f.dead) {
                        let (dx, dy) = (f.x - sx, f.y - sy);
                        let al = dx * cx + dy * cy;
                        if al > 0.0 && al < r && (dx * cy - dy * cx).abs() < 26.0 + f.kind.spec().r * 0.5 { hit(f, 1.0, 0.05 + al / 2600.0) }
                    }
                }
            }
            self.hits.append(&mut new);
            self.emit(GameEvent::Fire { slot: i, shape: c.id, to, r, both });
        }
    }
    fn land(&mut self, h: Hit, crew: &Crew) {
        let Some(i) = self.foes.iter().position(|f| f.id == h.foe && !f.dead) else { return };
        let f = &mut self.foes[i];
        let k = f.kind.spec();
        let strong = k.band == h.band;
        let mut d = h.d * if strong { 1.5 } else { 1.0 };
        let mut charge = 0.0;
        if let Some(c) = &h.by {
            match c.id {
                Shape::Merkaba if c.rank(2) > 0 => { if c.rank(2) == 3 && f.slow > 0.0 { d *= 1.4 } f.slow = f.slow.max([0.0, 0.5, 0.9, 1.2][c.rank(2)]) }
                Shape::Metatron => charge = [0.0, 0.12, 0.22, 0.35][c.rank(2)],
                Shape::Pentagon if matches!(f.kind, FoeKind::Flat | FoeKind::Cacophony) => d *= 1.5,
                Shape::Torus => d *= 1.0 + f.d * [0.0, 0.8, 1.6, 2.8][c.rank(2)],
                Shape::Dodeca => {
                    if matches!(f.kind, FoeKind::Flat | FoeKind::Cacophony) { d *= [1.0, 1.4, 1.9, 2.6][c.rank(2)] }
                    if f.kind != FoeKind::Cacophony && f.hp - d < f.max * [0.0, 0.1, 0.18, 0.28][c.rank(0)] { d = d.max(f.hp) }
                }
                _ => {}
            }
        }
        if charge > 0.0 { self.fill(charge) }
        self.hurt(i, d, strong, h.attack, h.slot, crew);
    }
    /// Take health from a note, and settle up if that resolves it
    fn hurt(&mut self, i: usize, d: f64, strong: bool, attack: Attack, slot: Option<usize>, crew: &Crew) {
        let d = d * (1.0 + self.gear(gear::CRESCENDO) * self.along());
        let f = &mut self.foes[i];
        let k = f.kind.spec();
        let before = f.hp;
        f.hp -= d;
        f.flash = 1.0;
        let (x, y, kind, fd, track, dead) = (f.x, f.y, f.kind, f.d, f.track, f.hp <= 0.0);
        if dead { f.dead = true }
        if let Some(i) = slot { self.dealt[i] += d.min(before) }
        self.emit(GameEvent::Hit { x, y, r: k.r, dmg: d, strong, attack, slot });
        if dead {
            self.kills += 1;
            self.combo += 1;
            self.best = self.best.max(self.combo);
            let fruit = slot.map_or(0.0, |s| harvest(crew, &self.lay, s));
            let pay = if self.lay.mark(x, y) == Some(MarkKind::Accent) { 1.6 } else { 1.0 } * k.cost * self.ramp(1.22) * self.pay_k * self.mult.sqrt() * (1.0 + fruit) * if self.broken { 0.5 } else { 1.0 };
            self.earned += pay;
            self.score += k.cost * 10.0 * self.ramp(1.12) * if self.broken { 0.0 } else { 1.0 };
            self.fill(k.cost * 1.15 * if self.quick_chorus { 1.8 } else { 1.0 });
            self.emit(GameEvent::Kill { x, y, kind, pay });
            if kind == FoeKind::Discord { for o in [-0.012, 0.012] { self.spawn_on(FoeKind::Stray, (fd + o / self.lay.pace).max(0.0), track) } }
        }
    }
    /// Fill the chorus; a tuned Ophanim answers with perfect notes as it goes
    fn fill(&mut self, v: f64) {
        let was = self.meter;
        let v = v * if self.along() > 0.8 { 1.0 + self.gear(gear::CODA) } else { 1.0 };
        self.meter = (self.meter + v).min(100.0);
        if self.broken { return }
        if self.collect {
            // each quarter of the bar sends one of the player's bars, in order
            self.filled += self.meter - was;
            let every = 25.0 / [1.0, 1.25, 1.6, 2.2][self.gyro[0].min(3) as usize];
            while self.filled >= every { self.filled -= every; let b = self.sent_bars % notes::BARS; self.sent_bars += 1; self.strike_up(b, 1.0, 0.0) }
            return;
        }
        if self.gyro[0] == 0 { return }
        self.filled += self.meter - was;
        let every = [100.0, 25.0, 16.0, 10.0][self.gyro[0].min(3) as usize];
        while self.filled >= every { self.filled -= every; self.release(if self.gyro[2] >= 2 { 2 } else { 1 }) }
    }
    fn release(&mut self, n: usize) { let from = self.due.iter().copied().fold(self.clock, f64::max); for i in 0..n { self.due.push(from + 0.22 * (i + 1) as f64) } }
    /// Send a bar out on the beat, in the rhythm it is written in
    fn strike_up(&mut self, bar: usize, force: f64, late: f64) {
        let Some(b) = self.music.get(bar).filter(|b| !b.is_empty()).cloned() else { return };
        let start = self.beat.floor() + 1.0 + late;
        let mut at = 0.0;
        for n in &b {
            for (k, p) in notes::parts(*n).iter().enumerate() { self.march.push((start + at + p, *n, force, notes::pitch(bar, at + p), k == 0, bar)) }
            at += notes::beats(*n) as f64;
        }
        // Harmony: the strongest note comes back after the last
        if self.gyro[2] >= 2 { let n = *b.iter().max_by_key(|n| (notes::grade(**n), notes::beats(**n))).unwrap(); for (k, p) in notes::parts(n).iter().enumerate() { self.march.push((start + at + p, n, force, notes::pitch(bar, at + p), k == 0, bar)) } }
    }
    /// The player's notes set out on their beats, run up the staff and do what they do
    fn parade(&mut self, crew: &Crew, dt: f64, step: f64, bl: f64) {
        let now = self.beat;
        let (out, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.march).into_iter().partition(|m| m.0 <= now);
        self.march = rest;
        let lanes = self.lay.tracks.len();
        for (_, n, force, pitch, first, bar) in out {
            if self.broken { continue }
            let top = crew.iter().flatten().map(|c| c.lvl).max().unwrap_or(1);
            let toll = [1.0, 1.4, 2.0, 2.8][self.gyro[1].min(3) as usize];
            let share = notes::beats(n) as f64 / notes::parts(n).len() as f64 * if notes::kind(n) == notes::WHOLE { 1.2 } else { 1.0 };
            let power = NOTE * self.big * notes::power(n) * lvl_dmg(top) * self.mult * toll * share * force;
            let worst = self.foes.iter().filter(|f| !f.dead).max_by(|a, b| a.d.total_cmp(&b.d)).map_or(0, |f| f.track);
            let track = (worst + bar) % lanes;
            let (x, y) = self.lay.at(track, 1.0);
            self.next_id += 1;
            self.perfects.push(Perfect { id: self.next_id, track, d: 1.0, x, y, power, max: power, note: Some(n), met: vec![], stood: 0.0 });
            self.emit(GameEvent::March { note: n, pitch, first });
        }
        let slows = self.gyro[2] > 0;
        let ticked = (now - dt / bl).floor() < now.floor();
        let mut ps = std::mem::take(&mut self.perfects);
        for p in &mut ps {
            let n = p.note.unwrap_or(notes::FIRST);
            let gold = notes::gold(n);
            let was = p.d;
            if notes::kind(n) == notes::WHOLE {
                // walks out, stops where it meets something or well down the path, and strikes on every beat
                let close: Vec<usize> = (0..self.foes.len()).filter(|&i| { let f = &self.foes[i]; !f.dead && f.track == p.track && f.d <= p.d && f.d > p.d - 0.03 }).collect();
                if close.is_empty() && p.d > 0.42 { p.d -= step * 0.8 } else { p.stood += dt / bl }
                (p.x, p.y) = self.lay.at(p.track, p.d);
                if ticked && p.stood > 0.0 {
                    let each = p.max * 0.07;
                    for i in close.into_iter().take(5) {
                        let d = each.min(self.foes[i].hp).min(p.power);
                        if d <= 0.0 { continue }
                        // it wears down no faster than it strikes
                        p.power -= d * 0.8;
                        if slows { self.foes[i].slow = self.foes[i].slow.max(1.5 * bl.max(0.4)) }
                        self.by_gyro += d;
                        let (x, y) = (self.foes[i].x, self.foes[i].y);
                        self.hurt(i, d + 1e-9, false, Attack::Tap, None, crew);
                        self.emit(GameEvent::Clash { x, y, spent: false });
                    }
                }
                // even a wall grows tired
                if p.stood > 32.0 { p.power = 0.0 }
                continue;
            }
            p.d -= step * match notes::kind(n) { notes::EIGHTHS => 1.8, notes::HALF => 0.85, notes::REST => 1.2, _ => 1.0 };
            (p.x, p.y) = self.lay.at(p.track, p.d);
            while p.power > 0.0 {
                let Some(i) = (0..self.foes.len()).filter(|&i| { let f = &self.foes[i]; !f.dead && f.track == p.track && !p.met.contains(&f.id) && f.d <= was + 0.004 && f.d >= p.d - 0.012 }).max_by(|&a, &b| self.foes[a].d.total_cmp(&self.foes[b].d)) else { break };
                let (id, x, y, hp, boss) = { let f = &self.foes[i]; (f.id, f.x, f.y, f.hp, f.kind == FoeKind::Cacophony) };
                if slows { let f = &mut self.foes[i]; f.slow = f.slow.max(1.5 * bl.max(0.4)) }
                let d = match notes::kind(n) {
                    // passes through, leaving silence behind it
                    notes::REST => {
                        p.met.push(id);
                        if !boss || gold { let f = &mut self.foes[i]; f.hold = f.hold.max(if boss { 1.0 } else { 1.4 + 0.25 * notes::tier(n) as f64 }) }
                        let d = (p.max * 0.25).min(p.power);
                        p.power -= d;
                        d
                    }
                    notes::EIGHTHS if gold && p.met.is_empty() => { p.met.push(id); p.power }
                    notes::QUARTER if gold => { let d = (p.power * 2.0).min(hp); p.power -= d / 2.0; d }
                    _ => { let d = p.power.min(hp); p.power -= d; d }
                };
                if notes::kind(n) == notes::HALF {
                    let back = 0.05 / self.lay.pace;
                    for f in self.foes.iter_mut().filter(|f| !f.dead && f.track == p.track && (gold || f.id == id)) { f.d = (f.d - back / if f.kind == FoeKind::Cacophony { 4.0 } else { 1.0 }).max(0.006) }
                }
                self.by_gyro += d.min(hp);
                self.hurt(i, d + 1e-9, false, Attack::Tap, None, crew);
                if notes::kind(n) == notes::SIXTEENTHS {
                    let spent = p.power <= 0.0;
                    let (r, share) = if gold && spent { (170.0, p.max * 0.8) } else { (95.0, d * 0.4) };
                    if gold && spent { self.emit(GameEvent::Burst { x, y, r }) }
                    for j in 0..self.foes.len() { let f = &self.foes[j]; if !f.dead && f.id != id && (f.x - x).hypot(f.y - y) < r { self.by_gyro += share.min(f.hp); self.hurt(j, share, false, Attack::Tap, None, crew) } }
                }
                self.emit(GameEvent::Clash { x, y, spent: p.power <= 0.0 });
            }
        }
        ps.retain(|p| p.power > p.max * 0.004 && p.d > 0.0);
        self.perfects = ps;
    }
    /// Perfect notes set out, run up the staff, and contest every malformed note they meet
    fn duel(&mut self, crew: &Crew, step: f64, bl: f64) {
        let t = self.clock;
        let out = self.due.iter().filter(|d| **d <= t).count();
        self.due.retain(|d| *d > t);
        for _ in 0..out {
            if self.broken { break }
            self.next_id += 1;
            let top = best(crew);
            let power = 48.0 * self.big * top * self.mult * [1.0, 1.8, 3.2, 5.8][self.gyro[1].min(3) as usize];
            // towards whichever track is in most trouble, then the others in turn
            let n = self.lay.tracks.len();
            let worst = self.foes.iter().filter(|f| !f.dead).max_by(|a, b| a.d.total_cmp(&b.d)).map_or(0, |f| f.track);
            let track = (worst + self.sent) % n;
            self.sent = (self.sent + 1) % n;
            let (x, y) = self.lay.at(track, 1.0);
            self.perfects.push(Perfect { id: self.next_id, track, d: 1.0, x, y, power, max: power, note: None, met: vec![], stood: 0.0 });
            self.emit(GameEvent::Perfect);
        }
        let mut ps = std::mem::take(&mut self.perfects);
        for p in &mut ps {
            let was = p.d;
            p.d -= step;
            (p.x, p.y) = self.lay.at(p.track, p.d);
            while p.power > 0.0 {
                // the first note in its way, nearest first
                let Some(i) = (0..self.foes.len()).filter(|&i| { let f = &self.foes[i]; !f.dead && f.track == p.track && f.d <= was + 0.004 && f.d >= p.d - 0.012 }).max_by(|&a, &b| self.foes[a].d.total_cmp(&self.foes[b].d)) else { break };
                let f = &mut self.foes[i];
                let d = p.power.min(f.hp);
                p.power -= d;
                if self.gyro[2] > 0 { f.slow = f.slow.max(1.5 * bl.max(0.4)) }
                let (x, y) = (f.x, f.y);
                self.by_gyro += d;
                self.hurt(i, d + 1e-9, false, Attack::Tap, None, crew);
                self.emit(GameEvent::Clash { x, y, spent: p.power <= 0.0 });
            }
        }
        ps.retain(|p| p.power > 0.0 && p.d > 0.0);
        self.perfects = ps;
    }
    /// Two circles have traded shapes: what each has done goes with it
    pub fn traded(&mut self, a: usize, b: usize) { self.dealt.swap(a, b); self.shots.swap(a, b); self.streak.swap(a, b) }
    pub fn start_chorus(&mut self) -> bool {
        if self.meter < 100.0 || self.chorus > 0 { return false }
        self.meter = 0.0;
        self.chorus = 12;
        // everything at once, and twice as strong
        if self.collect && !self.broken { for b in 0..notes::BARS { self.strike_up(b, 2.0, 0.0); if self.gyro[2] >= 3 { self.strike_up(b, 2.0, notes::BEATS as f64) } } }
        if !self.collect && self.gyro[0] > 0 && self.gyro[2] >= 3 && !self.broken { self.release(5) }
        self.emit(GameEvent::Chorus);
        true
    }
    /// A tap near the beat fills the chorus and strikes the lead note. 2 = perfect, 1 = good.
    pub fn tap(&mut self, crew: &Crew, t: f64) -> u8 {
        let ms = t * 1000.0;
        let from = self.bi.saturating_sub(1);
        let d = self.map.beats.iter().skip(from).take(4).map(|b| (b - ms).abs()).fold(1e9, f64::min);
        if t - self.last_tap < 0.22 && t >= self.last_tap { return 0 }
        self.last_tap = t;
        let g = if d < 70.0 { 2 } else if d < 130.0 { 1 } else { 0 };
        if g > 0 {
            self.fill(g as f64 * 1.5);
            if !self.broken { self.score += g as f64 * 4.0 }
            let top = best(crew);
            if let Some(f) = self.foes.iter().filter(|f| !f.dead).max_by(|a, b| a.d.total_cmp(&b.d)) {
                self.hits.push(Hit { t: self.clock + 0.06, foe: f.id, d: g as f64 * 4.0 * self.big * self.mult * top * 0.6, band: -2, slot: None, attack: Attack::Tap, by: None });
            }
        }
        g
    }
}
/// The strongest shape standing, which sets how hard taps and perfect notes land
fn best(crew: &Crew) -> f64 { crew.iter().flatten().map(|c| c.might()).fold(0.0, f64::max).max(if crew.iter().flatten().next().is_none() { 1.0 } else { 0.0 }) }
/// Spend on the cheapest level again and again, until nothing more can be afforded; returns the slots that went up, once each.
pub fn auto_buy(gold: &mut f64, crew: &mut Crew) -> Vec<usize> {
    let mut out = vec![];
    for _ in 0..20_000 {
        let best = crew.iter().enumerate().filter_map(|(i, c)| c.map(|c| (lvl_cost(c.lvl), i))).fold(None, |b: Option<(f64, usize)>, c| if b.map_or(true, |b| c.0 < b.0) { Some(c) } else { b });
        let Some((cost, i)) = best else { break };
        if cost > *gold { break }
        *gold -= cost;
        crew[i].as_mut().unwrap().lvl += 1;
        if !out.contains(&i) { out.push(i) }
    }
    out
}
