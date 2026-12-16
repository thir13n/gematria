//! The Studio: what is owned, what it can become, and drawing more.
use crate::app::{fmt, App};
use crate::audio::Cue;
use crate::forms::{self, Item, *};
use crate::sim::SLOTS;
use crate::ui::{esc, hex, Sheet, CLOSE};

pub const OT: &str = r#"<svg class="ot" viewBox="-12 -12 24 24" aria-hidden="true"><circle r="9.5"/><circle r="5"/><circle r="1.6"/></svg>"#;
const COMPASS: &str = r#"<svg class="cmp" viewBox="-44 -44 88 88" aria-hidden="true"><circle cy="8" r="30" opacity=".5"/><path d="M0 -36L-18 30M0 -36L20 26M-9 -4H10"/><circle cy="-38" r="4"/></svg>"#;
/// A still picture of a shape, painted when its sheet goes up
pub fn pic(i: Item) -> String { format!(r#"<canvas data-g="{i}" aria-hidden="true"></canvas>"#) }
fn col(i: Item) -> String { format!("--k:{}", hex(forms::col(i))) }
/// "2 grey Lines and 1 green Circle"
fn list(v: &[(Item, u32)]) -> String {
    let one = |(i, n): &(Item, u32)| { let t = title(*i); if simple(*i) { let (a, b) = t.split_once(' ').unwrap(); let (b, p) = b.strip_suffix(" +1").map_or((b, ""), |b| (b, " +1")); format!("{n} {} {b}{}{p}", a.to_lowercase(), if *n > 1 { "s" } else { "" }) } else { format!("{n} {t}") } };
    let v: Vec<String> = v.iter().map(one).collect();
    match v.len() { 0 => String::new(), 1 => v[0].clone(), n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]) }
}
fn share(p: f64) -> String { let v = p * 100.0; if v < 9.95 { format!("{v:.1}%") } else { format!("{v:.0}%") } }

