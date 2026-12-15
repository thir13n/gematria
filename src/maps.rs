//! Maps for every pattern, growing every few ranks as a song is played again and again. The staff follows the figure's own lines and the
//! circles sit on its own points, all measured from the pattern's centre. Where the figure splits, so do the notes.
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
/// Ranks to a step. Every step makes the map richer, the waves thicker, or both.
pub const STEP: u32 = 5;
/// The step from which the map changes no further
pub const TOP: u32 = 4;
pub fn step(rank: u32) -> u32 { rank.saturating_sub(1) / STEP }
/// Circles open at a step. They open in balanced groups, so a mirrored pair never has just one half open.
pub fn circles(i: usize, step: u32) -> usize { [9, 12, if matches!(i, 0 | 1 | 3 | 7 | 8) { 15 } else { 16 }, 18][step.min(3) as usize] }
/// What is new when a song first reaches this rank
pub fn growth(rank: u32) -> Option<&'static str> {
    if rank < 2 || (rank - 1) % STEP > 0 { return None }
    Some(match step(rank) {
        1 => "The map grows: a longer staff, 12 circles and thicker waves.",
        2 => "More circles open, the waves thicken, and there is one more Cacophony.",
        3 => "All 18 circles are open, and the waves thicken again.",
        4 => "New gates open. Notes join from more sides, with another Cacophony.",
        n if n % 2 == 0 => "The waves thicken again, with another Cacophony.",
        _ => "The waves thicken again.",
    })
}

