//! What players collect: five simple shapes in six grades, thirteen middle forms, and the nine perfect ones.
//!
//! Simple shapes are drawn. Everything else is made, and gold is only ever made.
use crate::sim::{Rng, Shape};
use serde::{Deserialize, Serialize};

/// A thing that can be owned: simple shapes first, six grades of each, then the middle forms, then the perfect ones
pub type Item = u8;
pub const SIMPLE: [(&str, Shape); 5] = [("Circle", Shape::Circle), ("Line", Shape::Line), ("Triangle", Shape::Triangle), ("Square", Shape::Square), ("Pentagon", Shape::Pentagon)];
pub const GRADES: u8 = 6;
pub const MID: Item = 30;
pub const GOLD: Item = 43;
pub const ITEMS: usize = 52;
/// grey, green, green +1, blue, blue +1, purple
const GRADE_WORTH: [f64; 6] = [1.0, 3.0, 5.0, 10.0, 16.0, 32.0];
pub const TIERS: [&str; 5] = ["Grey", "Green", "Blue", "Purple", "Gold"];
pub const TIER_COL: [u32; 5] = [0xb9b3cc, 0x5df2a0, 0x5fb4ff, 0xc98bff, 0xffd23e];

const fn s(shape: u8, grade: u8) -> Item { shape * GRADES + grade }
const CIRCLE: u8 = 0;
const LINE: u8 = 1;
const TRIANGLE: u8 = 2;
const SQUARE: u8 = 3;
const PENTAGON: u8 = 4;
/// The only thing a new player owns
pub const FIRST: Item = s(CIRCLE, 0);

const LENS: Item = 30;
const STAR: Item = 31;
const LATTICE: Item = 32;
const CUP: Item = 33;
const PILLAR: Item = 34;
const RECTANGLE: Item = 35;
const SEED: Item = 36;
const PYRAMID: Item = 37;
const RING: Item = 38;
const BOWL: Item = 39;
const NINE: Item = 40;
const TEMPLE: Item = 41;
const FRUIT: Item = 42;
struct Form { name: &'static str, shape: Shape, tier: u8, from: &'static [(Item, u32)] }
const FORMS: [Form; 22] = [
    Form { name: "Lens", shape: Shape::Vesica, tier: 2, from: &[(s(CIRCLE, 2), 2)] },
    Form { name: "Star", shape: Shape::Sri, tier: 2, from: &[(s(TRIANGLE, 2), 2)] },
    Form { name: "Lattice", shape: Shape::Metatron, tier: 2, from: &[(s(LINE, 1), 6)] },
    Form { name: "Cup", shape: Shape::Dodeca, tier: 2, from: &[(s(PENTAGON, 3), 1), (s(PENTAGON, 2), 2)] },
    Form { name: "Pillar", shape: Shape::Tree, tier: 2, from: &[(s(CIRCLE, 2), 3), (s(LINE, 1), 2)] },
    Form { name: "Golden Rectangle", shape: Shape::Spiral, tier: 3, from: &[(s(SQUARE, 3), 3)] },
    Form { name: "Seed of Life", shape: Shape::Flower, tier: 3, from: &[(LENS, 3), (s(CIRCLE, 2), 1)] },
    Form { name: "Pyramid", shape: Shape::Merkaba, tier: 3, from: &[(s(TRIANGLE, 3), 4)] },
    Form { name: "Ring", shape: Shape::Torus, tier: 3, from: &[(s(CIRCLE, 3), 4)] },
    Form { name: "Bowl", shape: Shape::Dodeca, tier: 3, from: &[(CUP, 2)] },
    Form { name: "Nine Triangles", shape: Shape::Sri, tier: 3, from: &[(STAR, 4), (s(TRIANGLE, 2), 1)] },
    Form { name: "Temple", shape: Shape::Tree, tier: 3, from: &[(PILLAR, 3)] },
    Form { name: "Fruit of Life", shape: Shape::Metatron, tier: 3, from: &[(SEED, 1), (LENS, 3)] },
    // the perfect ones, in the order of Shape::ALL
    Form { name: "Merkaba", shape: Shape::Merkaba, tier: 4, from: &[(PYRAMID, 2)] },
    Form { name: "Golden Spiral", shape: Shape::Spiral, tier: 4, from: &[(RECTANGLE, 2), (s(SQUARE, 2), 2), (s(CIRCLE, 2), 2)] },
    Form { name: "Vesica Piscis", shape: Shape::Vesica, tier: 4, from: &[(s(CIRCLE, 5), 2), (s(TRIANGLE, 3), 2)] },
    Form { name: "Sri Yantra", shape: Shape::Sri, tier: 4, from: &[(NINE, 1), (s(CIRCLE, 3), 2), (s(SQUARE, 2), 4)] },
    Form { name: "Flower of Life", shape: Shape::Flower, tier: 4, from: &[(SEED, 2), (s(CIRCLE, 1), 5)] },
    Form { name: "Metatron\u{2019}s Cube", shape: Shape::Metatron, tier: 4, from: &[(FRUIT, 1), (LATTICE, 1)] },
    Form { name: "Torus", shape: Shape::Torus, tier: 4, from: &[(RING, 2)] },
    Form { name: "Dodecahedron", shape: Shape::Dodeca, tier: 4, from: &[(BOWL, 2)] },
    Form { name: "Tree of Life", shape: Shape::Tree, tier: 4, from: &[(TEMPLE, 1), (LATTICE, 1), (s(CIRCLE, 1), 1)] },
];

