//! Talent branches. Three to a shape, three ranks to a branch; the numbers live in `sim`, the words here.
use crate::sim::Shape;

pub struct Branch { pub name: &'static str, pub ranks: [&'static str; 3] }
const fn b(name: &'static str, one: &'static str, two: &'static str, three: &'static str) -> Branch { Branch { name, ranks: [one, two, three] } }

/// One point for every five levels
pub const LEVELS_PER_POINT: u32 = 5;

pub fn branches(s: Shape) -> &'static [Branch; 3] {
    const T: [[Branch; 3]; 9] = [
        [
            b("Ascension", "Blast is 20% wider", "Blast is 40% wider", "Blast is 60% wider and bursts again half a beat later"),
            b("Counter-spin", "The second tetrahedron strikes another note at 40%", "The second strike lands at 70%", "Both tetrahedra strike at full force"),
            b("Grounding", "Hits slow for a moment", "Slows for longer", "Slowed notes also take 40% more from this shape"),
        ],
        [
            b("Fibonacci", "Each hit on the same note adds 8%, up to 8 times", "Each hit adds 14%", "Each hit adds 22%"),
            b("Phyllotaxis", "Scatters a seed at 1 more note for 40%", "Scatters 2 seeds", "Scatters 3 seeds"),
            b("Golden ratio", "Every 8th shot does 2.6 times the damage", "Every 5th shot", "Every 3rd shot"),
        ],
        [
            b("Second sight", "Sees and reaches 15% farther", "30% farther", "45% farther, and the beam fires both ways"),
            b("Mandorla", "Beam is 50% wider", "Twice as wide", "Two and a half times as wide, for 25% more damage"),
            b("Overlap", "Each note the beam passes through adds 30% to the next", "Adds 60%", "Adds 100%"),
        ],
        [
            b("Bindu", "The last leap does 1.6 times the damage", "The last leap does 2.4 times", "The last leap does 3.5 times"),
            b("Forty-three triangles", "2 more leaps, and they may double back", "4 more leaps", "6 more leaps"),
            b("Nine gates", "Leaps 25% farther and no longer fades", "Each leap gains 12%", "Each leap gains 25%"),
        ],
        [
            b("Full bloom", "Blooms 12% wider", "24% wider", "36% wider, for 25% more damage"),
            b("Deep petals", "Slows for longer", "Slows for longer still", "Notes crawl at a quarter speed"),
            b("Perennial", "Blooms again on the third beat at 35%", "The second bloom is at 60%", "Both blooms are full"),
        ],
        [
            b("Overclock", "Hears the song as louder, so it fires faster", "Louder still", "Always fires at full speed"),
            b("Thirteen", "Every 13th shot hits everything in range", "That shot does twice the damage", "That shot does 3.5 times the damage"),
            b("Conductor", "Each hit adds a little to the chorus", "Adds more", "Adds more still, for 20% more damage"),
        ],
        [
            b("Undertow", "Drags notes 50% farther back", "Twice as far", "Nearly three times as far"),
            b("Event horizon", "Holds notes still for a moment", "Holds them longer", "Holds them for over a second"),
            b("Reversal", "Does up to 80% more to notes that have come far", "Up to 160% more", "Up to 280% more"),
        ],
        [
            b("Quintessence", "Ends any note left under 10% health, bosses aside", "Under 18%", "Under 28%"),
            b("Shatter", "30% of the blow breaks over notes nearby", "50% breaks over them", "80% breaks over them"),
            b("Twelve faces", "40% more to Flats and Cacophony", "90% more", "160% more"),
        ],
        [
            b("Kingdom", "Lends 10% more", "Lends 20% more", "Lends 35% more"),
            b("Crown", "Reaches 20% farther", "Reaches 40% farther", "Reaches every shape on the stage"),
            b("Fruit", "Shapes it joins earn 15% more starlight", "30% more", "50% more"),
        ],
    ];
    &T[s as usize]
}
/// The Ophanim's own branches, bought with starlight
pub const GYRO: [Branch; 3] = [
    b("Perfect pitch", "Sends a perfect note up the staff for every 25% of chorus filled", "For every 16% filled", "For every 10% filled"),
    b("Resonance", "Perfect notes are 1.8 times as strong", "3.2 times as strong", "5.8 times as strong"),
    b("Harmony", "Perfect notes slow whatever they meet", "They travel in pairs", "A chorus opens with five more"),
];
/// What the same branches do for an army of the player's own notes
pub const ARMY: [Branch; 3] = [
    b("Perfect pitch", "Your bars set out 1.25 times as often as the chorus fills", "1.6 times as often", "2.2 times as often"),
    b("Resonance", "Your notes are 1.4 times as strong", "Twice as strong", "2.8 times as strong"),
    b("Harmony", "Your notes slow whatever they meet", "The strongest note of each bar comes back after the last", "A chorus plays every bar twice"),
];
pub fn gyro_cost(bought: u32) -> f64 { (120.0 * 2.6f64.powi(bought as i32)).ceil() }
