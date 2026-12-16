//! Light thrown off by the fight: lightning, frost, blasts, beams and everything that flies off them.
//!
//! How these are staged (bolts that fork by midpoint displacement, strike again as they hold and leave a cooling trace;
//! crystals that punch up in rings; ice that sets in facets and bursts into panes; cracks that walk out from a blow;
//! starbursts whose ring breaks into arcs; debris that stretches as it falls in) is adapted from pixelfx,
//! https://github.com/patch-gg/pixelfx, MIT License, Copyright (c) 2026 Patch and (c) 2026 Hugo Duprez.
//! See NOTICE.md. Theirs are pixels; these are the same ideas drawn as lines of light.
use crate::{art::{Art, GOLD, INK}, gfx::{rgb, Col, Gfx, Path}, sim::Shape};
use std::f32::consts::{PI, TAU};

const ICE: Col = rgb(0x7fd6ff);
const RIME: Col = rgb(0xdcf6ff);
const DEEP: Col = rgb(0x3a8bd8);
type Pt = (f32, f32);

/// The same throws every time for the same seed, so a shape holds still from frame to frame
struct Dice(u32);
impl Dice {
    fn new(s: u32) -> Self { Self(s.wrapping_mul(2_654_435_761) ^ 0x9e37_79b9 | 1) }
    fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as f32 / 16_777_216.0 }
    fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    fn side(&mut self) -> f32 { if self.f() < 0.5 { -1.0 } else { 1.0 } }
}
fn rnd() -> f32 { js_sys::Math::random() as f32 }
fn out(u: f32) -> f32 { 1.0 - (1.0 - u.clamp(0.0, 1.0)).powi(3) }
fn part(a: f32, b: f32, t: f32) -> f32 { ((t - a) / (b - a)).clamp(0.0, 1.0) }
fn mix(a: Col, b: Col, u: f32) -> Col { Col { r: a.r + (b.r - a.r) * u, g: a.g + (b.g - a.g) * u, b: a.b + (b.b - a.b) * u, a: a.a + (b.a - a.a) * u } }
fn polar(x: f32, y: f32, a: f32, d: f32) -> Pt { (x + a.cos() * d, y + a.sin() * d) }

// ---- what flies off ----
#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Chip, /// a hot streak, as long as it is fast
    Streak, /// a splinter of glass, tumbling
    Shard, /// snow
    Flake, /// a point of light that winks
    Glint }