/// Tracks, circles, the Ophanim, whether the figure is tall, and the size at which it is drawn beneath (0 for not at all)
type Map = (Vec<Vec<P>>, Vec<P>, P, bool, f64);
/// `i` is the palette and figure of the stage. Tall figures lie on their side on a wide screen.
pub fn build(i: usize, wide: bool, step: u32) -> Rc<Layout> {
    let k = (step > 0) as usize + (step >= TOP) as usize;
    let (mut tracks, slots, heart, tall, under) = if k == 0 { small(i) } else { grand(i) };
    if k == 2 { tracks.extend(gates(i, &tracks)) }
    let flip = |p: P| if wide && tall { (p.1, p.0) } else { p };
    let tracks: Vec<Vec<P>> = tracks.into_iter().map(|t| t.into_iter().map(flip).collect()).collect();
    let slots: Vec<P> = slots.into_iter().map(flip).collect();
    debug_assert!(slots.len() <= SLOTS);
    Layout::new(tracks, slots, circles(i, step), flip(heart), under, EASE[k][i], if k == 0 { 1.0 } else { 1.6 })
}
/// Nine circles: how every song begins
fn small(i: usize) -> Map {
    let o = (0.0, 0.0);
    let pair = |x: f64, y: f64| [(-x, y), (x, y)];
    match i {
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
            (vec![t], s, o, false, 510.0)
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
            (vec![t], s, o, false, 0.0)
        }
        // Flower of Life: two strands weaving a chain of circles
        2 => {
            let r = 215.0;
            let mut t = vec![(0.0, -760.0)];
            for k in 0..3 { let s = if k % 2 == 0 { 180.0 } else { -180.0 }; t.extend(arc((0.0, (k as f64 - 1.0) * 2.0 * r), r, -90.0, -90.0 + s)) }
            t.push((0.0, 3.0 * r + 75.0));
            let mut s = vec![(0.0, -430.0), o, (0.0, 430.0)];
            for (x, y) in [(280.0, -215.0), (280.0, 215.0), (272.0, 668.0)] { s.extend(pair(x, y)) }
            (vec![t.clone(), mirror(&t)], s, (0.0, 3.0 * r + 195.0), true, 0.0)
        }
        // Torus: once round the rim, over the lip, and round again inside
        3 => {
            let mut t = vec![(262.5, -640.0)];
            t.extend(arc(o, 525.0, -60.0, 232.0));
            t.extend([at(450.0, 246.0), at(300.0, 264.0)]);
            t.extend(arc(o, 225.0, 278.0, 552.0));
            t.push(at(125.0, 575.0));
            (vec![t], (1..10).map(|k| at(375.0, 255.0 + 36.0 * k as f64)).collect(), o, false, 525.0)
        }
        // Sri Yantra: the staff draws interlocking triangles, three circles to a triangle
        4 => {
            let t = vec![(-560.0, 57.0), (460.0, 400.0), (-460.0, 710.0), (460.0, 1020.0), (95.0, 1270.0)];
            let mut s = vec![];
            for (y, w) in [(400.0, 1.0), (710.0, -1.0), (1020.0, 1.0)] { for x in [20.0, -186.0, -392.0] { s.push((x * w, y)) } }
            (vec![t], s, (0.0, 1360.0), true, 0.0)
        }
        // Metatron's Cube: down both sides of the cube and in along its edges, three circles to a face
        5 => {
            let r = 560.0;
            let t = vec![(0.0, -700.0), at(r, -90.0), at(r, -150.0), at(r, 150.0), at(125.0, 150.0)];
            let mut s = vec![(0.0, 280.0)];
            s.extend(pair(215.0, 280.0));
            for (x, y) in [(134.0, -326.0), (242.0, -140.0), (350.0, 46.0)] { s.extend(pair(x, y)) }
            (vec![t.clone(), mirror(&t)], s, o, false, 560.0 / 0.83)
        }
        // Enneagram: nine points, a circle in each
        7 => {
            let mut t = vec![(0.0, -700.0)];
            for k in 0..9 { let a = -90.0 + 40.0 * k as f64; t.push(at(575.0, a)); t.push(at(440.0, a + 20.0)) }
            t.push(at(125.0, 250.0));
            (vec![t], (0..9).map(|k| at(376.0, -90.0 + 40.0 * k as f64)).collect(), o, false, 575.0 / 0.94)
        }
        // The 64-tetrahedron lattice: three staves, each turning only where the lattice does
        8 => {
            let t = [(0.0, -680.0), (0.0, -560.0), (140.0, -479.0), (140.0, -301.0), (0.0, -220.0), (0.0, -125.0)];
            let mut s = vec![];
            for k in 0..3 { for (r, a) in [(250.0, 80.0), (395.0, 27.0), (488.0, 65.0)] { s.push(at(r, a + 120.0 * k as f64)) } }
            ((0..3).map(|k| t.iter().map(|p| turn(*p, 120.0 * k as f64)).collect()).collect(), s, o, false, 620.0)
        }
        // Tree of Life: the two pillars, from crown to kingdom. Nine spheres, and the Ophanim is the tenth
        9 => {
            let t = vec![(0.0, -800.0), (0.0, -700.0), (-400.0, -470.0), (-400.0, -200.0), (-26.0, 30.0), (-400.0, 260.0), (-400.0, 440.0), (0.0, 670.0), (0.0, 770.0)];
            let mut s = vec![(0.0, -520.0), (0.0, 205.0), (0.0, 495.0)];
            for (x, y) in [(205.0, -335.0), (330.0, 30.0), (180.0, 350.0)] { s.extend(pair(x, y)) }
            (vec![t.clone(), mirror(&t)], s, (0.0, 890.0), true, 0.0)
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
            (vec![t.clone(), mirror(&t)], s, o, false, q / 0.667)
        }
    }
}
/// Eighteen circles and about three times the ground
fn grand(i: usize) -> Map {
    let o = (0.0, 0.0);
    let pair = |x: f64, y: f64| [(-x, y), (x, y)];
    match i {
        // Seed of Life: round the six great petals, in through the gap, and round six small ones
        0 => {
            let (q, r) = (500.0, 210.0);
            let mut t = vec![(q, -1230.0)];
            t.extend(arc(at(q, -60.0), q, -60.0, 0.0));
            for k in 1..5 { let a = -60.0 + 60.0 * k as f64; t.extend(arc(at(q, a), q, a - 60.0, a + 60.0)) }
            t.extend(arc(at(q, 240.0), q, 180.0, 300.0));
            for k in 0..5 { let a = -60.0 + 60.0 * k as f64; t.extend(arc(at(r, a), r, a - 60.0, a + 60.0)) }
            t.push(at(125.0, 210.0));
            let mut s: Vec<P> = (0..6).map(|k| at(1050.0, 30.0 + 60.0 * k as f64)).collect();
            s.extend([0, 2, 4, 6, 8, 10, 1, 5, 9, 3, 7, 11].map(|k| at(if k == 7 { 725.0 } else { 640.0 }, 15.0 + 30.0 * k as f64)));
            (vec![t], s, o, false, 1000.0)
        }
        // Golden Spiral: one long arm, nearly three turns, with seeds along the gap between them
        1 => {
            let turns = 2.9;
            let r = |u: f64| 1090.0 - 330.0 * u;
            let mut t = vec![(-1090.0, -1230.0)];
            t.extend((0..=420).map(|k| { let u = turns * k as f64 / 420.0; at(r(u), 180.0 - 360.0 * u) }));
            let mut u = 0.03;
            let arm: Vec<P> = (0..SLOTS).map(|_| { let q = r(u) - 165.0; let p = at(q, 180.0 - 360.0 * u); u += 432.0 / (2.0 * PI * q); p }).collect();
            // two in every three at first, then the gaps between
            let s = (0..SLOTS).filter(|k| k % 3 != 2).chain([2, 8, 14, 5, 11, 17]).map(|k| arm[k]).collect();
            (vec![t], s, o, false, 0.0)
        }
        // Flower of Life: four strands weaving two chains of circles
        2 => {
            let (c, r) = (420.0, 250.0);
            let y = |k: usize| -750.0 + 500.0 * k as f64;
            let strand = |first: usize| { let mut t = vec![(-c, -1230.0)]; for k in 0..4 { t.extend(arc((-c, y(k)), r, -90.0, if (k + first) % 2 == 0 { 90.0 } else { -270.0 })) } t.push((-100.0, 1255.0)); t };
            let (a, b) = (strand(0), strand(1));
            let mut s = vec![];
            for k in 0..4 { s.extend(pair(c, y(k))) }
            s.extend((0..4).map(|k| (0.0, y(k))));
            for k in [0, 2, 1] { s.extend(pair(757.0, y(k) + r)) }
            (vec![a.clone(), mirror(&a), b.clone(), mirror(&b)], s, (0.0, 1330.0), true, 0.0)
        }
        // Torus: round the rim, over the lip, and twice more on the way down
        3 => {
            let mut t = vec![(515.0, -1230.0)];
            t.extend(arc(o, 1030.0, -60.0, 232.0));
            t.extend([at(940.0, 246.0), at(770.0, 264.0)]);
            t.extend(arc(o, 680.0, 278.0, 570.0));
            t.extend([at(590.0, 586.0), at(420.0, 606.0)]);
            t.extend(arc(o, 330.0, 622.0, 872.0));
            t.push(at(125.0, 892.0));
            let mut s: Vec<P> = (1..7).map(|k| at(505.0, 236.0 + 360.0 / 7.0 * k as f64)).collect();
            s.extend([1, 3, 5, 8, 10, 12, 2, 6, 11, 4, 7, 9].map(|k| at(855.0, 255.0 + 360.0 / 13.0 * k as f64)));
            (vec![t], s, o, false, 1030.0)
        }
        // Sri Yantra: two staves cross and recross, and every crossing leaves a triangle
        4 => {
            let t = vec![(-760.0, 0.0), (760.0, 560.0), (-760.0, 1120.0), (760.0, 1680.0), (-380.0, 2100.0), (-95.0, 2330.0)];
            let mut s = vec![];
            for y in [560.0, 1120.0, 1680.0] { s.push((0.0, y)); s.extend(pair(255.0, y)) }
            // the one above the first crossing keeps the axis in balance
            s.push((0.0, 20.0));
            for y in [840.0, 1400.0, 280.0, 1960.0] { s.extend(pair(600.0, y)) }
            (vec![t.clone(), mirror(&t)], s, (0.0, 2410.0), true, 0.0)
        }
        // Metatron's Cube: down the outer cube, along its edges, and up and over the inner one
        5 => {
            let (q, r) = (1080.0, 560.0);
            let t = vec![(0.0, -1250.0), at(q, -90.0), at(q, -150.0), at(q, 150.0), at(r, 150.0), at(r, -150.0), at(r, -90.0), (0.0, -125.0)];
            let c = [(0.0, -820.0), at(820.0, -30.0), at(820.0, 30.0)];
            let mut s = vec![];
            for k in [1, 3, 5, 2, 4] { let d = k as f64 / 3.0; let (a, b, f) = if d <= 1.0 { (c[0], c[1], d) } else { (c[1], c[2], d - 1.0) }; s.extend(pair(a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)) }
            for (x, y) in [(300.0, 0.0), (250.0, 330.0), (506.0, 523.0), (723.0, 648.0)] { s.extend(pair(x, y)) }
            (vec![t.clone(), mirror(&t)], s, o, false, q / 0.83)
        }
        // Enneagram: a nine-pointed star inside a nine-pointed star
        7 => {
            let mut t = vec![(0.0, -1250.0)];
            for k in 0..9 { let a = -90.0 + 40.0 * k as f64; t.extend([at(1080.0, a), at(880.0, a + 20.0)]) }
            for k in 0..9 { let a = 250.0 + 40.0 * k as f64; t.extend([at(560.0, a), at(430.0, a + 20.0)]) }
            t.push(at(125.0, 230.0));
            let mut s: Vec<P> = (0..9).map(|k| at(775.0, -90.0 + 40.0 * k as f64)).collect();
            s.extend([1, 4, 7, 2, 5, 8, 0, 3, 6].map(|k| at(1080.0, -70.0 + 40.0 * k as f64)));
            (vec![t], s, o, false, 1080.0 / 0.94)
        }
        // The 64-tetrahedron lattice: three staves, each turning only where the lattice does
        8 => {
            let t = [(0.0, -1230.0), (0.0, -1080.0), (433.0, -830.0), (433.0, -450.0), (0.0, -700.0), (-330.0, -510.0), (-330.0, -190.0), at(125.0, 210.0)];
            let mut s = vec![];
            for p in [(216.0, -765.0), (200.0, -350.0), (-120.0, -350.0), (-190.0, -890.0), (573.0, -293.0), (640.0, -590.0)] { for k in 0..3 { s.push(turn(p, 120.0 * k as f64)) } }
            ((0..3).map(|k| t.iter().map(|p| turn(*p, 120.0 * k as f64)).collect()).collect(), s, o, false, 1080.0)
        }
        // Tree of Life: three pillars from crown to kingdom, the outer two changing sides at the heart
        9 => {
            let t = vec![(0.0, -1400.0), (0.0, -1230.0), (-480.0, -950.0), (-480.0, -250.0), (480.0, 310.0), (480.0, 970.0), (0.0, 1250.0), (0.0, 1405.0)];
            let mut s = vec![];
            for y in [-890.0, 910.0, -310.0, 370.0] { s.extend(pair(240.0, y)) }
            for (x, y) in [(660.0, -600.0), (660.0, 640.0), (240.0, -600.0), (240.0, 640.0), (400.0, 30.0)] { s.extend(pair(x, y)) }
            (vec![t.clone(), vec![(0.0, -1400.0), (0.0, 1405.0)], mirror(&t)], s, (0.0, 1530.0), true, 0.0)
        }
        // Vesica Piscis: all the way round one circle or the other, then down into the eye between them
        _ => {
            let (q, c) = (560.0, 330.0);
            let a = (c / q as f64).acos() * 180.0 / PI;
            let mut t = vec![(0.0, -1050.0)];
            t.extend(arc((-c, 0.0), q, -a, -a - 360.0));
            t.push((0.0, -125.0));
            let mut s = vec![];
            for (r, b) in [(370.0, 22.0), (370.0, 66.0)] { let p = at(r, b); s.extend(pair(c + p.0, p.1)); s.extend(pair(c + p.0, -p.1)) }
            for (x, y) in [(200.0, -770.0), (240.0, 740.0)] { s.extend(pair(x, y)) }
            { let p = at(742.0, 22.0); s.extend(pair(c + p.0, p.1)); s.extend(pair(c + p.0, -p.1)) }
            s.extend(pair(200.0, -1035.0));
            (vec![t.clone(), mirror(&t)], s, o, false, q / 0.667)
        }
    }
}
/// Further ways in. Each joins the staff part way along, between the circles.
fn gates(i: usize, main: &[Vec<P>]) -> Vec<Vec<P>> {
    let join = |from: P, t: &[P], at: P| { let n = t.iter().enumerate().min_by(|a, b| { let d = |p: &P| (p.0 - at.0).hypot(p.1 - at.1); d(a.1).total_cmp(&d(b.1)) }).unwrap().0; let mut v = vec![from]; v.extend(&t[n..]); v };
    let both = |t: Vec<P>| { let m = mirror(&t); vec![t, m] };
    match i {
        0 => vec![mirror(&main[0])],
        1 => vec![join((925.0, 1230.0), &main[0], (925.0, 0.0))],
        2 => {
            // in from the sides at the third ring, then on down the chain
            let mut t = vec![(-1230.0, 250.0)];
            t.extend(arc((-420.0, 250.0), 250.0, 180.0, 90.0));
            t.extend(arc((-420.0, 750.0), 250.0, -90.0, 90.0));
            t.push((-100.0, 1255.0));
            both(t)
        }
        3 => vec![join((-1030.0, 1230.0), &main[0], (-1030.0, 0.0))],
        4 => both(vec![(-1230.0, 1120.0), (-760.0, 1120.0), (760.0, 1680.0), (-380.0, 2100.0), (-95.0, 2330.0)]),
        5 => { let mut t = vec![(-935.3, 1250.0), at(1080.0, 150.0)]; t.extend(&main[0][4..]); both(t) }
        7 => vec![join(at(1400.0, 110.0), &main[0], at(1080.0, 110.0))],
        8 => (0..3).map(|k| { let mut t = vec![turn((433.0, -1230.0), 120.0 * k as f64)]; t.extend(&main[k][2..]); t }).collect(),
        9 => both(vec![(1000.0, 10.0), (480.0, 310.0), (480.0, 970.0), (0.0, 1250.0), (0.0, 1405.0)]),
        _ => { let mut t = vec![(-1350.0, 0.0)]; t.extend(arc((-330.0, 0.0), 560.0, -180.0, -360.0 - (330.0f64 / 560.0).acos() * 180.0 / PI)); t.push((0.0, -125.0)); both(t) }
    }
}
/// Some maps let the shapes see more of the staff than others; this evens out how tough the notes are on each
const EASE: [[f64; COUNT]; 3] = [[0.91, 0.98, 1.14, 0.93, 0.91, 0.95, 1.06, 0.91, 1.21, 1.0], [0.52, 0.62, 0.87, 0.59, 0.63, 0.75, 0.68, 0.57, 0.84, 0.7], [0.51, 0.63, 0.8, 0.63, 0.61, 0.72, 0.61, 0.53, 0.85, 0.61]];
