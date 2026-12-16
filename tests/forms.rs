//! Collecting, combining and drawing, and a whole campaign played by a patient bot.
use gematria::{analysis::BeatMap, forms::*, maps, save::*, sim::*};
use std::{collections::HashMap, rc::Rc};

fn new() -> Save { let mut s = Save::default(); s.start_over(); s.luck.dice = 7; s }
fn give(s: &mut Save, what: &[(&str, u32)]) { for (t, n) in what { let i = (0..ITEMS as u8).find(|i| title(*i) == *t).unwrap_or_else(|| panic!("no {t}")); s.own[i as usize] += n } }
fn item(t: &str) -> Item { (0..ITEMS as u8).find(|i| title(*i) == t).unwrap() }

#[test]
fn every_perfect_form_costs_about_the_same() {
    for i in GOLD..ITEMS as u8 { let w = worth(i); assert!((79.0..=86.0).contains(&w), "{} is worth {w}", name(i)); assert_eq!(gold_of(shape(i)), i) }
    for i in 0..ITEMS as u8 {
        assert_eq!(recipe(i).is_none(), i < MID && grade(i) == 0);
        // nothing is ever weaker than the sum of what went into it
        if let Some(r) = recipe(i) { let sum: f64 = r.parts.iter().map(|(p, n)| power(*p) * *n as f64).sum::<f64>() + r.any.map_or(0.0, |(g, n)| power(g) * n as f64); assert!(power(i) > sum, "{} {} < {sum}", title(i), power(i)) }
    }
}
#[test]
fn the_ladder_climbs_as_agreed() {
    let mut s = new();
    give(&mut s, &[("Grey Circle", 2), ("Grey Line", 1), ("Grey Square", 3)]);
    assert!(!s.combine(item("Green Circle +1")));
    assert!(s.combine(item("Green Circle")));
    assert_eq!(s.own[item("Grey Circle") as usize], 0);
    // any two greys will do, and the most plentiful go
    assert!(s.combine(item("Green Circle +1")));
    assert_eq!((s.own[item("Grey Square") as usize], s.own[item("Grey Line") as usize]), (1, 1));
    give(&mut s, &[("Green Circle +1", 1)]);
    assert!(s.combine(item("Blue Circle")));
    assert!(!s.combine(item("Blue Circle +1")));
    give(&mut s, &[("Green Pentagon", 2), ("Blue Circle +1", 1)]);
    assert!(s.combine(item("Blue Circle +1")) && s.combine(item("Purple Circle")));
    give(&mut s, &[("Blue Triangle", 8)]);
    for _ in 0..2 { assert!(s.combine(item("Pyramid"))) }
    assert!((progress(&s.own, item("Merkaba")) - 1.0).abs() < 1e-9);
    assert!(s.combine(item("Merkaba")));
    assert_eq!(s.perfects(), 1);
}
#[test]
fn combining_takes_spares_first_and_keeps_the_best_circle() {
    let mut s = new();
    give(&mut s, &[("Grey Circle", 3)]);
    s.lv[..3].copy_from_slice(&[4, 9, 2]);
    for i in 0..3 { s.place(i, FIRST) }
    // four circles, three standing: one spare goes, and two of the lowest
    assert!(s.combine(item("Green Circle")));
    let on = |s: &Save, i: usize| s.crew[i].map(|c| (title(c.item), c.lvl));
    assert_eq!(on(&s, 1), Some(("Grey Circle".into(), 9)));
    assert_eq!(on(&s, 0), Some(("Green Circle".into(), 4)));
    assert_eq!(on(&s, 2), None);
    // levels belong to the circles, not the shapes
    s.trade(0, 1);
    assert_eq!(on(&s, 1), Some(("Green Circle".into(), 9)));
    s.trade(1, 5);
    assert_eq!((on(&s, 5), s.lv[1]), (Some(("Green Circle".into(), 9)), 0));
}
#[test]
fn luck_keeps_its_promises() {
    let mut firsts = 0;
    let (mut count, mut blues) = ([0u32; 4], 0);
    for seed in 1..2000u32 {
        let mut s = new();
        s.luck.dice = seed.wrapping_mul(0x9e3779b1) | 1;
        let got = s.draw(5);
        assert_eq!((got.len(), s.ot), (5, 0));
        assert!(s.draw(1).is_empty());
        // the welcome always makes a green Circle, and next to never a purple anything
        assert!(s.own[0] + 3 * s.own[1] >= 3, "{got:?}");
        firsts += (tier(*got.iter().max_by_key(|i| tier(**i)).unwrap()) >= 3) as u32;
        let (mut b, mut p) = (0, 0);
        for i in got { b += 1; p += 1; if tier(i) >= 2 { b = 0 } if tier(i) == 3 { p = 0 } }
        for _ in 0..200 {
            let i = s.luck.draw();
            assert!(simple(i) && !plus(i));
            (b, p) = (b + 1, p + 1);
            if tier(i) >= 2 { b = 0; blues += 1 }
            if tier(i) == 3 { p = 0 }
            assert!(b < BLUE_BY && p < PURPLE_BY);
            count[tier(i)] += 1;
        }
    }
    assert!(firsts < 200);
    let all = count.iter().sum::<u32>() as f64;
    println!("{:?}, blue or better {:.2}%", count.map(|c| (c as f64 / all * 1000.0).round() / 10.0), blues as f64 / all * 100.0);
    assert!(count[0] as f64 / all > 0.72 && count[3] as f64 / all < 0.03);
}
#[test]
fn rebirth_lets_go_of_circles_and_keeps_the_collection() {
    let mut s = new();
    give(&mut s, &[("Merkaba", 1)]);
    s.gold = 1e6;
    for i in 0..4 { assert!(s.open(i)) }
    s.fill();
    assert_eq!(s.crew[0].unwrap().item, item("Merkaba"));
    s.lv[0] = 40; s.settle();
    s.reborn(1, 1.0);
    assert_eq!((s.hired(), s.crew.iter().flatten().count(), s.perfects(), s.ot), (0, 0, 1, WELCOME + REBIRTH_OT));
}

