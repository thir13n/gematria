//! Sacred geometry, malformed notes and the Ophanim.
use crate::app::mix;
use crate::gfx::{rgb, Col, Gfx, Path};
use crate::sim::{FoeKind, Shape};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::rc::Rc;

const PHI: f32 = 1.618_034;
pub const INK: Col = rgb(0x07050f);
pub const BAD: Col = rgb(0xff2f6d);
const HOT: Col = rgb(0xffd7e2);
const COLD: Col = rgb(0x7fd6ff);
pub const GOLD: Col = rgb(0xffcf5c);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fig { Seed, Spiral, Flower, Torus, Sri, Metatron, Vesica, Ennea, Lattice, Tree }
/// One look per solfeggio tone: line colour, second colour, ground, ground glow
pub struct Palette { pub c: u32, pub d: u32, pub g: u32, pub h: u32, pub fig: Fig, pub dim: f32 }
pub const PALETTES: [Palette; 10] = [
    Palette { c: 0xff5d73, d: 0xffb27a, g: 0x12040b, h: 0x4a0f24, fig: Fig::Seed, dim: 1.0 },
    Palette { c: 0xff9d3c, d: 0xffe066, g: 0x120802, h: 0x4d2406, fig: Fig::Spiral, dim: 0.9 },
    Palette { c: 0x8dff6a, d: 0xf4ff8a, g: 0x041006, h: 0x12401c, fig: Fig::Flower, dim: 0.8 },
    Palette { c: 0x2ff3d0, d: 0x8ad8ff, g: 0x020f10, h: 0x06434a, fig: Fig::Torus, dim: 0.55 },
    Palette { c: 0x5aa2ff, d: 0x9ff0ff, g: 0x030918, h: 0x0d2a66, fig: Fig::Sri, dim: 0.95 },
    Palette { c: 0xc07bff, d: 0xff8ae2, g: 0x0b0416, h: 0x371063, fig: Fig::Metatron, dim: 0.7 },
    Palette { c: 0xffe9b0, d: 0x9fd8ff, g: 0x07070d, h: 0x262a48, fig: Fig::Vesica, dim: 1.0 },
    Palette { c: 0xe8b04a, d: 0xff8660, g: 0x0e0903, h: 0x40290a, fig: Fig::Ennea, dim: 1.0 },
    Palette { c: 0x7cf7ff, d: 0xe9a6ff, g: 0x060c18, h: 0x1c2a52, fig: Fig::Lattice, dim: 0.7 },
    Palette { c: 0xeef0ff, d: 0xffd76a, g: 0x0a0a16, h: 0x34305c, fig: Fig::Tree, dim: 0.95 },
];

/// The ten spheres, crown to kingdom, and the twenty-two paths between them
pub const SPHERES: [(f32, f32); 10] = [(0.0, -0.84), (0.4, -0.6), (-0.4, -0.6), (0.4, -0.14), (-0.4, -0.14), (0.0, 0.08), (0.4, 0.34), (-0.4, 0.34), (0.0, 0.54), (0.0, 0.85)];
const PATHS: [(usize, usize); 22] = [(0, 1), (0, 2), (0, 5), (1, 2), (1, 5), (1, 3), (2, 5), (2, 4), (3, 4), (3, 5), (3, 6), (4, 5), (4, 7), (5, 6), (5, 7), (5, 8), (6, 7), (6, 8), (6, 9), (7, 8), (7, 9), (8, 9)];

fn hexes(n: i32) -> Vec<(f32, f32)> {
    let mut o = vec![];
    for q in -n..=n { for r in -n..=n { if (q + r).abs() <= n { o.push((q as f32 + r as f32 / 2.0, r as f32 * 3f32.sqrt() / 2.0)) } } }
    o
}
/// Each figure fills a unit circle
pub fn build(f: Fig) -> Path {
    let mut p = Path::new();
    match f {
        Fig::Seed => { p.circ(0.0, 0.0, 1.0); for (a, b) in hexes(1) { p.circ(a * 0.5, b * 0.5, 0.5); } }
        Fig::Flower => { p.circ(0.0, 0.0, 1.0).circ(0.0, 0.0, 0.955); for (a, b) in hexes(2) { p.circ(a * 0.318, b * 0.318, 0.318); } }
        Fig::Torus => for i in 0..24 { let (s, c) = (i as f32 / 24.0 * TAU).sin_cos(); p.circ(c * 0.5, s * 0.5, 0.5); },
        Fig::Vesica => { p.circ(-0.333, 0.0, 0.667).circ(0.333, 0.0, 0.667).circ(0.0, 0.0, 1.0).circ(0.0, 0.0, 0.2); p.mv(0.0, -0.577).ln(0.333, 0.0).ln(0.0, 0.577).ln(-0.333, 0.0).close(); }
        Fig::Spiral => {
            p.circ(0.0, 0.0, 1.0);
            for i in 2..120 { let a = i as f32 * TAU / PHI / PHI; let r = (i as f32 / 120.0).sqrt() * 0.95; p.poly(8, 0.012 + 0.022 * r, 0.0, a.cos() * r, a.sin() * r); }
            for (w, n) in [(1.0f32, 8), (-1.0, 5)] { for k in 0..n { for i in 0..=26 {
                let r = 0.08 + 0.87 * i as f32 / 26.0; let a = k as f32 / n as f32 * TAU + w * (r / 0.08).ln() / PHI.ln() * 0.62;
                if i == 0 { p.mv(a.cos() * r, a.sin() * r) } else { p.ln(a.cos() * r, a.sin() * r) };
            } } }
        }
        Fig::Metatron => {
            let mut q = vec![(0.0, 0.0)];
            for r in [0.415, 0.83] { for i in 0..6 { let (s, c) = (i as f32 / 6.0 * TAU + PI / 6.0).sin_cos(); q.push((c * r, s * r)) } }
            for i in 0..13 { p.circ(q[i].0, q[i].1, 0.17); for j in 0..i { p.mv(q[i].0, q[i].1).ln(q[j].0, q[j].1); } }
        }
        Fig::Ennea => {
            // a nine-pointed star for each way of stepping round nine points
            p.circ(0.0, 0.0, 1.0).circ(0.0, 0.0, 0.94);
            let at = |i: usize| { let (s, c) = (i as f32 / 9.0 * TAU - FRAC_PI_2).sin_cos(); (c * 0.94, s * 0.94) };
            for k in [2, 3, 4] { for i in 0..9 { let (a, b) = (at(i), at(i + k)); p.mv(a.0, a.1).ln(b.0, b.1); } }
            for i in 0..9 { let a = at(i); p.circ(a.0, a.1, 0.045); }
            p.circ(0.0, 0.0, 0.163);
        }
        Fig::Lattice => {
            // the 64-tetrahedron grid, seen face on
            p.circ(0.0, 0.0, 1.0);
            let h = 3f32.sqrt() / 2.0;
            for (dir, off) in [(0.0f32, 0.0f32), (PI / 3.0, 0.0), (-PI / 3.0, 0.0)] { for i in -4..=4 { let y = i as f32 * 0.24 * h + off; let half = 0.96 - (i as f32).abs() * 0.12; let (s, c) = dir.sin_cos(); p.mv(-half * c - y * s, -half * s + y * c).ln(half * c - y * s, half * s + y * c); } }
            for (a, b) in hexes(2) { p.circ(a * 0.24, b * 0.24, 0.139); }
        }
        Fig::Tree => {
            p.circ(0.0, 0.0, 1.0);
            for (i, (x, y)) in SPHERES.iter().enumerate() { p.circ(*x, *y, if i == 5 { 0.125 } else { 0.1 }); }
            for (i, j) in PATHS { let (a, b) = (SPHERES[i], SPHERES[j]); let l = (b.0 - a.0).hypot(b.1 - a.1); let (u, v) = ((b.0 - a.0) / l, (b.1 - a.1) / l); let (q, w) = (if i == 5 { 0.125 } else { 0.1 }, if j == 5 { 0.125 } else { 0.1 }); p.mv(a.0 + u * q, a.1 + v * q).ln(b.0 - u * w, b.1 - v * w); }
        }
        Fig::Sri => {
            p.circ(0.0, 0.0, 1.0).circ(0.0, 0.0, 0.8).circ(0.0, 0.0, 0.025);
            for i in 0..16 { let (a, b) = (i as f32 / 16.0 * TAU, (i + 1) as f32 / 16.0 * TAU); let m = (a + b) / 2.0;
                p.mv(a.cos() * 0.8, a.sin() * 0.8).quad((a + 0.06).cos() * 0.95, (a + 0.06).sin() * 0.95, m.cos(), m.sin()).quad((b - 0.06).cos() * 0.95, (b - 0.06).sin() * 0.95, b.cos() * 0.8, b.sin() * 0.8); }
            // nine triangles: five point down, four point up
            for (b, w, t) in [(-0.31, 0.738, 0.8), (-0.52, 0.5, 0.36), (-0.16, 0.56, 0.53), (-0.02, 0.33, 0.24), (-0.42, 0.3, 0.0), (0.3, 0.742, -0.8), (0.5, 0.5, -0.31), (0.13, 0.5, -0.52), (0.04, 0.24, -0.16)] { p.mv(-w, b).ln(w, b).ln(0.0, t).close(); }
        }
    }
    p
}

