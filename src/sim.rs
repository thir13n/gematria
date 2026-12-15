//! The rules of the game. No drawing, no audio, no browser: driven only by song time, so whole songs can be replayed in tests.
use crate::analysis::BeatMap;
use serde::{Deserialize, Serialize};
use std::f64::consts::FRAC_PI_2;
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
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Attack { Splash, Shot, Pierce, Chain, Nova, /// drags everything in range back down the staff
    Pull, /// one heavy shot at the toughest note in range
    Heavy, Tap }
pub struct ShapeSpec { pub name: &'static str, pub sub: &'static str, pub band: usize, pub range: f64, pub dmg: f64, pub attack: Attack, pub col: u32, pub rhythm: &'static str, pub what: &'static str }
impl Shape {
    pub const ALL: [Shape; 9] = [Shape::Merkaba, Shape::Spiral, Shape::Vesica, Shape::Sri, Shape::Flower, Shape::Metatron, Shape::Torus, Shape::Dodeca, Shape::Tree];
    pub fn spec(self) -> &'static ShapeSpec {
        const S: [ShapeSpec; 9] = [
            ShapeSpec { name: "Merkaba", sub: "Two spinning tetrahedra", band: 0, range: 250.0, dmg: 8.6, attack: Attack::Splash, col: 0xffb52e, rhythm: "Every beat", what: "Splash around the target" },
            ShapeSpec { name: "Golden Spiral", sub: "Seeds at the golden angle", band: 1, range: 290.0, dmg: 6.2, attack: Attack::Shot, col: 0xf6ff5c, rhythm: "Every half beat", what: "Fast single shots" },
            ShapeSpec { name: "Vesica Piscis", sub: "Two circles, one eye", band: 1, range: 370.0, dmg: 18.0, attack: Attack::Pierce, col: 0x4fb4ff, rhythm: "Every 2 beats", what: "Beam that pierces the whole line" },
            ShapeSpec { name: "Sri Yantra", sub: "Nine interlocking triangles", band: 2, range: 300.0, dmg: 8.0, attack: Attack::Chain, col: 0x4dffb0, rhythm: "Off-beats", what: "Leaps between 4 notes" },
            ShapeSpec { name: "Flower of Life", sub: "Nineteen circles in bloom", band: 2, range: 275.0, dmg: 18.0, attack: Attack::Nova, col: 0xffffff, rhythm: "First beat of the bar", what: "Hits everything near and slows it" },
            ShapeSpec { name: "Metatron\u{2019}s Cube", sub: "Thirteen circles, every line", band: 0, range: 260.0, dmg: 4.1, attack: Attack::Shot, col: 0xb58cff, rhythm: "Faster as the song gets louder", what: "Rapid shots, best at the peaks" },
            ShapeSpec { name: "Torus", sub: "A ring that breathes itself in", band: 0, range: 265.0, dmg: 13.0, attack: Attack::Pull, col: 0x35e8ff, rhythm: "Third beat of the bar", what: "Hits everything near and drags it back" },
            ShapeSpec { name: "Dodecahedron", sub: "Twelve pentagons, the fifth solid", band: 2, range: 350.0, dmg: 30.0, attack: Attack::Heavy, col: 0xff9e7a, rhythm: "Beats 2 and 4", what: "Heavy blow to the toughest note in range" },
            ShapeSpec { name: "Tree of Life", sub: "Ten spheres, twenty-two paths", band: 1, range: 345.0, dmg: 9.0, attack: Attack::Shot, col: 0xb9ff6a, rhythm: "Every 2 beats", what: "Strengthens the shapes around it" },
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
            Shape::Metatron => e > 0.62 || if e > 0.3 { s % 2 == 0 } else { s % 4 == 0 },
        }
    }
}

