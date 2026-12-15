//! Plays every bundled song from start to finish, with no browser, and checks the analyser on a known beat.
use gematria::{analysis::*, sim::*};
use std::{collections::HashMap, rc::Rc};

const SONGS: [&str; 9] = ["dreaming", "sunflower", "decisive", "frozen", "cyber", "techno", "space", "gear", "scope"];
fn maps() -> HashMap<String, BeatMap> { serde_json::from_str(include_str!("../assets/maps.json")).unwrap() }
fn crew(lvl: u32) -> Crew { let mut c: Crew = [None; SLOTS]; for (i, s) in Shape::ALL.iter().enumerate() { c[i] = Some(Tower::new(*s, lvl + i as u32)) } c }
fn play(map: &BeatMap, lay: Rc<Layout>, crew: &Crew, step: f64) -> Run {
    let mut r = Run::new(RunConfig { map: Rc::new(map.clone()), layout: lay, rank: 3, base: 4.0, pay: 2.0, mult: 1.2, heart: 3, gyro: [0; 3] });
    let mut t = 0.0;
    while t < map.dur { r.advance(crew, t); r.events.clear(); t += step }
    r
}

#[test]
fn every_stage_has_waves_a_boss_and_ends_before_the_song() {
    for id in SONGS {
        let m = &maps()[id];
        let p = plan(m);
        assert!(p.waves.len() >= 4, "{id}");
        assert!(p.waves.iter().any(|w| w.boss), "{id} has no boss");
        assert!(p.spawns.iter().all(|s| m.beats[s.0 as usize] / 1000.0 < m.dur - 8.0), "{id} spawns too late");
    }
}
#[test]
fn a_trained_set_clears_and_an_empty_one_falls() {
    for id in SONGS {
        for lay in [Layout::tall(), Layout::wide()] {
            let m = &maps()[id];
            let won = play(m, lay.clone(), &crew(20), 0.5);
            assert!(!won.broken && won.earned > 0.0, "{id}");
            assert!(play(m, lay, &[None; SLOTS], 0.5).broken, "{id}");
        }
    }
}
#[test]
fn the_same_song_plays_out_the_same_way() {
    let m = &maps()["dreaming"];
    let (a, b) = (play(m, Layout::tall(), &crew(8), 0.5), play(m, Layout::tall(), &crew(8), 0.5));
    assert_eq!((a.kills, a.earned, a.best), (b.kills, b.earned, b.best));
    assert!(a.kills > 150);
}
#[test]
fn circles_sit_midway_between_the_lanes() {
    for lay in [Layout::tall(), Layout::wide()] {
        for (x, y) in lay.slots {
            let near = |up: bool| lay.pts.iter().filter(|p| (p.x - x).abs() < 12.0 && (p.y < y) == up).map(|p| (p.y - y).abs()).fold(f64::MAX, f64::min);
            let (a, b) = (near(true), near(false));
            // below the last row the track bends away into the gyroscope
            if a < 200.0 && b < 200.0 { assert!((a - b).abs() < 3.0, "({x}, {y}) is {a:.1} from one lane and {b:.1} from the other") }
        }
    }
}
#[test]
fn the_analyser_finds_a_120_bpm_pulse_in_a() {
    let sr = RATE as usize;
    let x: Vec<f32> = (0..sr * 40).map(|i| {
        let t = i as f32 / sr as f32;
        let b = t % 0.5;
        (t * 440.0 * std::f32::consts::TAU).sin() * 0.2 + (b * 60.0 * std::f32::consts::TAU).sin() * 0.7 * (-b * 25.0).exp()
    }).collect();
    let m = Analyser::new(x).finish();
    assert!((m.bpm - 120.0).abs() < 1.0, "bpm {}", m.bpm);
    assert_eq!(m.key, 9);
}