pub struct Bit { k: Kind, x: f32, y: f32, vx: f32, vy: f32, l: f32, d: f32, r: f32, c: Col, a: f32, va: f32 }
#[derive(Default)]
pub struct Bits(Vec<Bit>, Option<fastnoise_lite::FastNoiseLite>);
impl Bits {
    pub fn clear(&mut self) { self.0.clear() }
    pub fn len(&self) -> usize { self.0.len() }
    /// Throw one at this speed and heading, to last about `life` seconds
    fn one(&mut self, k: Kind, p: Pt, a: f32, v: f32, r: f32, life: f32, c: Col) {
        if self.0.len() < 420 { self.0.push(Bit { k, x: p.0, y: p.1, vx: a.cos() * v, vy: a.sin() * v, l: 1.0, d: 1.0 / life, r, c, a: rnd() * TAU, va: (rnd() - 0.5) * 18.0 }) }
    }
    pub fn chips(&mut self, x: f32, y: f32, c: Col, n: usize, v: f32) { for _ in 0..n { self.one(Kind::Chip, (x, y), rnd() * TAU, v * (0.3 + rnd()), 3.0 + rnd() * 5.0, 0.3 + rnd() * 0.3, c) } }
    /// Sparks sprayed along a blow: `wide` is how far either side of `a` they may go
    pub fn spray(&mut self, x: f32, y: f32, a: f32, wide: f32, c: Col, n: usize, v: f32) { for _ in 0..n { let hot = rnd() < 0.4; self.one(Kind::Streak, (x, y), a + (rnd() * 2.0 - 1.0) * wide, v * (0.4 + rnd()), 3.0 + rnd() * 2.5, 0.18 + rnd() * 0.24, if hot { mix(c, Col::WHITE, 0.6) } else { c }) } }
    pub fn shards(&mut self, x: f32, y: f32, r: f32, c: Col, n: usize, v: f32) { for _ in 0..n { let a = rnd() * TAU; self.one(Kind::Shard, polar(x, y, a, r * rnd()), a, v * (0.4 + rnd()), 6.0 + rnd() * 9.0, 0.45 + rnd() * 0.4, c) } }
    pub fn snow(&mut self, x: f32, y: f32, r: f32, n: usize) { for _ in 0..n { let a = rnd() * TAU; self.one(Kind::Flake, polar(x, y, a, r * rnd().sqrt()), a, 14.0 + rnd() * 34.0, 4.0 + rnd() * 4.0, 0.7 + rnd() * 0.7, RIME) } }
    pub fn glints(&mut self, x: f32, y: f32, r: f32, c: Col, n: usize) { for _ in 0..n { let a = rnd() * TAU; self.one(Kind::Glint, polar(x, y, a, r * rnd()), a, 6.0 + rnd() * 14.0, 9.0 + rnd() * 12.0, 0.25 + rnd() * 0.35, c) } }
    pub fn draw(&mut self, g: &mut Gfx, dt: f32) {
        // a wind that snow and lights are carried on, the same for neighbours so they drift together
        let wind = self.1.get_or_insert_with(|| { let mut n = fastnoise_lite::FastNoiseLite::with_seed(3); n.set_frequency(Some(0.006)); n });
        for p in &mut self.0 {
            if matches!(p.k, Kind::Flake | Kind::Glint) { let a = wind.get_noise_2d(p.x + p.l * 30.0, p.y) * TAU; p.vx += a.cos() * 130.0 * dt; p.vy += a.sin() * 130.0 * dt }
            p.l -= dt * p.d;
            if p.l <= 0.0 { continue }
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            let (fall, drag) = match p.k { Kind::Chip => (260.0, 1.8), Kind::Streak => (90.0, 4.2), Kind::Shard => (420.0, 1.6), Kind::Flake => (26.0, 1.4), Kind::Glint => (0.0, 2.0) };
            p.vy += fall * dt;
            p.vx *= (-drag * dt).exp();
            if p.k == Kind::Streak { p.vy *= (-drag * dt).exp() }
            p.a += p.va * dt;
            let a = (p.l * 1.8).min(1.0);
            match p.k {
                Kind::Chip => { let r = p.r * p.l; g.tri([(p.x, p.y - r * 1.5), (p.x + r * 1.3, p.y + r), (p.x - r * 1.3, p.y + r)], p.c.a(a)) }
                Kind::Streak => g.seg(p.x, p.y, p.x - p.vx * 0.07 * p.l, p.y - p.vy * 0.07 * p.l, p.r * (0.4 + 0.6 * p.l), p.c.a(a), 0.6),
                Kind::Shard => {
                    // it squashes as it turns edge-on, and flashes as it squares up to the light
                    let (s, c) = p.a.sin_cos();
                    let k = (p.a * 1.7).cos();
                    let at = |x: f32, y: f32| (p.x + (x * c - y * k * s) * p.r, p.y + (x * s + y * k * c) * p.r);
                    let t = [at(-1.0, 0.5), at(1.1, 0.2), at(0.1, -1.0)];
                    g.tri(t, mix(p.c, Col::WHITE, (k - 0.75).max(0.0) * 3.0).a(a * 0.55));
                    g.seg(t[0].0, t[0].1, t[2].0, t[2].1, 2.0, Col::WHITE.a(a * 0.8), 0.0);
                }
                Kind::Flake => for i in 0..3 { let (s, c) = (p.a * 0.2 + i as f32 * PI / 3.0).sin_cos(); let r = p.r * (0.6 + 0.4 * p.l); g.seg(p.x - c * r, p.y - s * r, p.x + c * r, p.y + s * r, 1.8, p.c.a(a * 0.9), 0.0) },
                Kind::Glint => star(g, p.x, p.y, p.r * (PI * p.l).sin(), 2.6, mix(p.c, Col::WHITE, 0.4).a(a)),
            }
        }
        self.0.retain(|p| p.l > 0.0);
    }
}
/// Four points of light, the level ones longer
fn star(g: &mut Gfx, x: f32, y: f32, r: f32, lw: f32, c: Col) { if r < 1.5 { return } g.seg(x - r, y, x + r, y, lw, c, 0.7); g.seg(x, y - r * 0.7, x, y + r * 0.7, lw, c, 0.7) }

