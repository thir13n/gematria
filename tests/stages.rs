//! Plays every bundled song from start to finish, with no browser, and checks the analyser on a known beat.
use gematria::{analysis::*, maps, sim::*};
use std::{collections::HashMap, rc::Rc};

const SONGS: [&str; 9] = ["dreaming", "sunflower", "decisive", "frozen", "cyber", "techno", "space", "gear", "scope"];
fn maps() -> HashMap<String, BeatMap> { serde_json::from_str(include_str!("../assets/maps.json")).unwrap() }
/// Each song's own map, as `app.rs` pairs them
fn map_of(id: &str, wide: bool) -> Rc<Layout> { maps::build([0, 1, 2, 3, 4, 5, 9, 7, 8][SONGS.iter().position(|s| *s == id).unwrap()], wide, 0) }
fn crew(lvl: u32) -> Crew { let mut c: Crew = [None; SLOTS]; for i in 0..SLOTS { c[i] = Some(Tower::new(Shape::ALL[i % 9], lvl + (i % 9) as u32)) } c }
fn play(map: &BeatMap, lay: Rc<Layout>, crew: &Crew, step: f64) -> Run {
    let mut r = Run::new(RunConfig { map: Rc::new(map.clone()), layout: lay, rank: 3, base: 4.0, pay: 2.0, mult: 1.2, heart: 3, gyro: [0; 3], collect: false });
    let mut t = 0.0;
    while t < map.dur { r.advance(crew, t); r.events.clear(); t += step }
    r
}