pub fn simple(i: Item) -> bool { i < MID }
pub fn perfect(i: Item) -> bool { i >= GOLD }
pub fn grade(i: Item) -> u8 { i % GRADES }
pub fn gold_of(s: Shape) -> Item { GOLD + s as u8 }
fn form(i: Item) -> &'static Form { &FORMS[(i - MID) as usize] }
pub fn name(i: Item) -> &'static str { if simple(i) { SIMPLE[(i / GRADES) as usize].0 } else { form(i).name } }
pub fn shape(i: Item) -> Shape { if simple(i) { SIMPLE[(i / GRADES) as usize].1 } else { form(i).shape } }
/// 0 grey to 4 gold
pub fn tier(i: Item) -> usize { if simple(i) { [0, 1, 1, 2, 2, 3][grade(i) as usize] } else { form(i).tier as usize } }
pub fn plus(i: Item) -> bool { simple(i) && matches!(grade(i), 2 | 4) }
pub fn col(i: Item) -> u32 { TIER_COL[tier(i)] }
/// Perfect forms keep colours of their own, or a skin's; the rest show how far along they are
pub fn look(i: Item) -> u32 { if !perfect(i) { return col(i) } match worn(i) { 0 => shape(i).spec().col, k => SKINS[k as usize - 1].1[1] } }

// ---- skins: looks only ----
/// Three for every perfect form: a name, and the colours it runs through from corner to corner
pub const SKINS: [(&str, [u32; 3]); 3] = [("Aurora", [0x5df2c8, 0x5fb4ff, 0xb06bff]), ("Ember", [0xffe066, 0xff8a3b, 0xff2f5c]), ("Moonstone", [0xffffff, 0xcfe0ff, 0x7fa8ff])];
/// Overtones for one
pub const SKIN: u32 = 1000;
pub const ALL_SKINS: u8 = 27;
static WORN: [std::sync::atomic::AtomicU8; 9] = [const { std::sync::atomic::AtomicU8::new(0) }; 9];
/// Which skin each perfect form wears from now on: 0 for its own colours
pub fn wear(k: [u8; 9]) { for (w, k) in WORN.iter().zip(k) { w.store(k.min(3), std::sync::atomic::Ordering::Relaxed) } }
pub fn wearing() -> [u8; 9] { std::array::from_fn(|i| WORN[i].load(std::sync::atomic::Ordering::Relaxed)) }
pub fn worn(i: Item) -> u8 { if perfect(i) { wearing()[(i - GOLD) as usize % 9] } else { 0 } }
/// Its name as a player would say it: "Green Circle +1", or just "Pyramid"
pub fn title(i: Item) -> String { if simple(i) { format!("{} {}{}", TIERS[tier(i)], name(i), if plus(i) { " +1" } else { "" }) } else { name(i).into() } }
/// How many grey shapes went into it
pub fn worth(i: Item) -> f64 { if simple(i) { GRADE_WORTH[grade(i) as usize] } else { form(i).from.iter().map(|(p, n)| worth(*p) * *n as f64).sum() } }
/// Strength beside a perfect form. Always a little more than everything that went into it.
pub fn power(i: Item) -> f64 { if perfect(i) { 1.0 } else { (worth(i) / 87.0).powf(1.02) } }