// ---- lightning ----
/// A bolt from a to b, the trunk first, then its forks with how heavy each is
fn bolt(d: &mut Dice, a: Pt, b: Pt, jag: f32, forks: f32, w: f32, depth: u8, all: &mut Vec<(Vec<Pt>, f32)>) {
    let len = (b.0 - a.0).hypot(b.1 - a.1).max(1.0);
    let (mut p, mut off) = (vec![a, b], len * jag);
    while (p.len() as f32) < 2.0 + len / 20.0 && p.len() < 40 {
        let mut q = vec![p[0]];
        for s in p.windows(2) {
            let (dx, dy) = (s[1].0 - s[0].0, s[1].1 - s[0].1);
            let o = d.r(-off, off) / dx.hypot(dy).max(1.0);
            q.push(((s[0].0 + s[1].0) / 2.0 - dy * o, (s[0].1 + s[1].1) / 2.0 + dx * o));
            q.push(s[1]);
        }
        p = q;
        off *= 0.52;
    }
    let n = p.len();
    all.push((p.clone(), w));
    if depth > 1 || n < 6 { return }
    for i in 1..n - 2 {
        if d.f() > forks / (1.0 + depth as f32) / (n as f32 / 6.0).max(1.5) { continue }
        let (p, q) = (p[i], p[i + 2]);
        let h = (q.1 - p.1).atan2(q.0 - p.0) + d.side() * d.r(0.4, 0.95);
        let l = (len * (1.0 - i as f32 / n as f32) * d.r(0.25, 0.5)).min(120.0);
        bolt(d, p, polar(p.0, p.1, h, l), jag * 1.1, forks, w * 0.5, depth + 1, all);
    }
}
/// Ink a bolt: light along it, a coloured body, a white core. `upto` draws only that much of the trunk.
fn ink(g: &mut Gfx, b: &[(Vec<Pt>, f32)], k: f32, lw: f32, c: Col, upto: f32) {
    for (p, w) in b {
        if *w < 1.0 && (k < 0.45 || upto < 1.0) { continue }
        let n = ((p.len() - 1) as f32 * upto).ceil() as usize;
        for (i, s) in p.windows(2).take(n).enumerate() {
            if *w >= 1.0 && i % 3 == 1 && lw > 5.0 { g.glow(s[1].0, s[1].1, 58.0, c, 0.3 * k) }
            g.seg(s[0].0, s[0].1, s[1].0, s[1].1, lw * (0.35 + 0.65 * w) * (0.6 + 0.4 * k), c.a(k), w * 0.95);
        }
    }
}
/// Short arcs crawling over something caught in the current
fn crawl(g: &mut Gfx, d: &mut Dice, x: f32, y: f32, r: f32, n: usize, k: f32, c: Col) {
    for _ in 0..n {
        let a = d.r(0.0, TAU);
        let b = a + d.side() * d.r(0.6, 1.3);
        let mut all = vec![];
        let (p, q) = (polar(x, y, a, r * d.r(0.8, 1.1)), polar(x, y, b, r * d.r(0.9, 1.4)));
        bolt(d, p, q, 0.35, 0.0, 1.0, 2, &mut all);
        ink(g, &all, k, 3.2, c, 1.0);
    }
}

// ---- ice ----
/// Ice set round a slowed note: facets that close from the bottom up, lit from above, with light sliding over them.
/// `age` is how long it has been frozen and `left` how long it has to go.
pub fn frozen(g: &mut Gfx, r: f32, id: u32, age: f32, left: f32, t: f32, calm: bool) {
    let mut d = Dice::new(id);
    let set = if calm { 1.0 } else { out(age / 0.22) };
    let n = 7;
    let rim: Vec<Pt> = (0..n).map(|i| { let a = PI / 2.0 + (i as f32 + 0.5 + d.r(-0.22, 0.22)) / n as f32 * TAU; let q = r * d.r(1.28, 1.6) * set; (a.cos() * q, a.sin() * q * 1.05 - r * 0.1) }).collect();
    let mid: Pt = (r * d.r(-0.25, 0.1), r * d.r(-0.45, -0.15));
    let sweep = if calm { 9.0 } else { (t * 0.7 + id as f32 * 0.37).fract() * 3.4 - 1.2 };
    let fresh = if calm { 0.0 } else { 1.0 - part(0.0, 0.3, age) };
    // cracks show as it is about to let go
    let worn = if calm { 0.0 } else { 1.0 - part(0.0, 0.35, left) };
    for i in 0..n {
        let (p, q) = (rim[i], rim[(i + 1) % n]);
        let m = ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
        let lit = (-(m.0 * 0.55 + m.1 * 0.84) / (r * 1.4)).clamp(-1.0, 1.0) * 0.5 + 0.5;
        let shine = (1.0 - ((m.0 + m.1 * 0.5) / r - sweep * 1.2).abs() * 2.2).max(0.0) * lit;
        g.tri([mid, p, q], mix(DEEP, RIME, lit).a(0.14 + 0.16 * lit + 0.4 * shine + 0.4 * fresh));
        g.seg(p.0, p.1, q.0, q.1, 3.0, mix(ICE, Col::WHITE, if lit > 0.6 { 0.8 } else { fresh }).a(0.5 + 0.5 * lit), 0.0);
        if i % 2 == 0 || worn > 0.0 { g.seg(mid.0, mid.1, p.0, p.1, 1.8 + worn * 1.4, RIME.a(0.35 + 0.6 * worn), 0.0) }
    }
    // rime standing out from the edge
    for i in 0..4 { let p = rim[(i * 2) % n]; let k = 1.0 + 0.2 * set; g.seg(p.0, p.1, p.0 * k, p.1 * k, 3.0, RIME.a(0.9 * set), 0.0) }
}
/// One crystal standing on the floor, leaning out from the middle: a shaded side, a lit side, a bright edge
fn crystal(g: &mut Gfx, x: f32, y: f32, a: f32, h: f32, w: f32, k: f32, white: f32) {
    let (s, c) = a.sin_cos();
    let at = |u: f32, v: f32| (x + c * u - s * v, y + s * u + c * v);
    let (foot, tip, l, r) = (at(0.0, 0.0), at(h, 0.0), at(h * 0.42, -w), at(h * 0.42, w));
    g.tri([foot, tip, l], mix(ICE, Col::WHITE, white).a(0.5 * k));
    g.tri([foot, tip, r], mix(DEEP, Col::WHITE, white).a(0.5 * k));
    g.seg(l.0, l.1, tip.0, tip.1, 2.6, Col::WHITE.a(k), 0.0);
    g.seg(tip.0, tip.1, r.0, r.1, 2.2, ICE.a(k), 0.0);
    for e in [l, r] { g.seg(foot.0, foot.1, e.0, e.1, 2.0, ICE.a(k), 0.0) }
    g.seg(foot.0, foot.1, tip.0, tip.1, 1.5, RIME.a(0.6 * k), 0.0);
}
/// Cracks walking out from a point, forking as they go
fn cracks(g: &mut Gfx, d: &mut Dice, x: f32, y: f32, r: f32, n: usize, grown: f32, lw: f32, c: Col, core: f32) {
    let spin = d.r(0.0, TAU);
    for i in 0..n {
        let (mut p, mut a) = ((x, y), spin + (i as f32 + d.r(-0.3, 0.3)) / n as f32 * TAU);
        let long = r * d.r(0.6, 1.0);
        let steps = 5;
        for j in 0..steps {
            let (h, l) = (a + d.r(-0.6, 0.6), long / steps as f32);
            let q = polar(p.0, p.1, h, l);
            let (fork, side) = (d.f() < 0.4, d.side());
            let on = part(j as f32 / steps as f32, (j + 1) as f32 / steps as f32, grown);
            if on > 0.0 {
                let w = lw * (1.0 - j as f32 / steps as f32 * 0.7);
                g.seg(p.0, p.1, p.0 + (q.0 - p.0) * on, p.1 + (q.1 - p.1) * on, w, c, core);
                if fork && on >= 1.0 { let e = polar(q.0, q.1, h + side * 0.8, l * 0.7); g.seg(q.0, q.1, e.0, e.1, w * 0.6, c, core) }
            }
            p = q;
            a += (h - a) * 0.4;
        }
    }
}

