//! The Studio: what is owned, what it can become, and drawing more.
use crate::app::{fmt, App};
use crate::audio::Cue;
use crate::forms::{self, Item, *};
use crate::gear::{self, Piece};
use crate::notes::{self, Note};
use crate::save::price;
use crate::sim::SLOTS;
use crate::vault::Deed;
use crate::ui::{STAR, esc, hex, Sheet, CLOSE};

pub const OT: &str = r#"<svg class="ot" viewBox="-12 -12 24 24" aria-hidden="true"><circle r="9.5"/><circle r="5"/><circle r="1.6"/></svg>"#;
const COMPASS: &str = r#"<svg class="cmp" viewBox="-44 -44 88 88" aria-hidden="true"><circle cy="8" r="30" opacity=".5"/><path d="M0 -36L-18 30M0 -36L20 26M-9 -4H10"/><circle cy="-38" r="4"/></svg>"#;
const FOUNDRY: &str = r#"<svg class="cmp" viewBox="-44 -44 88 88" aria-hidden="true"><path d="M-26 -22H26L18 14C16 24 -16 24 -18 14ZM-26 -22L-36 -30M0 22V34M-18 36H18"/><path d="M-8 -34C-12 -38 -4 -40 -8 -44M8 -34C4 -38 12 -40 8 -44" opacity=".6"/></svg>"#;
const QUILL: &str = r#"<svg class="cmp" viewBox="-44 -44 88 88" aria-hidden="true"><path d="M-30 36C-18 6 6 -30 34 -38C32 -10 8 16 -18 20M-30 36L10 -14"/><path d="M-36 38H6" opacity=".5"/></svg>"#;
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

pub fn tier_of(tool: u8, i: u8) -> usize { if tool == 0 { tier(i) } else { notes::tier(i) } }