/// What goes into one of these. `any` counts shapes of any kind in the colour below.
pub struct Recipe { pub parts: Vec<(Item, u32)>, pub any: Option<(u8, u32)> }
pub fn recipe(i: Item) -> Option<Recipe> {
    if !simple(i) { return Some(Recipe { parts: form(i).from.to_vec(), any: None }) }
    match grade(i) {
        0 => None,
        1 => Some(Recipe { parts: vec![(i - 1, 3)], any: None }),
        2 => Some(Recipe { parts: vec![(i - 1, 1)], any: Some((0, 2)) }),
        4 => Some(Recipe { parts: vec![(i - 1, 1)], any: Some((1, 2)) }),
        _ => Some(Recipe { parts: vec![(i - 1, 2)], any: None }),
    }
}
/// Every shape that would be used up to make this from what is owned, or None if something is missing.
/// `busy` is how many of each stand on the map: spares go first.
pub fn spend(own: &[u32], busy: &[u32], i: Item) -> Option<Vec<(Item, u32)>> {
    let r = recipe(i)?;
    let mut left = own.to_vec();
    let mut out: Vec<(Item, u32)> = vec![];
    for (p, n) in &r.parts { if left[*p as usize] < *n { return None } left[*p as usize] -= n; out.push((*p, *n)) }
    if let Some((g, n)) = r.any { for _ in 0..n {
        let spare = |p: Item| left[p as usize] as i64 - busy[p as usize] as i64;
        // whatever there is most of, and never one off the map while a spare will do
        let p = (0..5).map(|k| s(k, g)).filter(|p| left[*p as usize] > 0).max_by_key(|p| (spare(*p) > 0, spare(*p), left[*p as usize]))?;
        left[p as usize] -= 1;
        match out.iter_mut().find(|o| o.0 == p) { Some(o) => o.1 += 1, None => out.push((p, 1)) }
    } }
    Some(out)
}
pub fn can(own: &[u32], i: Item) -> bool { spend(own, &[0; ITEMS], i).is_some() }
/// What a shape breaks back down into: everything that went into it, with spares of its own kind for the ones of any kind
pub fn split(i: Item) -> Option<Vec<(Item, u32)>> {
    let r = recipe(i)?;
    let mut out = r.parts;
    if let Some((g, n)) = r.any { out.push((i / GRADES * GRADES + g, n)) }
    Some(out)
}
/// Which better simple shapes to break down first, so that this form can be made. Empty if nothing needs it.
pub fn plan(own: &[u32], busy: &[u32], i: Item) -> Option<Vec<Item>> {
    if spend(own, busy, i).is_some() { return Some(vec![]) }
    if simple(i) { return None }
    let need = recipe(i)?.parts;
    let kept = |p: Item| need.iter().find(|n| n.0 == p).map_or(0, |n| n.1);
    let (mut own, mut out) = (own.to_vec(), vec![]);
    while let Some((p, _)) = need.iter().find(|(p, n)| own[*p as usize] < *n) {
        if !simple(*p) || out.len() > 40 { return None }
        // the nearest one above it that this form does not need as it is, off the map if there is a choice
        let top = p / GRADES * GRADES + GRADES;
        let h = (p + 1..top).filter(|h| own[*h as usize] > kept(*h)).min_by_key(|h| (own[*h as usize] <= busy[*h as usize], *h))?;
        own[h as usize] -= 1;
        for (q, n) in split(h)? { own[q as usize] += n }
        out.push(h);
    }
    Some(out)
}
/// How near a form is, 0 to 1, counting everything owned that could go towards it
pub fn progress(own: &[u32], i: Item) -> f64 {
    fn get(left: &mut [u32], i: Item, n: u32) -> f64 {
        let have = left[i as usize].min(n);
        left[i as usize] -= have;
        let mut w = worth(i) * have as f64;
        let mut n = n;
        // a better one of the same shape counts for as many as it would break down into
        if simple(i) { for h in i + 1..i / GRADES * GRADES + GRADES { while n > have && left[h as usize] > 0 { left[h as usize] -= 1; let k = ((worth(h) / worth(i)) as u32).clamp(1, n - have); w += worth(i) * k as f64; n -= k } } }
        if n > have { if let Some(r) = recipe(i) {
            for (p, k) in &r.parts { w += get(left, *p, k * (n - have)) }
            if let Some((g, k)) = r.any { let mut k = k * (n - have); for j in 0..5 { let p = s(j, g) as usize; let u = left[p].min(k); left[p] -= u; k -= u; w += GRADE_WORTH[g as usize] * u as f64 } }
        } }
        w
    }
    let Some(r) = recipe(i) else { return 0.0 };
    let mut left = own.to_vec();
    (r.parts.iter().map(|(p, n)| get(&mut left, *p, *n)).sum::<f64>() / worth(i)).min(1.0)
}