// ---- whole effects ----
pub enum FxKind {
    Ring { x: f32, y: f32, r: f32, c: Col },
    /// frost running out from the Flower of Life, with crystals rising behind it
    Frost { x: f32, y: f32, r: f32, c: Col },
    /// everything falling towards the Torus
    Hole { x: f32, y: f32, r: f32, c: Col },
    Shot { x: f32, y: f32, foe: u32, tx: f32, ty: f32, shape: Shape, r: f32, big: bool, heavy: bool, c: Col },
    Beam { x: f32, y: f32, a: f32, l: f32, c: Col },
    Chain { x: f32, y: f32, to: Vec<(u32, f32, f32)>, c: Col },
    Blast { x: f32, y: f32, r: f32, c: Col },
    Slam { x: f32, y: f32, r: f32, c: Col },
    /// a telling hit
    Crit { x: f32, y: f32, c: Col },
    Firework { x: f32, y: f32, r: f32, c: Col },
    /// a boss falls in on itself, then goes up
    Undoing { x: f32, y: f32, c: Col },
    Sunburst { x: f32, y: f32, c: Col },
}
pub struct Fx { pub k: FxKind, pub t: f32, pub d: f32, seed: u32 }
impl Fx { pub fn new(k: FxKind, d: f32) -> Self { Self { k, t: 0.0, d, seed: (rnd() * 1e9) as u32 } } }

