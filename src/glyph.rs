//! One simple figure for everything that can be collected, drawn the same on the map, in the Studio and on a poster.
use crate::forms::{self, Item};
use crate::gfx::Path;
use crate::sim::Shape;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const U: f32 = 1.0 / 42.0;
const UP: f32 = -FRAC_PI_2;
/// Each fills a unit circle
pub fn glyph(i: Item) -> Path {
    let mut p = Path::new();
    let at = |a: f32, r: f32| { let (s, c) = a.sin_cos(); (c * r, s * r) };
    let ring = |n: usize| (0..n).map(move |i| i as f32 / n as f32 * TAU);
    let tri = |p: &mut Path, up: f32, s: f32, y: f32| { p.mv(-s * U, (y + up * s * 0.75) * U).ln(s * U, (y + up * s * 0.75) * U).ln(0.0, (y - up * s * 0.95) * U).close(); };
    let fruit = || std::iter::once((0.0, 0.0)).chain([16.0, 32.0].into_iter().flat_map(move |q| ring(6).map(move |a| at(a + TAU / 12.0, q * U))));
    if forms::simple(i) {
        match forms::shape(i) {
            Shape::Line => { p.mv(-28.0 * U, 28.0 * U).ln(28.0 * U, -28.0 * U).circ(-28.0 * U, 28.0 * U, 5.0 * U).circ(28.0 * U, -28.0 * U, 5.0 * U); }
            Shape::Triangle => { p.poly(3, 37.0 * U, UP, 0.0, 6.0 * U); }
            Shape::Square => { p.poly(4, 38.0 * U, PI / 4.0, 0.0, 0.0); }
            Shape::Pentagon => { p.poly(5, 35.0 * U, UP, 0.0, 0.0); }
            _ => { p.circ(0.0, 0.0, 31.0 * U); }
        }
        return p;
    }
    match forms::name(i) {
        "Lens" => { p.circ(-14.0 * U, 0.0, 27.0 * U).circ(14.0 * U, 0.0, 27.0 * U); }
        "Star" => { p.poly(3, 38.0 * U, UP, 0.0, 0.0).poly(3, 38.0 * U, -UP, 0.0, 0.0); }
        "Lattice" => for k in 0..6 { let q = at(k as f32 * PI / 6.0, 38.0 * U); p.mv(q.0, q.1).ln(-q.0, -q.1); },
        "Cup" => for a in ring(3) { let q = at(a + UP, 20.0 * U); p.poly(5, 19.0 * U, a + PI + UP, q.0, q.1); },
        "Pillar" => { for y in [-28.0, 0.0, 28.0] { p.circ(0.0, y * U, 10.0 * U); } p.mv(0.0, -18.0 * U).ln(0.0, -10.0 * U).mv(0.0, 10.0 * U).ln(0.0, 18.0 * U); }
        "Golden Rectangle" => { p.mv(-38.0 * U, -24.0 * U).ln(38.0 * U, -24.0 * U).ln(38.0 * U, 24.0 * U).ln(-38.0 * U, 24.0 * U).close(); p.mv(8.0 * U, -24.0 * U).ln(8.0 * U, 24.0 * U).mv(8.0 * U, 0.0).ln(38.0 * U, 0.0); }
        "Seed of Life" => { p.circ(0.0, 0.0, 20.0 * U); for a in ring(6) { let q = at(a, 20.0 * U); p.circ(q.0, q.1, 20.0 * U); } }
        "Pyramid" => { let v = [(0.0, -36.0), (36.0, 26.0), (-36.0, 26.0), (8.0, 8.0)].map(|v| (v.0 * U, v.1 * U)); for (a, b) in [(0, 1), (1, 2), (2, 0), (0, 3), (1, 3), (2, 3)] { p.mv(v[a].0, v[a].1).ln(v[b].0, v[b].1); } }
        "Ring" => for a in ring(4) { let q = at(a, 16.0 * U); p.circ(q.0, q.1, 22.0 * U); },
        "Bowl" => { p.poly(5, 15.0 * U, -UP, 0.0, 0.0); for a in ring(5) { let q = at(a + UP, 25.0 * U); p.poly(5, 14.0 * U, a + UP, q.0, q.1); } }
        "Nine Triangles" => for (u, s, y) in [(1.0, 36.0, 4.0), (-1.0, 36.0, -4.0), (1.0, 24.0, 4.0), (-1.0, 24.0, -5.0), (1.0, 13.0, 2.0), (-1.0, 13.0, -2.0)] { tri(&mut p, u, s, y) },
        "Temple" => for x in [-24.0, 0.0, 24.0] { for y in [-28.0, 0.0, 28.0] { p.circ(x * U, y * U, 8.0 * U); } p.mv(x * U, -20.0 * U).ln(x * U, -8.0 * U).mv(x * U, 8.0 * U).ln(x * U, 20.0 * U); },
        "Fruit of Life" => for q in fruit() { p.circ(q.0, q.1, 8.0 * U); },
        _ => match forms::shape(i) {
            Shape::Merkaba => { p.poly(3, 40.0 * U, UP, 0.0, 0.0).poly(3, 40.0 * U, -UP, 0.0, 0.0).mv(0.0, -40.0 * U).ln(0.0, 40.0 * U); for a in ring(3) { let q = at(a + TAU / 12.0, 23.0 * U); p.mv(q.0, q.1).ln(-q.0, -q.1); } }
            Shape::Spiral => { p.circ(0.0, 0.0, 40.0 * U); for k in 0..90 { let a = k as f32 / 90.0 * TAU * 2.4; let q = at(a, 1.6 * (a * 0.208).exp() * U); if k == 0 { p.mv(q.0, q.1); } else { p.ln(q.0, q.1); } } }
            Shape::Vesica => { p.circ(-13.0 * U, 0.0, 28.0 * U).circ(13.0 * U, 0.0, 28.0 * U).poly(4, 14.0 * U, 0.0, 0.0, 0.0); }
            Shape::Sri => { p.circ(0.0, 0.0, 40.0 * U).circ(0.0, 0.0, 36.0 * U); for (u, s, y) in [(1.0, 30.0, 3.0), (-1.0, 30.0, -3.0), (1.0, 20.0, 4.0), (-1.0, 20.0, -5.0), (-1.0, 11.0, 1.0)] { tri(&mut p, u, s, y) } }
            Shape::Flower => { p.circ(0.0, 0.0, 40.0 * U); for a in -2i32..=2 { for b in -2i32..=2 { if (a + b).abs() < 3 { p.circ((a as f32 + b as f32 / 2.0) * 13.3 * U, b as f32 * 11.5 * U, 13.3 * U); } } } }
            Shape::Metatron => { let v: Vec<_> = fruit().collect(); for (k, a) in v.iter().enumerate() { for b in &v[..k] { p.mv(a.0, a.1).ln(b.0, b.1); } p.circ(a.0, a.1, 6.5 * U); } }
            Shape::Torus => for a in ring(12) { let q = at(a, 19.0 * U); p.circ(q.0, q.1, 20.0 * U); },
            Shape::Dodeca => { p.poly(10, 40.0 * U, UP, 0.0, 0.0).poly(5, 22.0 * U, -UP, 0.0, 0.0); for a in ring(5) { let (q, r) = (at(a - UP, 22.0 * U), at(a - UP, 40.0 * U)); p.mv(q.0, q.1).ln(r.0, r.1); } }
            _ => return crate::art::build(crate::art::Fig::Tree),
        },
    }
    p
}
/// A written note: its lines, then its heads (centre, filled or open). It fills a box about two units wide.
pub fn note(kind: u8) -> (Path, Vec<(f32, f32, bool)>) {
    const U: f32 = 1.0 / 30.0;
    let mut p = Path::new();
    let stem = |p: &mut Path, x: f32| { p.mv((x + 7.4) * U, 14.0 * U).ln((x + 7.4) * U, -20.0 * U); };
    let head = |x: f32, y: f32, f: bool| (x * U, y * U, f);
    match kind {
        crate::notes::WHOLE => (p, vec![head(0.0, 2.0, false)]),
        crate::notes::HALF => { stem(&mut p, -4.0); (p, vec![head(-4.0, 16.0, false)]) }
        crate::notes::QUARTER => { stem(&mut p, -4.0); (p, vec![head(-4.0, 16.0, true)]) }
        crate::notes::EIGHTHS => { for x in [-16.0, 8.0] { stem(&mut p, x) } for y in [-20.0, -18.0] { p.mv(-8.6 * U, y * U).ln(15.4 * U, y * U); } (p, vec![head(-16.0, 16.0, true), head(8.0, 16.0, true)]) }
        crate::notes::SIXTEENTHS => { let xs = [-30.0, -14.0, 2.0, 18.0]; for x in xs { stem(&mut p, x) } for y in [-20.0, -18.5, -11.5, -10.0] { p.mv(-22.6 * U, y * U).ln(25.4 * U, y * U); } (p, xs.map(|x| head(x, 16.0, true)).to_vec()) }
        _ => { p.mv(-4.0 * U, -22.0 * U).ln(6.0 * U, -8.0 * U).cubic(-3.0 * U, -1.0 * U, 0.0, 6.0 * U, 7.0 * U, 13.0 * U).cubic(-4.0 * U, 8.0 * U, -9.0 * U, 15.0 * U, 0.0, 23.0 * U); (p, vec![]) }
    }
}
/// Half the width of a note's head; it is three quarters as tall and leans up to the right
pub const HEAD: f32 = 8.4 / 30.0;