pub const SLOTS: usize = 9;
/// How much a Tree of Life at this level adds to each neighbour's damage
pub fn aura(l: u32) -> f64 { (0.24 + 0.01 * l as f64).min(0.75) }
/// The total lent to one circle by the trees around it
pub fn blessing(crew: &Crew, lay: &Layout, slot: usize) -> f64 {
    let (x, y) = lay.slots[slot];
    let reach = Shape::Tree.spec().range;
    crew.iter().enumerate().filter_map(|(j, c)| { let c = (*c)?; (j != slot && c.id == Shape::Tree && (lay.slots[j].0 - x).hypot(lay.slots[j].1 - y) < reach).then(|| aura(c.lvl)) }).sum()
}
const HOP: f64 = 0.11;
pub fn lvl_dmg(l: u32) -> f64 { (1.0 + 0.22 * (l as f64 - 1.0)) * 1.6f64.powi((l / 10) as i32) }
pub fn lvl_cost(l: u32) -> f64 { (9.0 * 1.17f64.powi(l as i32 - 1)).ceil() }
pub fn hire_cost(n: usize) -> f64 { if n == 0 { 0.0 } else { (15.0 * 2.75f64.powi(n as i32 - 1)).ceil() } }
pub fn heart_cost(l: u32) -> f64 { (60.0 * 1.9f64.powi(l as i32 - 1)).ceil() }
pub fn fan_mult(f: f64) -> f64 { 1.0 + 0.04 * f }
pub fn fans_for(total: f64) -> f64 { ((total / 25000.0).powf(0.45) * 4.0).floor() }

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub struct Tower { pub id: Shape, pub lvl: u32 }
pub type Crew = [Option<Tower>; SLOTS];

