//! A map for every pattern. The staff follows the figure's own lines and the nine circles sit on its own points,
//! all measured from the pattern's centre. Where the figure splits in two or three, so do the notes.
use crate::sim::{Layout, SLOTS};
use std::f64::consts::PI;
use std::rc::Rc;

type P = (f64, f64);
/// Polar to point, in degrees, 0 to the right and 90 straight down
fn at(r: f64, deg: f64) -> P { let a = deg * PI / 180.0; (r * a.cos(), r * a.sin()) }
fn add(a: P, b: P) -> P { (a.0 + b.0, a.1 + b.1) }
fn arc(c: P, r: f64, from: f64, to: f64) -> Vec<P> { let n = ((to - from).abs() / 3.0).ceil().max(2.0) as usize; (0..=n).map(|i| add(c, at(r, from + (to - from) * i as f64 / n as f64))).collect() }
fn turn(p: P, deg: f64) -> P { let (s, c) = (deg * PI / 180.0).sin_cos(); (p.0 * c - p.1 * s, p.0 * s + p.1 * c) }
fn mirror(t: &[P]) -> Vec<P> { t.iter().map(|p| (-p.0, p.1)).collect() }

pub const COUNT: usize = 10;
/// `i` is the palette and figure of the stage. Tall figures lie on their side on a wide screen.
pub fn build(i: usize, wide: bool) -> Rc<Layout> {
    let o = (0.0, 0.0);
    let nine = |v: Vec<P>| -> [P; SLOTS] { v.try_into().expect("nine circles") };
    let pair = |x: f64, y: f64| [(-x, y), (x, y)];
    // (tracks, circles, Ophanim, tall, size of the figure drawn beneath, strength of the notes)
    let (tracks, slots, heart, tall, under, ease): (Vec<Vec<P>>, Vec<P>, P, bool, f64, f64) = match i {
        // Seed of Life: round the outside of the six petals, then in to the heart of the seventh
        0 => {
            let r = 255.0;
            let mut t = vec![(255.0, -640.0)];
            t.extend(arc(at(r, -60.0), r, -60.0, 0.0));
            for k in 1..5 { let a = -60.0 + 60.0 * k as f64; t.extend(arc(at(r, a), r, a - 60.0, a + 60.0)) }
            t.extend(arc(at(r, 240.0), r, 180.0, 300.0));
            t.push((0.0, -125.0));
            let mut s: Vec<P> = (0..6).map(|k| at(360.0, 60.0 * k as f64)).collect();
            s.extend([30.0, 90.0, 150.0].map(|a| at(252.0, a)));
            (vec![t], s, o, false, 510.0, EASE[0])
        }
        // Golden Spiral: one arm winding inward, seeds along the gap between its turns
        1 => {
            let turns = 1.52;
            let r = |u: f64| 560.0 - 283.0 * u;
            let mut t = vec![(-560.0, -640.0)];
            t.extend((0..=220).map(|k| { let u = turns * k as f64 / 220.0; at(r(u), 180.0 - 360.0 * u) }));
            // seven along the gap, an even stride apart, and two outside
            let mut u = 0.02;
            let mut s: Vec<P> = (0..7).map(|_| { let q = r(u) - 141.0; let p = at(q, 180.0 - 360.0 * u); u += 205.0 / (2.0 * PI * q); p }).collect();
            s.extend([0.56, 0.72].map(|u| at(r(u) + 146.0, 180.0 - 360.0 * u)));
            (vec![t], s, o, false, 0.0, EASE[1])
        }
        // Flower of Life: two strands weaving a chain of circles
        2 => {
            let r = 215.0;
            let mut t = vec![(0.0, -760.0)];
            for k in 0..3 { let s = if k % 2 == 0 { 180.0 } else { -180.0 }; t.extend(arc((0.0, (k as f64 - 1.0) * 2.0 * r), r, -90.0, -90.0 + s)) }
            t.push((0.0, 3.0 * r + 75.0));
            let mut s = vec![(0.0, -430.0), o, (0.0, 430.0)];
            for (x, y) in [(280.0, -215.0), (280.0, 215.0), (272.0, 668.0)] { s.extend(pair(x, y)) }
            (vec![t.clone(), mirror(&t)], s, (0.0, 3.0 * r + 195.0), true, 0.0, EASE[2])
        }
        // Torus: once round the rim, over the lip, and round again inside
        3 => {
            let mut t = vec![(262.5, -640.0)];
            t.extend(arc(o, 525.0, -60.0, 232.0));
            t.extend([at(450.0, 246.0), at(300.0, 264.0)]);
            t.extend(arc(o, 225.0, 278.0, 552.0));
            t.push(at(125.0, 575.0));
            (vec![t], (1..10).map(|k| at(375.0, 255.0 + 36.0 * k as f64)).collect(), o, false, 525.0, EASE[3])
        }
        // Sri Yantra: the staff draws interlocking triangles, three circles to a triangle
        4 => {
            let t = vec![(-560.0, 57.0), (460.0, 400.0), (-460.0, 710.0), (460.0, 1020.0), (95.0, 1270.0)];
            let mut s = vec![];
            for (y, w) in [(400.0, 1.0), (710.0, -1.0), (1020.0, 1.0)] { for x in [20.0, -186.0, -392.0] { s.push((x * w, y)) } }
            (vec![t], s, (0.0, 1360.0), true, 0.0, EASE[4])
        }
        // Metatron's Cube: down both sides of the cube and in along its edges, three circles to a face
        5 => {
            let r = 560.0;
            let t = vec![(0.0, -700.0), at(r, -90.0), at(r, -150.0), at(r, 150.0), at(125.0, 150.0)];
            let mut s = vec![(0.0, 280.0)];
            s.extend(pair(215.0, 280.0));
            for (x, y) in [(134.0, -326.0), (242.0, -140.0), (350.0, 46.0)] { s.extend(pair(x, y)) }
            (vec![t.clone(), mirror(&t)], s, o, false, 560.0 / 0.83, EASE[5])
        }
        // Enneagram: nine points, a circle in each
        7 => {
            let mut t = vec![(0.0, -700.0)];
            for k in 0..9 { let a = -90.0 + 40.0 * k as f64; t.push(at(575.0, a)); t.push(at(440.0, a + 20.0)) }
            t.push(at(125.0, 250.0));
            (vec![t], (0..9).map(|k| at(376.0, -90.0 + 40.0 * k as f64)).collect(), o, false, 575.0 / 0.94, EASE[7])
        }
        // The 64-tetrahedron lattice: three staves, each turning only where the lattice does
        8 => {
            let t = [(0.0, -680.0), (0.0, -560.0), (140.0, -479.0), (140.0, -301.0), (0.0, -220.0), (0.0, -125.0)];
            let mut s = vec![];
            for k in 0..3 { for (r, a) in [(250.0, 80.0), (395.0, 27.0), (488.0, 65.0)] { s.push(at(r, a + 120.0 * k as f64)) } }
            ((0..3).map(|k| t.iter().map(|p| turn(*p, 120.0 * k as f64)).collect()).collect(), s, o, false, 620.0, EASE[8])
        }
        // Tree of Life: the two pillars, from crown to kingdom. Nine spheres, and the Ophanim is the tenth
        9 => {
            let t = vec![(0.0, -800.0), (0.0, -700.0), (-400.0, -470.0), (-400.0, -200.0), (-26.0, 30.0), (-400.0, 260.0), (-400.0, 440.0), (0.0, 670.0), (0.0, 770.0)];
            let mut s = vec![(0.0, -520.0), (0.0, 205.0), (0.0, 495.0)];
            for (x, y) in [(205.0, -335.0), (330.0, 30.0), (180.0, 350.0)] { s.extend(pair(x, y)) }
            (vec![t.clone(), mirror(&t)], s, (0.0, 890.0), true, 0.0, EASE[9])
        }
        // Vesica Piscis: round one circle or the other, and up into the eye between them
        _ => {
            let (q, c) = (330.0, 190.0);
            let a = (c / q as f64).acos() * 180.0 / PI;
            let mut t = vec![(0.0, -640.0)];
            t.extend(arc((-c, 0.0), q, -a, a - 360.0));
            t.push((0.0, 125.0));
            let mut s = vec![(0.0, 432.0)];
            for (x, y) in [(382.0, 0.0), (230.0, -185.0), (230.0, 185.0), (152.0, -480.0)] { s.extend(pair(x, y)) }
            (vec![t.clone(), mirror(&t)], s, o, false, q / 0.667, EASE[6])
        }
    };
    let flip = |p: P| if wide && tall { (p.1, p.0) } else { p };
    let tracks: Vec<Vec<P>> = tracks.into_iter().map(|t| t.into_iter().map(flip).collect()).collect();
    Layout::new(tracks, nine(slots.into_iter().map(flip).collect()), flip(heart), under, ease)
}
/// Some maps let the shapes see more of the staff than others; this evens out how tough the notes are on each
const EASE: [f64; COUNT] = [0.91, 0.98, 1.14, 0.93, 0.91, 0.95, 1.06, 0.91, 1.21, 1.0];