struct Stage { map: Rc<BeatMap>, base: f64, pay: f64, fig: usize }
#[test]
fn a_new_player_loses_first_then_slowly_gains() {
    for seed in [3, 5, 77] {
        let l = play(seed, 75, false);
        assert!(!l.won[0], "the very first song should be too much");
        let wins = l.won.iter().filter(|w| **w).count();
        assert!((25..=50).contains(&wins), "{wins} of 75 won");
        let first = l.perfect.first().copied().unwrap_or(999);
        assert!((24..=75).contains(&first), "first perfect form after {first} songs");
        assert!(l.reborn.first().is_some_and(|n| (18..=60).contains(n)), "{:?}", l.reborn);
        // never stuck: a win at least every dozen songs
        assert!(!l.won.windows(12).any(|w| w.iter().all(|w| !w)));
    }
}
#[test]
#[ignore = "plays a whole campaign and prints how it goes: SONGS=200 cargo test campaign -- --ignored --nocapture"]
fn campaign() {
    let env = |k: &str, d: usize| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let l = play(env("SEED", 5) as u32, env("SONGS", 120), std::env::var("QUIET").is_err());
    println!("{} of {} won, perfect forms at {:?}, reborn at {:?}", l.won.iter().filter(|w| **w).count(), l.won.len(), l.perfect, l.reborn);
}
#[derive(Default)]
struct Log { won: Vec<bool>, perfect: Vec<usize>, reborn: Vec<usize> }
/// Plays like a patient person: draws, combines towards the nearest perfect form, opens circles, levels, and plays on.
fn play(seed: u32, songs: usize, show: bool) -> Log {
    let maps_: HashMap<String, BeatMap> = serde_json::from_str(include_str!("../assets/maps.json")).unwrap();
    let row = [("dreaming", 1.15, 0.8, 0), ("sunflower", 1.9, 1.5, 1), ("decisive", 3.0, 2.2, 2), ("frozen", 4.6, 3.1, 3), ("cyber", 6.6, 4.2, 4), ("techno", 9.5, 5.6, 5), ("space", 13.0, 7.2, 9), ("gear", 17.5, 9.2, 7), ("scope", 23.0, 11.5, 8)];
    let st: Vec<Stage> = row.iter().map(|r| Stage { map: Rc::new(maps_[r.0].clone()), base: r.1, pay: r.2, fig: r.3 }).collect();
    let mut log = Log::default();
    let mut s = new();
    s.luck.dice = seed;
    let mut seen = 0;
    let (mut at, mut mins) = (0usize, 0.0);
    for n in 1..=songs {
        // a fifth of the draws go to the Quill, and a fifth to the Foundry
        while s.ot >= DRAW { match (s.luck.pulls + s.quill.pulls + s.foundry.pulls) % 5 { 2 => { s.quill(1); } 4 => { s.cast(1); s.forge_all(); if std::env::var("BARE").is_ok() { s.gear = vec![0; 64] } } _ => { s.draw(1); } } }
        if std::env::var("DEAF").is_ok() { s.notes = vec![0; 48]; s.bars = Default::default(); } else { s.merge_all(); s.compose(); }
        // combine: everything for the form in sight, then plain merges once there are more shapes than circles
        loop {
            // the nearest three forms, new ones before seconds
            let mut goals: Vec<Item> = (GOLD..ITEMS as u8).collect();
            let near = |i: &Item| progress(&s.own, *i) - s.own[*i as usize] as f64;
            goals.sort_by(|a, b| near(b).total_cmp(&near(a)));
            fn want(s: &Save, i: Item) -> Option<Item> {
                if can(&s.own, i) { return Some(i) }
                let r = recipe(i)?;
                r.parts.iter().filter(|(p, n)| s.own[*p as usize] < *n).find_map(|(p, _)| want(s, *p)).or_else(|| if r.any.is_some_and(|a| a.0 == 1) { (0..5).map(|k| k * GRADES + 1).find(|k| can(&s.own, *k)) } else { None })
            }
            let i = goals.iter().take(3).find_map(|g| want(&s, *g)).or_else(|| (0..MID).filter(|i| grade(*i) == 1 && can(&s.own, *i) && s.own.iter().sum::<u32>() as usize > s.hired() + 30).next());
            match i { Some(i) => assert!(s.combine(i)), None => break }
        }
        let g = &st[at];
        let first = s.first_rank();
        let rank = s.rank(row[at].0).cur.max(first);
        let lay = maps::build(g.fig, false, maps::step(rank));
        let shop = |s: &mut Save| {
            while s.hired() < lay.slots.len().min(s.own.iter().sum::<u32>() as usize) && s.gold >= hire_cost(s.hired()) && hire_cost(s.hired()) < 3.0 * lvl_cost(s.lv.iter().max().copied().unwrap().max(1)) + 20.0 { let k = (0..SLOTS).find(|i| s.lv[*i] == 0).unwrap(); s.open(k); s.fill(); }
            auto_buy(&mut s.gold, &mut s.crew);
            for (l, c) in s.lv.iter_mut().zip(&s.crew) { if let Some(c) = c { *l = c.lvl } }
        };
        shop(&mut s);
        s.place_best();
        let mut r = Run::new(RunConfig { map: g.map.clone(), layout: lay.clone(), rank, base: g.base, pay: g.pay, mult: s.mult(), heart: s.heart, gyro: s.gyro, collect: true });
        r.music = s.music();
        (r.worn, r.clef) = (s.worn(), 1);
        let (mut t, mut got) = (0.0, 0.0);
        while t < g.map.dur { t += 5.0; r.advance(&s.crew, t.min(g.map.dur)); s.gold += r.earned - got; got = r.earned; shop(&mut s) }
        mins += g.map.dur / 60.0;
        let win = !r.broken;
        log.won.push(win);
        s.ot += SONG_OT;
        let un = s.un;
        let k = s.rank(row[at].0);
        if win {
            if k.best < rank { k.best = rank; s.ot += RANK_OT + if is_trial(rank) { TRIAL_OT } else { 0 } }
            s.rank(row[at].0).cur = rank + 1;
            if at == un && un < 8 { s.un += 1 }
            s.gold += got * 0.25;
        } else { k.cur = (rank - 1).max(first) }
        if show { println!("{n:3} {:5.0}m {:9} r{rank:<2} {} earned {:8.0} steady {:6.0}  circles {:2} lv {:3} heart {} power {:.3} ot {} best {} gold {}  notes {:2.0}% best {}", mins, row[at].0, if win { "WIN " } else { "lose" }, got, r.steady * g.map.dur, s.hired(), s.lv.iter().max().unwrap(), s.heart, s.crew.iter().flatten().map(|c| c.power()).sum::<f64>(), s.ot, (0..ITEMS as u8).filter(|i| s.own[*i as usize] > 0).max_by(|a, b| power(*a).total_cmp(&power(*b))).map(title).unwrap(), s.perfects(), r.by_gyro / (r.by_gyro + r.dealt.iter().sum::<f64>()).max(1.0) * 100.0, (0..48u8).filter(|n| s.notes[*n as usize] > 0).max_by_key(|n| gematria::notes::grade(*n)).map(gematria::notes::title).unwrap_or_default()) }
        let pf = s.perfects(); if pf > seen { seen = pf; log.perfect.push(n) }
        while s.gold > heart_cost(s.heart) * 4.0 { s.gold -= heart_cost(s.heart); s.heart += 1 }
        loop { let have: u32 = s.gyro.iter().map(|g| *g as u32).sum(); let q = gematria::talents::gyro_cost(have); if have >= 9 || s.gold < q * 3.0 { break } let i = if s.gyro[0] == 0 { 0 } else { (0..3).min_by_key(|i| s.gyro[*i]).unwrap() }; s.gold -= q; s.gyro[i] += 1; }
        if let Some(to) = s.ready() { s.reborn(to, st[(at + 1) % (s.un + 1)].pay); log.reborn.push(n) }
        // after a loss try the next song along; after three, round again
        if !win || is_trial(rank) { at = (at + 1) % (s.un + 1) }
    }
    log
}

