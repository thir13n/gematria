//! Maps that grow from a song and a seed. The song decides the kind of plant: its key sets how many petals the staff has,
//! its mode whether they are round or pointed, its loudness how far they swing, and the staff tends to double back where
//! the music falls away. Notes rush where the song drops and linger where it is quiet. The seed is the weather: which way
//! it first winds, how it leans, how long each lane runs, and now and then a turn the song did not ask for. Each generation wraps another ring round the last,
//! so a map keeps its shape as it grows and no two people's are alike.
use crate::analysis::BeatMap;
use crate::sim::{Gift, Layout, Mark, MarkKind, Rng, SLOTS};
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

type P = (f64, f64);
const GAP: f64 = 375.0;
const CORE: f64 = 310.0;
/// Generations after which a map stops growing
pub const FULL: u32 = 7;

/// What a generation has: lanes round the Ophanim, open circles, further gates, gifts and marks
pub struct Stage { pub lanes: usize, pub circles: usize, pub gates: usize, pub gifts: usize, pub marks: usize }
pub fn stage(gen: u32, bonus: Bonus) -> Stage {
    let g = gen.min(FULL) as usize;
    let mut s = Stage { lanes: [2, 2, 3, 3, 3, 3, 3, 3][g], circles: [9, 10, 12, 13, 15, 16, 17, 18][g], gates: [0, 0, 0, 1, 1, 2, 2, 3][g], gifts: [1, 2, 2, 3, 3, 4, 5, 6][g], marks: [0, 1, 1, 2, 2, 3, 3, 4][g] };
    if bonus == Bonus::Gate { s.gates += 1 }
    if bonus == Bonus::Gifts { s.gifts = (s.gifts * 2 + 1).min(s.circles) }
    s
}
/// The week's twist, where it touches the map
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bonus { None, Gate, Gifts }

pub fn hash(s: &str) -> u32 { s.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) }

struct Shape { n: f64, sharp: bool, phase: f64, lean: [(f64, f64); 2], swing: f64, e: Vec<f64> }
impl Shape {
    /// Bend a point given as an angle and a plain radius. `u` is how far out along the staff it lies, 0 at the Ophanim.
    fn bend(&self, a: f64, r: f64, u: f64) -> P {
        let w = self.n * a + self.phase;
        let wave = if self.sharp { 2.0 / PI * w.sin().asin() * 1.15 } else { w.sin() };
        let e = self.e[((1.0 - u.clamp(0.0, 1.0)) * (self.e.len() - 1) as f64) as usize];
        let lean = 1.0 + self.lean[0].0 * (a + self.lean[0].1).sin() + self.lean[1].0 * (2.0 * a + self.lean[1].1).sin();
        let r = r * lean + self.swing * wave * (0.45 + 0.55 * e) * (r / 900.0).min(1.15) * ((r - 125.0) / 200.0).clamp(0.0, 1.0);
        (r * a.cos(), r * a.sin())
    }
}

pub fn grow(song: &BeatMap, seed: u32, gen: u32, bonus: Bonus) -> Rc<Layout> {
    // a seed that would run out of room at any age is passed over for the next, so a map never has to be replanted as it grows
    for k in 0..40u32 {
        let s = seed.wrapping_add(k.wrapping_mul(0x9e37_79b9));
        if [7, 5, 3, 2, 0].iter().all(|g| *g == gen || attempt(song, s, *g, bonus, false).is_some()) { if let Some(l) = attempt(song, s, gen, bonus, false) { return l } }
    }
    attempt(song, seed, gen, bonus, true).expect("a plain map always fits")
}