type V3 = [f32; 3];
type M3 = [[f32; 3]; 3];
fn mul(a: M3, b: M3) -> M3 { let mut o = [[0.0; 3]; 3]; for i in 0..3 { for j in 0..3 { o[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum() } } o }
fn rx(a: f32) -> M3 { let (s, c) = a.sin_cos(); [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]] }
fn ry(a: f32) -> M3 { let (s, c) = a.sin_cos(); [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]] }
fn rz(a: f32) -> M3 { let (s, c) = a.sin_cos(); [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]] }
fn ap(m: &M3, x: f32, y: f32, z: f32) -> V3 { [0, 1, 2].map(|i| m[i][0] * x + m[i][1] * y + m[i][2] * z) }

#[derive(Clone, Copy)]
pub struct TowerLook { pub item: crate::forms::Item, /// 0 for its own colours
    pub skin: u8, pub t: f32, pub hit: f32, pub spin: f32, pub aim: f32, pub lvl: u32, pub pulse: f32, /// ranks in each talent branch
    pub tal: [u8; 3] }
pub struct FoeLook { pub kind: FoeKind, pub id: u32, pub slow: bool, pub flash: f32, pub t: f32, pub pulse: f32, pub calm: bool }
#[derive(Clone, Copy)]
pub struct GyroLook { pub a: f32, pub c: Col, pub d: Col, pub hit: f32, pub pulse: f32, /// 1 steady, 0 fallen
    pub life: f32, pub letters: bool, pub bold: f32, /// where the eye looks, -1 to 1 each way
    pub look: (f32, f32), /// 0 open, 1 shut
    pub lid: f32 }

/// A slow wandering gaze for when there is nothing to watch
pub fn drift(t: f32) -> (f32, f32) { ((t * 0.43).sin() * 0.3 + (t * 1.1).sin() * 0.1, (t * 0.31 + 1.0).sin() * 0.2) }
/// A quick blink every few seconds, never quite on a beat
pub fn blink(t: f32) -> f32 { let p = t % 5.3; if p < 0.22 { (p / 0.22 * PI).sin() } else { 0.0 } }