use gematria::notes::{self, Note};
fn note(t: &str) -> Note { (0..48u8).find(|n| notes::title(*n) == t).unwrap_or_else(|| panic!("no {t}")) }
#[test]
fn notes_climb_to_gold() {
    for n in 0..48u8 { if let Some((k, any)) = notes::recipe(n) { assert!(notes::power(n) > notes::power(n - 1) * k as f64 + any.map_or(0.0, |(g, m)| notes::power(g) * m as f64), "{}", notes::title(n)); assert_eq!(notes::kind(n), notes::kind(n - 1)) } }
    let mut s = new();
    assert_eq!(s.bars[0], [notes::FIRST]);
    s.notes[note("Grey Quarter") as usize] = 3;
    // the one in the bar is used, and the green one takes its place
    assert!(s.merge(note("Green Quarter"), true));
    assert_eq!(s.bars[0], [note("Green Quarter")]);
    s.notes[note("Grey Rest") as usize] = 2;
    assert!(s.merge(note("Green Quarter +1"), true));
    assert_eq!(s.bars[0], [note("Green Quarter +1")]);
    // a note of another kind is not torn out of a bar to raise this one
    s.notes[note("Purple Half") as usize] = 1;
    s.notes[note("Blue Half") as usize] = 2;
    assert!(s.write(0, note("Blue Half")));
    assert!(!s.merge(note("Purple Half +1"), true));
    assert!(s.merge(note("Purple Half +1"), false));
    s.notes[note("Purple Half +1") as usize] = 2;
    assert!(s.merge(note("Golden Half"), true));
}
#[test]
fn bars_hold_four_beats_and_open_with_the_maps() {
    let mut s = new();
    s.notes = vec![2; 48];
    s.bars = Default::default();
    assert!(s.write(0, note("Grey Half")) && s.write(0, note("Grey Rest")) && !s.write(0, note("Grey Whole")) && s.write(0, note("Grey Eighths")) && !s.write(0, note("Grey Quarter")));
    assert!(!s.write(1, note("Grey Whole")));
    s.maps = 2;
    assert!(s.write(2, note("Grey Whole")) && !s.write(3, note("Grey Whole")));
    assert!(s.write(1, note("Golden Whole")));
    s.compose();
    assert_eq!(s.music().len(), 3);
    for b in s.music() { assert_eq!(notes::used(&b), 4); assert!(b.iter().all(|n| notes::gold(*n))) }
    s.unwrite(0, 0);
    s.notes = vec![0; 48];
    s.settle();
    assert!(s.bars.iter().all(|b| b.is_empty()));
}
#[test]
fn the_chorus_sends_out_the_bars_in_order() {
    let m: HashMap<String, BeatMap> = serde_json::from_str(include_str!("../assets/maps.json")).unwrap();
    let go = |music: Vec<Vec<Note>>, gyro: [u8; 3]| {
        let mut r = Run::new(RunConfig { map: Rc::new(m["dreaming"].clone()), layout: maps::build(0, false, 0), rank: 1, base: 8.0, pay: 1.0, mult: 1.0, heart: 900, gyro, collect: true });
        r.music = music;
        let mut c: Crew = [None; SLOTS];
        for i in 0..6 { c[i] = Some(Tower::of(3, 12)) }
        let (mut seen, mut t) = (vec![], 0.0);
        while t < m["dreaming"].dur { t += 0.1; r.advance(&c, t); for e in r.events.drain(..) { if let GameEvent::March { note, first: true, .. } = e { seen.push(note) } } }
        (seen, r.by_gyro)
    };
    let (w, q) = (note("Blue Whole"), note("Blue Quarter"));
    let (a, hurt) = go(vec![vec![w], vec![q, q]], [0; 3]);
    assert!(a.len() > 8 && a.starts_with(&[w, q, q]), "{a:?}");
    assert!(hurt > 0.0);
    assert!(go(vec![], [0; 3]).0.is_empty());
    assert!(go(vec![vec![w], vec![q, q]], [3, 3, 3]).0.len() > a.len() * 2);
    // every kind, grey and gold, does something
    for k in 0..6u8 { for g in [0, 7] { let n = k * 8 + g; let (s, d) = go(vec![vec![n]], [0; 3]); assert!(!s.is_empty() && d > 0.0, "{}", notes::title(n)); println!("{:18} {d:9.0} a beat {:8.0}", notes::title(n), d / s.len() as f64 / notes::beats(n) as f64) } }
}