fn attempt(song: &BeatMap, seed: u32, gen: u32, bonus: Bonus, plain: bool) -> Option<Rc<Layout>> {
    let st = stage(gen, bonus);
    let mut rng = Rng::new(seed ^ 0x5bd1_e995);
    let n = [3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 5.0, 6.0, 7.0, 8.0, 12.0][song.key.rem_euclid(12) as usize];
    // loudness along the song, smoothed over eight bars
    let e: Vec<f64> = (0..48).map(|i| { let c = i * song.e.len() / 48; let w = &song.e[c.saturating_sub(16)..(c + 16).min(song.e.len())]; w.iter().sum::<f64>() / w.len() as f64 / 99.0 }).collect();
    let k = if plain { 0.0 } else { 1.0 };
    let sh = Shape { n, sharp: song.minor == 1, phase: rng.next() * TAU, lean: [(k * (0.03 + 0.08 * rng.next()), rng.next() * TAU), (k * (0.03 + 0.07 * rng.next()), rng.next() * TAU)], swing: k * (52.0 + 34.0 * rng.next()) * if n > 7.0 { 0.75 } else { 1.0 }, e };
    // walk outward from the Ophanim: (angle, radius), turning back or winding on at the end of each lane
    let mut a = rng.next() * TAU;
    let mut dir = if rng.next() < 0.5 { 1.0 } else { -1.0 };
    let mut w: Vec<P> = vec![];
    let mut lanes: Vec<(usize, usize)> = vec![];
    let step = |w: &mut Vec<P>, a: &mut f64, dir: f64, span: f64, r0: f64, r1: f64| { let m = (span / 0.03).ceil() as usize; for i in 0..m { let u = i as f64 / m as f64; let s = u * u * (3.0 - 2.0 * u); w.push((*a + dir * span * u, r0 + (r1 - r0) * s)) } *a += dir * span };
    step(&mut w, &mut a, dir, 1.0, 122.0, CORE);
    for l in 0..st.lanes {
        // these draws happen lane by lane from the inside, which is what keeps earlier rings in place
        let (span, whim) = (4.5 + 0.9 * rng.next(), rng.next());
            // the innermost lane is the end of the song, the next one out the stretch before it
            let part = |l: usize| { let hi = 48 - l * 12; let v = &sh.e[hi - 12..hi]; v.iter().sum::<f64>() / 12.0 };
            let back = (part(l) < part(l + 1)) != (whim < 0.3);
        let r = CORE + GAP * l as f64;
        let from = w.len();
        step(&mut w, &mut a, dir, span, r, r);
        lanes.push((from, w.len()));
        if l + 1 == st.lanes { break }
        if back {
            let mid = r + GAP / 2.0;
            for i in 0..24 { let t = i as f64 / 24.0 * PI; w.push((a + dir * GAP / 2.0 / mid * t.sin(), mid - GAP / 2.0 * t.cos())) }
            dir = -dir;
        } else { step(&mut w, &mut a, dir, 0.75, r, r + GAP) }
    }
    let out = CORE + GAP * (st.lanes - 1) as f64;
    // and away: a quarter turn, then straight out
    let gate = |w: &mut Vec<P>, a: f64, dir: f64, r: f64, far: f64| { let q = 170.0; for i in 0..=14 { let t = i as f64 / 14.0 * PI / 2.0; w.push((a + dir * q / r * t.sin(), r + q * (1.0 - t.cos()))) } let b = a + dir * q / r; let mut d = r + q + 30.0; while d < far { w.push((b, d)); d += 30.0 } };
    gate(&mut w, a, dir, out, out + 330.0);
    let total = w.len() as f64;
    let place = |w: &[P], start: usize| -> Vec<P> { let mut v: Vec<P> = w.iter().enumerate().map(|(i, p)| sh.bend(p.0, p.1, (start + i) as f64 / total)).collect(); v.reverse(); v };
    let mut tracks = vec![place(&w, 0)];
    // further gates cross the outer ring and join the one within
    let mut grng = Rng::new(seed ^ 0x1234_5678);
    let mut used = vec![w[w.len() - 1].0];
    for _ in 0..st.gates {
        let (from, to) = lanes[if st.lanes > 1 { st.lanes - 2 } else { 0 }];
        for tries in 0..90 {
            let j = from + 12 + ((to - from - 24) as f64 * grng.next()) as usize;
            let d = if w[j + 1].0 > w[j].0 { 1.0 } else { -1.0 };
            let b = w[j].0 + d * 170.0 / w[j].1;
            if used.iter().any(|u| { let x = (b - u).rem_euclid(TAU); x.min(TAU - x) < 0.8 - 0.005 * tries as f64 }) { continue }
            let mut v = w[..=j].to_vec();
            gate(&mut v, w[j].0, d, w[j].1, out + 330.0);
            // keep clear of the places where the staff itself passes between rings
            let p = place(&v, 0);
            used.push(b);
            tracks.push(p);
            break;
        }
    }
    let pts: Vec<P> = tracks.iter().flat_map(|t| thin(t, 36.0)).collect();
    // the staff must not brush against itself: anything near in space must be near along the track
    let main = thin(&tracks[0], 22.0);
    for i in 0..main.len() { for j in i + 18..main.len() { if (main[i].0 - main[j].0).hypot(main[i].1 - main[j].1) < 225.0 && j - i > 26 { return None } } }
    let slots = circles(&pts, &mut Rng::new(seed ^ 0x0bad_cafe))?;
    let mut seen = 0.0;
    for s in slots.iter().take(9) { for t in &tracks { let t = thin(t, 22.0); seen += t.iter().filter(|p| (p.0 - s.0).hypot(p.1 - s.1) < 290.0).count() as f64 / t.len() as f64 / tracks.len() as f64 } }
    let long = thin(&tracks[0], 22.0).len() as f64 * 22.0;
    let pace = (long / 4300.0).clamp(1.0, 1.7);
    let mut frng = Rng::new(seed ^ 0x00c0_ffee);
    let mut gifts = vec![None; SLOTS];
    // gifts are handed out in the order circles open, so they too stay put as the map grows
    let mut given = 0;
    let first = (frng.next() * 3.0) as usize;
    let mut i = (frng.next() * 3.0) as usize;
    while given < st.gifts && i < st.circles { gifts[i] = Some([Gift::Lens, Gift::Amplifier, Gift::Echo][(first + given) % 3]); given += 1; i += if st.gifts > 6 { 1 } else { 2 + (frng.next() * 1.4) as usize } }
    // the song's sharpest rises and its quietest stretches, as places along the staff
    let mut marks: Vec<Mark> = vec![];
    for k in 0..st.marks {
        let rush = (k + first) % 2 == 1;
        let mut best = (f64::MIN, (0.0, 0.0));
        for i in 5..44 {
            let v = if rush { sh.e[i + 2] - sh.e[i - 2] } else { -sh.e[i] } + 0.12 * frng.next();
            let j = ((1.0 - i as f64 / 47.0) * (w.len() - 1) as f64) as usize;
            let p = sh.bend(w[j].0, w[j].1, j as f64 / total);
            if v > best.0 && w[j].1 > CORE - 20.0 && marks.iter().all(|m| (m.x - p.0).hypot(m.y - p.1) > 420.0) { best = (v, p) }
        }
        if best.0 > f64::MIN { marks.push(Mark { x: best.1.0, y: best.1.1, r: 150.0, kind: if rush { MarkKind::Accent } else { MarkKind::Fermata } }) }
    }
    Some(Layout::new(tracks, slots, st.circles, (0.0, 0.0), 0.0, (seen / 9.0 * EASE * pace.powf(0.6)).clamp(0.4, 1.6), pace).with(gifts, marks))
}
/// Turns how much staff the circles see into how tough the notes should be
const EASE: f64 = 6.4;