struct Rng(i32);
impl Rng {
    fn next(&mut self) -> f64 {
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

/// Read the beat map into waves and a spawn list.
pub fn plan(map: &BeatMap) -> Plan {
    let n = map.e.len() as i64;
    let e: Vec<f64> = map.e.iter().map(|v| v / 99.0).collect();
    let bands = [ranks(&map.l), ranks(&map.m), ranks(&map.h)];
    let mut rng = Rng(7);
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

    let mut spawns = vec![];
    let mut budget = 0.0;
    let mut want: Option<FoeKind> = None;
    for w in &waves {
        if w.boss { spawns.push((w.from as f64 + 2.0, FoeKind::Cacophony)) }
        for b in w.from + if w.i > 0 { 3 } else { 4 }..w.to {
            let v = e[b];
            budget = f64::min(budget + 0.3 + 1.25 * v.powf(1.35), 9.0);
            // the strongest band picks the note; heavy ones wait until the music has paid for them
            let kind = *want.get_or_insert_with(|| {
                let k = argmax([bands[0][b], bands[1][b] * 0.97, bands[2][b] * 0.96]);
                if v < 0.22 || rng.next() < 0.34 { FoeKind::Stray } else { [FoeKind::Flat, FoeKind::Discord, FoeKind::Sharp][if rng.next() < 0.75 { k } else { w.band }] }
            });
            let cost = kind.spec().cost;
            for c in 0..2 {
                if budget < cost { break }
                spawns.push((b as f64 + c as f64 * 0.5, kind));
                budget -= cost;
                if matches!(kind, FoeKind::Flat | FoeKind::Discord) || c == 1 || budget < cost { want = None; break }
            }
        }
    }
    spawns.sort_by(|a, b| a.0.total_cmp(&b.0));
    for w in &mut waves { for s in &spawns { if s.0 >= w.from as f64 && s.0 < w.to as f64 { w.mix[s.1 as usize] += 1 } } }
    Plan { waves, spawns, e, bands }
}

// ---- the track: compass and ruler only ----
#[derive(Clone, Copy, Debug)]
pub struct TrackPoint { pub x: f64, pub y: f64, pub nx: f64, pub ny: f64, /// 1 on the straights, easing to .22 in the turns
    pub calm: f64 }
pub struct Layout { pub w: f64, pub h: f64, pub pts: Vec<TrackPoint>, pub slots: [(f64, f64); SLOTS], pub heart: (f64, f64) }
enum Seg { Line(f64, f64), /// centre, radius, from and to in quarter turns
    Arc(f64, f64, f64, f64, f64) }
pub const TRACK_N: usize = 320;

impl Layout {
    pub fn at(&self, d: f64) -> (f64, f64) {
        let f = d.clamp(0.0, 1.0) * TRACK_N as f64;
        let i = (f as usize).min(TRACK_N - 1);
        let (u, a, b) = (f - i as f64, &self.pts[i], &self.pts[i + 1]);
        (a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u)
    }
    fn new(w: f64, h: f64, start: (f64, f64), segs: &[Seg], slots: [(f64, f64); SLOTS], heart: (f64, f64)) -> Rc<Self> {
        let mut p = vec![];
        let mut q = start;
        for s in segs {
            match *s {
                Seg::Line(x, y) => { for i in 0..=40 { let u = i as f64 / 40.0; p.push((q.0 + (x - q.0) * u, q.1 + (y - q.1) * u)) } q = (x, y) }
                Seg::Arc(cx, cy, r, a, b) => { for i in 1..=60 { let g = (a + (b - a) * i as f64 / 60.0) * FRAC_PI_2; p.push((cx + g.cos() * r, cy + g.sin() * r)) } q = *p.last().unwrap() }
            }
        }
        let mut l = vec![0.0];
        for i in 1..p.len() { l.push(l[i - 1] + (p[i].0 - p[i - 1].0).hypot(p[i].1 - p[i - 1].1)) }
        let total = *l.last().unwrap();
        let mut j = 0;
        let mut pts: Vec<TrackPoint> = (0..=TRACK_N).map(|i| {
            let s = total * i as f64 / TRACK_N as f64;
            while j < l.len() - 2 && l[j + 1] < s { j += 1 }
            let d = l[j + 1] - l[j];
            let u = (s - l[j]) / if d == 0.0 { 1.0 } else { d };
            TrackPoint { x: p[j].0 + (p[j + 1].0 - p[j].0) * u, y: p[j].1 + (p[j + 1].1 - p[j].1) * u, nx: 0.0, ny: 0.0, calm: 1.0 }
        }).collect();
        for i in 0..=TRACK_N {
            let (a, b) = (pts[i.saturating_sub(1)], pts[(i + 1).min(TRACK_N)]);
            let n = (b.x - a.x).hypot(b.y - a.y);
            pts[i].nx = -(b.y - a.y) / n;
            pts[i].ny = (b.x - a.x) / n;
        }
        for i in 0..=TRACK_N as i64 {
            let g = |k: i64| pts[(i + k).clamp(0, TRACK_N as i64) as usize];
            let c = (-9..=9).filter(|&k| { let (a, b) = (g(k), g(k + 1)); (a.nx * b.ny - a.ny * b.nx).abs() > 0.01 }).count();
            pts[i as usize].calm = 1.0 - 0.78 * (c as f64 / 9.0).min(1.0);
        }
        Rc::new(Self { w, h, pts, slots, heart })
    }
    pub fn tall() -> Rc<Self> {
        use Seg::*;
        Self::new(1000.0, 1500.0, (-70.0, 150.0), &[Line(780.0, 150.0), Arc(780.0, 310.0, 160.0, -1.0, 1.0), Line(220.0, 470.0), Arc(220.0, 630.0, 160.0, -1.0, -3.0), Line(780.0, 790.0), Arc(780.0, 950.0, 160.0, -1.0, 1.0), Line(655.0, 1110.0), Arc(655.0, 1265.0, 155.0, -1.0, -2.0)],
            [(500.0, 310.0), (220.0, 310.0), (780.0, 310.0), (500.0, 630.0), (780.0, 630.0), (220.0, 630.0), (780.0, 950.0), (500.0, 950.0), (220.0, 950.0)], (500.0, 1352.0))
    }
    pub fn wide() -> Rc<Self> {
        use Seg::*;
        Self::new(1760.0, 960.0, (-70.0, 150.0), &[Line(1520.0, 150.0), Arc(1520.0, 305.0, 155.0, -1.0, 1.0), Line(240.0, 460.0), Arc(240.0, 615.0, 155.0, -1.0, -3.0), Line(1450.0, 770.0)],
            [(880.0, 305.0), (560.0, 305.0), (1200.0, 305.0), (880.0, 615.0), (560.0, 615.0), (1200.0, 615.0), (240.0, 305.0), (1520.0, 305.0), (240.0, 615.0)], (1590.0, 770.0))
    }
}

// ---- one play of one song ----
#[derive(Clone, Debug)]
pub struct Foe { pub id: u32, pub kind: FoeKind, pub hp: f64, pub max: f64, pub d: f64, pub slow: f64, pub off: f64, pub flash: f64, pub x: f64, pub y: f64, pub dead: bool }
struct Hit { t: f64, foe: u32, d: f64, band: i32, slot: Option<usize>, attack: Attack }
#[derive(Clone, Debug)]
pub enum GameEvent {
    Fire { slot: usize, shape: Shape, to: Vec<(u32, f64, f64)> },
    Hit { x: f64, y: f64, r: f64, dmg: f64, strong: bool, attack: Attack, slot: Option<usize> },
    Kill { x: f64, y: f64, kind: FoeKind, pay: f64 },
    Leak, Broken, Chorus, Wave(usize),
}
pub struct RunConfig { pub map: Rc<BeatMap>, pub layout: Rc<Layout>, pub rank: u32, pub base: f64, pub pay: f64, pub mult: f64, pub heart: u32 }
pub struct Run {
    pub map: Rc<BeatMap>, pub plan: Plan, pub lay: Rc<Layout>, pub rank: u32, mult: f64, hp_k: f64, pay_k: f64,
    pub hp: f64, pub max_hp: f64, pub foes: Vec<Foe>, hits: Vec<Hit>, pub t: f64, pub bi: usize, pub pos: f64, pub step: i64, si: usize,
    pub events: Vec<GameEvent>, pub kills: u32, pub earned: f64, pub meter: f64, pub chorus: u32, pub auto_chorus: bool, pub broken: bool, next_id: u32,
    pub wave: Option<usize>, combo: u32, pub best: u32, pub dealt: [f64; SLOTS], last_tap: f64,
}
impl Run {
    pub fn new(c: RunConfig) -> Self {
        let hp = 20.0 + 6.0 * (c.heart as f64 - 1.0);
        Self { plan: plan(&c.map), map: c.map, lay: c.layout, rank: c.rank, mult: c.mult, hp_k: c.base * 1.5f64.powi(c.rank as i32 - 1), pay_k: c.pay * 1.45f64.powi(c.rank as i32 - 1),
            hp, max_hp: hp, foes: vec![], hits: vec![], t: 0.0, bi: 0, pos: 0.0, step: -1, si: 0, events: vec![], kills: 0, earned: 0.0, meter: 0.0, chorus: 0, auto_chorus: true, broken: false,
            next_id: 0, wave: None, combo: 0, best: 0, dealt: [0.0; SLOTS], last_tap: -1.0 }
    }
    pub fn energy(&self) -> f64 { self.plan.e[self.bi.min(self.plan.e.len() - 1)] }
    pub fn band(&self, b: usize) -> f64 { self.plan.bands[b].get(self.bi).copied().unwrap_or(0.0) }
    fn beat_at(&mut self, t: f64) -> f64 {
        let (b, ms) = (&self.map.beats, t * 1000.0);
        while self.bi < b.len() - 2 && b[self.bi + 1] <= ms { self.bi += 1 }
        while self.bi > 0 && b[self.bi] > ms { self.bi -= 1 }
        self.bi as f64 + (ms - b[self.bi]) / (b[self.bi + 1] - b[self.bi])
    }
    fn emit(&mut self, e: GameEvent) { if self.events.len() < 400 { self.events.push(e) } }
    pub fn spawn(&mut self, kind: FoeKind, d: f64) {
        self.next_id += 1;
        let hp = kind.spec().hp * self.hp_k;
        let (x, y) = self.lay.at(d);
        self.foes.push(Foe { id: self.next_id, kind, hp, max: hp, d, slow: 0.0, off: ((self.next_id * 37 % 7) as f64 - 3.0) * 7.0, flash: 0.0, x, y, dead: false });
    }
    pub fn advance(&mut self, crew: &Crew, t: f64) { while self.t < t - 1e-6 { let dt = f64::min(1.0 / 60.0, t - self.t); self.tick(crew, dt) } }
    fn tick(&mut self, crew: &Crew, dt: f64) {
        self.t += dt;
        let p = self.beat_at(self.t);
        self.pos = p;
        let st = (p * 4.0).floor() as i64;
        let bl = (self.map.beats[self.bi + 1] - self.map.beats[self.bi]) / 1000.0;
        let ph = p - p.floor();
        while self.si < self.plan.spawns.len() && self.plan.spawns[self.si].0 <= p { let k = self.plan.spawns[self.si].1; self.si += 1; self.spawn(k, 0.0) }
        let w = self.plan.waves.iter().position(|w| p >= w.from as f64 && p < w.to as f64);
        if w.is_some() && w != self.wave { self.wave = w; self.emit(GameEvent::Wave(w.unwrap())) }
        // the notes surge forward on each beat
        let pulse = 0.45 + 1.65 * (-ph * 3.0).exp();
        let lay = self.lay.clone();
        let mut leaks = vec![];
        for f in &mut self.foes {
            f.slow = (f.slow - dt).max(0.0);
            f.flash = (f.flash - dt * 6.0).max(0.0);
            f.d += dt / (f.kind.spec().beats * bl) * pulse * if f.slow > 0.0 { 0.5 } else { 1.0 };
            (f.x, f.y) = lay.at(f.d);
            if f.d >= 1.0 { f.dead = true; leaks.push(f.kind.spec().dmg) }
        }
        for d in leaks {
            if self.broken { continue }
            self.hp -= d;
            self.combo = 0;
            self.emit(GameEvent::Leak);
            if self.hp <= 0.0 { self.hp = 0.0; self.broken = true; self.emit(GameEvent::Broken) }
        }
        while self.step < st { self.step += 1; if self.step >= 0 { self.play(crew, self.step) } }
        let (due, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.hits).into_iter().partition(|h| h.t <= self.t);
        self.hits = rest;
        for h in due { self.land(h) }
        self.foes.retain(|f| !f.dead);
    }
    fn play(&mut self, crew: &Crew, g: i64) {
        let s = (g - self.map.down as i64 * 4).rem_euclid(16);
        let e = self.energy();
        if g % 4 == 0 {
            self.chorus = self.chorus.saturating_sub(1);
            if self.auto_chorus && self.meter >= 100.0 && self.chorus == 0 && (e > 0.6 || self.foes.len() > 9) { self.start_chorus(); }
        }
        for (i, c) in crew.iter().enumerate() {
            let Some(c) = c else { continue };
            let k = c.id.spec();
            if !c.id.plays(s, e) && !(self.chorus > 0 && c.id.plays((s + if c.id == Shape::Spiral { 1 } else { 2 }) % 16, e)) { continue }
            let (sx, sy) = self.lay.slots[i];
            let mut near: Vec<usize> = (0..self.foes.len()).filter(|&j| { let f = &self.foes[j]; !f.dead && f.d > 0.005 && (f.x - sx).powi(2) + (f.y - sy).powi(2) < k.range * k.range }).collect();
            if near.is_empty() { continue }
            near.sort_by(|&a, &b| self.foes[b].d.total_cmp(&self.foes[a].d));
            let d = k.dmg * lvl_dmg(c.lvl) * self.mult * (1.0 + blessing(crew, &self.lay, i)) * (0.75 + 0.6 * self.band(k.band)) * if self.chorus > 0 { 2.0 } else { 1.0 };
            let now = self.t;
            let mut new = vec![];
            let mut hit = |f: &Foe, m: f64, delay: f64| new.push(Hit { t: now + delay, foe: f.id, d: d * m, band: k.band as i32, slot: Some(i), attack: k.attack });
            let pick = if k.attack == Attack::Heavy { *near.iter().max_by(|&&a, &&b| self.foes[a].hp.total_cmp(&self.foes[b].hp)).unwrap() } else { near[0] };
            let target = self.foes[pick].clone();
            let mut to = vec![(target.id, target.x, target.y)];
            match k.attack {
                Attack::Shot | Attack::Heavy | Attack::Tap => hit(&target, 1.0, HOP),
                Attack::Pull => {
                    for &j in &near { let f = &self.foes[j]; hit(f, 1.0, 0.05 + (f.x - sx).hypot(f.y - sy) / 1600.0) }
                    // heavy notes are harder to move
                    for &j in &near { let f = &mut self.foes[j]; f.d = (f.d - 0.05 / (f.kind.spec().cost + 1.0).sqrt()).max(0.006) }
                }
                Attack::Splash => for f in &self.foes { if !f.dead && (f.x - target.x).powi(2) + (f.y - target.y).powi(2) < 105.0 * 105.0 { hit(f, if f.id == target.id { 1.0 } else { 0.65 }, HOP) } },
                Attack::Pierce => {
                    let a = (target.y - sy).atan2(target.x - sx);
                    let (cy, cx) = a.sin_cos();
                    for f in &self.foes {
                        let (dx, dy) = (f.x - sx, f.y - sy);
                        let al = dx * cx + dy * cy;
                        if !f.dead && al > 0.0 && al < k.range * 1.45 && (dx * cy - dy * cx).abs() < 38.0 + f.kind.spec().r * 0.5 { hit(f, 1.0, 0.05 + al / 2600.0) }
                    }
                }
                Attack::Chain => {
                    hit(&target, 1.0, HOP);
                    let mut cur = (target.x, target.y);
                    for n in 1..4 {
                        let mut best: Option<&Foe> = None;
                        let mut bd = 190.0 * 190.0;
                        for f in &self.foes {
                            let q = (f.x - cur.0).powi(2) + (f.y - cur.1).powi(2);
                            if !f.dead && q < bd && !to.iter().any(|s| s.0 == f.id) { bd = q; best = Some(f) }
                        }
                        let Some(b) = best else { break };
                        hit(b, 0.85, HOP + n as f64 * 0.05);
                        to.push((b.id, b.x, b.y));
                        cur = (b.x, b.y);
                    }
                }
                Attack::Nova => {
                    for &j in &near { let f = &self.foes[j]; hit(f, 1.0, 0.05 + (f.x - sx).hypot(f.y - sy) / 1600.0) }
                    for &j in &near { self.foes[j].slow = 1.6 }
                }
            }
            self.hits.append(&mut new);
            self.emit(GameEvent::Fire { slot: i, shape: c.id, to });
        }
    }
    fn land(&mut self, h: Hit) {
        let Some(f) = self.foes.iter_mut().find(|f| f.id == h.foe && !f.dead) else { return };
        let k = f.kind.spec();
        let strong = k.band == h.band;
        let d = h.d * if strong { 1.5 } else { 1.0 };
        let before = f.hp;
        f.hp -= d;
        f.flash = 1.0;
        let (x, y, kind, fd, dead) = (f.x, f.y, f.kind, f.d, f.hp <= 0.0);
        if dead { f.dead = true }
        if let Some(i) = h.slot { self.dealt[i] += d.min(before) }
        self.emit(GameEvent::Hit { x, y, r: k.r, dmg: d, strong, attack: h.attack, slot: h.slot });
        if dead {
            self.kills += 1;
            self.combo += 1;
            self.best = self.best.max(self.combo);
            let pay = k.cost * self.pay_k * self.mult.sqrt() * if self.broken { 0.5 } else { 1.0 };
            self.earned += pay;
            self.meter = (self.meter + k.cost * 1.15).min(100.0);
            self.emit(GameEvent::Kill { x, y, kind, pay });
            if kind == FoeKind::Discord { for o in [-0.012, 0.012] { self.spawn(FoeKind::Stray, (fd + o).max(0.0)) } }
        }
    }
    pub fn start_chorus(&mut self) -> bool {
        if self.meter < 100.0 || self.chorus > 0 { return false }
        self.meter = 0.0;
        self.chorus = 12;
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
            self.meter = (self.meter + g as f64 * 1.5).min(100.0);
            let top = crew.iter().flatten().map(|c| c.lvl).max().unwrap_or(1);
            if let Some(f) = self.foes.iter().filter(|f| !f.dead).max_by(|a, b| a.d.total_cmp(&b.d)) {
                self.hits.push(Hit { t: self.t + 0.06, foe: f.id, d: g as f64 * 4.0 * self.mult * lvl_dmg(top) * 0.6, band: -2, slot: None, attack: Attack::Tap });
            }
        }
        g
    }
}
/// Spend on the cheapest level again and again; returns the slots that went up.
pub fn auto_buy(gold: &mut f64, crew: &mut Crew) -> Vec<usize> {
    let mut out = vec![];
    for _ in 0..12 {
        let best = crew.iter().enumerate().filter_map(|(i, c)| c.map(|c| (lvl_cost(c.lvl), i))).fold(None, |b: Option<(f64, usize)>, c| if b.map_or(true, |b| c.0 < b.0) { Some(c) } else { b });
        let Some((cost, i)) = best else { break };
        if cost > *gold { break }
        *gold -= cost;
        crew[i].as_mut().unwrap().lvl += 1;
        out.push(i);
    }
    out
}