impl App {
    fn head(&self, tab: u8) -> String {
        format!(r#"<div class="hd"><h2>Studio</h2><span class="otv num" aria-label="{0} Overtones">{OT}{0}</span>{CLOSE}</div><div class="tabs" role="group" aria-label="Studio">{1}</div>"#, fmt(self.sv.ot as f64),
            [("Shapes", self.sv.makeable()), ("Notes", self.sv.mergeable() > 0), ("Gear", self.sv.forgeable() > 0), ("Draw", self.sv.ot >= DRAW)].iter().enumerate().map(|(i, (t, dot))| format!(r#"<button data-a="tab" data-i="{i}" aria-pressed="{}"{}>{t}</button>"#, i as u8 == tab, if *dot { r#" class="dot""# } else { "" })).collect::<String>())
    }
    pub fn studio(&mut self, tab: u8) {
        if self.home.is_some() { return self.toast("The Studio is closed during a challenge. You play it with what you brought.") }
        self.countdown = None;
        let body = match tab { 0 => self.shapes(), 1 => self.writing(), 2 => self.wardrobe(), _ => self.drawing() };
        let html = self.head(tab) + &body;
        self.show(Sheet::Studio(tab), &html);
    }
    fn shapes(&self) -> String {
        let own = &self.sv.own;
        let cell = |i: Item, extra: &str, class: &str| format!(r#"<button class="cell {class}" style="{}" data-a="item" data-i="{i}">{}<b>{}</b>{extra}</button>"#, col(i), pic(i), esc(name(i)));
        let count = |i: Item| format!(r#"<em class="num">×{}</em>{}"#, own[i as usize], if plus(i) { r#"<u>+1</u>"# } else { "" });
        let mut golds: Vec<Item> = (GOLD..ITEMS as u8).collect();
        golds.sort_by(|a, b| { let k = |i: &Item| own[*i as usize] as f64 * 10.0 + self.sv.plan(*i).is_some() as u8 as f64 * 5.0 + progress(own, *i); k(b).total_cmp(&k(a)) });
        let gold: String = golds.iter().map(|i| {
            let n = own[*i as usize];
            if self.sv.plan(*i).is_some() { cell(*i, &format!(r#"{}<span class="tag">Combine</span>"#, if n > 0 { count(*i) } else { String::new() }), "rdy") }
            else if n > 0 { cell(*i, &count(*i), "") }
            else { let p = progress(own, *i); cell(*i, &format!(r#"<span class="pbar"><i style="width:{:.0}%"></i></span><small class="num">{}</small>"#, p * 100.0, if p > 0.995 { "Parts ready".into() } else { share(p.min(0.99)) }), "no") }
        }).collect();
        // the most advanced first, and only what is not a perfect form
        let mut make: Vec<Item> = (0..GOLD).filter(|i| self.sv.plan(*i).is_some()).collect();
        make.sort_by(|a, b| power(*b).total_cmp(&power(*a)));
        let ready: String = make.iter().take(8).map(|i| cell(*i, &format!(r#"{}<span class="tag">Make</span>"#, if plus(*i) { "<u>+1</u>" } else { "" }), "rdy")).collect();
        let mut have: Vec<Item> = (0..GOLD).filter(|i| own[*i as usize] > 0).collect();
        have.sort_by(|a, b| power(*b).total_cmp(&power(*a)));
        let mine: String = have.iter().map(|i| cell(*i, &count(*i), "")).collect();
        let (on, open) = (self.sv.crew.iter().flatten().count(), self.sv.hired());
        let better = { let mut s = self.sv.clone(); !s.place_best().is_empty() };
        format!(r#"{}<h3>Your shapes <i class="num">{on} on the map, {open} circle{} open</i></h3>{}<div class="cells four">{mine}</div>{}<h3>Perfect forms <i class="num">{} of 9 · <button class="link" data-a="skins">Skins</button></i></h3><div class="cells">{gold}</div>"#,
            if ready.is_empty() { String::new() } else { format!(r#"<h3>You can make</h3><div class="cells four">{ready}</div>"#) },
            if open == 1 { "" } else { "s" },
            if better { r#"<div class="row" style="margin-bottom:10px"><button class="btn alt" data-a="best">Place my strongest shapes</button></div>"# } else { "" },
            self.sell_link(0), self.sv.perfects())
    }
    /// One shape: what it does, what it is made of, and what it goes into
    pub fn item_sheet(&mut self, i: Item) {
        self.countdown = None;
        let (own, busy) = (self.sv.own.clone(), self.sv.busy());
        let k = shape(i).spec();
        let n = own[i as usize];
        // better shapes are broken down first where that is what it takes
        let down = self.sv.plan(i);
        let mut then = self.sv.clone();
        for h in down.iter().flatten() { then.split(*h); }
        let cost = if down.is_some() { then.cost(i) } else { None };
        let helped = down.as_ref().is_some_and(|d| !d.is_empty());
        let row = |p: Item, need: u32| { let h = own[p as usize]; format!(r#"<button class="need" style="{}" data-a="item" data-i="{p}">{}<span><b>{}</b><small>{}</small></span><strong class="num {}">{h} / {need}</strong></button>"#, col(p), pic(p), title(p), if h >= need { "Ready" } else if helped { "From a better one, broken down" } else if can(&own, p) { "You can make this now" } else if simple(p) && grade(p) == 0 { "Drawn in the Studio" } else { "See how it is made" }, if h >= need || helped { "ok" } else { "" }) };
        let made = match recipe(i) {
            None => r#"<p>Drawn with the Compass. Combine it to make better ones.</p>"#.to_string(),
            Some(r) => {
                let mut s: String = r.parts.iter().map(|(p, n)| row(*p, *n)).collect();
                if let Some((g, n)) = r.any { let have: u32 = (0..5).map(|k| own[(k * GRADES + g) as usize]).sum(); s += &format!(r#"<div class="need" style="--k:{}"><span class="any">Any</span><span><b>Any {n} {} shapes</b><small>Whichever you have most of</small></span><strong class="num {}">{have} / {n}</strong></div>"#, hex(TIER_COL[if g == 0 { 0 } else { 1 }]), if g == 0 { "grey" } else { "green" }, if have >= n { "ok" } else { "" }) }
                s
            }
        };
        let (has, stand) = (&then.own, then.busy());
        let from_map = cost.as_ref().map_or(0, |c| c.iter().map(|(p, n)| (n + stand[*p as usize]).saturating_sub(has[*p as usize]).min(*n)).sum::<u32>());
        let go = match &cost {
            Some(c) => format!(r#"<p class="uses">{}Uses {}{}.</p><div class="row"><button class="btn gold" data-a="combine" data-i="{i}">{}</button></div>"#, match down.as_ref().filter(|d| !d.is_empty()) { Some(d) => { let mut v: Vec<(Item, u32)> = vec![]; for h in d.iter().filter(|h| own[**h as usize] > 0) { match v.iter_mut().find(|x| x.0 == *h) { Some(x) => x.1 += 1, None => v.push((*h, 1)) } } for x in &mut v { x.1 = x.1.min(own[x.0 as usize]) } format!("Breaks down {} first, and you keep what is left over. ", list(&v)) } None => String::new() }, list(c), match from_map { 0 => String::new(), 1 => ". One is on the map, and the new shape takes over".into(), n => format!(". {n} are on the map, and the new shape takes over the best of their circles") }, if perfect(i) { "Combine into gold" } else { "Combine" }),
            None => String::new(),
        };
        let into: String = (0..ITEMS as u8).filter(|j| recipe(*j).is_some_and(|r| r.parts.iter().any(|p| p.0 == i))).map(|j| format!(r#"<button class="cell" style="{}" data-a="item" data-i="{j}">{}<b>{}</b>{}</button>"#, col(j), pic(j), esc(name(j)), if plus(j) { "<u>+1</u>" } else { "" })).collect();
        let held = busy[i as usize];
        let apart = split(i).filter(|_| n > 0).map_or(String::new(), |p| format!(r#"<h3>Break it down</h3><p class="uses">Gives back {}. Nothing is lost.{}</p><div class="row"><button class="btn alt" data-a="split" data-i="{i}">Break down</button></div>"#, list(&p), if n <= held { " This one is on the map, so the best of them takes over its circle." } else { "" }));
        self.show(Sheet::Item(i), &format!(r#"<div class="hd"><button class="x" data-a="studio" aria-label="Back to the Studio"><svg viewBox="0 0 24 24"><path d="M15 4l-8 8 8 8" fill="none"/></svg></button><h2>{}</h2>{CLOSE}</div><div class="big" style="{}">{}</div>{}<p class="mid">{}. {}.{}</p><dl class="facts"><dt>You own</dt><dd class="num">{n}{}</dd><dt>Strength</dt><dd class="num">{}</dd></dl>{}{made}{go}{}{apart}"#,
            title(i), col(i), if perfect(i) { format!(r#"<canvas data-p="{i}" data-k="{}"></canvas>"#, self.skin.unwrap_or(worn(i))) } else { pic(i) }, if perfect(i) { self.colours(i) } else { String::new() }, k.rhythm, k.what, if perfect(i) { "" } else if simple(i) { "" } else { " On its way to a perfect form" },
            if held > 0 { format!(", {held} on the map") } else { String::new() },
            if perfect(i) { "100%, and it earns talents".into() } else { format!("{} of a perfect form", share(power(i))) },
            if recipe(i).is_some() { "<h3>Made from</h3>" } else { "" },
            if into.is_empty() { String::new() } else { format!(r#"<h3>Goes into</h3><div class="cells four">{into}</div>"#) }));
    }
    pub fn item_stay(&mut self, i: Item) { let e: web_sys::Element = crate::ui::el("sheet"); let y = e.scroll_top(); self.item_sheet(i); e.set_scroll_top(y) }
    /// The four looks of a perfect form, and what can be done about the one being looked at
    fn colours(&self, i: Item) -> String {
        let f = i - GOLD;
        let (on, at) = (self.sv.skin[f as usize], self.skin.unwrap_or(self.sv.skin[f as usize]));
        let has = |k: u8| k == 0 || self.sv.skins.contains(&(f * 3 + k - 1));
        let name = |k: u8| if k == 0 { "Original" } else { SKINS[k as usize - 1].0 };
        let cells: String = (0..4).map(|k| format!(r#"<button class="cell{}" style="--k:{}" data-a="tryon" data-i="{i}" data-k="{k}" aria-pressed="{}"><canvas data-s="{i}" data-k="{k}"></canvas><b>{}</b><small>{}</small></button>"#, if k == at { " at" } else { "" }, if k == 0 { hex(shape(i).spec().col) } else { hex(SKINS[k as usize - 1].1[1]) }, k == at, name(k), if k == on { "Worn" } else if has(k) { "Yours" } else { "Locked" })).collect();
        let short = SKIN.saturating_sub(self.sv.ot);
        let go = if at == on { String::new() }
            else if has(at) { format!(r#"<button class="btn gold" data-a="wear" data-i="{i}" data-k="{at}">Wear {}</button>"#, name(at)) }
            else if !self.cloud.signed_in() { r#"<button class="btn alt" data-a="account">Sign in to unlock skins<small>They belong to your account</small></button>"#.into() }
            else { format!(r#"<button class="btn gold" data-a="unlock" data-i="{i}" data-k="{at}" {}>Unlock {}<small class="num">{OT}{}{}</small></button>"#, if short > 0 { "disabled" } else { "" }, name(at), fmt(SKIN as f64), if short > 0 { format!(", {} to go", fmt(short as f64)) } else { String::new() }) };
        format!(r#"<div class="cells skins">{cells}</div>{}"#, if go.is_empty() { String::new() } else { format!(r#"<div class="row" style="margin:10px 0 14px">{go}</div>"#) })
    }
    pub fn skins_sheet(&mut self) {
        self.countdown = None;
        let rows: String = (GOLD..ITEMS as u8).map(|i| { let f = (i - GOLD) as usize; let on = self.sv.skin[f];
            let cells: String = (0..4u8).map(|k| { let has = k == 0 || self.sv.skins.contains(&(f as u8 * 3 + k - 1)); format!(r#"<button class="cell{}{}" style="--k:{}" data-a="tryon" data-i="{i}" data-k="{k}" aria-label="{} {}"><canvas data-s="{i}" data-k="{k}"></canvas></button>"#, if k == on { " at" } else { "" }, if has { "" } else { " no" }, if k == 0 { hex(shape(i).spec().col) } else { hex(SKINS[k as usize - 1].1[1]) }, if k == 0 { "Original" } else { SKINS[k as usize - 1].0 }, esc(name(i))) }).collect();
            format!(r#"<h3>{}{}</h3><div class="cells skins">{cells}</div>"#, esc(name(i)), if self.sv.own[i as usize] > 0 { "" } else { " <i>Not made yet</i>" }) }).collect();
        self.show(Sheet::Skins, &format!(r#"<div class="hd"><button class="x" data-a="studio" aria-label="Back to the Studio"><svg viewBox="0 0 24 24"><path d="M15 4l-8 8 8 8" fill="none"/></svg></button><h2>Skins</h2><span class="otv num">{OT}{}</span>{CLOSE}</div><p>New colors for your perfect forms, {} Overtones each. Looks only: a skin never makes anything stronger.</p>{rows}"#, fmt(self.sv.ot as f64), fmt(SKIN as f64)));
    }
    pub fn wear(&mut self, i: Item, k: u8) {
        if !perfect(i) || i as usize >= ITEMS { return }
        self.sv.skin[(i - GOLD) as usize] = k;
        self.sv.settle();
        forms::wear(self.sv.skin);
        self.skin = None;
        self.bought();
        self.save();
        self.cloud_soon();
        self.item_stay(i);
    }
    pub fn unlock(&mut self, i: Item, k: u8) {
        let id = (i.clamp(GOLD, ITEMS as u8 - 1) - GOLD) * 3 + k.clamp(1, 3) - 1;
        if !self.cloud.signed_in() || self.sv.ot < SKIN || self.sv.skins.contains(&id) { return }
        self.sv.ot -= SKIN;
        self.sv.skins.push(id);
        self.deed(Deed::Skin { id });
        self.cue(Cue::Perfect, -3);
        self.wear(i, k);
        self.toast(&format!("{} {} is yours.", SKINS[k as usize - 1].0, name(i)));
        crate::ui::replay("sheet", "made");
    }
    pub fn combine(&mut self, i: Item) {
        if self.home.is_some() { return }
        let was = self.sv.crew;
        let Some(down) = self.sv.plan(i) else { return };
        for h in down { if self.sv.split(h) { self.deed(Deed::Split { id: h }) } }
        let Some(used) = self.sv.cost(i) else { return };
        if !self.sv.combine(i) { return }
        self.deed(Deed::Make { tool: 0, id: i, used });
        for s in 0..SLOTS { if was[s].map(|c| c.item) != self.sv.crew[s].map(|c| c.item) && self.sv.crew[s].is_some() { self.level_flash(s) } }
        self.cue(if tier(i) >= 2 { Cue::Perfect } else { Cue::Buy }, -3);
        self.save();
        if perfect(i) { self.cloud_soon() }
        self.item_sheet(i);
        let on = self.sv.crew.iter().flatten().any(|c| c.item == i);
        self.toast(&if perfect(i) { format!("{}: a perfect form. {}", title(i), if on { "It is on the map." } else { "Place it on a circle." }) } else { format!("{} made.", title(i)) });
        crate::ui::replay("sheet", "made");
    }
    pub fn split(&mut self, i: Item) {
        if self.home.is_some() || !self.sv.split(i) { return }
        self.deed(Deed::Split { id: i });
        self.bought();
        self.save();
        self.item_sheet(i);
        self.toast(&format!("Broken down into {}.", list(&split(i).unwrap_or_default())));
    }
    pub fn place_best(&mut self) {
        for s in self.sv.place_best() { if self.sv.crew[s].is_some() { self.level_flash(s) } }
        self.bought();
        self.save();
        self.studio(0);
        self.toast("Your strongest shapes are on the map.");
    }
    // ---- notes ----
    fn writing(&mut self) -> String {
        let open = notes::open(self.sv.maps);
        self.bar = self.bar.min(open - 1);
        let w = self.sv.written();
        let pic = |n: Note| format!(r#"<canvas data-n="{n}" aria-hidden="true"></canvas>"#);
        // the next bar to come is shown, shut
        let bars: String = (0..notes::BARS.min(open + 1)).map(|b| {
            if b >= open { return format!(r#"<div class="stave shut"><span><b>Bar {}</b><i>Opens on map {}</i></span><div class="lines"></div></div>"#, b + 1, b + 1) }
            let bar = &self.sv.bars[b];
            let used = notes::used(bar);
            let written: String = bar.iter().enumerate().map(|(i, n)| format!(r#"<button style="grid-column:span {};--k:{}" data-a="unwrite" data-b="{b}" data-i="{i}" aria-label="Take {} out of bar {}">{}{}</button>"#, notes::beats(*n), hex(notes::col(*n)), notes::title(*n), b + 1, pic(*n), if notes::plus(*n) { "<u>+1</u>" } else { "" })).collect();
            let room: String = (used..notes::BEATS).map(|_| format!(r#"<button class="room" data-a="bar" data-i="{b}" aria-label="Write in bar {}">+</button>"#, b + 1)).collect();
            format!(r#"<div class="stave{}"><button data-a="bar" data-i="{b}"><b>Bar {}{}</b><i class="num">{used} of 4 beats</i></button><div class="lines">{written}{room}</div></div>"#, if b == self.bar { " on" } else { "" }, b + 1, if b == self.bar && open > 1 { ": writing here" } else { "" })
        }).collect();
        let own = &self.sv.notes;
        let mut have: Vec<Note> = (0..notes::NOTES as Note).filter(|n| own[*n as usize] > 0).collect();
        have.sort_by_key(|n| (std::cmp::Reverse(notes::grade(*n)), notes::kind(*n)));
        let cells: String = have.iter().map(|n| { let spare = own[*n as usize] - w[*n as usize]; format!(r#"<div class="cell{}" style="--k:{}"><button data-a="write" data-i="{n}" aria-label="Write {}">{}<b>{}</b><small>{}</small></button><em class="num">×{}</em>{}<button class="why" data-a="note" data-i="{n}" aria-label="About {}">?</button></div>"#, if spare == 0 { " out" } else { "" }, hex(notes::col(*n)), notes::title(*n), pic(*n), notes::spec(*n).name, if spare == 0 { "In a bar".into() } else { format!("{spare} spare") }, own[*n as usize], if notes::plus(*n) { "<u>+1</u>" } else { "" }, notes::title(*n)) }).collect();
        let ready = self.sv.mergeable();
        let strong: f64 = self.sv.music().iter().flatten().map(|n| notes::power(*n) * notes::beats(*n) as f64).sum::<f64>() * 1000.0;
        format!(r#"<h3>Your music <i class="num">Strength {}</i></h3>{bars}<div class="row" style="margin:10px 0 4px"><button class="btn alt" data-a="hear">Hear it<small>In this song’s key</small></button><button class="btn alt" data-a="compose">Write my strongest</button></div><h3>Your notes <i>Tap to write</i></h3>{}<div class="cells four">{cells}</div>{}"#, fmt(strong.round()), if ready > 0 { format!(r#"<div class="row" style="margin-bottom:10px"><button class="btn gold" data-a="mergeall">Raise all<small>{ready} kind{} ready</small></button></div>"#, if ready == 1 { "" } else { "s" }) } else { String::new() }, self.sell_link(1))
    }
    /// The bars have changed: save, let the stage know, and show them
    pub fn rewritten(&mut self, say: &str) {
        if let Some(r) = &mut self.run { if self.home.is_none() { r.music = self.sv.music() } }
        self.save();
        if matches!(self.sheet, Some(Sheet::Studio(1))) { self.studio_stay(1) }
        if !say.is_empty() { self.toast(say) }
    }
    pub fn write_note(&mut self, n: Note) {
        if n as usize >= notes::NOTES { return }
        let open = notes::open(self.sv.maps);
        // the bar being written, or else the first with room
        let Some(b) = std::iter::once(self.bar).chain(0..open).find(|b| self.sv.write(*b, n)) else {
            return self.toast(if self.sv.notes[n as usize] <= self.sv.written()[n as usize] { "All of those are already in your bars." } else { "No room for it. Tap a note in a bar to take it out first." });
        };
        self.audio.note(notes::pitch(b, (notes::used(&self.sv.bars[b]) - notes::beats(n)) as f64), notes::kind(n), 0.0);
        self.rewritten("");
    }
    pub fn unwrite(&mut self, b: usize, i: usize) { self.bar = b.min(3); self.sv.unwrite(b, i); self.rewritten("") }
    pub fn note_sheet(&mut self, n: Note) {
        self.countdown = None;
        let (k, own, w) = (notes::spec(n), self.sv.notes.clone(), self.sv.written());
        let pic = |n: Note| format!(r#"<canvas data-n="{n}" aria-hidden="true"></canvas>"#);
        let c = |n: Note| format!("--k:{}", hex(notes::col(n)));
        let next = if notes::gold(n) { String::new() } else {
            let up = n + 1;
            let (need, any) = notes::recipe(up).unwrap();
            let mut s = format!(r#"<div class="need" style="{}">{}<span><b>{}</b></span><strong class="num {}">{} / {need}</strong></div>"#, c(n), pic(n), notes::title(n), if own[n as usize] >= need { "ok" } else { "" }, own[n as usize]);
            if let Some((g, m)) = any { let have: u32 = (0..notes::KINDS).map(|k| k * notes::GRADES + g).map(|p| own[p as usize] - w[p as usize]).sum::<u32>() - if g == notes::grade(n) { need } else { 0 }.min(own[n as usize]); s += &format!(r#"<div class="need" style="--k:{}"><span class="any">Any</span><span><b>Any {m} {} notes</b><small>From your spares, whichever you have most of</small></span><strong class="num {}">{have} / {m}</strong></div>"#, hex(notes::col(g)), notes::title(g).split(' ').next().unwrap_or("").to_lowercase(), if have >= m { "ok" } else { "" }) }
            let go = notes::spend(&own, &w, up, true);
            format!(r#"<h3>Raise it to {}</h3>{s}{}"#, notes::title(up), if go.is_some() { format!(r#"<div class="row"><button class="btn gold" data-a="merge" data-i="{up}">{}</button></div>"#, if notes::gold(up) { "Raise to gold" } else { "Raise" }) } else { String::new() })
        };
        self.show(Sheet::Note(n), &format!(r#"<div class="hd"><button class="x" data-a="tab" data-i="1" aria-label="Back to your notes"><svg viewBox="0 0 24 24"><path d="M15 4l-8 8 8 8" fill="none"/></svg></button><h2>{}</h2>{CLOSE}</div><div class="big" style="{}">{}</div><p class="mid">{}.</p><dl class="facts"><dt>Length</dt><dd>{} beat{}</dd><dt>You own</dt><dd class="num">{}</dd><dt>Strength</dt><dd class="num">{}</dd><dt>{}</dt><dd>{}</dd></dl>{next}"#,
            notes::title(n), c(n), pic(n), k.what, k.beats, if k.beats == 1 { "" } else { "s" }, own[n as usize], if notes::gold(n) { "100%".into() } else { format!("{} of a golden one", share(notes::power(n))) }, if notes::gold(n) { "Golden power" } else { "Once golden" }, k.gold));
    }
    pub fn merge(&mut self, n: Note) {
        if self.home.is_some() || n as usize >= notes::NOTES { return }
        let Some(used) = notes::spend(&self.sv.notes, &self.sv.written(), n, true) else { return };
        if !self.sv.merge(n, true) { return }
        self.deed(Deed::Make { tool: 1, id: n, used });
        self.cue(if notes::tier(n) >= 2 { Cue::Perfect } else { Cue::Buy }, -3);
        self.rewritten("");
        self.note_sheet(n);
        self.toast(&if notes::gold(n) { format!("{}: {}.", notes::title(n), notes::spec(n).gold) } else { format!("{} made.", notes::title(n)) });
        crate::ui::replay("sheet", "made");
    }
    pub fn merge_all(&mut self) {
        if self.home.is_some() { return }
        let mut k = 0;
        while let Some((n, used)) = self.sv.next_merge() { if !self.sv.merge(n, true) { break } self.deed(Deed::Make { tool: 1, id: n, used }); k += 1 }
        self.cue(Cue::Perfect, -3);
        self.rewritten(&format!("{k} note{} raised.", if k == 1 { "" } else { "s" }));
    }
    /// Play the bars through once, one after another
    pub fn hear(&mut self) {
        let beat = (60.0 / self.song.map.bpm).clamp(0.3, 0.6);
        let mut at = 0.05;
        for (b, bar) in self.sv.music().iter().enumerate() {
            let mut t = 0.0;
            for n in bar { for p in notes::parts(*n) { self.audio.note(notes::pitch(b, t + p), notes::kind(*n), at + (t + p) * beat) } t += notes::beats(*n) as f64 }
            if !bar.is_empty() { at += beat * notes::BEATS as f64 }
        }
        if at < 0.1 { self.toast("Write a note in a bar first.") }
    }
    /// Show a tab again without losing the place in it
    pub fn studio_stay(&mut self, tab: u8) { let e: web_sys::Element = crate::ui::el("sheet"); let y = e.scroll_top(); self.studio(tab); e.set_scroll_top(y) }
    // ---- gear ----
    fn wardrobe(&self) -> String {
        let worn = self.sv.worn();
        let own = &self.sv.gear;
        let at = self.slot;
        let m = |p: Piece| format!(r#"<canvas data-m="{p}" aria-hidden="true"></canvas>"#);
        let c = |p: Piece| format!("--k:{}", hex(gear::col(p)));
        let slots: String = (0..gear::SLOTS).map(|s| { let a = s as f64 / 8.0 * std::f64::consts::TAU; let (x, y) = (a.sin() * 38.5, -a.cos() * 39.0); let dot = (0..gear::GRADES).any(|g| self.sv.can_forge(s as u8 * gear::GRADES + g));
            format!(r#"<button class="sock{}{}" style="left:{:.1}%;top:{:.1}%;{}" data-a="slot" data-i="{s}" aria-pressed="{}" aria-label="{}, {}"><span>{}</span>{}</button>"#, if worn[s].is_none() { " none" } else { "" }, if dot { " dot" } else { "" }, 50.0 + x, 46.5 + y, worn[s].map_or(String::new(), c), s == at, gear::NAMES[s], worn[s].map_or("empty".into(), gear::title), worn[s].map_or("<i>+</i>".into(), m), gear::NAMES[s]) }).collect();
        let first = at as u8 * gear::GRADES;
        let about = match worn[at] {
            Some(p) => {
                let next = (gear::grade(p) + 1..gear::GRADES).find(|g| !notes::plus(*g)).map(|g| at as u8 * gear::GRADES + g);
                format!(r#"<div class="worn" style="{}">{}<div><b>{}</b><small>{}{}</small></div></div><p>{}</p>{}"#, c(p), m(p), gear::NAMES[at], gear::title(p).replace(&format!(" {}", gear::NAMES[at]), ""), ", worn", gear::what(p, self.sv.clef), next.map_or(String::new(), |n| format!(r#"<p class="fine">{}: {}</p>"#, gear::title(n).split(' ').next().unwrap_or(""), if gear::gold(n) { gear::what(n, self.sv.clef) } else { gear::short(n) })))
            }
            None => format!(r#"<div class="worn" style="--k:#8a82a8">{}<div><b>{}</b><small>Nothing worn yet</small></div></div><p>{}</p>"#, m(first), gear::NAMES[at], gear::what(first, self.sv.clef)),
        };
        let clefs = if at == gear::CLEF { format!(r#"<div class="tabs" role="group" aria-label="Which clef">{}</div>"#, gear::CLEFS.iter().enumerate().map(|(i, n)| format!(r#"<button data-a="clef" data-i="{i}" aria-pressed="{}">{n}</button>"#, i == self.sv.clef)).collect::<String>()) } else { String::new() };
        // each piece of this kind, and what it could be raised to
        let cells: String = (0..gear::GRADES).rev().map(|g| first + g).filter(|p| own[*p as usize] > 0).map(|p| {
            let up = p + 1;
            let can = !gear::gold(p) && self.sv.can_forge(up);
            let (need, any) = if gear::gold(p) { (0, None) } else { notes::recipe(up % gear::GRADES).unwrap_or((0, None)) };
            let how = if gear::gold(p) { String::new() } else { format!("<small>{need}{} makes {}</small>", any.map_or(String::new(), |(g, k)| format!(" and any {k} {}", crate::forms::TIERS[notes::tier(g)].to_lowercase())), if gear::gold(up) { "gold".into() } else { gear::title(up).replace(&format!(" {}", gear::NAMES[at]), "").to_lowercase() }) };
            let inside = format!(r#"<em class="num">×{}</em>{}{}<b class="num">{}</b>{}"#, own[p as usize], if gear::plus(p) { "<u>+1</u>" } else { "" }, m(p), gear::short(p), if can { r#"<span class="tag">Raise</span>"#.to_string() } else { how });
            if can { format!(r#"<button class="cell rdy" style="{}" data-a="forge" data-i="{up}" aria-label="Raise to {}">{inside}</button>"#, c(p), gear::title(up)) } else { format!(r#"<span class="cell" style="{}">{inside}</span>"#, c(p)) }
        }).collect();
        let ready = self.sv.forgeable();
        format!(r#"<div class="ring"><canvas data-p="gyro"></canvas>{slots}</div><div class="card">{about}{clefs}</div>{}{}{}"#,
            if ready > 0 { format!(r#"<div class="row" style="margin-top:10px"><button class="btn gold" data-a="forgeall">Raise all<small>{ready} kind{} ready</small></button></div>"#, if ready == 1 { "" } else { "s" }) } else { String::new() },
            if cells.is_empty() { r#"<div class="row" style="margin-top:10px"><button class="btn alt" data-a="tool" data-i="2">Cast gear at the Foundry</button></div>"#.into() } else { format!(r#"<h3>Your {}s</h3><div class="cells">{cells}</div>"#, gear::NAMES[at]) }, self.sell_link(2))
    }
    /// Ophanim has changed what it wears
    pub fn dressed(&mut self) { if let Some(r) = &mut self.run { if self.home.is_none() { (r.worn, r.clef) = (self.sv.worn(), self.sv.clef) } } self.save() }
    pub fn forge(&mut self, p: Piece) {
        if self.home.is_some() || p as usize >= gear::PIECES { return }
        let Some(used) = self.sv.forge_cost(p) else { return };
        if !self.sv.forge(p) { return }
        self.deed(Deed::Make { tool: 2, id: p, used });
        self.slot = gear::slot(p);
        self.cue(if gear::tier(p) >= 2 { Cue::Perfect } else { Cue::Buy }, -3);
        self.dressed();
        self.studio_stay(2);
        self.toast(&format!("{} made.", gear::title(p)));
    }
    pub fn forge_all(&mut self) {
        if self.home.is_some() { return }
        let mut k = 0;
        while let Some((p, used)) = self.sv.next_forge() { if !self.sv.forge(p) { break } self.deed(Deed::Make { tool: 2, id: p, used }); k += 1 }
        self.cue(Cue::Perfect, -3);
        self.dressed();
        self.studio_stay(2);
        self.toast(&format!("{k} piece{} raised.", if k == 1 { "" } else { "s" }));
    }
    pub fn draw_gear(&mut self, n: u32) { self.pull(2, n, false, |a, got, _| a.reveal_gear(got)) }
    fn reveal_gear(&mut self, got: Vec<Piece>) {
        self.dressed();
        self.cloud_soon();
        let m = |p: Piece| format!(r#"<canvas data-m="{p}" aria-hidden="true"></canvas>"#);
        let c = |p: Piece| format!("--k:{}", hex(gear::col(p)));
        let best = got.iter().copied().max_by_key(|p| gear::grade(*p)).unwrap();
        self.slot = gear::slot(best);
        let cells: String = got.iter().enumerate().map(|(k, p)| format!(r#"<span class="cell in" style="{};--d:{}ms">{}<b>{}</b></span>"#, c(*p), k * 130, m(*p), gear::NAMES[gear::slot(*p)])).collect();
        let left = (self.sv.ot / DRAW).min(10);
        let end = got.len() * 130;
        let ready = self.sv.forgeable();
        let again = if left > 0 { format!(r#"<button class="btn alt" data-a="draw" data-n="{left}">Draw {left} more<small class="num">{OT}{}</small></button>"#, left * DRAW) } else { String::new() };
        self.show(Sheet::Reveal, &format!(r#"<div class="hd"><h2>The Foundry</h2>{CLOSE}</div><div class="big in" style="{};--d:{end}ms">{}<b>{}</b><small>{}</small></div><div class="cells five">{cells}</div><div class="in" style="--d:{}ms"><div class="row" style="margin-top:14px"><button class="btn gold" data-a="tab" data-i="2">See your gear{}</button>{again}</div></div>"#, c(best), m(best), gear::title(best), if self.sv.worn()[gear::slot(best)] == Some(best) { "Worn now".into() } else { format!("You have {}", self.sv.gear[best as usize]) }, end + 120, if ready > 0 { format!("<small>{ready} ready to raise</small>") } else { String::new() }));
        self.cue(if gear::tier(best) >= 2 { Cue::Perfect } else { Cue::Buy }, -3);
    }
    fn drawing(&self) -> String {
        let (quill, foundry) = (self.tool == 1, self.tool == 2);
        let l = if quill { &self.sv.quill } else if foundry { &self.sv.foundry } else { &self.sv.luck };
        let n = (self.sv.ot / DRAW).min(10);
        let many = n.max(2);
        let odds: String = ODDS.iter().map(|o| format!("{o}%")).chain(["Made".into()]).enumerate().map(|(i, o)| format!(r#"<span style="--k:{}"><i></i>{}<b class="num">{o}</b></span>"#, hex(TIER_COL[i]), TIERS[i])).collect();
        let kinds: String = if foundry { gear::ODDS.iter().enumerate().map(|(i, o)| format!(r#"<span><canvas data-m="{}"></canvas>{}<b class="num">{o}%</b></span>"#, i as u8 * gear::GRADES, gear::NAMES[i])).collect() } else if quill { notes::ODDS.iter().enumerate().map(|(i, o)| { let i = i as u8 * notes::GRADES; format!(r#"<span><canvas data-n="{i}"></canvas>{}<b class="num">{o}%</b></span>"#, notes::spec(i).name) }).collect() } else { KINDS.iter().enumerate().map(|(i, o)| { let i = i as u8 * GRADES; format!(r#"<span style="{}">{}{}<b class="num">{o}%</b></span>"#, col(i), pic(i), name(i)) }).collect() };
        let tool = |i: u8, svg: &str, name: &str, what: &str| format!(r#"<button class="toolc" data-a="tool" data-i="{i}" aria-pressed="{}">{svg}<b>{name}</b><span>{what}</span></button>"#, self.tool == i);
        format!(r#"<div class="tools">{}{}</div><p style="margin-bottom:12px">{}</p><div class="row"><button class="btn gold" data-a="draw" data-n="1" {}>Draw 1<small class="num">{OT}{DRAW}</small></button><button class="btn gold" data-a="draw" data-n="{many}" {}>Draw {many}<small class="num">{OT}{}</small></button></div>{}<dl class="facts"><dt>Blue or better</dt><dd class="num">within {}</dd><dt>Purple</dt><dd class="num">within {}</dd></dl><h3>Chances in each draw</h3><div class="odds">{odds}</div><div class="odds{}">{kinds}</div><p class="fine">Gold is never drawn, only made. Finish any song for 10 Overtones, won or lost. A rank cleared for the first time gives 10 more, a trial 50 more, and Rebirth 200. Each week’s league pays 50 to 1,500 by place.</p>"#,
            tool(0, COMPASS, "The Compass", "Draws shapes"), tool(1, QUILL, "The Quill", "Writes notes") + &tool(2, FOUNDRY, "The Foundry", "Casts gear"),
            if foundry { if l.pulls == 0 { "Eight musical markings for Ophanim to wear." } else { "Gear for Ophanim\u{2019}s eight slots." } } else if quill { if l.pulls == 0 { "Notes fight beside your shapes. The chorus sends them out." } else { "Six kinds of note for your bars." } } else if l.pulls == 0 { "Five draws to welcome you. At least two will be Circles." } else if n == 0 { "Finish a song and you have another draw." } else { "Circles, lines, triangles, squares and pentagons." },
            if n < 1 { "disabled" } else { "" }, if n < 2 { "disabled" } else { "" }, many * DRAW, if quill || foundry { String::new() } else { self.buying() },
            left(BLUE_BY, l.blue), left(PURPLE_BY, l.purple), if foundry { " eight" } else if quill { " six" } else { "" })
    }
    pub fn draw_notes(&mut self, n: u32) { self.pull(1, n, false, |a, got, _| a.reveal_notes(got)) }
    fn reveal_notes(&mut self, got: Vec<Note>) {
        self.rewritten("");
        self.cloud_soon();
        let pic = |n: Note| format!(r#"<canvas data-n="{n}" aria-hidden="true"></canvas>"#);
        let c = |n: Note| format!("--k:{}", hex(notes::col(n)));
        let best = got.iter().copied().max_by_key(|n| (notes::grade(*n), notes::beats(*n))).unwrap();
        let cells: String = got.iter().enumerate().map(|(k, i)| format!(r#"<span class="cell in" style="{};--d:{}ms">{}<b>{}</b></span>"#, c(*i), k * 130, pic(*i), notes::spec(*i).name)).collect();
        let left = (self.sv.ot / DRAW).min(10);
        let end = got.len() * 130;
        let ready = self.sv.mergeable();
        let again = if left > 0 { format!(r#"<button class="btn alt" data-a="draw" data-n="{left}">Draw {left} more<small class="num">{OT}{}</small></button>"#, left * DRAW) } else { String::new() };
        self.show(Sheet::Reveal, &format!(r#"<div class="hd"><h2>The Quill</h2>{CLOSE}</div><div class="big in" style="{};--d:{end}ms">{}<b>{}</b><small>{}</small></div><div class="cells five">{cells}</div><div class="in" style="--d:{}ms">{}<div class="row" style="margin-top:14px"><button class="btn gold" data-a="tab" data-i="1">See your music{}</button>{again}</div></div>"#, c(best), pic(best), notes::title(best), match self.sv.notes[best as usize] { 1 => "Your first".into(), n => format!("You have {n}") }, end + 120, "", if ready > 0 { format!("<small>{ready} ready to raise</small>") } else { String::new() }));
        self.cue(if notes::tier(best) >= 2 { Cue::Perfect } else { Cue::Buy }, -3);
        // the new notes, as a little run
        for (k, n) in got.iter().enumerate() { self.audio.note(5 + k as i32 % 8, notes::kind(*n), k as f64 * 0.13) }
    }
    pub fn draw_shapes(&mut self, n: u32) { self.pull(0, n, false, |a, got, could| a.reveal_shapes(got, could)) }
    /// Buy with starlight instead of Overtones
    pub fn buy_shapes(&mut self, n: u32) {
        let n = n.clamp(1, 10);
        if self.sv.gold < STARS * n as f64 { return self.toast(&format!("{} more starlight to go.", fmt((STARS * n as f64 - self.sv.gold).ceil()))) }
        self.pull(0, n, true, |a, got, could| a.reveal_shapes(got, could))
    }
    /// As many as there is starlight for, up to ten
    fn afford(&self) -> u32 { (self.sv.gold / STARS).min(10.0) as u32 }
    fn buying(&self) -> String {
        let many = self.afford().max(2);
        let b = |n: u32| format!(r#"<button class="btn alt" data-a="buy" data-n="{n}">Buy {n}<small class="num">{STAR}{}</small></button>"#, fmt(STARS * n as f64));
        format!(r#"<h3>Or with starlight</h3><div class="row">{}{}</div><button class="btn alt keep" data-a="keep" aria-pressed="{}">Auto saves up for a shape<small>{}</small></button>"#, b(1), b(many), self.sv.set.keep, if self.sv.set.keep { format!("On. Levels leave {} starlight unspent", fmt(STARS)) } else { "Off. Auto-level spends it all on levels".into() })
    }
    // ---- selling ----
    /// How many spares a tool has, for the button that leads to selling them
    fn sell_link(&self, tool: u8) -> String { let n: u32 = self.sv.spares(tool).iter().sum(); if n == 0 { String::new() } else { format!(r#"<div class="row" style="margin-top:14px"><button class="btn alt" data-a="sellers" data-i="{tool}">Sell spares<small class="num">{n} spare</small></button></div>"#) } }
    pub fn sell_sheet(&mut self, tool: u8) {
        if self.home.is_some() { return }
        self.countdown = None;
        let tool = tool.min(2);
        let spare = self.sv.spares(tool);
        let sign = if tool == 0 { STAR } else { OT };
        let mut have: Vec<u8> = (0..spare.len() as u8).filter(|i| spare[*i as usize] > 0).collect();
        have.sort_by(|a, b| price(tool, *b).total_cmp(&price(tool, *a)).then(a.cmp(b)));
        let bulk: String = (0..4).filter_map(|t| {
            let (n, pay) = have.iter().filter(|i| tier_of(tool, **i) == t).fold((0, 0.0), |s, i| (s.0 + spare[*i as usize], s.1 + price(tool, *i) * spare[*i as usize] as f64));
            (n > 0).then(|| format!(r#"<button class="btn alt" style="border-color:{}" data-a="selltier" data-i="{tool}" data-k="{t}">All {}<small class="num">{n} for {sign}{}</small></button>"#, hex(TIER_COL[t]), TIERS[t].to_lowercase(), fmt(pay)))
        }).collect();
        let rows: String = have.iter().map(|i| { let n = spare[*i as usize]; let (c, art, t) = match tool { 0 => (forms::col(*i), pic(*i), title(*i).to_string()), 1 => (notes::col(*i), format!(r#"<canvas data-n="{i}"></canvas>"#), notes::title(*i)), _ => (gear::col(*i), format!(r#"<canvas data-m="{i}"></canvas>"#), gear::title(*i)) };
            let b = |k: u32, w: &str| format!(r#"<button class="btn alt" data-a="sell" data-b="{tool}" data-i="{i}" data-n="{k}">{w}<small class="num">{sign}{}</small></button>"#, fmt(price(tool, *i) * k as f64));
            format!(r#"<div class="need sale" style="--k:{}">{art}<span><b>{t}</b><small>{n} spare</small></span>{}{}</div>"#, hex(c), b(1, "Sell 1"), if n > 1 { b(n, "All") } else { String::new() }) }).collect();
        self.show(Sheet::Sell(tool), &format!(r#"<div class="hd"><button class="x" data-a="tab" data-i="{tool}" aria-label="Back to the Studio"><svg viewBox="0 0 24 24"><path d="M15 4l-8 8 8 8" fill="none"/></svg></button><h2>Sell</h2><span class="otv num">{sign}{}</span>{CLOSE}</div><p>{}</p>{}"#, fmt(if tool == 0 { self.sv.gold.floor() } else { self.sv.ot as f64 }),
            ["Shapes sell for starlight. Only spares are listed, never what is on the map.", "Notes sell for Overtones. Only spares are listed, never what is written in your bars.", "Gear sells for Overtones. Only spares are listed, never what Ophanim is wearing."][tool as usize],
            if have.is_empty() { "<p>Nothing spare to sell.</p>".into() } else { format!(r#"{}<h3>One kind at a time</h3>{rows}"#, if bulk.is_empty() { String::new() } else { format!(r#"<div class="bulk">{bulk}</div>"#) }) }));
    }
    fn let_go(&mut self, tool: u8, what: &[(u8, u32)]) {
        if self.home.is_some() { return }
        let (mut pay, mut k) = (0.0, 0);
        for (i, n) in what { if let Some(p) = self.sv.sell(tool, *i, *n) { pay += p; k += n; self.deed(Deed::Sell { tool, id: *i, count: *n }) } }
        if k == 0 { return }
        self.cue(Cue::Buy, -3);
        self.bought();
        self.save();
        self.cloud_soon();
        let e: web_sys::Element = crate::ui::el("sheet");
        let y = e.scroll_top();
        self.sell_sheet(tool);
        e.set_scroll_top(y);
        self.toast(&format!("Sold {k} for {} {}.", fmt(pay), if tool == 0 { "starlight" } else { "Overtones" }));
    }
    pub fn sell(&mut self, tool: u8, i: u8, n: u32) { let n = n.min(self.sv.spares(tool).get(i as usize).copied().unwrap_or(0)); self.let_go(tool, &[(i, n)]) }
    /// Every spare of one colour
    pub fn sell_tier(&mut self, tool: u8, t: usize) {
        if t > 3 { return }
        let what: Vec<(u8, u32)> = self.sv.spares(tool).into_iter().enumerate().map(|(i, n)| (i as u8, n)).filter(|(i, n)| *n > 0 && tier_of(tool, *i) == t).collect();
        self.let_go(tool, &what)
    }
    fn reveal_shapes(&mut self, got: Vec<Item>, could: Vec<bool>) {
        self.cloud_soon();
        let best = got.iter().copied().max_by(|a, b| power(*a).total_cmp(&power(*b))).unwrap();
        let cells: String = got.iter().enumerate().map(|(k, i)| format!(r#"<span class="cell in" style="{};--d:{}ms">{}<b>{}</b></span>"#, col(*i), k * 130, pic(*i), name(*i))).collect();
        let new = (0..ITEMS as u8).filter(|i| !could[*i as usize] && can(&self.sv.own, *i)).max_by(|a, b| power(*a).total_cmp(&power(*b)));
        let more = new.map_or(String::new(), |i| format!(r#"<h3>You can make</h3><button class="need" style="{}" data-a="item" data-i="{i}">{}<span><b>{}</b><small>From {}</small></span><span class="tag">Open</span></button>"#, col(i), pic(i), title(i), list(&self.sv.cost(i).unwrap_or_default())));
        let left = (self.sv.ot / DRAW).min(10);
        let end = got.len() * 130;
        let again = if left > 0 { format!(r#"<button class="btn alt" data-a="draw" data-n="{left}">Draw {left} more<small class="num">{OT}{}</small></button>"#, left * DRAW) } else { String::new() };
        let can = self.afford();
        let again = if can > 0 { again + &format!(r#"<button class="btn alt" data-a="buy" data-n="{can}">Buy {can} more<small class="num">{STAR}{}</small></button>"#, fmt(STARS * can as f64)) } else { again };
        self.show(Sheet::Reveal, &format!(r#"<div class="hd"><h2>The Compass</h2>{CLOSE}</div><div class="big in" style="{};--d:{end}ms">{}<b>{}</b><small>{}</small></div><div class="cells five">{cells}</div><div class="in" style="--d:{}ms">{more}<div class="row" style="margin-top:14px"><button class="btn gold" data-a="studio">Done</button>{again}</div></div>"#, col(best), pic(best), title(best), match self.sv.own[best as usize] { 1 => "Your first".into(), n => format!("You have {n}") }, end + 120));
        self.cue(if tier(best) >= 2 { Cue::Perfect } else { Cue::Buy }, -3);
    }
}
fn left(by: u32, since: u32) -> String { let n = by.saturating_sub(since).max(1); if n == 1 { "the next draw".into() } else { format!("{n} draws") } }