/// Points an even distance apart
fn thin(t: &[P], d: f64) -> Vec<P> {
    let mut v = vec![t[0]];
    let mut left = d;
    for w in t.windows(2) {
        let l = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        let mut at = left;
        while at <= l { v.push((w[0].0 + (w[1].0 - w[0].0) * at / l, w[0].1 + (w[1].1 - w[0].1) * at / l)); at += d }
        left = at - l;
    }
    v
}

/// Find eighteen places to stand: midway between lanes, or just outside the last, spread evenly and seeing plenty of staff
fn circles(pts: &[P], rng: &mut Rng) -> Option<Vec<P>> {
    // the staff sorted into squares, so a question about one place only looks nearby
    const Q: f64 = 300.0;
    const N: usize = 16;
    let cell = |v: f64| ((v / Q).floor() as i64 + N as i64 / 2).clamp(0, N as i64 - 1) as usize;
    let mut grid = vec![vec![]; N * N];
    for p in pts { grid[cell(p.1) * N + cell(p.0)].push(*p) }
    let around = |x: f64, y: f64, f: &mut dyn FnMut(&P)| { let (cx, cy) = (cell(x), cell(y)); for j in cy.saturating_sub(1)..=(cy + 1).min(N - 1) { for i in cx.saturating_sub(1)..=(cx + 1).min(N - 1) { grid[j * N + i].iter().for_each(&mut *f) } } };
    let near = |x: f64, y: f64| { let mut b = (1e12, (0.0, 0.0)); around(x, y, &mut |p| { let d = (p.0 - x).powi(2) + (p.1 - y).powi(2); if d < b.0 { b = (d, *p) } }); (f64::sqrt(b.0), b.1) };
    let far = pts.iter().map(|p| p.0.hypot(p.1)).fold(0.0, f64::max).min(1500.0);
    let mut c: Vec<(f64, P)> = vec![];
    let m = (far / 58.0) as i32;
    for i in -m..=m { for j in -m..=m {
        let (mut x, mut y) = (i as f64 * 58.0 + if j % 2 == 0 { 0.0 } else { 29.0 }, j as f64 * 58.0);
        if !(110.0..300.0).contains(&near(x, y).0) { continue }
        // step away from the nearest staff until another is just as near, or until a comfortable distance outside
        for s in [24.0f64, 16.0, 10.0, 6.0, 4.0, 2.0, 1.0] { for _ in 0..6 {
            let (d, p) = near(x, y);
            let (ux, uy) = ((x - p.0) / d, (y - p.1) / d);
            if d > 196.0 { x -= ux * s.min(d - 194.0); y -= uy * s.min(d - 194.0); continue }
            let (nx, ny) = (x + ux * s, y + uy * s);
            if near(nx, ny).0 > d + s * 0.2 { x = nx; y = ny } else { break }
        } }
        let d = near(x, y).0;
        if d < 160.0 || x.hypot(y) < 268.0 || d > 225.0 { continue }
        let mut seen = 0.0;
        around(x, y, &mut |p| if (p.0 - x).hypot(p.1 - y) < 290.0 { seen += 1.0 });
        c.push((seen + rng.next() * 2.0, (x, y)));
    } }
    let best = c.iter().map(|c| c.0).fold(0.0, f64::max);
    let mut v: Vec<P> = vec![];
    while v.len() < SLOTS {
        let gap = |p: &P| v.iter().map(|q| (p.0 - q.0).hypot(p.1 - q.1)).fold(f64::MAX, f64::min);
        let next = c.iter().filter(|c| gap(&c.1) > 244.0).max_by(|a, b| { let s = |c: &(f64, P)| c.0 / best + 0.55 * (gap(&c.1) / 700.0).min(1.0) - 0.25 * c.1.0.hypot(c.1.1) / 1000.0; s(a).total_cmp(&s(b)) })?;
        v.push(next.1);
    }
    Some(v)
}