/// The state of a player's luck. It is saved before a draw is shown, so looking again changes nothing.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Luck { pub dice: u32, pub pulls: u32, /// draws since the last blue or better, and since the last purple
    pub blue: u32, pub purple: u32 }
/// What one draw costs, in Overtones
pub const DRAW: u32 = 10;
/// Starlight for a shape, drawn with the Compass like any other
pub const STARS: f64 = 5000.0;
/// What a shape sells for, for each grey shape that went into it. Always less than one costs, so there is no going round in circles.
pub const SELL: f64 = 1000.0;
/// What a note or a piece of gear sells for, the same way, in Overtones
pub const SELL_OT: u32 = 2;
pub const WELCOME: u32 = 50;
pub const BLUE_BY: u32 = 20;
pub const PURPLE_BY: u32 = 80;
/// Chances per draw, out of 100: grey, green, blue, purple
pub const ODDS: [u32; 4] = [80, 15, 4, 1];
/// And which shape, out of 100
pub const KINDS: [u32; 5] = [40, 18, 18, 12, 12];
impl Luck {
    /// Which kind, and how good: 0 grey to 3 purple
    pub fn roll(&mut self, kinds: &[u32]) -> (u8, usize) {
        self.pulls += 1;
        let mut r = Rng::new(self.dice);
        let (a, b, next) = (r.next() * 100.0, r.next() * 100.0, r.next());
        self.dice = (next * 4294967296.0) as u32 ^ self.pulls.wrapping_mul(0x9e37_79b1);
        self.blue += 1;
        self.purple += 1;
        let pick = |v: f64, of: &[u32]| { let mut t = 0; of.iter().position(|o| { t += o; v < t as f64 }).unwrap_or(0) };
        let mut g = pick(a, &ODDS);
        if self.blue >= BLUE_BY { g = g.max(2) }
        if self.purple >= PURPLE_BY { g = 3 }
        if g >= 2 { self.blue = 0 }
        if g == 3 { self.purple = 0 }
        (pick(b, kinds) as u8, g)
    }
    pub fn draw(&mut self) -> Item {
        // two circles in the welcome, which with the first make a green one
        let was = (self.blue, self.purple);
        let (mut k, mut g) = self.roll(&KINDS);
        if self.pulls == 2 || self.pulls == 4 { (k, g) = (CIRCLE, 0); (self.blue, self.purple) = (was.0 + 1, was.1 + 1) }
        s(k, [0, 1, 3, 5][g])
    }
}
/// Starlight that comes in every second a song plays, whatever happens on the stage
pub fn steady(map: u32, rank: u32) -> f64 { map as f64 * rank as f64 }