/// The eye at the centre: a true sphere, so the iris narrows as it turns away
fn eyeball(g: &mut Gfx, r: f32, lw: f32, o: &GyroLook) {
    let dead = o.life <= 0.0;
    let l = o.look.0.hypot(o.look.1).max(1e-4);
    let k = l.min(0.62) / l;
    let d: V3 = [o.look.0 * k, o.look.1 * k, (1.0 - (l * k).powi(2)).sqrt()];
    // two directions across the iris
    let h = d[0].hypot(d[2]);
    let u: V3 = [d[2] / h, 0.0, -d[0] / h];
    let v: V3 = [d[1] * u[2], d[2] * u[0] - d[0] * u[2], -d[1] * u[0]];
    // a point on the ball, `s` out from the centre of the gaze
    let on = |s: f32, a: f32| { let (c, (y, x)) = ((1.0 - s * s).max(0.0).sqrt(), a.sin_cos()); ((d[0] * c + (u[0] * x + v[0] * y) * s) * r, (d[1] * c + (u[1] * x + v[1] * y) * s) * r) };
    let ring = |s: f32| { let mut p = Path::new(); for i in 0..=40 { let q = on(s, i as f32 / 40.0 * TAU); if i == 0 { p.mv(q.0, q.1); } else { p.ln(q.0, q.1); } } p };
    g.disc(0.0, 0.0, r * 1.07, INK);
    // the white, rounded off by shade toward the rim
    for (q, c) in [(1.0, 0x2e2744), (0.95, 0x51476d), (0.87, 0x756a90), (0.76, 0x9388ab), (0.6, 0xa89ebd)] { g.disc(-r * (1.0 - q) * 0.3, -r * (1.0 - q) * 0.3, r * q, rgb(c)) }
    // fine veins creeping in from the rim, more of them as it weakens
    let sore = 0.3 + 0.6 * (1.0 - o.life) + 0.3 * o.hit;
    for i in 0..11 {
        let a = i as f32 / 11.0 * TAU + (i * i) as f32 * 0.37;
        let mut p = Path::new();
        for j in 0..5 { let q = on(0.97 - j as f32 * 0.075, a + (j as f32 * 2.1 + i as f32).sin() * 0.07); if j == 0 { p.mv(q.0, q.1); } else { p.ln(q.0, q.1); } }
        g.stroke(&p, lw * 0.4, rgb(0xd0385e).a(sore.min(1.0)), 0.0);
    }
    // iris: dark bed, fibres in both of the stage's colours, a bright limbal ring
    let (iris, pup) = (0.64, 0.26 + 0.08 * o.pulse - 0.06 * o.hit);
    g.fill(&ring(iris + 0.05), INK);
    g.fill(&ring(iris), mix(rgb(0x0c0918), o.c, 0.4));
    for i in 0..36 { let a = i as f32 / 36.0 * TAU; let (p, q) = (on(pup + 0.02, a), on(iris - if i % 3 == 0 { 0.03 } else { 0.1 + 0.05 * (i as f32 * 2.4).sin() }, a + 0.05)); g.seg(p.0, p.1, q.0, q.1, lw * 0.5, if i % 2 == 0 { o.c } else { o.d }, 0.2) }
    g.stroke(&ring(iris), lw * 0.9, o.c, 0.6);
    g.fill(&ring(pup), rgb(0x05030a));
    g.stroke(&ring(pup), lw * 0.6, o.d, 0.5);
    // the light stays put while the eye turns under it
    g.disc(-r * 0.27 + d[0] * r * 0.45, -r * 0.3 + d[1] * r * 0.45, r * 0.1, Col::WHITE);
    g.disc(r * 0.2 + d[0] * r * 0.45, r * 0.24 + d[1] * r * 0.45, r * 0.045, Col::WHITE.a(0.7));
    // lids
    let shut = if dead { 1.0 } else { o.lid.max(o.hit * 0.65).clamp(0.0, 1.0) };
    if shut > 0.01 {
        let open = 1.0 - shut;
        const N: usize = 28;
        let x = |i: usize| -(i as f32 / N as f32 * PI).cos() * r * 1.02;
        let y = |i: usize| (i as f32 / N as f32 * PI).sin() * r * 1.02;
        // the seam sags a little, as a closed eye does
        let edge = |i: usize, s: f32| y(i) * (s * open + 0.2 * shut);
        for s in [-1.0, 1.0] {
            for i in 0..N { let (a, b, c, e) = ((x(i), y(i) * s), (x(i + 1), y(i + 1) * s), (x(i), edge(i, s)), (x(i + 1), edge(i + 1, s))); let f = mix(rgb(0x0c0918), o.c, 0.16); g.tri([a, b, e], f); g.tri([a, e, c], f) }
            let mut p = Path::new();
            for i in 0..=N { if i == 0 { p.mv(x(i), edge(i, s)); } else { p.ln(x(i), edge(i, s)); } }
            g.stroke(&p, lw * 0.9, o.c, 0.5);
        }
        if dead { for i in [5, 9, 14, 19, 23] { let (a, b) = (x(i), edge(i, 1.0)); g.seg(a, b, a * 1.12, b + r * 0.2, lw * 0.7, o.c, 0.0) } }
    }
    g.stroke(Path::new().circ(0.0, 0.0, r * 1.02), lw, o.d, 0.5);
}

/// Figures are built once and replayed
pub struct Art { figs: [Rc<Path>; 10] }
impl Art {
    pub fn new() -> Self { Self { figs: [Fig::Seed, Fig::Spiral, Fig::Flower, Fig::Torus, Fig::Sri, Fig::Metatron, Fig::Vesica, Fig::Ennea, Fig::Lattice, Fig::Tree].map(|f| Rc::new(build(f))) } }
    pub fn fig(&self, f: Fig) -> Rc<Path> { self.figs[f as usize].clone() }
    /// `lw` is in units of the surrounding drawing, whatever the figure's size
    pub fn put(&self, g: &mut Gfx, f: Fig, r: f32, rot: f32, lw: f32, c: Col, core: f32) {
        let p = self.fig(f);
        g.push(); g.rotate(rot); g.scale(r, r); g.stroke(&p, lw / r, c, core); g.pop();
    }

    /// The stage's own figure, opening forever
    #[allow(clippy::too_many_arguments)]
    pub fn mandala(&self, g: &mut Gfx, p: &Palette, w: f32, h: f32, cy: f32, t: f32, zoom: f32, al: f32, pulse: f32) {
        let r = w.hypot(h) * 0.5;
        g.haze(w / 2.0, cy, r * 1.25, rgb(p.h), 1.0, 1.0);
        for i in 0..150 { let a = i as f32 * TAU / PHI / PHI; let q = (i as f32 / 150.0).sqrt() * r * 1.04; let f = i as f32;
            g.disc(w / 2.0 + a.cos() * q, cy + a.sin() * q, 0.5 + 0.9 * ((f * 0.371) % 1.0), if i % 3 > 0 { Col::WHITE } else { rgb(p.d) }.a(0.15 + 0.45 * ((f * 0.618) % 1.0))) }
        g.push(); g.translate(w / 2.0, cy);
        for i in 0..4 {
            let u = (i as f32 + zoom).rem_euclid(4.0) / 4.0;
            let a = (u * PI).sin() * al * p.dim * (1.0 + 0.5 * pulse * (1.0 - u));
            let odd = i % 2 == 1;
            self.put(g, p.fig, r * 0.16 * 8.5f32.powf(u) * (1.0 + 0.035 * pulse), if odd { 1.0 } else { -1.0 } * (t * 0.03 + u * 0.6), 1.1 + 1.3 * u, rgb(if odd { p.c } else { p.d }).a(a), 0.25);
        }
        g.pop();
    }