/// How long a bolt takes to leap one link
const LEAP: f32 = 0.035;
/// `calm` holds everything still that would flicker or flash; `lite` leaves out the extras when there is a lot going on.
pub fn draw(f: &mut Fx, g: &mut Gfx, art: &Art, dt: f32, calm: bool, lite: bool, find: &dyn Fn(u32, f32, f32) -> Pt, bits: &mut Bits, more: &mut Vec<Fx>) {
    let was = f.t;
    f.t += dt;
    if f.t <= 0.0 { return }
    let (t, first) = (f.t, was <= 0.0);
    let past = |at: f32| was <= at && t > at;
    let u = (t / f.d).min(1.0);
    let (q, fade) = (out(u), 1.0 - u);
    let mut d = Dice::new(f.seed);
    let mut p = Path::new();
    match &mut f.k {
        FxKind::Ring { x, y, r, c } => { p.poly(6, *r * q, u, *x, *y); g.stroke(&p, 7.0 * fade + 1.5, c.a(fade), 0.3) }
        FxKind::Frost { x, y, r, c } => {
            let (x, y, r) = (*x, *y, *r);
            if first && !lite { bits.snow(x, y, r * 0.9, 10) }
            // the bloom it has always had, now a faint print on the floor
            for i in 0..6 { let a = i as f32 / 6.0 * TAU + u * 0.3; p.circ(x + a.cos() * r * q * 0.5, y + a.sin() * r * q * 0.5, r * q * 0.5); }
            g.stroke(&p, 2.4, mix(*c, ICE, 0.5).a(fade * 0.35), 0.0);
            let front = r * out(u * 1.9);
            let mut p = Path::new();
            p.circ(x, y, front);
            let edge = 1.0 - part(0.25, 0.65, u);
            g.stroke(&p, 6.0 * edge + 1.0, ICE.a(edge), 0.5);
            // a snowflake the cold spreads along: six arms with side branches
            let k = 1.0 - part(0.5, 1.0, u);
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU + PI / 6.0;
                let l = front * 0.92;
                let e = polar(x, y, a, l);
                let s = polar(x, y, a, 46.0f32.min(l));
                g.seg(s.0, s.1, e.0, e.1, 3.4, RIME.a(k * 0.8), 0.4);
                for j in 1..if lite { 2 } else { 4 } { let v = 0.28 + j as f32 * 0.2; if v * r < front { let b = polar(x, y, a, v * r); for s in [-1.0, 1.0] { let e = polar(b.0, b.1, a + s * PI / 3.0, r * 0.13 * (1.2 - v)); g.seg(b.0, b.1, e.0, e.1, 2.6, RIME.a(k * 0.7), 0.0) } } }
            }
            // three rings of crystals punch up as the front passes them, smaller further out, then melt
            for (ring, n) in [(0.36, 6), (0.62, 10), (0.88, 14)] {
                for i in 0..n {
                    let a = (i as f32 + d.r(0.1, 0.9)) / n as f32 * TAU;
                    let far = ring + d.r(-0.07, 0.07);
                    let (h, w) = (r * d.r(0.2, 0.36) * (1.3 - ring * 0.6), r * d.r(0.028, 0.045));
                    if lite && i % 2 == 1 { continue }
                    let age = t - f.d * (1.0 - (1.0 - far.min(1.0)).cbrt()) / 1.9;
                    if age <= 0.0 { continue }
                    let up = if calm { 1.0 } else { let v = (age / 0.11).min(1.0); out(v) * (1.0 + 0.25 * (PI * v).sin()) };
                    let k = 1.0 - part(0.62, 1.0, u);
                    let b = polar(x, y, a, far * r - h * 0.3);
                    crystal(g, b.0, b.1, a, h * up * (0.55 + 0.45 * k), w.max(3.5), k, (1.0 - age / 0.12).max(0.0));
                }
            }
        }
        FxKind::Hole { x, y, r, c } => {
            let (x, y, r, c) = (*x, *y, *r, *c);
            // debris spirals in, stretching and heating as it falls
            let n = if lite { 12 } else { 24 };
            for i in 0..n {
                let (a0, far, late, hot) = ((i as f32 + d.r(0.0, 1.0)) / n as f32 * TAU, d.r(0.6, 1.0), d.r(-0.2, 0.3), d.f());
                let v = part(late, late + 0.7, u);
                if v <= 0.0 || v >= 1.0 { continue }
                let at = |v: f32| { let v = v.clamp(0.0, 1.0); polar(x, y, a0 + 3.6 * v * v + 1.1 * v, 44.0 + (r * far - 44.0) * (1.0 - v).powf(0.62)) };
                let long = 0.16 + 0.2 * v;
                let mut e = at(v);
                for j in 1..=6 { let k = j as f32 / 6.0; let b = at(v - long * k); g.seg(e.0, e.1, b.0, b.1, (4.0 + 4.0 * v) * (1.15 - k), mix(c, Col::WHITE, hot * v).a((v * 5.0).min(1.0) * (1.0 - k * 0.7)), 0.5); e = b }
            }
            // bands of light winding down on it, the side coming towards us brighter
            for i in 0..2 {
                let v = (u * 1.25 - i as f32 * 0.2).clamp(0.0, 1.0);
                if v <= 0.0 || v >= 1.0 { continue }
                let (z, spin) = (48.0 + (r * 0.95 - 48.0) * (1.0 - v).powf(0.8), v * 4.0 + i as f32);
                for j in 0..32 { let a = j as f32 / 32.0 * TAU; let (s, e) = (polar(x, y, a, z), polar(x, y, a + TAU / 32.0, z)); let side = 0.5 + 0.5 * (a - spin).cos(); g.seg(s.0, s.1, e.0, e.1, 1.5 + 5.0 * side, c.a((PI * v).sin() * (0.12 + 0.7 * side * side)), side * 0.6) }
            }
            // swallowed: the ring at its edge flares
            let e = part(0.62, 0.8, u) * (1.0 - part(0.8, 1.0, u));
            if e > 0.0 { let mut p = Path::new(); p.circ(x, y, 50.0 + 10.0 * (1.0 - e)); g.stroke(&p, 7.0 * e, mix(c, Col::WHITE, 0.5).a(e), 0.8) }
        }
        FxKind::Shot { x, y, foe, tx, ty, shape, r, big, heavy, c } => {
            (*tx, *ty) = find(*foe, *tx, *ty);
            let at = |u: f32| (*x + (*tx - *x) * u, *y + (*ty - *y) * u);
            let (h, b) = (at(u), at((u - 0.35).max(0.0)));
            // a tail that thins behind it
            for j in 0..3 { let k = j as f32 / 3.0; let (m, n) = ((h.0 + (b.0 - h.0) * k, h.1 + (b.1 - h.1) * k), (h.0 + (b.0 - h.0) * (k + 0.34), h.1 + (b.1 - h.1) * (k + 0.34))); g.seg(m.0, m.1, n.0, n.1, if *big { 13.0 } else { 7.0 } * (1.0 - k), c.a(0.6 * (1.0 - k)), 0.3) }
            art.shot(g, *shape, *c, h.0, h.1, if *big { 26.0 } else { 17.0 }, t * 16.0);
            if u >= 1.0 && *big {
                let (x, y, c) = (*tx, *ty, *c);
                more.push(if *heavy { Fx::new(FxKind::Slam { x, y, r: 105.0, c }, 0.5) } else { Fx::new(FxKind::Blast { x, y, r: if *shape == Shape::Merkaba { *r } else { 85.0 }, c }, 0.42) });
            }
        }
        FxKind::Beam { x, y, a, l, c } => {
            let (s0, s1) = ((u * 1.5 - 0.5).max(0.0) * *l, (u * 2.2).min(1.0) * *l);
            let (s, k) = a.sin_cos();
            let at = |u: f32, v: f32| (*x + k * u - s * v, *y + s * u + k * v);
            let (b, e) = (at(s0, 0.0), at(s1, 0.0));
            g.seg(b.0, b.1, e.0, e.1, 38.0 * fade, c.a(0.18 * fade), 0.0);
            g.seg(b.0, b.1, e.0, e.1, 15.0 * (1.0 - u * 0.7), *c, 1.0);
            // two strands wound round it, opening as it spends itself
            if !lite { let n = (*l / 10.0) as usize; for side in [0.0, PI] { let mut was = None; for i in 0..=n { let z = i as f32 / n as f32 * *l; if z < s0 || z > s1 { continue } let w = at(z, (z * 0.055 - t * 26.0 + side).sin() * (9.0 + 16.0 * u)); if let Some((a, b)) = was { g.seg(a, b, w.0, w.1, 2.8, mix(*c, Col::WHITE, 0.4).a(fade), 0.0) } was = Some(w) } } }
            if !calm { star(g, *x, *y, 54.0 * (1.0 - part(0.0, 0.5, u)), 5.0, mix(*c, Col::WHITE, 0.5)) }
            if first && !lite { for _ in 0..8 { let z = rnd() * *l; let w = at(z, 0.0); bits.spray(w.0, w.1, *a, 0.5, *c, 1, 260.0) } }
        }
        FxKind::Chain { x, y, to, c } => {
            let c = *c;
            for t in to.iter_mut() { (t.1, t.2) = find(t.0, t.1, t.2) }
            let last = to.len() as f32 * LEAP;
            let mut from = (*x, *y);
            // it strikes again about fifteen times a second while it holds
            let beat = if calm { 0 } else { (t * 15.0) as u32 };
            for (i, e) in to.iter().enumerate() {
                let (start, land) = (i as f32 * LEAP, (i + 1) as f32 * LEAP);
                let e = (e.1, e.2);
                if past(land) {
                    let a = (e.1 - from.1).atan2(e.0 - from.0);
                    bits.spray(e.0, e.1, a, 1.1, c, if lite { 3 } else { 8 }, 420.0);
                    if !lite { bits.glints(e.0, e.1, 26.0, c, 1) }
                }
                if t > start {
                    let held = t - last.max(land);
                    let end = f.d - last.max(land);
                    let k = if calm { fade } else if held < 0.0 { 1.0 } else { (1.0 - part(end * 0.45, end * 0.8, held)) * if beat % 3 == 1 { 0.72 } else { 1.0 } };
                    let mut d = Dice::new(f.seed ^ (i as u32 * 977) ^ beat.wrapping_mul(7919));
                    let mut all = vec![];
                    bolt(&mut d, from, e, 0.17, if lite { 0.0 } else { 0.9 }, 1.0, if lite { 2 } else { 0 }, &mut all);
                    if k > 0.05 { ink(g, &all, k, 7.0, c, part(start, land, t).max(0.05)) }
                    // the spent channel cools
                    else { for s in all[0].0.windows(2).step_by(2) { g.seg(s[0].0, s[0].1, s[1].0, s[1].1, 2.4, c.a(fade * 2.0), 0.0) } }
                    if t > land && k > 0.05 {
                        // where it lands: a node of light, with arcs crawling over what it caught
                        let hit = 1.0 - part(land, land + 0.09, t);
                        g.disc(e.0, e.1, (8.0 + 12.0 * if calm { 0.0 } else { hit }) * k, mix(c, Col::WHITE, 0.7).a(0.9 * k));
                        if hit > 0.0 && !calm { star(g, e.0, e.1, 48.0 * hit, 4.0, mix(c, Col::WHITE, 0.6)) }
                        crawl(g, &mut d, e.0, e.1, 30.0, if lite { 1 } else { 2 }, k, c);
                    }
                }
                from = e;
            }
        }
        FxKind::Blast { x, y, r, c } => {
            let (x, y, r, c) = (*x, *y, *r, *c);
            if first { bits.spray(x, y, 0.0, PI, mix(c, rgb(0xff8a3b), 0.35), if lite { 4 } else { 10 }, r * 5.5) }
            // a starburst slams in and overshoots
            let k = 1.0 - part(0.0, 0.42, u);
            if k > 0.0 && !calm {
                let spin = d.r(0.0, TAU);
                let n = 9;
                for i in 0..n { let a = spin + i as f32 / n as f32 * TAU; let l = r * (if i % 2 == 0 { 0.95 } else { 0.55 }) * d.r(0.8, 1.15) * out(u * 7.0); let w = 0.3; g.tri([polar(x, y, a, l), polar(x, y, a - w, r * 0.26 * k), polar(x, y, a + w, r * 0.26 * k)], mix(c, Col::WHITE, k).a(k * 0.9)) }
                g.disc(x, y, r * 0.3 * k, Col::WHITE.a(k));
            }
            // fire that cools from the middle out, and rolls up into rings of smoke
            for i in 0..if lite { 3 } else { 6 } {
                let (a, far, big, late) = (d.r(0.0, TAU), d.r(0.15, 0.6), d.r(0.16, 0.3), d.r(0.0, 0.2));
                let v = part(late, 1.0, u);
                let e = polar(x, y, a, r * far * out(v * 1.4));
                let (cy, z) = (e.1 - 26.0 * v * v, r * big * (0.5 + 0.7 * out(v)));
                let hot = mix(mix(rgb(0xfff0c0), c, part(0.0, 0.3, v)), rgb(0x5a4668), part(0.35, 0.9, v));
                g.glow(e.0, cy, z * 2.1, hot, 0.75 * (1.0 - v));
                if i % 2 == 0 { let mut p = Path::new(); p.arc(e.0, cy, z, a + v * 2.0, a + v * 2.0 + 4.2); g.stroke(&p, 2.6, hot.a(0.8 * (1.0 - v)), 0.0) }
            }
            broken_ring(g, &mut d, x, y, r * q, u, c);
        }
        FxKind::Slam { x, y, r, c } => {
            let (x, y, r, c) = (*x, *y, *r, *c);
            if first { bits.shards(x, y, 20.0, c, if lite { 4 } else { 9 }, 340.0); bits.spray(x, y, 0.0, PI, c, 5, 420.0) }
            // the floor gives: dark cracks with the heat still in them
            let grown = if calm { 1.0 } else { part(0.0, 0.22, u) };
            let mut e = Dice::new(f.seed);
            cracks(g, &mut e, x, y, r, if lite { 5 } else { 7 }, grown, 11.0, INK.a(0.8 * fade), 0.0);
            let mut e = Dice::new(f.seed);
            cracks(g, &mut e, x, y, r, if lite { 5 } else { 7 }, grown, 4.5, mix(c, Col::WHITE, 0.7 * (1.0 - part(0.0, 0.4, u))).a(fade), 0.5);
            // five sides of it stamped where it landed
            let mut p = Path::new();
            p.poly(5, r * (0.34 + 0.12 * q), -PI / 2.0, x, y);
            g.stroke(&p, 6.0 * fade + 1.0, c.a(fade), 0.6);
            // two crescents race away
            for s in [0.0, PI] { let mut p = Path::new(); p.arc(x, y, r * (0.4 + 0.9 * q), s - 0.75, s + 0.75); g.stroke(&p, 10.0 * fade, c.a(fade * 0.8), 0.6) }
            if !calm { star(g, x, y, r * 0.9 * (1.0 - part(0.0, 0.35, u)), 7.0, Col::WHITE) }
        }
        FxKind::Crit { x, y, c } => {
            let k = fade * fade;
            if !calm { star(g, *x, *y, 62.0 * k, 5.5 * k + 1.0, mix(*c, Col::WHITE, 0.6)) }
            broken_ring(g, &mut d, *x, *y, 46.0 * q, u, *c);
        }
        FxKind::Firework { x, y, r, c } => {
            let (x, y, r, c) = (*x, *y, *r, *c);
            if first { bits.glints(x, y, r, c, if lite { 3 } else { 8 }) }
            // willow trails: out fast, then they droop
            let n = if lite { 10 } else { 18 };
            for i in 0..n {
                let (a, l) = (i as f32 / n as f32 * TAU + d.r(-0.12, 0.12), r * d.r(0.7, 1.1));
                let at = |u: f32| { let u = u.max(0.0); let e = polar(x, y, a, l * out(u)); (e.0, e.1 + 46.0 * u * u) };
                let mut e = at(u);
                for j in 1..=3 { let b = at(u - 0.09 * j as f32); g.seg(e.0, e.1, b.0, b.1, 5.0 - j as f32, mix(Col::WHITE, c, part(0.0, 0.3, u)).a(fade * (1.2 - j as f32 * 0.3).min(1.0)), 0.4); e = b }
            }
        }
        FxKind::Undoing { x, y, c } => {
            let (x, y, c) = (*x, *y, *c);
            let go = 0.28;
            if u < go {
                // the light falls in first
                let v = u / go;
                for i in 0..22 { let (a, far) = (i as f32 / 22.0 * TAU + d.r(-0.1, 0.1), d.r(150.0, 330.0)); let k = far * (1.0 - v * v); let (s, e) = (polar(x, y, a, k), polar(x, y, a, k + 60.0 * v)); g.seg(s.0, s.1, e.0, e.1, 5.0, mix(c, Col::WHITE, v).a(v), 0.5) }
                let mut p = Path::new();
                p.circ(x, y, 190.0 * (1.0 - v) + 12.0);
                g.stroke(&p, 5.0, c.a(v), 0.5);
            } else {
                let v = (u - go) / (1.0 - go);
                let w = out(v);
                if past(go * f.d) {
                    bits.shards(x, y, 50.0, c, 34, 620.0);
                    bits.spray(x, y, 0.0, PI, rgb(0xffd7e2), 34, 1100.0);
                    bits.glints(x, y, 170.0, GOLD, 12);
                    for i in 0..4 { let a = i as f32 * 1.7 + rnd(); let e = polar(x, y, a, 60.0 + 70.0 * rnd()); let mut b = Fx::new(FxKind::Blast { x: e.0, y: e.1, r: 90.0 + 40.0 * rnd(), c: if i % 2 == 0 { GOLD } else { c } }, 0.5); b.t = -0.1 * i as f32; more.push(b) }
                }
                let k = 1.0 - part(0.0, 0.35, v);
                if k > 0.0 && !calm { g.glow(x, y, 230.0 * k, Col::WHITE, k); g.disc(x, y, 80.0 * k * k, Col::WHITE) }
                for (i, (z, lw)) in [(420.0, 16.0), (300.0, 9.0), (560.0, 5.0)].into_iter().enumerate() { let mut p = Path::new(); p.circ(x, y, z * w); g.stroke(&p, lw * (1.0 - v) + 0.5, if i == 0 { GOLD } else { c }.a(1.0 - v), 0.5) }
                for i in 0..16 { let (a, l) = (i as f32 / 16.0 * TAU + d.r(-0.1, 0.1) + v * 0.2, d.r(200.0, 460.0)); let (s, e) = (polar(x, y, a, l * w * 0.5), polar(x, y, a, l * w)); g.seg(s.0, s.1, e.0, e.1, 8.0 * (1.0 - v), GOLD.a(1.0 - v), 0.7) }
            }
        }
        FxKind::Sunburst { x, y, c } => {
            // long and short rays by turns, breathing as a wave runs round them, with a glint running out along the long ones
            let k = part(0.0, 0.12, u) * (1.0 - part(0.5, 1.0, u));
            let turn = if calm { 0.0 } else { t * 0.35 };
            for i in 0..24 {
                let a = i as f32 / 24.0 * TAU + turn;
                let long = i % 2 == 0;
                let l = if long { 330.0 } else { 190.0 } * (0.85 + 0.15 * (i as f32 * 1.3 + if calm { 0.0 } else { t * 6.0 }).sin()) * out(u * 3.0);
                let w = 0.028;
                g.tri([polar(*x, *y, a - w, 105.0), polar(*x, *y, a + w, 105.0), polar(*x, *y, a, 110.0 + l)], mix(*c, Col::WHITE, 0.3).a(0.42 * k));
                if long && !calm { let v = (u * 2.0 + i as f32 * 0.05).fract(); let e = polar(*x, *y, a, 110.0 + l * v); star(g, e.0, e.1, 13.0 * (PI * v).sin(), 2.6, Col::WHITE.a(k)) }
            }
        }
    }
}
/// A shock ring that breaks into arcs as it goes
fn broken_ring(g: &mut Gfx, d: &mut Dice, x: f32, y: f32, r: f32, u: f32, c: Col) {
    let n = 7;
    let spin = d.r(0.0, TAU);
    for i in 0..n {
        let (a, far, cut) = (spin + i as f32 / n as f32 * TAU, 1.0 + d.r(-0.06, 0.16) * u, d.r(0.5, 1.0) * part(0.2, 1.0, u));
        let half = TAU / n as f32 / 2.0 * (1.0 - cut);
        let mut was = None;
        for j in 0..=4 { let e = polar(x, y, a - half + half * 2.0 * j as f32 / 4.0, r * far); if let Some((p, q)) = was { g.seg(p, q, e.0, e.1, 8.0 * (1.0 - u) + 1.2, c.a(1.0 - u), 0.5) } was = Some(e) }
    }
}