use gematria::gear::{self, Piece};
fn piece(t: &str) -> Piece { (0..64u8).find(|p| gear::title(*p) == t).unwrap_or_else(|| panic!("no {t}")) }
#[test]
fn gear_climbs_and_the_best_is_worn() {
    for p in 0..64u8 { if gear::grade(p) > 0 { assert!(gear::value(p) >= gear::value(p - 1), "{}", gear::title(p)) } }
    for s in 0..8u8 { for (a, b) in [(0, 1), (1, 3), (3, 5), (5, 7)] { assert!(gear::value(s * 8 + a) < gear::value(s * 8 + b)) } }
    let mut s = new();
    assert!(s.worn().iter().all(|w| w.is_none()));
    s.gear[piece("Grey Coda") as usize] = 4;
    assert!(s.forge(piece("Green Coda")));
    assert_eq!(s.worn()[gear::CODA], Some(piece("Green Coda")));
    // a +1 takes any two greys, but never one that is worn
    s.gear[piece("Grey Clef") as usize] = 1;
    assert!(!s.can_forge(piece("Green Coda +1")));
    s.gear[piece("Grey Clef") as usize] = 2;
    assert!(s.forge(piece("Green Coda +1")));
    assert_eq!((s.worn()[gear::CLEF], s.gear[piece("Grey Coda") as usize]), (Some(piece("Grey Clef")), 0));
    s.gear[piece("Golden Ostinato") as usize] = 1;
    s.rate = 1.0;
    assert_eq!(s.away(1e9), 0.2 * 4.0 * 57600.0);
}
#[test]
fn every_piece_of_gear_does_its_work() {
    let m: HashMap<String, BeatMap> = serde_json::from_str(include_str!("../assets/maps.json")).unwrap();
    let go = |wear: &[&str], base: f64, heart: u32| {
        let mut r = Run::new(RunConfig { map: Rc::new(m["dreaming"].clone()), layout: maps::build(0, false, 0), rank: 1, base, pay: 1.0, mult: 1.0, heart, gyro: [0; 3], collect: true });
        for w in wear { let p = piece(w); r.worn[gear::slot(p)] = Some(p) }
        let mut c: Crew = [None; SLOTS];
        for i in 0..6 { c[i] = Some(Tower::of(3, 12)) }
        let (mut plucks, mut used, mut t, mut fell) = (0, [0; 8], 0.0, 0.0);
        while t < m["dreaming"].dur { t += 0.1; r.advance(&c, t); if r.broken && fell == 0.0 { fell = t } for e in r.events.drain(..) { match e { GameEvent::Pluck { .. } => plucks += 1, GameEvent::Gear(s) => used[s] += 1, _ => {} } } }
        (plucks, used, if fell == 0.0 { 999.0 } else { fell }, r.kills, r.dealt.iter().sum::<f64>())
    };
    let bare = go(&[], 30.0, 3);
    assert!(bare.2 < 999.0 && bare.0 == 0 && bare.1 == [0; 8], "{bare:?}");
    assert!(go(&["Grey Arpeggio"], 30.0, 3).0 > 10);
    let (seg, cap, hold) = (go(&["Purple Dal Segno"], 30.0, 3), go(&["Golden Da Capo"], 30.0, 3), go(&["Blue Fermata"], 30.0, 3));
    assert!(seg.1[gear::DAL_SEGNO] >= 1 && seg.2 > bare.2, "{seg:?} {bare:?}");
    assert!(cap.1[gear::DA_CAPO] == 1 && cap.2 > bare.2);
    assert!(hold.1[gear::FERMATA] >= 2 && hold.2 >= bare.2);
    let (all, loud, clef) = (go(&[], 30.0, 900), go(&["Golden Crescendo"], 30.0, 900), go(&["Golden Clef"], 30.0, 900));
    assert!(loud.3 > all.3 && clef.4 > all.4);
}
