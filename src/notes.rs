//! The army: six kinds of note, raised from grey to gold, and the bars they are written in.
use crate::forms::Luck;

/// kind * GRADES + grade
pub type Note = u8;
pub const GRADES: u8 = 8;
pub const KINDS: u8 = 6;
pub const NOTES: usize = 48;
pub const WHOLE: u8 = 0;
pub const HALF: u8 = 1;
pub const QUARTER: u8 = 2;
pub const EIGHTHS: u8 = 3;
pub const SIXTEENTHS: u8 = 4;
pub const REST: u8 = 5;
/// The one everyone starts with
pub const FIRST: Note = QUARTER * GRADES;
/// grey, green, green +1, blue, blue +1, purple, purple +1, gold
const WORTH: [f64; 8] = [1.0, 3.0, 5.0, 10.0, 16.0, 32.0, 52.0, 104.0];
/// Chance of each kind per draw, out of 100
pub const ODDS: [u32; 6] = [10, 18, 25, 20, 12, 15];
pub struct Kind { pub name: &'static str, pub beats: u8, pub what: &'static str, pub gold: &'static str }
const K: [Kind; 6] = [
    Kind { name: "Whole", beats: 4, what: "A slow, tough wall. It stops on the path and nothing gets past until it falls", gold: "While it stands, nothing can hurt Ophanim" },
    Kind { name: "Half", beats: 2, what: "A guard that knocks back whatever it hits", gold: "The push hits the whole lane" },
    Kind { name: "Quarter", beats: 1, what: "A soldier with one strong, steady blow", gold: "Strikes twice" },
    Kind { name: "Eighths", beats: 1, what: "Two fast runners that reach the front first", gold: "Each runs through the first enemy it meets" },
    Kind { name: "Sixteenths", beats: 1, what: "Four tiny notes whose blows spread through a crowd", gold: "Each one bursts as it falls" },
    Kind { name: "Rest", beats: 1, what: "Silence that passes through enemies and stuns them", gold: "Stuns Cacophony too" },
];
pub const BEATS: u8 = 4;
pub const BARS: usize = 4;
/// Bars open on a map, counting maps from 0
pub fn open(maps: u32) -> usize { (maps as usize + 1).min(BARS) }

pub fn kind(n: Note) -> u8 { n / GRADES }
pub fn grade(n: Note) -> u8 { n % GRADES }
pub fn spec(n: Note) -> &'static Kind { &K[kind(n) as usize % 6] }
pub fn beats(n: Note) -> u8 { spec(n).beats }
pub fn gold(n: Note) -> bool { grade(n) == 7 }
pub fn plus(n: Note) -> bool { matches!(grade(n), 2 | 4 | 6) }
/// 0 grey to 4 gold
pub fn tier(n: Note) -> usize { [0, 1, 1, 2, 2, 3, 3, 4][grade(n) as usize] }
pub fn col(n: Note) -> u32 { crate::forms::TIER_COL[tier(n)] }
pub fn title(n: Note) -> String { if gold(n) { format!("Golden {}", spec(n).name) } else { format!("{} {}{}", crate::forms::TIERS[tier(n)], spec(n).name, if plus(n) { " +1" } else { "" }) } }
pub fn worth(n: Note) -> f64 { WORTH[grade(n) as usize] }
/// Strength per beat beside a golden note. Always a little more than everything that went into it.
pub fn power(n: Note) -> f64 { if gold(n) { 1.0 } else { (worth(n) / 112.0).powf(1.02) } }
pub fn used(bar: &[Note]) -> u8 { bar.iter().map(|n| beats(*n)).sum() }

/// How many of the grade below it takes, and how many more of any kind, of which grade
pub fn recipe(n: Note) -> Option<(u32, Option<(u8, u32)>)> {
    Some(match grade(n) { 0 => return None, 1 => (3, None), 2 => (1, Some((0, 2))), 4 => (1, Some((1, 2))), 6 => (1, Some((3, 2))), _ => (2, None) })
}
/// What would be used up to make this. With `keep`, nothing of another kind is taken from a bar.
pub fn spend(own: &[u32], busy: &[u32], n: Note, keep: bool) -> Option<Vec<(Note, u32)>> { spend_of(KINDS, own, busy, n, keep) }
/// The same, for anything that climbs these grades in this many kinds
pub fn spend_of(kinds: u8, own: &[u32], busy: &[u32], n: u8, keep: bool) -> Option<Vec<(u8, u32)>> {
    let (need, any) = recipe(n)?;
    if own[n as usize - 1] < need { return None }
    let mut left = own.to_vec();
    left[n as usize - 1] -= need;
    let mut out = vec![(n - 1, need)];
    if let Some((g, k)) = any { for _ in 0..k {
        let spare = |p: Note| left[p as usize] as i64 - busy[p as usize] as i64;
        let p = (0..kinds).map(|k| k * GRADES + g).filter(|p| left[*p as usize] > 0 && (!keep || spare(*p) > 0)).max_by_key(|p| (spare(*p) > 0, spare(*p), left[*p as usize]))?;
        left[p as usize] -= 1;
        match out.iter_mut().find(|o| o.0 == p) { Some(o) => o.1 += 1, None => out.push((p, 1)) }
    } }
    Some(out)
}
pub fn can(own: &[u32], busy: &[u32], n: Note) -> bool { spend(own, busy, n, true).is_some() }
pub fn draw(luck: &mut Luck) -> Note { let (k, g) = luck.roll(&ODDS); k * GRADES + [0, 1, 3, 5][g] }
/// When each of a note's parts sets out, in beats from its own start
pub fn parts(n: Note) -> &'static [f64] { match kind(n) { EIGHTHS => &[0.0, 0.5], SIXTEENTHS => &[0.0, 0.25, 0.5, 0.75], _ => &[0.0] } }
/// A step of the scale for a note written at this beat of this bar, so a bar is a little tune
pub fn pitch(bar: usize, beat: f64) -> i32 { [5, 7, 9, 8, 10, 12, 11, 7][(bar * 2 + (beat * 2.0) as usize) % 8] }
