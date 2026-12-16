//! What Ophanim wears: eight musical markings, each doing what it means. The best piece of each is always worn.
use crate::forms::Luck;

/// slot * GRADES + grade, with the same eight grades as notes
pub type Piece = u8;
pub const GRADES: u8 = 8;
pub const SLOTS: usize = 8;
pub const PIECES: usize = 64;
pub const CLEF: usize = 0;
pub const ARPEGGIO: usize = 1;
pub const CRESCENDO: usize = 2;
pub const OSTINATO: usize = 3;
pub const CODA: usize = 4;
pub const DA_CAPO: usize = 5;
pub const DAL_SEGNO: usize = 6;
pub const FERMATA: usize = 7;
pub const NAMES: [&str; SLOTS] = ["Clef", "Arpeggio", "Crescendo", "Ostinato", "Coda", "Da Capo", "Dal Segno", "Fermata"];
pub const MEANS: [&str; SLOTS] = ["Which notes you read", "A chord played one note at a time", "Gradually louder", "A pattern that keeps repeating", "The closing passage", "Back to the beginning", "Go back to the sign", "Hold this note"];
/// grey, green, blue, purple, gold. A +1 piece sits halfway to the next.
const V: [[f64; 5]; SLOTS] = [[0.1, 0.18, 0.3, 0.45, 0.7], [2.0, 3.0, 4.0, 5.0, 7.0], [0.15, 0.25, 0.4, 0.6, 0.9], [0.25, 0.5, 1.0, 1.75, 3.0], [0.3, 0.5, 0.8, 1.2, 2.0], [0.2, 0.35, 0.5, 0.75, 1.0], [1.0, 2.0, 3.0, 5.0, 8.0], [1.0, 1.5, 2.0, 3.0, 4.0]];
/// Chance of each slot per draw, out of 100
pub const ODDS: [u32; SLOTS] = [13, 13, 13, 12, 13, 12, 12, 12];
/// The clefs, by the part of the music they read: bass, mids, treble
pub const CLEFS: [&str; 3] = ["Bass", "Alto", "Treble"];

pub fn slot(p: Piece) -> usize { (p / GRADES) as usize % SLOTS }
pub fn grade(p: Piece) -> u8 { p % GRADES }
pub fn gold(p: Piece) -> bool { grade(p) == 7 }
/// Grades, colours and recipes are the same as for notes
pub fn tier(p: Piece) -> usize { crate::notes::tier(grade(p)) }
pub fn col(p: Piece) -> u32 { crate::notes::col(grade(p)) }
pub fn plus(p: Piece) -> bool { crate::notes::plus(grade(p)) }
pub fn title(p: Piece) -> String { if gold(p) { format!("Golden {}", NAMES[slot(p)]) } else { format!("{} {}{}", crate::forms::TIERS[tier(p)], NAMES[slot(p)], if plus(p) { " +1" } else { "" }) } }
pub fn value(p: Piece) -> f64 {
    let v = V[slot(p)];
    let x = match grade(p) { 2 => (v[1] + v[2]) / 2.0, 4 => (v[2] + v[3]) / 2.0, 6 => (v[3] + v[4]) / 2.0, _ => v[tier(p)] };
    if matches!(slot(p), ARPEGGIO | DAL_SEGNO) { x.floor() } else { x }
}
/// The worn piece in each slot
pub type Worn = [Option<Piece>; SLOTS];
pub fn worn(own: &[u32]) -> Worn { std::array::from_fn(|s| (0..GRADES).rev().map(|g| s as u8 * GRADES + g).find(|p| own.get(*p as usize).is_some_and(|n| *n > 0))) }
pub fn busy(own: &[u32]) -> Vec<u32> { let mut b = vec![0; PIECES]; for p in worn(own).into_iter().flatten() { b[p as usize] = 1 } b }
/// What a piece does, in a few words
pub fn short(p: Piece) -> String {
    let v = value(p);
    let pc = format!("+{:.0}%", v * 100.0);
    match slot(p) { ARPEGGIO => format!("{v} shots"), DAL_SEGNO => format!("{v} a song"), FERMATA => format!("{v} s"), DA_CAPO => format!("{:.0}%", v * 100.0), _ => pc }
}
pub fn what(p: Piece, clef: usize) -> String {
    let (v, g) = (value(p), gold(p));
    let pc = format!("<b>{:.0}%</b>", v * 100.0);
    match slot(p) {
        CLEF => format!("Shapes strong on {} hit {pc} harder.{}", ["bass", "mids", "treble"][clef % 3], if g { " The others gain half as much." } else { "" }),
        ARPEGGIO => format!("Ophanim fires a run of <b>{v} shots</b> at the nearest enemies every 4 beats.{}", if g { " They never miss a beat, even after the tone is lost." } else { "" }),
        CRESCENDO => format!("All damage grows through the song, up to {pc} more by the last note."),
        OSTINATO => format!("{pc} more starlight while you are away.{}", if g { " Time away counts for up to 16 hours." } else { "" }),
        CODA => format!("In the last fifth of the song, the Chorus fills {pc} faster.{}", if g { " Winning also pays for an extra draw." } else { "" }),
        DA_CAPO => format!("Once a song, when Ophanim would fall, it recovers {pc} of its balance and every enemy returns to the start."),
        DAL_SEGNO => format!("The first <b>{v}</b> {} to reach Ophanim each song {} sent back to the halfway point instead.", if v == 1.0 { "enemy" } else { "enemies" }, if v == 1.0 { "is" } else { "are" }),
        _ => format!("Once a wave, when an enemy gets close, everything on the path freezes for <b>{v} second{}</b>{}.", if v == 1.0 { "" } else { "s" }, if g { ", Cacophony included" } else { "" }),
    }
}
pub fn draw(luck: &mut Luck) -> Piece { let (s, g) = luck.roll(&ODDS); s * GRADES + [0, 1, 3, 5][g] }