#[test]
fn a_tree_strengthens_its_neighbours() {
    let lay = Layout::tall();
    let mut c: Crew = [None; SLOTS];
    c[0] = Some(Tower::new(Shape::Spiral, 5));
    assert_eq!(blessing(&c, &lay, 0), 0.0);
    c[1] = Some(Tower::new(Shape::Tree, 6));
    assert!((blessing(&c, &lay, 0) - 0.30).abs() < 1e-9);
    assert_eq!(blessing(&c, &lay, 1), 0.0, "a tree does not strengthen itself");
}
#[test]
fn fast_forward_changes_nothing_but_the_wait() {
    let m = &maps()["dreaming"];
    let (slow, fast) = (play(m, Layout::tall(), &crew(8), 1.0 / 60.0), play(m, Layout::tall(), &crew(8), 8.0 / 60.0));
    assert!((slow.earned / fast.earned - 1.0).abs() < 0.02, "{} at 1x, {} at 8x", slow.earned, fast.earned);
}
#[test]
#[ignore = "prints how each shape does alone, averaged over every circle: cargo test solo -- --ignored --nocapture"]
fn solo() {
    let mut best = 0.0f64;
    let rows: Vec<(Shape, f64)> = Shape::ALL.iter().map(|&s| {
        let mut d = 0.0;
        for lay in [Layout::tall(), Layout::wide()] { for id in SONGS { for i in 0..SLOTS {
            let mut c: Crew = [None; SLOTS];
            c[i] = Some(Tower::new(s, 10));
            let m = &maps()[id];
            let mut r = Run::new(RunConfig { map: Rc::new(m.clone()), layout: lay.clone(), rank: 1, base: 8.0, pay: 1.0, mult: 1.0, heart: 9999, gyro: [0; 3] });
            r.hp = 1e9;
            let mut t = 0.0;
            while t < m.dur { r.advance(&c, t); r.events.clear(); t += 0.5 }
            d += r.dealt[i];
        } } }
        best = best.max(d);
        (s, d)
    }).collect();
    for (s, d) in rows { println!("{:?} {:.2}", s, d / best) }
}

fn alone(t: Tower, gyro: [u8; 3]) -> f64 {
    let mut d = 0.0;
    for id in ["dreaming", "frozen", "techno"] { for i in [0, 4, 7] {
        let mut c: Crew = [None; SLOTS];
        c[i] = Some(t);
        let m = &maps()[id];
        let mut r = Run::new(RunConfig { map: Rc::new(m.clone()), layout: Layout::tall(), rank: 1, base: 8.0, pay: 1.0, mult: 1.0, heart: 1, gyro });
        r.max_hp = 1e9;
        r.hp = 1e9;
        let mut t = 0.0;
        while t < m.dur { r.advance(&c, t); r.events.clear(); t += 0.5 }
        d += r.dealt[i] + r.by_gyro;
    } }
    d
}
#[test]
#[ignore = "prints what each talent is worth: cargo test branches -- --ignored --nocapture"]
fn branches() {
    for s in Shape::ALL {
        let base = alone(Tower::new(s, 15), [0; 3]);
        let row: Vec<String> = (0..3).map(|b| format!("{:24}{}", gematria::talents::branches(s)[b].name, (1..=3).map(|k| { let mut t = Tower::new(s, 15); t.tal[b] = k; format!(" {:.2}", alone(t, [0; 3]) / base) }).collect::<String>())).collect();
        println!("{:9} {}", format!("{s:?}"), row.join("  "));
    }
    let t = Tower::new(Shape::Spiral, 15);
    let base = alone(t, [0; 3]);
    for g in [[1, 0, 0], [2, 0, 0], [3, 0, 0], [3, 3, 0], [3, 0, 3], [3, 3, 3]] { println!("gyro {g:?} {:.2}", alone(t, g) / base) }
}
#[test]
fn perfect_notes_only_come_from_a_tuned_gyroscope() {
    let m = &maps()["dreaming"];
    let go = |gyro: [u8; 3]| { let mut r = Run::new(RunConfig { map: Rc::new(m.clone()), layout: Layout::tall(), rank: 1, base: 2.0, pay: 1.0, mult: 1.0, heart: 1, gyro }); let mut seen = 0; let mut t = 0.0; while t < m.dur { r.advance(&crew(3), t); seen += r.events.iter().filter(|e| matches!(e, GameEvent::Perfect)).count(); r.events.clear(); t += 0.1 } (seen, r.by_gyro) };
    assert_eq!(go([0, 3, 3]).0, 0);
    let (one, all) = (go([1, 0, 0]), go([3, 3, 3]));
    assert!(one.0 > 3 && one.1 > 0.0, "{one:?}");
    assert!(all.0 > one.0 * 3, "{one:?} {all:?}");
}
#[test]
fn talent_points_come_every_five_levels() {
    let mut t = Tower::new(Shape::Torus, 4);
    assert_eq!(t.unspent(), 0);
    t.lvl = 16;
    t.tal = [1, 1, 0];
    assert_eq!((t.points(), t.unspent()), (3, 1));
    t.lvl = 90;
    assert_eq!(t.points(), 9);
}