impl App {
    fn head(&self, tab: u8) -> String {
        format!(r#"<div class="hd"><h2>Studio</h2><span class="otv num" aria-label="{0} Overtones">{OT}{0}</span>{CLOSE}</div><div class="tabs" role="group" aria-label="Studio">{1}</div>"#, fmt(self.sv.ot as f64),
            [("Shapes", self.sv.makeable()), ("Draw", self.sv.ot >= DRAW)].iter().enumerate().map(|(i, (t, dot))| format!(r#"<button data-a="tab" data-i="{i}" aria-pressed="{}"{}>{t}</button>"#, i as u8 == tab, if *dot { r#" class="dot""# } else { "" })).collect::<String>())
    }
    pub fn studio(&mut self, tab: u8) {
        if self.home.is_some() { return self.toast("The Studio is closed during a challenge: everyone plays with the same shapes.") }
        self.countdown = None;
        let body = if tab == 0 { self.shapes() } else { self.drawing() };
        let html = self.head(tab) + &body;
        self.show(Sheet::Studio(tab), &html);
    }
    fn shapes(&self) -> String {
        let own = &self.sv.own;
        let cell = |i: Item, extra: &str, class: &str| format!(r#"<button class="cell {class}" style="{}" data-a="item" data-i="{i}">{}<b>{}</b>{extra}</button>"#, col(i), pic(i), esc(name(i)));
        let count = |i: Item| format!(r#"<em class="num">×{}</em>{}"#, own[i as usize], if plus(i) { r#"<u>+1</u>"# } else { "" });
        let mut golds: Vec<Item> = (GOLD..ITEMS as u8).collect();
        golds.sort_by(|a, b| { let k = |i: &Item| own[*i as usize] as f64 * 10.0 + can(own, *i) as u8 as f64 * 5.0 + progress(own, *i); k(b).total_cmp(&k(a)) });
        let gold: String = golds.iter().map(|i| {
            let n = own[*i as usize];
            if can(own, *i) { cell(*i, &format!(r#"{}<span class="tag">Combine</span>"#, if n > 0 { count(*i) } else { String::new() }), "rdy") }
            else if n > 0 { cell(*i, &count(*i), "") }
            else { let p = progress(own, *i); cell(*i, &format!(r#"<span class="pbar"><i style="width:{:.0}%"></i></span><small class="num">{}</small>"#, p * 100.0, if p > 0.995 { "Parts ready".into() } else { share(p.min(0.99)) }), "no") }
        }).collect();
        // the most advanced first, and only what is not a perfect form
        let mut make: Vec<Item> = (0..GOLD).filter(|i| can(own, *i)).collect();
        make.sort_by(|a, b| power(*b).total_cmp(&power(*a)));
        let ready: String = make.iter().take(8).map(|i| cell(*i, &format!(r#"{}<span class="tag">Make</span>"#, if plus(*i) { "<u>+1</u>" } else { "" }), "rdy")).collect();
        let mut have: Vec<Item> = (0..GOLD).filter(|i| own[*i as usize] > 0).collect();
        have.sort_by(|a, b| power(*b).total_cmp(&power(*a)));
        let mine: String = have.iter().map(|i| cell(*i, &count(*i), "")).collect();
        let (on, open) = (self.sv.crew.iter().flatten().count(), self.sv.hired());
        let better = { let mut s = self.sv.clone(); !s.place_best().is_empty() };
        format!(r#"{}<h3>Your shapes <i class="num">{on} on the map, {open} circle{} open</i></h3>{}<div class="cells four">{mine}</div><h3>Perfect forms <i class="num">{} of 9</i></h3><div class="cells">{gold}</div>"#,
            if ready.is_empty() { String::new() } else { format!(r#"<h3>You can make</h3><div class="cells four">{ready}</div>"#) },
            if open == 1 { "" } else { "s" },
            if better { r#"<div class="row" style="margin-bottom:10px"><button class="btn alt" data-a="best">Place my strongest shapes</button></div>"# } else { "" },
            self.sv.perfects())
    }
    /// One shape: what it does, what it is made of, and what it goes into
    pub fn item_sheet(&mut self, i: Item) {
        self.countdown = None;
        let (own, busy) = (self.sv.own.clone(), self.sv.busy());
        let k = shape(i).spec();
        let n = own[i as usize];
        let cost = self.sv.cost(i);
        let row = |p: Item, need: u32| { let h = own[p as usize]; format!(r#"<button class="need" style="{}" data-a="item" data-i="{p}">{}<span><b>{}</b><small>{}</small></span><strong class="num {}">{h} / {need}</strong></button>"#, col(p), pic(p), title(p), if h >= need { "Ready" } else if can(&own, p) { "You can make this now" } else if simple(p) && grade(p) == 0 { "Drawn in the Studio" } else { "See how it is made" }, if h >= need { "ok" } else { "" }) };
        let made = match recipe(i) {
            None => r#"<p>Drawn with the Compass. Combine it to make better ones.</p>"#.to_string(),
            Some(r) => {
                let mut s: String = r.parts.iter().map(|(p, n)| row(*p, *n)).collect();
                if let Some((g, n)) = r.any { let have: u32 = (0..5).map(|k| own[(k * GRADES + g) as usize]).sum(); s += &format!(r#"<div class="need" style="--k:{}"><span class="any">Any</span><span><b>Any {n} {} shapes</b><small>Whichever you have most of</small></span><strong class="num {}">{have} / {n}</strong></div>"#, hex(TIER_COL[if g == 0 { 0 } else { 1 }]), if g == 0 { "grey" } else { "green" }, if have >= n { "ok" } else { "" }) }
                s
            }
        };
        let from_map = cost.as_ref().map_or(0, |c| c.iter().map(|(p, n)| (n + busy[*p as usize]).saturating_sub(own[*p as usize]).min(*n)).sum::<u32>());
        let go = match &cost {
            Some(c) => format!(r#"<p class="uses">Uses {}{}.</p><div class="row"><button class="btn gold" data-a="combine" data-i="{i}">{}</button></div>"#, list(c), match from_map { 0 => String::new(), 1 => ". One is on the map, and the new shape takes over".into(), n => format!(". {n} are on the map, and the new shape takes over the best of their circles") }, if perfect(i) { "Combine into gold" } else { "Combine" }),
            None => String::new(),
        };
        let into: String = (0..ITEMS as u8).filter(|j| recipe(*j).is_some_and(|r| r.parts.iter().any(|p| p.0 == i))).map(|j| format!(r#"<button class="cell" style="{}" data-a="item" data-i="{j}">{}<b>{}</b>{}</button>"#, col(j), pic(j), esc(name(j)), if plus(j) { "<u>+1</u>" } else { "" })).collect();
        let held = busy[i as usize];
        self.show(Sheet::Item(i), &format!(r#"<div class="hd"><button class="x" data-a="studio" aria-label="Back to the Studio"><svg viewBox="0 0 24 24"><path d="M15 4l-8 8 8 8" fill="none"/></svg></button><h2>{}</h2>{CLOSE}</div><div class="big" style="{}">{}</div><p class="mid">{}. {}.{}</p><dl class="facts"><dt>You own</dt><dd class="num">{n}{}</dd><dt>Strength</dt><dd class="num">{}</dd></dl>{}{made}{go}{}"#,
            title(i), col(i), pic(i), k.rhythm, k.what, if perfect(i) { "" } else if simple(i) { "" } else { " On its way to a perfect form" },
            if held > 0 { format!(", {held} on the map") } else { String::new() },
            if perfect(i) { "100%, and it earns talents".into() } else { format!("{} of a perfect form", share(power(i))) },
            if recipe(i).is_some() { "<h3>Made from</h3>" } else { "" },
            if into.is_empty() { String::new() } else { format!(r#"<h3>Goes into</h3><div class="cells four">{into}</div>"#) }));
    }
    pub fn combine(&mut self, i: Item) {
        if self.home.is_some() { return }
        let was = self.sv.crew;
        if !self.sv.combine(i) { return }
        for s in 0..SLOTS { if was[s].map(|c| c.item) != self.sv.crew[s].map(|c| c.item) && self.sv.crew[s].is_some() { self.level_flash(s) } }
        self.cue(if tier(i) >= 2 { Cue::Perfect } else { Cue::Buy }, -3);
        self.save();
        if perfect(i) { self.cloud_soon() }
        self.item_sheet(i);
        let on = self.sv.crew.iter().flatten().any(|c| c.item == i);
        self.toast(&if perfect(i) { format!("{}: a perfect form. {}", title(i), if on { "It is on the map." } else { "Place it on a circle." }) } else { format!("{} made.", title(i)) });
        crate::ui::replay("sheet", "made");
    }
    pub fn place_best(&mut self) {
        for s in self.sv.place_best() { if self.sv.crew[s].is_some() { self.level_flash(s) } }
        self.bought();
        self.save();
        self.studio(0);
        self.toast("Your strongest shapes are on the map.");
    }
    fn drawing(&self) -> String {
        let l = &self.sv.luck;
        let n = (self.sv.ot / DRAW).min(10);
        let many = n.max(2);
        let odds: String = ODDS.iter().map(|o| format!("{o}%")).chain(["Made".into()]).enumerate().map(|(i, o)| format!(r#"<span style="--k:{}"><i></i>{}<b class="num">{o}</b></span>"#, hex(TIER_COL[i]), TIERS[i])).collect();
        let kinds: String = KINDS.iter().enumerate().map(|(i, o)| { let i = i as u8 * GRADES; format!(r#"<span style="{}">{}{}<b class="num">{o}%</b></span>"#, col(i), pic(i), name(i)) }).collect();
        format!(r#"<div class="comp">{COMPASS}<div><h3>The Compass</h3><p>{}</p></div></div><div class="row"><button class="btn gold" data-a="draw" data-n="1" {}>Draw 1<small class="num">{OT}{DRAW}</small></button><button class="btn gold" data-a="draw" data-n="{many}" {}>Draw {many}<small class="num">{OT}{}</small></button></div><dl class="facts"><dt>Blue or better</dt><dd class="num">within {}</dd><dt>Purple</dt><dd class="num">within {}</dd></dl><h3>Chances in each draw</h3><div class="odds">{odds}</div><div class="odds">{kinds}</div><p class="fine">Gold is never drawn, only made. Finish any song for 10 Overtones, won or lost. A rank cleared for the first time gives 10 more, a trial 50 more, your first weekly challenge each week 50, and Rebirth 200.</p>"#,
            if l.pulls == 0 { "Five draws to welcome you. At least two will be Circles." } else if n == 0 { "Finish a song and you have another draw." } else { "Draws circles, lines, triangles, squares and pentagons." },
            if n < 1 { "disabled" } else { "" }, if n < 2 { "disabled" } else { "" }, many * DRAW,
            left(BLUE_BY, l.blue), left(PURPLE_BY, l.purple))
    }
    pub fn draw_shapes(&mut self, n: u32) {
        if self.home.is_some() { return }
        let could: Vec<bool> = (0..ITEMS as u8).map(|i| can(&self.sv.own, i)).collect();
        let got = self.sv.draw(n);
        if got.is_empty() { return }
        // written down before it is shown, so there is no drawing again by reloading
        self.save();
        self.cloud_soon();
        let best = got.iter().copied().max_by(|a, b| power(*a).total_cmp(&power(*b))).unwrap();
        let cells: String = got.iter().enumerate().map(|(k, i)| format!(r#"<span class="cell in" style="{};--d:{}ms">{}<b>{}</b></span>"#, col(*i), k * 130, pic(*i), name(*i))).collect();
        let new = (0..ITEMS as u8).filter(|i| !could[*i as usize] && can(&self.sv.own, *i)).max_by(|a, b| power(*a).total_cmp(&power(*b)));
        let more = new.map_or(String::new(), |i| format!(r#"<h3>You can make</h3><button class="need" style="{}" data-a="item" data-i="{i}">{}<span><b>{}</b><small>From {}</small></span><span class="tag">Open</span></button>"#, col(i), pic(i), title(i), list(&self.sv.cost(i).unwrap_or_default())));
        let left = (self.sv.ot / DRAW).min(10);
        let end = got.len() * 130;
        let again = if left > 0 { format!(r#"<button class="btn alt" data-a="draw" data-n="{left}">Draw {left} more<small class="num">{OT}{}</small></button>"#, left * DRAW) } else { String::new() };
        self.show(Sheet::Reveal, &format!(r#"<div class="hd"><h2>The Compass</h2>{CLOSE}</div><div class="big in" style="{};--d:{end}ms">{}<b>{}</b><small>{}</small></div><div class="cells five">{cells}</div><div class="in" style="--d:{}ms">{more}<div class="row" style="margin-top:14px"><button class="btn gold" data-a="studio">Done</button>{again}</div></div>"#, col(best), pic(best), title(best), match self.sv.own[best as usize] { 1 => "Your first".into(), n => format!("You have {n}") }, end + 120));
        self.cue(if tier(best) >= 2 { Cue::Perfect } else { Cue::Buy }, -3);
    }
}
fn left(by: u32, since: u32) -> String { let n = by.saturating_sub(since).max(1); if n == 1 { "the next draw".into() } else { format!("{n} draws") } }