    pub fn tower(&self, g: &mut Gfx, s: Shape, r: f32, o: TowerLook) {
        let dye = (o.skin > 0 && crate::forms::perfect(o.item)).then(|| crate::forms::SKINS[o.skin as usize - 1].1);
        let c = rgb(match dye { Some(d) => d[1], None if crate::forms::perfect(o.item) => s.spec().col, None => crate::forms::col(o.item) });
        let (h, t) = (o.hit, o.t);
        g.push();
        g.glow(0.0, 0.0, r * (1.6 + 0.6 * h), c, 0.16 + 0.4 * h);
        // a dark lens keeps the figure readable over any background
        g.disc(0.0, 0.0, r * 1.02, INK.a(0.84));
        let z = r * (1.0 + 0.16 * h + 0.035 * o.pulse);
        let solid = |pts: &[V3], ed: &[(usize, usize)], r: f32, a: f32, b: f32, flip: f32| { let m = mul(rx(b), ry(a)); let q: Vec<V3> = pts.iter().map(|p| ap(&m, p[0], p[1], p[2])).collect(); let mut p = Path::new(); for &(i, j) in ed { p.mv(q[i][0] * r, q[i][1] * r * flip).ln(q[j][0] * r, q[j][1] * r * flip); } p };
        if !crate::forms::perfect(o.item) {
            // still on its way to a perfect form: one plain figure, in the colour of how far it has come
            let n = crate::forms::tier(o.item) as f32;
            g.stroke(Path::new().circ(0.0, 0.0, r), 1.6 + 0.4 * n, c.a(0.5), 0.2 + 0.1 * n);
            let turn = if s == Shape::Circle || s == Shape::Tree { 0.0 } else { o.spin * 0.26 };
            let (sn, cs) = turn.sin_cos();
            let mut p = crate::glyph::glyph(o.item);
            for q in p.subs.iter_mut().flatten() { *q = ((q.0 * cs - q.1 * sn) * z * 0.92, (q.0 * sn + q.1 * cs) * z * 0.92) }
            g.stroke(&p, 4.2, c, 0.35 + 0.12 * n + 0.4 * h);
            if h > 0.05 { g.stroke(Path::new().circ(0.0, 0.0, r * (1.0 + 0.5 * (1.0 - h))), 2.5, c.a(h * 0.7), 0.4) }
            if crate::forms::plus(o.item) { let (x, y, w) = (r * 0.78, -r * 0.78, r * 0.17); g.disc(x, y, w * 1.75, INK); g.seg(x - w, y, x + w, y, 5.0, c, 0.3); g.seg(x, y - w, x, y + w, 5.0, c, 0.3) }
            g.pop();
            return;
        }
        g.dye(r, dye.map(|d| d.map(rgb)));
        match s {
            Shape::Merkaba => {
                const TET: [V3; 4] = [[0.0, -1.0, 0.0], [0.943, 0.333, 0.0], [-0.471, 0.333, 0.816], [-0.471, 0.333, -0.816]];
                const E: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (2, 3), (3, 1)];
                g.stroke(Path::new().circ(0.0, 0.0, r), 2.4, c, 0.5);
                let a = o.spin * 0.9 + t * 0.5;
                g.stroke(&solid(&TET, &E, z * 0.93, a, 0.22, 1.0), 4.0, c, 0.8);
                g.stroke(&solid(&TET, &E, z * 0.93, -a, 0.22, -1.0), 4.0, rgb(0xff7a3c), 0.8);
            }
            Shape::Spiral => self.put(g, Fig::Spiral, z, o.spin * 0.39 + t * 0.15, 2.0, c, 0.5),
            Shape::Vesica => { g.push(); g.rotate(o.aim); g.scale(1.0 + 0.22 * h, 1.0); self.put(g, Fig::Vesica, r, 0.0, 3.0, c, 0.7); g.pop(); g.disc(o.aim.cos() * r * 0.08, o.aim.sin() * r * 0.08, r * (0.07 + 0.08 * h), Col::WHITE) }
            Shape::Sri => { self.put(g, Fig::Sri, z, 0.0, 2.0, c, 0.5); if h > 0.05 { let q = r * (1.1 + 0.7 * (1.0 - h)); g.stroke(Path::new().poly(3, q, -FRAC_PI_2, 0.0, 0.0).poly(3, q, FRAC_PI_2, 0.0, 0.0), 3.0, c.a(h), 0.6) } }
            Shape::Flower => { self.put(g, Fig::Flower, z, o.spin * 0.26, 2.0, rgb(0xe6f2ff), 0.4); if h > 0.05 { self.put(g, Fig::Seed, r * (1.0 + 1.1 * (1.0 - h)), -t * 0.3, 2.4, rgb(0x9fe8ff).a(h * 0.8), 0.4) } }
            Shape::Torus => {
                // sixteen rings swept round a circle; each shot turns the flow inside out
                g.stroke(Path::new().circ(0.0, 0.0, r), 2.2, c, 0.4);
                let m = mul(rx(1.0 + 0.16 * (t * 0.7).sin()), rz(0.2));
                let flow = o.spin * 0.8 + t * 0.4;
                let tube = 0.31 * (1.0 + 0.3 * h);
                let pt = |u: f32, v: f32| { let q = 0.6 + tube * v.cos(); let a = ap(&m, u.cos() * q, u.sin() * q, tube * v.sin()); (a[0] * z, a[1] * z, a[2]) };
                for i in 0..16 { let u = i as f32 / 16.0 * TAU + flow * 0.25; for k in 0..14 { let (a, b) = (pt(u, k as f32 / 14.0 * TAU), pt(u, (k + 1) as f32 / 14.0 * TAU)); g.seg(a.0, a.1, b.0, b.1, 2.0, c.a(0.45 + 0.55 * (0.5 + a.2 * 0.6).clamp(0.0, 1.0)), 0.3) } }
                for k in 0..5 { let v = k as f32 / 5.0 * TAU + flow; let mut p = Path::new(); for j in 0..=36 { let a = pt(j as f32 / 36.0 * TAU, v); p.ln(a.0, a.1); } g.stroke(&p, 2.4, rgb(0x9dfcff).a(0.75), 0.5) }
            }
            Shape::Dodeca => {
                let (a, b) = (0.577f32, 0.577 / PHI);
                let d = 0.577 * PHI;
                let mut v: Vec<V3> = (0..8).map(|i| [1, 2, 4].map(|k| if i & k > 0 { a } else { -a })).collect();
                for s in [-1.0, 1.0] { for q in [-1.0, 1.0] { v.push([0.0, s * b, q * d]); v.push([s * b, q * d, 0.0]); v.push([q * d, 0.0, s * b]) } }
                let side = 2.0 * b;
                let mut e = vec![];
                for i in 0..20 { for j in 0..i { let l = (0..3).map(|k| (v[i][k] - v[j][k]).powi(2)).sum::<f32>().sqrt(); if (l - side).abs() < 0.02 { e.push((i, j)) } } }
                g.stroke(Path::new().circ(0.0, 0.0, r), 2.2, c, 0.4);
                g.stroke(&solid(&v, &e, z * 0.93, o.spin * 0.63 + t * 0.35, 0.45, 1.0), 3.2, c, 0.7);
                g.stroke(&solid(&v, &e, z * (0.42 + 0.3 * h), -o.spin * 0.63 - t * 0.35, 0.45, 1.0), 2.2, rgb(0xffe0a0), 0.6);
            }
            Shape::Tree => {
                self.put(g, Fig::Tree, z, 0.0, 2.0, c.a(0.9), 0.3);
                // light climbs from kingdom to crown, one sphere a shot
                let at = (o.spin + t * 0.5).rem_euclid(10.0);
                for (i, (x, y)) in SPHERES.iter().enumerate() { let d = ((9 - i) as f32 - at).rem_euclid(10.0); let k = (1.0 - d.min(10.0 - d) / 2.2).max(0.0).max(h * 0.8); if k > 0.0 { g.disc(x * z, y * z, z * 0.075, Col::WHITE.a(k)); g.glow(x * z, y * z, z * 0.3, c, 0.6 * k) } }
            }
            Shape::Metatron => {
                let cube: Vec<V3> = (0..8).map(|i| [1, 2, 4].map(|b| if i & b > 0 { 0.577 } else { -0.577 })).collect();
                let edges: Vec<(usize, usize)> = (0..8usize).flat_map(|i| [1, 2, 4].into_iter().filter(move |b| i & b == 0).map(move |b| (i, i | b))).collect();
                self.put(g, Fig::Metatron, z * 1.02, o.spin * 0.1, 1.4, c.a(0.8), 0.2);
                g.stroke(&solid(&cube, &edges, z * 0.62, o.spin * 0.35 + t * 0.3, 0.6, 1.0), 3.8, rgb(0xff8af0), 0.8);
            }
            _ => {}
        }
        g.dye(0.0, None);
        // a skin never hides that it is gold
        if dye.is_some() { g.stroke(Path::new().circ(0.0, 0.0, r * 1.03), 2.6, GOLD, 0.3) }
        // talents: three arcs outside the figure, each lit a third at a time
        if o.tal != [0; 3] { for (i, k) in o.tal.iter().enumerate() { for j in 0..3 {
            let a = -FRAC_PI_2 + (i as f32 - 1.0) * TAU / 3.0 + (j as f32 - 1.0) * 0.56;
            let on = j < *k as usize;
            let mut p = Path::new();
            p.arc(0.0, 0.0, r * 1.11, a - 0.23, a + 0.23);
            g.stroke(&p, if on { 4.2 } else { 1.6 }, if on { c } else { c.a(0.3) }, if on { 0.6 } else { 0.0 });
        } } }
        // one satellite for every ten levels
        let n = (o.lvl / 10).min(9);
        if n > 0 {
            g.stroke(Path::new().circ(0.0, 0.0, r * 1.22), 1.4, c.a(0.4), 0.0);
            for i in 0..n { let a = i as f32 / n as f32 * TAU + t * 0.6; let mut p = Path::new(); p.poly(3 + n as usize % 4, r * 0.1, a, a.cos() * r * 1.22, a.sin() * r * 1.22); g.fill(&p, Col::WHITE); g.stroke(&p, 2.4, c, 0.0) }
        }
        g.pop();
    }
    pub fn seat(&self, g: &mut Gfx, r: f32, t: f32, c: Col, on: bool, pulse: f32) {
        g.push(); g.alpha *= if on { 1.0 } else { 0.6 };
        g.disc(0.0, 0.0, r * 0.8, INK.a(0.7));
        let q = r * (0.8 + if on { 0.06 * pulse } else { 0.0 });
        dashes(g, q, 16, 0.57, t * 8.0 / q, 2.8, c);
        let k = r * 0.24;
        g.seg(-k, 0.0, k, 0.0, 4.8, Col::WHITE, 0.0); g.seg(0.0, -k, 0.0, k, 4.8, Col::WHITE, 0.0);
        g.pop();
    }

    // ---- malformed notes: black inside so they read on any colour ----
    pub fn foe(&self, g: &mut Gfx, o: &FoeLook) {
        let r = o.kind.spec().r as f32;
        let w = o.id as f32 * 1.7;
        let t = o.t;
        let col = if o.slow { COLD } else { BAD };
        let body = if o.flash > 0.35 && r < 30.0 && !o.calm { Col::WHITE } else { rgb(0x1a0410) };
        g.push();
        let tick = (t * 7.0 + w) as i32;
        if !o.calm && tick.wrapping_mul(7919).rem_euclid(13) < 2 { g.translate(5.0, 0.0) }
        let sq = 1.0 + 0.09 * o.pulse;
        g.scale(1.0 / sq, sq);
        let wob = (t * 4.0 + w).sin();
        let ink = |g: &mut Gfx, p: &Path, lw: f32| { g.fill(p, body); g.stroke(p, lw * 1.9, col, 0.0); g.stroke(p, lw * 0.6, HOT, 0.0) };
        let line = |g: &mut Gfx, p: &Path, lw: f32| { g.stroke(p, lw, col, 0.0); g.stroke(p, lw * 0.36, HOT, 0.0) };
        let eye = |g: &mut Gfx, a: f32, b: f32, s: f32| { g.push(); g.translate(a, b); g.push(); g.scale(1.0, 0.78); g.disc(0.0, 0.0, s, Col::WHITE); g.pop(); g.disc(s * 0.22 * wob, 0.0, s * 0.52, col); g.disc(s * 0.22 * wob, 0.0, s * 0.24, rgb(0x12020a)); g.pop() };
        // an ellipse that will not stay round
        let blob = |a: f32, b: f32, q: f32, s: f32, n: f32| { let mut p = Path::new(); for i in 0..=36 { let u = i as f32 / 36.0 * TAU; let m = 1.0 + 0.13 * (u * n + w + t * 2.0).sin() + 0.07 * (u * 5.0 - w).sin(); let (x, y) = (u.cos() * q * m, u.sin() * q * s * m); let (sn, c) = (-0.35f32).sin_cos(); p.ln(a + x * c - y * sn, b + x * sn + y * c); } p };
        match o.kind {
            FoeKind::Stray => {
                // an eighth note whose stem has wilted
                let mut p = Path::new();
                p.mv(r * 0.72, r * 0.4).cubic(r * 0.9, -r * 0.7, r * 0.2 + wob * 5.0, -r * 1.1, r * 0.75 + wob * 6.0, -r * 1.75).cubic(r * 1.5 + wob * 6.0, -r * 1.5, r * 1.7, -r * 0.9, r * 1.2 + wob * 3.0, -r * 0.35);
                line(g, &p, 5.5); ink(g, &blob(0.0, r * 0.45, r * 0.92, 0.76, 3.0), 2.0); eye(g, -r * 0.08, r * 0.42, r * 0.34);
            }
            FoeKind::Sharp => {
                // a note broken into a screaming sharp sign, with flags for wings
                g.translate(0.0, -6.0);
                let a = (t * 16.0 + w).sin() * 0.4;
                for s in [-1.0, 1.0] { g.push(); g.scale(s, 1.0); g.rotate(-a); let p = Path::from(&[(r * 0.3, -r * 0.2), (r * 1.9, -r * 1.05), (r * 1.45, -r * 0.4), (r * 1.85, r * 0.05), (r * 1.1, -r * 0.02), (r * 0.3, r * 0.35), (r * 0.3, -r * 0.2)]); ink(g, &p, 1.6); g.pop() }
                let mut p = Path::new();
                p.mv(-r * 0.35, -r * 1.3).ln(-r * 0.25, r * 1.05).mv(r * 0.3, -r * 1.05).ln(r * 0.2, r * 1.35).mv(-r * 0.75, -r * 0.2).ln(r * 0.8, -r * 0.62).mv(-r * 0.8, r * 0.5).ln(r * 0.75, r * 0.1);
                line(g, &p, 5.0); eye(g, 0.0, -r * 0.05, r * 0.3);
            }
            FoeKind::Discord => {
                // two beamed notes that disagree, the beam snapped between them
                let q = wob * 4.0;
                let mut p = Path::new();
                p.mv(-r * 0.28, r * 0.5 + q).ln(-r * 0.42, -r * 1.05 + q).ln(r * 0.1, -r * 1.3 + q).ln(-r * 0.02, -r * 0.95).mv(r * 1.12, r * 0.45 - q).ln(r * 0.98, -r * 1.4 - q).ln(r * 0.34, -r * 0.95 - q).ln(r * 0.42, -r * 1.25);
                line(g, &p, 6.0); ink(g, &blob(-r * 0.72, r * 0.6 + q, r * 0.6, 0.78, 3.0), 2.0); ink(g, &blob(r * 0.68, r * 0.55 - q, r * 0.6, 0.78, 4.0), 2.0); eye(g, -r * 0.74, r * 0.58 + q, r * 0.25);
                g.seg(r * 0.5, r * 0.38 - q, r * 0.84, r * 0.7 - q, 3.0, HOT, 0.0); g.seg(r * 0.84, r * 0.38 - q, r * 0.5, r * 0.7 - q, 3.0, HOT, 0.0);
            }
            FoeKind::Flat => {
                // a swollen half note, dripping, too heavy for its stem
                let mut p = Path::new();
                p.mv(-r * 0.72, r * 0.2).cubic(-r * 0.9, -r * 0.6, -r * 0.45, -r * 1.1, -r * 0.75 + wob * 3.0, -r * 1.75);
                line(g, &p, 8.0); ink(g, &blob(0.0, r * 0.25, r * 1.12, 0.86, 3.0), 2.8);
                for q in [-0.5, 0.05, 0.55] { line(g, Path::new().mv(r * q, r * 0.95).ln(r * q, r * (1.25 + 0.18 * (t * 3.0 + q * 9.0 + w).sin())), 5.0) }
                g.push(); g.translate(0.0, r * 0.18); g.rotate(-0.35); g.scale(0.62, 0.4); let c = { let mut p = Path::new(); p.circ(0.0, 0.0, r); p }; g.fill(&c, rgb(0x3a0619)); g.stroke(&c, 5.0, col, 0.0); g.pop();
                eye(g, 0.0, r * 0.18, r * 0.34);
            }
            FoeKind::Cacophony => {
                // a treble clef tied in knots, sprouting wrong notes
                let q = r * 1.05;
                g.glow(0.0, 0.0, r * 2.6, col, 0.3);
                for i in 0..7 { let f = i as f32; let a = f / 7.0 * TAU + t * 0.5; let d = q * (1.45 + 0.12 * (t * 3.0 + f * 2.0).sin()); let (x, y) = (a.cos() * d, a.sin() * d);
                    line(g, Path::new().mv(x * 0.45, y * 0.45).quad(x * 0.7 - y * 0.25, y * 0.7 + x * 0.25, x, y), 4.5); ink(g, &blob(x, y, q * 0.24, 0.8, 3.0), 1.8) }
                ink(g, &blob(0.0, 0.0, q * 0.98, 0.95, 4.0), 3.0);
                let mut p = Path::new();
                p.mv(-q * 0.1, q * 1.25).cubic(-q * 0.6, q * 1.2, -q * 0.45, q * 0.75, -q * 0.1, q * 0.85).cubic(q * 0.35, q * 0.9, q * 0.2, -q * 0.4, q * 0.02, -q * 1.1).cubic(-q * 0.12, -q * 1.75, q * 0.6, -q * 1.7, q * 0.42, -q * 0.95).cubic(q * 0.3, -q * 0.45, -q * 0.8, -q * 0.3, -q * 0.72, q * 0.3).cubic(-q * 0.6, q * 0.85, q * 0.75, q * 0.8, q * 0.62, q * 0.15).cubic(q * 0.5, -q * 0.35, -q * 0.4, -q * 0.15, -q * 0.25, q * 0.25);
                line(g, &p, 8.0); eye(g, q * 0.04, q * 0.12, q * 0.3);
            }
        }
        g.pop();
    }
    /// What a note is meant to be: round head, straight stem, one clean flag, and a halo that shows the power left in it
    pub fn perfect(&self, g: &mut Gfx, c: Col, t: f32, left: f32) {
        g.push();
        g.glow(0.0, 0.0, 74.0, c, 0.5);
        let mut p = Path::new();
        p.arc(0.0, 0.0, 33.0, -FRAC_PI_2, -FRAC_PI_2 + TAU * left.clamp(0.02, 0.9999));
        g.disc(0.0, 0.0, 32.0, INK.a(0.8));
        g.stroke(&p, 3.6, c, 0.8);
        g.stroke(Path::new().poly(6, 33.0, t * 0.8, 0.0, 0.0), 1.2, c.a(0.5), 0.0);
        g.push(); g.translate(-3.0, 9.0); g.rotate(-0.35); g.scale(1.0, 0.76); g.disc(0.0, 0.0, 10.5, Col::WHITE); g.pop();
        g.seg(6.0, 6.0, 6.0, -20.0, 3.6, Col::WHITE, 0.0);
        let mut f = Path::new();
        f.mv(6.0, -20.0).cubic(7.0, -11.0, 18.0, -10.0, 14.5, 2.0);
        g.stroke(&f, 3.6, Col::WHITE, 0.0);
        g.pop();
    }
    /// A piece of gear in its ring
    pub fn piece(&self, g: &mut Gfx, p: crate::gear::Piece, z: f32) {
        let c = rgb(crate::gear::col(p));
        g.glow(0.0, 0.0, z * 1.9, c, if crate::gear::gold(p) { 0.45 } else { 0.22 });
        // solid, so nothing behind it shows through, with a dark edge to part it from the ring
        g.disc(0.0, 0.0, z * 1.2, INK);
        g.disc(0.0, 0.0, z, rgb(0x17122a));
        g.stroke(Path::new().circ(0.0, 0.0, z), z * 0.1, c, 0.4);
        let (mut q, dots) = crate::glyph::mark(crate::gear::slot(p));
        for v in q.subs.iter_mut().flatten() { *v = (v.0 * z * 0.68, v.1 * z * 0.68) }
        let bright = mix(c, Col::WHITE, 0.45);
        g.stroke(&q, z * if crate::gear::slot(p) == crate::gear::CLEF { 0.11 } else { 0.15 }, bright, 0.15);
        for (x, y, r) in dots { g.disc(x * z * 0.68, y * z * 0.68, r * z, bright) }
    }
    /// One of the player's notes on the march, in the colour of how far it has come, ringed by the strength it has left
    pub fn marcher(&self, g: &mut Gfx, n: crate::notes::Note, left: f32, t: f32) {
        use crate::{glyph, notes};
        let c = rgb(notes::col(n));
        let k = notes::kind(n);
        // runners and swarms travel one head at a time
        let (z, look) = match k { notes::WHOLE => (46.0, notes::WHOLE), notes::HALF => (36.0, notes::HALF), notes::EIGHTHS => (27.0, notes::QUARTER), notes::SIXTEENTHS => (19.0, notes::QUARTER), _ => (32.0, k) };
        g.push();
        g.glow(0.0, 0.0, z * 2.1, c, if notes::gold(n) { 0.6 } else { 0.35 });
        g.disc(0.0, 0.0, z, INK.a(0.82));
        let mut p = Path::new();
        p.arc(0.0, 0.0, z * 1.04, -FRAC_PI_2, -FRAC_PI_2 + TAU * left.clamp(0.02, 0.9999));
        g.stroke(&p, if k == notes::WHOLE { 6.0 } else { 3.4 }, c, 0.7);
        if k == notes::WHOLE { g.stroke(Path::new().poly(6, z * 1.28, t * 0.4, 0.0, 0.0), 2.2, c.a(0.6), 0.3) }
        let (mut p, heads) = glyph::note(look);
        let s = z * 0.92;
        for q in p.subs.iter_mut().flatten() { *q = (q.0 * s, q.1 * s) }
        g.stroke(&p, (z * 0.1).max(2.6), Col::WHITE, 0.3);
        for (x, y, full) in heads {
            g.push(); g.translate(x * s, y * s); g.rotate(-0.38); g.scale(1.0, 0.75);
            let r = glyph::HEAD * s * if look == notes::WHOLE { 1.5 } else { 1.15 };
            if full { g.disc(0.0, 0.0, r, Col::WHITE) } else { g.stroke(Path::new().circ(0.0, 0.0, r), z * 0.11, Col::WHITE, 0.3) }
            g.pop();
        }
        g.pop();
    }
    /// Each tower throws its own small shape
    #[allow(clippy::too_many_arguments)]
    pub fn shot(&self, g: &mut Gfx, s: Shape, c: Col, x: f32, y: f32, z: f32, rot: f32) {
        let mut p = Path::new();
        match s { Shape::Merkaba => { p.poly(3, z, rot, x, y).poly(3, z, rot + PI, x, y); } Shape::Spiral => { p.poly(5, z * 0.8, rot, x, y); } Shape::Dodeca => { p.poly(5, z * 1.1, rot, x, y).poly(5, z * 0.6, rot + PI, x, y); } Shape::Tree => { p.circ(x, y, z * 0.6).circ(x, y, z * 0.25); } Shape::Circle => { p.circ(x, y, z * 0.6); } Shape::Triangle => { p.poly(3, z, rot, x, y); } Shape::Square => { p.poly(4, z * 0.8, rot, x, y); } Shape::Pentagon => { p.poly(5, z * 0.8, rot, x, y); } _ => { p.poly(6, z * 0.8, rot, x, y); } }
        g.stroke(&p, 4.0, c, 0.9);
    }

    // ---- the Ophanim: wheels within wheels, each turning on a pivot set in the one outside it, round a single eye ----
    pub fn gyro(&self, g: &mut Gfx, size: f32, o: GyroLook) {
        struct Ring { r: f32, w: f32, n: usize, m: M3, col: Col }
        let (t, dead) = (o.a, o.life <= 0.0);
        let wob = (1.0 - o.life) * 0.3 + o.hit * 0.35;
        let mut m = if dead { mul(rx(1.05), rz(0.5)) } else { mul(rx(-0.42 + (t * 2.3).sin() * wob), rz(0.2 + (t * 1.9).cos() * wob)) };
        let rings: Vec<Ring> = [(1.0, 0.075, 0.31, 66), (0.83, 0.06, -0.53, 48), (0.68, 0.052, 0.79, 36), (0.58, 0.04, -1.13, 30)].iter().enumerate().map(|(i, &(r, w, s, n))| {
            let f = i as f32;
            let a = if dead { 0.16 * if i % 2 == 1 { -f } else { f } } else { t * s + f * 1.1 };
            m = mul(m, if i % 2 == 1 { rx(a) } else { ry(a) });
            Ring { r, w, n, m, col: if i % 2 == 1 { o.d } else { o.c } }
        }).collect();
        let pr = |p: V3| { let q = 3.4 / (3.4 - p[2]); (p[0] * q * size, p[1] * q * size) };
        let lit = if dead { 0.35 } else { 0.6 + 0.4 * o.life };
        let lw = (size * 0.026).max(1.3) * o.bold;
        g.push();
        if !dead { g.glow(0.0, 0.0, size * (1.5 + 0.3 * o.pulse), o.c, 0.25 * lit + 0.2 * o.pulse) }
        g.disc(0.0, 0.0, size * 1.13, INK.a(0.95));
        let base = g.alpha;
        // the cage: fixed, face on, graduated like a compass
        g.alpha = base * lit;
        g.stroke(Path::new().circ(0.0, 0.0, size * 1.03).circ(0.0, 0.0, size * 1.13), lw, o.c, 0.5);
        for k in 0..72 { let (s, c) = (k as f32 / 72.0 * TAU).sin_cos(); let q = size * if k % 6 == 0 { 1.03 } else if k % 3 == 0 { 1.07 } else { 1.1 }; g.seg(c * q, s * q, c * size * 1.13, s * size * 1.13, lw * 0.6, o.d, 0.0) }
        for k in 0..4 { let a = k as f32 * FRAC_PI_2; g.stroke(Path::new().poly(3, size * 0.06, a, a.cos() * size * 1.19, a.sin() * size * 1.19), lw * 0.7, o.d, 0.0) }
        let half = |g: &mut Gfx, i: usize, front: bool| {
            let k = &rings[i];
            let p: Vec<((f32, f32), (f32, f32), f32)> = (0..=k.n).map(|j| { let (s, c) = (j as f32 / k.n as f32 * TAU).sin_cos(); let (x, y) = (c * k.r, s * k.r); (pr(ap(&k.m, x, y, k.w)), pr(ap(&k.m, x, y, -k.w)), ap(&k.m, x, y, 0.0)[2]) }).collect();
            let on: Vec<usize> = (0..k.n).filter(|&j| (p[j].2 + p[j + 1].2 >= 0.0) == front).collect();
            g.alpha = base * lit * if front { 1.0 } else { 0.42 };
            for &j in &on { let (a, b, c, d) = (p[j].0, p[j].1, p[j + 1].0, p[j + 1].1); let f = rgb(0x0c0918).a(if !front { 0.6 } else if i > 1 { 0.3 } else { 0.8 }); g.tri([a, c, d], f); g.tri([a, d, b], f) }
            for &j in &on { for (a, b) in [(p[j].0, p[j + 1].0), (p[j].1, p[j + 1].1)] { g.seg(a.0, a.1, b.0, b.1, lw, k.col, if front { 0.7 } else { 0.0 }) } }
            for &j in &on {
                let (a, b) = (p[j].0, p[j].1);
                if j % 3 == 0 && !(o.letters && i < 2) { g.seg(a.0, a.1, b.0, b.1, lw * 0.55, k.col, 0.0) }
                else { let q = 0.28; g.seg(a.0, a.1, a.0 + (b.0 - a.0) * q, a.1 + (b.1 - a.1) * q, lw * 0.55, k.col, 0.0); g.seg(b.0, b.1, b.0 + (a.0 - b.0) * q, b.1 + (a.1 - b.1) * q, lw * 0.55, k.col, 0.0) }
            }
            // letters on the outer ring, their values on the second
            if o.letters && i < 2 && front {
                const ALEPH: &str = "אבגדהוזחטיכלמנסעפצקרשת";
                for (n, ch) in ALEPH.chars().enumerate() {
                    let (s, c) = ((n as f32 + 0.5) / 22.0 * TAU).sin_cos();
                    let q = ap(&k.m, c * k.r, s * k.r, 0.0);
                    if q[2] < 0.04 { continue }
                    let (tx, v, out) = (ap(&k.m, -s, c, 0.0), ap(&k.m, 0.0, 0.0, 1.0), ap(&k.m, c, s, 0.0)[2]);
                    let z = size * k.w * 1.5;
                    let f = if out >= 0.0 { z } else { -z };
                    let at = pr(q);
                    g.alpha = base * lit * (q[2] * 3.0).min(1.0);
                    let num = match n { 0..=8 => n + 1, 9..=17 => (n - 8) * 10, _ => (n - 17) * 100 }.to_string();
                    let s: Vec<char> = if i == 0 { vec![ch] } else { num.chars().collect() };
                    let len = s.len() as f32;
                    let sp = if i == 0 { 0.0 } else { 0.62 };
                    let z2 = if i == 0 { 1.0 } else { 0.8 };
                    for (j, c) in s.into_iter().enumerate() { let off = (j as f32 - (len - 1.0) / 2.0) * sp * z2; g.glyph(c, at.0 + tx[0] * f * off, at.1 + tx[1] * f * off, (tx[0] * f * z2, tx[1] * f * z2), (v[0] * z * z2, v[1] * z * z2), Col::WHITE) }
                }
                g.alpha = base * lit;
            }
            // pivots where this ring hangs from the one outside it
            for s in [-1.0, 1.0] {
                let v = if i % 2 == 1 { (s, 0.0) } else { (0.0, s) };
                let q = ap(&k.m, v.0 * k.r, v.1 * k.r, 0.0);
                if (q[2] >= 0.0) != front { continue }
                let (a, b) = (pr(q), pr(ap(&k.m, v.0 * (k.r + 0.11), v.1 * (k.r + 0.11), 0.0)));
                if i > 0 { g.seg(a.0, a.1, b.0, b.1, lw, Col::WHITE, 0.0) }
                g.disc(a.0, a.1, lw * 1.5, if front { Col::WHITE } else { k.col });
            }
            g.alpha = base;
        };
        for i in 0..4 { half(g, i, false) }
        g.alpha = base;
        eyeball(g, size * 0.51, lw, &o);
        for i in (0..4).rev() { half(g, i, true) }
        g.pop();
    }

    pub fn title(&self, g: &mut Gfx, w: f32, h: f32, t: f32, calm: bool) {
        let u = w.min(h);
        let wide = w > h * 1.05;
        let r = u * if wide { 0.375 } else { 0.385 };
        let p = &PALETTES[0];
        g.haze(w / 2.0, h * 0.46, w.hypot(h) * 0.65, rgb(p.h), 1.0, 1.0);
        for i in 0..150 { let a = i as f32 * TAU / PHI / PHI; let q = (i as f32 / 150.0).sqrt() * w.hypot(h) * 0.52; g.disc(w / 2.0 + a.cos() * q, h * 0.46 + a.sin() * q, 0.5 + 0.9 * ((i as f32 * 0.371) % 1.0), Col::WHITE.a(0.15 + 0.4 * ((i as f32 * 0.618) % 1.0))) }
        g.push();
        g.translate(w * if wide { 0.71 } else { 0.5 }, h * if wide { 0.5 } else { 0.485 });
        self.put(g, Fig::Metatron, r * 2.0, t * 0.02, 1.6, rgb(0x5aa2ff).a(0.3), 0.0);
        self.put(g, Fig::Flower, r * 1.5, -t * 0.03, 1.8, GOLD.a(0.4), 0.1);
        self.gyro(g, r, GyroLook { a: if calm { 4.4 } else { t * 0.55 + 4.4 }, c: GOLD, d: rgb(0x2ff3d0), hit: 0.0, pulse: if calm { 0.0 } else { 0.3 + 0.3 * (t * 1.6).sin() }, life: 1.0, letters: true, bold: 0.75, look: if calm { (0.0, 0.0) } else { drift(t) }, lid: if calm { 0.0 } else { blink(t) } });
        g.pop();
    }
}
/// A dashed circle that can creep around
pub fn dashes(g: &mut Gfx, r: f32, n: usize, fill: f32, rot: f32, lw: f32, c: Col) {
    let seg = ((r * TAU / n as f32 / 12.0) as usize).clamp(2, 6);
    for i in 0..n { let a0 = rot + i as f32 / n as f32 * TAU; let a1 = a0 + fill / n as f32 * TAU; for k in 0..seg { let (a, b) = (a0 + (a1 - a0) * k as f32 / seg as f32, a0 + (a1 - a0) * (k + 1) as f32 / seg as f32); g.seg(a.cos() * r, a.sin() * r, b.cos() * r, b.sin() * r, lw, c, 0.0) } }
}
