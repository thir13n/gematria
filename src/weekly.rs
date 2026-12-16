//! The weekly challenge: one song for everyone, the same fresh start, and a map that grows from each player's own seed.
use crate::organic::{hash, Bonus};
use serde::{Deserialize, Serialize};

/// Whole weeks since Monday 5 January 1970, changing over at midnight UTC on Mondays
pub fn week_of(ms: f64) -> u32 { ((ms / 86_400_000.0 - 4.0) / 7.0).max(0.0) as u32 }
/// Time left in the week, in milliseconds
pub fn left(ms: f64) -> f64 { (week_of(ms) + 1) as f64 * 604_800_000.0 + 4.0 * 86_400_000.0 - ms }

/// id, tone, title, artist, and what to call its palette
pub const SONGS: [(&str, u32, &str, &str, usize); 8] = [
    ("lastboss", 639, "Last Boss", "Komiku", 3),
    ("retro", 396, "Retro Synths", "HoliznaCC0", 0),
    ("glisten", 639, "This is the time to glisten", "Komiku", 6),
    ("expressway", 396, "Run on the expressway", "Komiku", 7),
    ("spacestar", 528, "Supersonic Spacestar", "Demoiselle Döner", 2),
    ("battle", 639, "Battle Theme", "Komiku", 5),
    ("roadhome", 396, "The road we used to travel", "Komiku", 1),
    ("cobblestone", 396, "Cobblestone", "Komiku", 4),
];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Twist { Gate, Gifts, Rich, Chorus, Plain }
impl Twist {
    pub fn name(self) -> &'static str { match self { Twist::Gate => "Open gate", Twist::Gifts => "Generous ground", Twist::Rich => "Rich start", Twist::Chorus => "Chorus line", Twist::Plain => "Pure tone" } }
    pub fn what(self) -> &'static str { match self { Twist::Gate => "One more gate than usual, from the very first map.", Twist::Gifts => "Twice as many circles carry gifts.", Twist::Rich => "Four times the starlight to begin with, against tougher notes.", Twist::Chorus => "The chorus fills almost twice as fast.", Twist::Plain => "No twist this week. Just you and the song." } }
    pub fn bonus(self) -> Bonus { match self { Twist::Gate => Bonus::Gate, Twist::Gifts => Bonus::Gifts, _ => Bonus::None } }
}
/// This week's song and twist. Eight songs against five twists, so a pairing takes forty weeks to come round.
pub fn song(week: u32) -> usize { week as usize % SONGS.len() }
pub fn twist(week: u32) -> Twist { [Twist::Plain, Twist::Gifts, Twist::Rich, Twist::Gate, Twist::Chorus][week as usize % 5] }

/// One person's plant for one week: enough to draw it again at any age
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Plant { pub week: u32, pub seed: u32, pub gen: u32, pub best: f64, pub tries: u32, /// the shapes that stood on it at its best, 0 for none, and how grown it was then
    pub crew: Vec<u8>, pub shown: u32, /// played with the player's own collection, as it has been since leagues began
    pub own: bool }
/// A short name for a seed, to show beside the map
pub fn tag(seed: u32) -> String { let h = format!("{:06X}", (seed ^ seed >> 13) & 0xff_ffff); format!("{}-{}", &h[..3], &h[3..]) }
/// The seed someone starts a week with: theirs alone, but the same each time they open the game
pub fn seed_for(player: u32, week: u32) -> u32 { hash(&format!("{player}:{week}")) }

/// How fast the notes toughen: this much more with every tenth of the song
pub fn climb(gen: u32) -> f64 { 1.65 + 0.05 * gen as f64 }
/// The five leagues, named for how loudly music is played: name, marking, and how tough their notes are
pub const LEAGUES: [(&str, &str, f64); 5] = [("Pianissimo", "pp", 0.4), ("Piano", "p", 0.8), ("Mezzo", "mf", 1.6), ("Forte", "f", 3.0), ("Fortissimo", "ff", 6.0)];
/// Overtones by place: 1st, 2nd, 3rd, to 10th, to 25th, and everyone else who played
pub const PRIZES: [(&str, [u32; 5]); 6] = [("1st", [500, 625, 750, 1000, 1500]), ("2nd", [350, 440, 525, 700, 1050]), ("3rd", [250, 310, 375, 500, 750]), ("4th to 10th", [150, 190, 225, 300, 450]), ("11th to 25th", [100, 125, 150, 200, 300]), ("26th on", [50, 60, 75, 100, 150])];
/// How many at the top of a group this size move up, and how many at the bottom move down
pub fn moving(of: u32) -> (u32, u32) { if of < 20 { (1, 0) } else { (of / 10, of / 10) } }
/// Toughness, pay and starting starlight for a generation
pub fn rules(gen: u32, t: Twist) -> (f64, f64, f64) {
    let g = gen as i32;
    let rich = t == Twist::Rich;
    (1.3 * 1.5f64.powi(g) * if rich { 1.25 } else { 1.0 }, 0.9 * 1.4f64.powi(g), (150.0 * 2.5f64.powi(g) * if rich { 4.0 } else { 1.0 }).round())
}
/// Points for what is left of the Ophanim's balance when the song ends
pub fn balance_bonus(gen: u32, share: f64) -> f64 { (share * 1500.0 * (1.0 + 0.5 * gen as f64)).round() }
/// Later maps are worth more
pub fn worth(gen: u32) -> f64 { 1.0 + 0.5 * gen as f64 }