#[test]
fn every_stage_has_waves_a_boss_and_ends_before_the_song() {
    for id in SONGS {
        let m = &maps()[id];
        let p = plan(m, 0, false);
        assert!(p.waves.len() >= 4, "{id}");
        assert!(p.waves.iter().any(|w| w.boss), "{id} has no boss");
        assert!(p.spawns.iter().all(|s| m.beats[s.0 as usize] / 1000.0 < m.dur - 8.0), "{id} spawns too late");
    }
}
#[test]
fn a_trained_set_clears_and_an_empty_one_falls() {
    for id in SONGS {
        for lay in [map_of(id, false), map_of(id, true)] {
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
    let (a, b) = (play(m, map_of("dreaming", false), &crew(8), 0.5), play(m, map_of("dreaming", false), &crew(8), 0.5));
    assert_eq!((a.kills, a.earned, a.best), (b.kills, b.earned, b.best));
    assert!(a.kills > 150);
}
#[test]
fn every_map_has_room_for_its_circles() {
    for step in 0..=maps::TOP { for i in 0..maps::COUNT { for wide in [false, true] {
        let lay = maps::build(i, wide, step);
        let (near, eye, gap) = if step == 0 { (127.0, 244.0, 185.0) } else { (155.0, 262.0, 238.0) };
        assert_eq!(lay.slots.len(), maps::circles(i, step));
        assert_eq!(lay.slots.len() + lay.shut.len(), if step == 0 { 9 } else { 18 });
        for (n, s) in lay.slots.iter().enumerate() {
            let to_staff = lay.tracks.iter().flatten().map(|p| (p.x - s.0).hypot(p.y - s.1)).fold(f64::MAX, f64::min);
            assert!(to_staff > near, "step {step} map {i} wide {wide}: circle {n} is {to_staff:.0} from the staff");
            assert!(to_staff < 275.0, "map {i} wide {wide}: circle {n} cannot reach the staff, {to_staff:.0} away");
            assert!((lay.heart.0 - s.0).hypot(lay.heart.1 - s.1) > eye, "map {i}: circle {n} crowds the Ophanim");
            for (m, o) in lay.slots.iter().enumerate().skip(n + 1) { assert!((o.0 - s.0).hypot(o.1 - s.1) > gap, "map {i}: circles {n} and {m} touch") }
        }
        // figures with two matching halves keep them matching at every step
        if step > 0 && matches!(i, 2 | 4 | 5 | 6 | 9) { for s in &lay.slots {
            let twin = if wide && matches!(i, 2 | 4 | 9) { (s.0, 2.0 * lay.heart.1 - s.1) } else { (2.0 * lay.heart.0 - s.0, s.1) };
            assert!(lay.slots.iter().any(|o| (o.0 - twin.0).hypot(o.1 - twin.1) < 2.0), "step {step} map {i}: a circle has lost its twin");
        } }
        for t in &lay.tracks { let e = t.last().unwrap(); assert!((lay.heart.0 - e.x).hypot(lay.heart.1 - e.y) < 135.0, "map {i}: a track misses the Ophanim") }
    } } }
}
#[test]
#[ignore = "prints how much staff the shapes can see on each map: cargo test ease -- --ignored --nocapture"]
fn ease() { for step in 0..=maps::TOP {
    let m = &maps()["dreaming"];
    let c: Crew = std::array::from_fn(|i| Some(Tower::new(Shape::ALL[i % 9], 10)));
    let d: Vec<f64> = (0..maps::COUNT).map(|i| [false, true].iter().map(|w| {
        // try the shapes in every rotation, so no map is judged on one arrangement; divide out the current setting
        let lay = maps::build(i, *w, step);
        (0..9).map(|k| { let mut c = c; c.rotate_left(k); let mut r = Run::new(RunConfig { map: Rc::new(m.clone()), layout: lay.clone(), rank: 1, base: 5000.0 / lay.ease, pay: 1.0, mult: 1.0, heart: 1, gyro: [0; 3], collect: false }); r.max_hp = 1e9; r.hp = 1e9; let mut t = 0.0; while t < m.dur { r.advance(&c, t); r.events.clear(); t += 0.5 } r.dealt.iter().sum::<f64>() }).sum::<f64>()
    }).sum::<f64>()).collect();
    let mean = d.iter().sum::<f64>() / d.len() as f64;
    println!("{:?}", d.iter().map(|v| (v / mean * 100.0).round() / 100.0).collect::<Vec<_>>());
} }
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
    let lay = map_of("dreaming", false);
    let mut c: Crew = [None; SLOTS];
    c[0] = Some(Tower::new(Shape::Spiral, 5));
    assert_eq!(blessing(&c, &lay, 0), 0.0);
    let by = (1..lay.slots.len()).min_by(|a, b| { let d = |i: usize| (lay.slots[i].0 - lay.slots[0].0).hypot(lay.slots[i].1 - lay.slots[0].1); d(*a).total_cmp(&d(*b)) }).unwrap();
    c[by] = Some(Tower::new(Shape::Tree, 6));
    assert!((blessing(&c, &lay, 0) - 0.30).abs() < 1e-9);
    assert_eq!(blessing(&c, &lay, by), 0.0, "a tree does not strengthen itself");
}
#[test]
fn fast_forward_multiplies_the_waves_and_keeps_the_song() {
    for id in SONGS {
        let m = &maps()[id];
        let go = |speed: u32, crew: &Crew, jump: bool| {
            let mut r = Run::new(RunConfig { map: Rc::new(m.clone()), layout: map_of(id, false), rank: 1, base: 1.0, pay: 1.0, mult: 1.0, heart: 1, gyro: [0; 3], collect: false });
            let mut t = 0.0;
            while t < m.dur { if jump { r.pace([1, 2, 4, 8][(t / 7.0) as usize % 4]) } else { r.pace(speed) } r.advance(crew, t); r.events.clear(); t += 1.0 / 60.0 }
            r
        };
        let n = plan(m, 0, false).spawns.len() as u32;
        for k in [1, 2, 4, 8] {
            let r = go(k, &[None; SLOTS], false);
            assert_eq!(r.next_id, n * k, "{id} at {k}x");
            assert!((r.t - m.dur).abs() < 0.1 && (r.clock / r.t - k as f64).abs() < 1e-6, "{id} at {k}x");
        }
        let (slow, fast, mixed) = (go(1, &crew(20), false), go(8, &crew(20), false), go(1, &crew(20), true));
        println!("{id}: earned x{:.2} at 8x, shots {:?}, hp {} / {} / {}", fast.earned / slow.earned, mixed.kills, slow.hp, fast.hp, mixed.hp);
        assert!((fast.earned / slow.earned / 8.0 - 1.0).abs() < 0.1, "{id}");
        assert!(!fast.broken && !mixed.broken, "{id}");
    }
}
#[test]
#[ignore = "prints how each shape does alone, averaged over every circle: cargo test solo -- --ignored --nocapture"]
fn solo() {
    let mut best = 0.0f64;
    let rows: Vec<(Shape, f64)> = Shape::ALL.iter().map(|&s| {
        let mut d = 0.0;
        for id in SONGS { for lay in [map_of(id, false), map_of(id, true)] { for i in 0..SLOTS {
            let mut c: Crew = [None; SLOTS];
            c[i] = Some(Tower::new(s, 10));
            let m = &maps()[id];
            let mut r = Run::new(RunConfig { map: Rc::new(m.clone()), layout: lay.clone(), rank: 1, base: 8.0, pay: 1.0, mult: 1.0, heart: 9999, gyro: [0; 3], collect: false });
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
        let mut r = Run::new(RunConfig { map: Rc::new(m.clone()), layout: map_of("dreaming", false), rank: 1, base: 8.0, pay: 1.0, mult: 1.0, heart: 1, gyro, collect: false });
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
fn perfect_notes_only_come_from_a_tuned_Ophanim() {
    let m = &maps()["dreaming"];
    let go = |gyro: [u8; 3]| { let mut r = Run::new(RunConfig { map: Rc::new(m.clone()), layout: map_of("dreaming", false), rank: 1, base: 2.0, pay: 1.0, mult: 1.0, heart: 1, gyro, collect: false }); let mut seen = 0; let mut t = 0.0; while t < m.dur { r.advance(&crew(3), t); seen += r.events.iter().filter(|e| matches!(e, GameEvent::Perfect)).count(); r.events.clear(); t += 0.1 } (seen, r.by_gyro) };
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
#[test]
fn every_fifth_rank_is_a_step_up() {
    for id in SONGS {
        let m = &maps()[id];
        let mut last = (0.0, 0);
        for step in 0..9 {
            let p = plan(m, step, false);
            let (cost, bosses) = (p.spawns.iter().map(|s| s.1.spec().cost).sum::<f64>(), p.waves.iter().filter(|w| w.boss).count());
            assert!(cost > last.0 && bosses >= last.1, "{id} step {step}: {cost} after {}", last.0);
            last = (cost, bosses);
        }
    }
    assert_eq!([1, 5, 6, 10, 11, 21, 26].map(maps::step), [0, 0, 1, 1, 2, 4, 5]);
    assert!(maps::growth(5).is_none() && maps::growth(6).is_some() && maps::growth(7).is_none() && maps::growth(41).is_some());
}
#[test]
fn each_map_ends_on_a_trial_and_rebirth_pays_for_the_next() {
    assert_eq!([4, 5, 6, 10].map(is_trial), [false, true, false, true]);
    for map in 0..8 {
        let r = map * maps::STEP;
        // the trial is a far bigger jump than any other rank
        assert!(grit(r + 5) / grit(r + 4) > 5.0 * grit(r + 4) / grit(r + 3));
        // and Rebirth multiplies damage by the same amount every time
        assert!((fan_mult(fans_at(map + 1)) / fan_mult(fans_at(map)) - REBORN).abs() < 1e-6 * REBORN);
        assert!(legacy(map + 1, 1.0, fan_mult(fans_at(map + 1))) > legacy(map, 1.0, fan_mult(fans_at(map))));
    }
    for id in SONGS { let m = &maps()[id]; let boss = |t: bool| plan(m, 0, t).waves.iter().filter(|w| w.boss).count(); assert!(boss(true) > boss(false), "{id}") }
}
#[test]
fn a_song_and_a_seed_grow_one_map_that_keeps_its_shape() {
    use gematria::{organic::*, weekly};
    let songs: HashMap<String, BeatMap> = serde_json::from_str(include_str!("../assets/weekly.json")).unwrap();
    for (id, ..) in weekly::SONGS {
        let m = &songs[id];
        for seed in [3u32, 0xdead_beef] {
            let same = (grow(m, seed, 2, Bonus::None), grow(m, seed, 2, Bonus::None));
            assert_eq!(same.0.slots, same.1.slots, "{id}: the same seed must grow the same map");
            assert_ne!(same.0.slots, grow(m, seed ^ 99, 2, Bonus::None).slots, "{id}: another seed must not");
            let mut last = 0;
            for gen in 0..=FULL { for bonus in [Bonus::None, Bonus::Gate, Bonus::Gifts] {
                let l = grow(m, seed, gen, bonus);
                let st = stage(gen, bonus);
                assert_eq!((l.slots.len(), l.tracks.len()), (st.circles, 1 + st.gates), "{id} growth {gen}");
                if bonus == Bonus::None { assert!(l.slots.len() >= last); last = l.slots.len() }
                let all: Vec<_> = l.slots.iter().chain(&l.shut).collect();
                for (n, s) in all.iter().enumerate() {
                    let d = l.tracks.iter().flatten().map(|p| (p.x - s.0).hypot(p.y - s.1)).fold(f64::MAX, f64::min);
                    assert!(d > 140.0 && d < 240.0, "{id} seed {seed} growth {gen}: circle {n} is {d:.0} from the staff");
                    for o in &all[n + 1..] { assert!((o.0 - s.0).hypot(o.1 - s.1) > 238.0, "{id} growth {gen}: circles touch") }
                }
                for t in &l.tracks { let e = t.last().unwrap(); assert!((l.heart.0 - e.x).hypot(l.heart.1 - e.y) < 140.0, "{id}: a track misses the Ophanim") }
            } }
            // the innermost ring of a young map is still there when it is old
            let inner = |g: u32| { let l = grow(m, seed, g, Bonus::None); let t = &l.tracks[0]; t.iter().map(|p| (p.x - l.heart.0, p.y - l.heart.1)).collect::<Vec<_>>() };
            let (young, old) = (inner(0), inner(FULL));
            for p in &young[500..] { let d = old.iter().map(|q| (q.0 - p.0).hypot(q.1 - p.1)).fold(f64::MAX, f64::min); assert!(d < 90.0, "{id}: the heart of the map moved by {d:.0}") }
        }
    }
    // Monday 14 December 2026, and the Sunday before
    assert_eq!(weekly::week_of(1_797_206_400_000.0), weekly::week_of(1_797_206_399_999.0) + 1);
}
#[test]
fn the_leaderboard_server_agrees_with_the_game() {
    use gematria::weekly;
    let ts = include_str!("../worker/index.ts");
    let songs: HashMap<String, BeatMap> = serde_json::from_str(include_str!("../assets/weekly.json")).unwrap();
    let list = ts.split("const SONGS = ").nth(1).unwrap().split(';').next().unwrap();
    let list: Vec<(u32, f64)> = serde_json::from_str(list).unwrap();
    assert_eq!(list.len(), weekly::SONGS.len());
    for ((id, ..), (secs, most)) in weekly::SONGS.iter().zip(list) {
        let m = &songs[*id];
        assert_eq!(secs, m.dur.floor() as u32, "{id}: length");
        // every note resolved at the very end, a perfect tap on every beat, and full balance
        let notes: f64 = plan(m, 0, false).spawns.iter().map(|s| (s.1.spec().cost + if s.1 == FoeKind::Discord { 2.0 } else { 0.0 }) * 10.0 * 1.12f64.powf(10.0)).sum();
        let top = notes + 8.0 * m.e.len() as f64 + weekly::balance_bonus(0, 1.0);
        assert!(most >= top && most < top * 1.12, "{id}: the server allows {most}, the game could reach {top:.0}");
    }
}

#[test]
fn saves_settle_without_losing_anything() {
    use gematria::sync::{settle, Here, There, Verdict::*};
    let h = |same, blank, rev, n| Here { same, blank, rev, n };
    let t = |rev, mine, heard| There { rev, mine, heard };
    // a brand new account takes whatever the guest had
    assert_eq!(settle(&h(false, false, 0, 40), &t(0, false, 0)), Send);
    // signing in on a fresh device, and on one with progress of its own
    assert_eq!(settle(&h(false, true, 0, 1), &t(9, false, 0)), Take);
    assert_eq!(settle(&h(false, false, 0, 40), &t(9, false, 0)), Ask);
    // this device belonged to someone else: their save must not pass as this account's
    assert_eq!(settle(&h(false, false, 9, 40), &t(9, true, 40)), Ask);
    // only this device has saved, even if the last answer never came back
    assert_eq!(settle(&h(true, false, 9, 50), &t(9, true, 48)), Send);
    assert_eq!(settle(&h(true, false, 9, 50), &t(11, true, 50)), Send);
    // another device went on from everything this one had sent
    assert_eq!(settle(&h(true, false, 9, 50), &t(12, false, 50)), Take);
    // both went on
    assert_eq!(settle(&h(true, false, 9, 53), &t(12, false, 50)), Ask);
}

#[test]
fn the_server_asks_for_the_same_terms_as_the_game() {
    let date = |s: &str, key: &str| s.split(key).nth(1).unwrap().split('"').nth(1).unwrap().to_string();
    assert_eq!(date(include_str!("../src/gate.rs"), "const VERSION"), date(include_str!("../worker/index.ts"), "const AGREED"));
}
