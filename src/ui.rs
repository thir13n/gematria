//! Menus, the timeline and input.
use crate::app::{app, fmt, times, Drag, Pan, hidden, mmss, now, own_song, window, App, Song, BAND_COL};
use crate::art::{build, PALETTES};
use crate::save::{Save, Settings};
use crate::sim::*;
use crate::talents::{branches, gyro_cost, Branch, GYRO};
use std::rc::Rc;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Sheet { Slot(usize), Hire { slot: usize, swap: bool }, Gyro, Setlist, Pause, Rebirth, Results }
pub struct Port { pub canvas: HtmlCanvasElement, pub ctx: CanvasRenderingContext2d, pub w: f32, pub h: f32, /// None is the Ophanim
    pub shape: Option<Shape>, pub lvl: u32, pub tal: [u8; 3] }

// ---- small DOM helpers ----
pub fn doc() -> Document { window().document().unwrap() }
pub fn el<T: JsCast>(id: &str) -> T { doc().get_element_by_id(id).unwrap_or_else(|| panic!("no #{id}")).unchecked_into() }
pub fn text(id: &str, v: &str) { if let Some(e) = doc().get_element_by_id(id) { e.set_text_content(Some(v)) } }
pub fn css_var(k: &str, c: u32) { let _ = doc().document_element().unwrap().unchecked_into::<HtmlElement>().style().set_property(k, &format!("#{c:06x}")); }
pub fn progress(v: f64) { let _ = el::<HtmlElement>("lb").style().set_property("transform", &format!("scaleX({v})")); }
pub fn loading(t: Option<&str>) { el::<HtmlElement>("load").set_hidden(t.is_none()); if let Some(t) = t { text("lt", t); progress(0.0) } }
/// Show on the button whether a tap zooms in or out
pub fn zoomed(on: bool) { let b: Element = el("bZoom"); if b.class_list().contains("in") != on { let _ = b.class_list().toggle_with_force("in", on); let _ = b.set_attribute("aria-label", if on { "Show the whole map" } else { "Zoom in" }); } }
pub fn shown(id: &str, on: bool) { let b: HtmlElement = el(id); if b.hidden() == on { b.set_hidden(!on) } }
pub fn pressed(id: &str, on: bool) { let _ = el::<Element>(id).set_attribute("aria-pressed", if on { "true" } else { "false" }); }
pub fn speed(v: u32) { text("spd", &format!("{v}×")); let b: Element = el("bSpeed"); let _ = b.set_attribute("aria-label", &format!("Game speed {v} times. Tap to change")); let _ = b.class_list().toggle_with_force("fast", v > 1); }
pub fn replay(id: &str, class: &str) { let e: HtmlElement = el(id); let _ = e.class_list().remove_1(class); let _ = e.offset_width(); let _ = e.class_list().add_1(class); }
pub fn chorus(fill: f64, full: bool, on: bool) {
    let e: HtmlElement = el("cho");
    if let Some(i) = e.first_element_child() { let _ = i.unchecked_into::<HtmlElement>().style().set_property("transform", &format!("scaleX({fill:.3})")); }
    let _ = e.class_list().toggle_with_force("full", full);
    let _ = e.class_list().toggle_with_force("on", on);
}
pub async fn sleep(ms: i32) {
    let p = js_sys::Promise::new(&mut |r, _| { let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&r, ms); });
    let _ = wasm_bindgen_futures::JsFuture::from(p).await;
}
fn esc(s: &str) -> String { s.chars().map(|c| if "&<>\"'".contains(c) { format!("&#{};", c as u32) } else { c.to_string() }).collect() }
fn ctx2d(c: &HtmlCanvasElement) -> CanvasRenderingContext2d { c.get_context("2d").unwrap().unwrap().unchecked_into() }
fn fit_canvas(c: &HtmlCanvasElement) -> (f64, f64, f64) {
    let d = window().device_pixel_ratio().min(2.0);
    let (w, h) = (c.client_width().max(1) as f64, c.client_height().max(1) as f64);
    c.set_width((w * d) as u32);
    c.set_height((h * d) as u32);
    (w, h, d)
}
fn hex(c: u32) -> String { format!("#{c:06x}") }

pub fn timeline(bars: &[(f32, usize)], bosses: &[f64], at: f64) {
    let c: HtmlCanvasElement = el("tl");
    let (w, h) = (c.client_width() as f64, c.client_height() as f64);
    if w < 1.0 { return }
    let d = window().device_pixel_ratio().min(2.0);
    if c.width() != (w * d) as u32 || c.height() != (h * d) as u32 { fit_canvas(&c); }
    let x = ctx2d(&c);
    let _ = x.set_transform(d, 0.0, 0.0, d, 0.0, 0.0);
    x.clear_rect(0.0, 0.0, w, h);
    let mut last = (9, 0.0);
    for (i, (e, b)) in bars.iter().enumerate() {
        let past = (i as f64 * 4.0) < at * w;
        let al = if past { 1.0 } else { 0.42 };
        if last != (*b, al) { x.set_fill_style_str(&BAND_COL.get(*b).map_or("#cbc2e6".into(), |c| hex(*c))); x.set_global_alpha(al); last = (*b, al) }
        let bh = 3.0 + *e as f64 * (h - 15.0);
        x.fill_rect(i as f64 * 4.0, h - bh, 3.0, bh);
    }
    x.set_global_alpha(1.0);
    for b in bosses {
        let p = b * w;
        x.begin_path();
        x.move_to(p, 0.8); x.line_to(p + 6.0, 6.8); x.line_to(p, 12.8); x.line_to(p - 6.0, 6.8);
        x.close_path();
        x.set_fill_style_str("#ff2f6d");
        x.fill();
        x.set_stroke_style_str("#fff");
        x.set_line_width(1.4);
        x.stroke();
    }
    x.set_fill_style_str("#fff");
    x.fill_rect(at * w - 1.0, 0.0, 2.0, h);
}
fn thumb(c: &HtmlCanvasElement, s: &Song) {
    let (w, h, d) = fit_canvas(c);
    let x = ctx2d(c);
    let _ = x.scale(d, d);
    let p = &PALETTES[s.pal];
    x.set_fill_style_str(&hex(p.g));
    x.fill_rect(0.0, 0.0, w, h);
    if let Ok(g) = x.create_radial_gradient(w * 0.7, h * 0.5, 0.0, w * 0.7, h * 0.5, w * 0.7) { let _ = g.add_color_stop(0.0, &hex(p.h)); let _ = g.add_color_stop(1.0, &hex(p.g)); x.set_fill_style_canvas_gradient(&g); x.fill_rect(0.0, 0.0, w, h) }
    let (cx, cy, r) = (w - h * 0.62, h * 0.5, h * 0.6);
    x.begin_path();
    for s in build(p.fig).subs { for (i, (a, b)) in s.iter().enumerate() { let (a, b) = (cx + *a as f64 * r, cy + *b as f64 * r); if i == 0 { x.move_to(a, b) } else { x.line_to(a, b) } } }
    x.set_stroke_style_str(&hex(p.c));
    x.set_shadow_color(&hex(p.c));
    x.set_shadow_blur(9.0 * d);
    x.set_line_width(1.1);
    x.stroke();
    x.set_shadow_blur(0.0);
    x.set_global_alpha(0.5);
    x.set_fill_style_str(&hex(p.c));
    let n = 64.0;
    for i in 0..64 { let e = s.map.e[(i as f64 / n * s.map.e.len() as f64) as usize] / 99.0; let bh = h * (0.03 + 0.17 * e); x.fill_rect(i as f64 * w / n + 1.0, h - bh, w / n - 2.0, bh) }
}

const STAR: &str = r#"<svg class="star" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 1l3 8 8 3-8 3-3 8-3-8-8-3 8-3z"/></svg>"#;
const CLOSE: &str = r#"<button class="x" data-a="close" aria-label="Close"><svg viewBox="0 0 24 24"><path d="M5 5l14 14M19 5L5 19"/></svg></button>"#;
const BANDS: [&str; 3] = ["bass", "mids", "treble"];
fn cost_n(l: u32, n: u32) -> f64 { (0..n).map(|i| lvl_cost(l + i)).sum() }
fn max_n(l: u32, gold: f64) -> u32 { let (mut n, mut c) = (0, 0.0); while n < 500 && c + lvl_cost(l + n) <= gold { c += lvl_cost(l + n); n += 1 } n }

/// Three branches, each a button for its next rank. `price` is what the button says it costs; None when it cannot be taken.
fn branch_cards(all: &[Branch; 3], have: [u8; 3], can: impl Fn(usize) -> bool, price: &str, locked: impl Fn(usize) -> Option<&'static str>) -> String {
    all.iter().enumerate().map(|(i, b)| {
        let k = have[i] as usize;
        let pips: String = (0..3).map(|j| format!("<i{}></i>", if j < k { " class=\"on\"" } else { "" })).collect();
        let now = if k > 0 { format!("<span class=\"now\">{}.</span>", b.ranks[k - 1]) } else { String::new() };
        let next = if k == 3 { "<em>Complete</em>".into() } else if let Some(l) = locked(i) { format!("<em>{l}</em>") } else { format!("<span><em>Next:</em> {}.</span>", b.ranks[k]) };
        let cost = if k == 3 || locked(i).is_some() { String::new() } else { format!("<small class=\"num\">{price}</small>") };
        format!(r#"<button class="tal" data-a="tal" data-i="{i}" aria-label="{}, rank {k} of 3" {}><b>{}</b><span class="pips">{pips}</span>{now}{next}{cost}</button>"#, b.name, if can(i) && k < 3 && locked(i).is_none() { "" } else { "disabled" }, b.name)
    }).collect()
}

impl App {
    fn show(&mut self, s: Sheet, html: &str) {
        let e: HtmlElement = el("sheet");
        self.sheet = Some(s);
        e.set_inner_html(html);
        self.ports.clear();
        let q = e.query_selector_all("canvas[data-p]").unwrap();
        for i in 0..q.length() {
            let c: HtmlCanvasElement = q.item(i).unwrap().unchecked_into();
            let (w, h, _) = fit_canvas(&c);
            let shape = c.get_attribute("data-p").and_then(|p| p.parse::<usize>().ok()).map(|i| Shape::ALL[i]);
            let lvl = c.get_attribute("data-l").and_then(|l| l.parse().ok()).unwrap_or(0);
            let tal = match s { Sheet::Slot(i) => self.sv.crew[i].map_or([0; 3], |c| c.tal), _ => [0; 3] };
            self.ports.push(Port { tal, ctx: ctx2d(&c), canvas: c, w: w as f32, h: h as f32, shape, lvl });
        }
        let _ = e.class_list().add_1("on");
        let _ = el::<Element>("veil").class_list().add_1("on");
        let _ = el::<Element>("hud").set_attribute("inert", "");
        if let Some(h) = e.query_selector("h2").unwrap() { let _ = e.set_attribute("aria-label", &h.text_content().unwrap_or_default()); }
        e.set_scroll_top(0);
        let _ = e.focus();
    }
    pub fn close(&mut self) {
        let Some(was) = self.sheet.take() else { return };
        self.ports.clear();
        self.countdown = None;
        let _ = el::<Element>("sheet").class_list().remove_1("on");
        let _ = el::<Element>("veil").class_list().remove_1("on");
        let _ = el::<Element>("hud").remove_attribute("inert");
        // turning Rebirth down from the results goes on to the next song
        if was == Sheet::Rebirth && self.ended { if let Some(n) = self.next.clone() { self.play(n, None) } return }
        if matches!(was, Sheet::Pause | Sheet::Rebirth) && self.paused { self.resume() }
    }
    pub fn slot_sheet(&mut self, i: usize) {
        let Some(c) = self.sv.crew[i] else { return self.hire_sheet(i, false) };
        let k = c.id.spec();
        self.texts.remove("ub");
        self.texts.remove("sl");
        self.texts.remove("sd");
        self.texts.remove("tal");
        self.show(Sheet::Slot(i), &format!(r#"<div class="hd"><h2>{}</h2>{CLOSE}</div><div class="pf"><canvas data-p="{}" data-l="{}"></canvas><div><p>{}. {}.</p><dl><dt>Plays</dt><dd>{}</dd><dt>Level</dt><dd id="sl" class="num"></dd><dt>Damage</dt><dd id="sd" class="num"></dd><dt>Strong on</dt><dd>{} and {}</dd></dl></div></div><div class="row" id="ub"></div><div id="tal"></div><div class="row" style="margin-top:14px"><button class="btn alt" data-a="move">Move<small>Or drag it on the stage</small></button><button class="btn alt" data-a="swap">Swap shape<small>Keeps level, not talents</small></button></div>"#,
            k.name, c.id as usize, c.lvl, k.sub, k.what, k.rhythm, BANDS[k.band], ["Flats", "Discords", "Sharps"][k.band]));
        self.refresh_prices();
    }
    /// Replace a block of buttons only when it has changed, keeping the keyboard where it was
    fn fill(&mut self, id: &'static str, html: String) {
        if self.texts.get(id) == Some(&html) { return }
        let Some(row) = doc().get_element_by_id(id) else { return };
        let at = doc().active_element().and_then(|f| (0..row.children().length()).find(|k| row.children().item(*k).as_ref() == Some(&f)));
        row.set_inner_html(&html);
        if let Some(e) = at.and_then(|k| row.children().item(k)) { let _ = e.unchecked_into::<HtmlElement>().focus(); }
        self.texts.insert(id, html);
    }
    /// Keep prices and buttons current while a sheet is open
    pub fn refresh_prices(&mut self) {
        match self.sheet {
            Some(Sheet::Slot(i)) => {
                let Some(c) = self.sv.crew[i] else { return };
                let gold = self.sv.gold;
                let m = max_n(c.lvl, gold);
                self.put("sl", format!("{}{}", c.lvl, if c.lvl % 10 == 9 { " (next level: \u{d7}1.6)" } else { "" }));
                let lent = blessing(&self.sv.crew, &self.lay, i);
                let note = if c.id == Shape::Tree { format!(", lends +{:.0}%", aura(c.lvl) * 100.0) } else if lent > 0.0 { format!(" (+{:.0}% from a Tree)", lent * 100.0) } else { String::new() };
                self.put("sd", format!("{} a hit{note}", fmt((c.id.spec().dmg * lvl_dmg(c.lvl) * self.sv.mult() * (1.0 + blessing(&self.sv.crew, &self.lay, i))).round())));
                let b = |n: u32, t: String| { let q = cost_n(c.lvl, n.max(1)); format!(r#"<button class="btn gold" data-a="up" data-n="{n}" {}>{t}<small class="num">{STAR}{}</small></button>"#, if n < 1 || q > gold { "disabled" } else { "" }, fmt(q)) };
                let free = c.unspent();
                let head = if c.points() == 0 { format!("First point at level {}", crate::talents::LEVELS_PER_POINT) } else if free > 0 { format!("{free} point{} to spend", if free == 1 { "" } else { "s" }) } else if c.points() == 9 { "All points spent".into() } else { format!("Next point at level {}", (c.points() + 1) * crate::talents::LEVELS_PER_POINT) };
                let reset = if c.tal == [0; 3] { "" } else { r#"<button class="lnk" data-a="reset">Reset talents, free</button>"# };
                self.fill("tal", format!(r#"<div class="th"><h3>Talents</h3><span{}>{head}</span></div>{}{reset}"#, if free > 0 { " class=\"hot\"" } else { "" }, branch_cards(branches(c.id), c.tal, |_| free > 0, "1 point", |_| None)));
                let html = b(1, "+1 level".into()) + &b(10, "+10".into()) + &b(m, if m > 1 { format!("Max +{m}") } else { "Max".into() });
                self.fill("ub", html);
            }
            Some(Sheet::Hire { swap, .. }) => {
                let ok = swap || self.sv.gold >= hire_cost(self.sv.hired());
                let q = doc().query_selector_all("#sheet .who").unwrap();
                for i in 0..q.length() { let _ = q.item(i).unwrap().unchecked_into::<Element>().toggle_attribute_with_force("disabled", !ok); }
            }
            Some(Sheet::Gyro) => {
                let _ = el::<Element>("hb").toggle_attribute_with_force("disabled", self.sv.gold < heart_cost(self.sv.heart));
                let have = self.sv.gyro;
                let cost = gyro_cost(have.iter().map(|g| *g as u32).sum());
                let ok = self.sv.gold >= cost;
                self.fill("tal", format!(r#"<div class="th"><h3>Tuning</h3><span>Perfect notes answer the malformed</span></div>{}"#, branch_cards(&GYRO, have, |_| ok, &format!("{STAR}{}", fmt(cost)), |i| (i > 0 && have[0] == 0).then_some("Opens with Perfect pitch"))));
            }
            _ => {}
        }
    }
    fn hire_sheet(&mut self, slot: usize, swap: bool) {
        let c = hire_cost(self.sv.hired());
        let cards: String = Shape::ALL.iter().enumerate().map(|(i, s)| { let k = s.spec(); format!(r#"<button class="who" data-a="hire" data-id="{i}"><canvas data-p="{i}"></canvas><b>{}</b><em>{}</em>{}. Strong on {}.</button>"#, k.name, k.rhythm, k.what, BANDS[k.band]) }).collect();
        let note = if swap { "The level stays. Talents start over.".into() } else if c > 0.0 { format!(r#"Costs <b class="num" style="color:var(--gold)">{} starlight</b>. Each new circle costs more."#, fmt(c)) } else { "Your first shape is free.".into() };
        self.show(Sheet::Hire { slot, swap }, &format!(r#"<div class="hd"><h2>{}</h2>{CLOSE}</div><p>{note}</p><div class="crew">{cards}</div>"#, if swap { "Swap in" } else { "Draw which shape?" }));
        self.refresh_prices();
    }
    pub fn gyro_sheet(&mut self) {
        self.texts.remove("tal");
        self.show(Sheet::Gyro, &format!(r#"<div class="hd"><h2>Ophanim</h2>{CLOSE}</div><div class="pf"><canvas data-p="gyro"></canvas><div><p>Wheels within wheels, around an eye that never loses the song. While they turn, the tone holds. Malformed notes that reach them knock them off balance.</p><dl><dt>Balance</dt><dd class="num">{} health</dd><dt>Followers</dt><dd class="num">{}, damage ×{}</dd></dl></div></div><div class="row"><button class="btn gold" id="hb" data-a="heart">+6 health<small class="num">{STAR}{}</small></button></div><div id="tal"></div>"#,
            20 + 6 * (self.sv.heart - 1), fmt(self.sv.fans), times(self.sv.mult()), fmt(heart_cost(self.sv.heart))));
        self.refresh_prices();
    }
    fn setlist(&mut self) {
        let songs = self.songs.clone();
        let cards: String = songs.iter().enumerate().map(|(i, s)| {
            let locked = i > self.sv.un;
            let line = if locked { format!("Clear {} to open", songs[i - 1].title()) } else { let rank = self.sv.rank(s.id).cur; format!("Map {} \u{b7} Rank {rank}{} \u{b7} {} BPM \u{b7} {}", crate::maps::step(rank) + 1, if is_trial(rank) { " trial" } else { "" }, s.map.bpm.round(), mmss(s.map.dur)) };
            format!(r#"<button class="song" data-a="song" data-i="{i}" {} aria-current="{}"><canvas data-t="{i}"></canvas><span><b class="hz num" style="color:{}">{} Hz</b><b>{}</b><span class="sd">{}</span><span class="m num">{line}</span></span></button>"#,
                if locked { "disabled" } else { "" }, !self.ended && Rc::ptr_eq(s, &self.song), hex(PALETTES[s.pal].c), s.hz, s.title(), s.said)
        }).collect();
        let credits: String = songs.iter().map(|s| format!("<li>{}, {}</li>", s.name, s.by)).collect();
        self.show(Sheet::Setlist, &format!(r#"<div class="hd"><h2>Setlist</h2>{CLOSE}</div>{cards}
<label class="file"><h3>Play your own song</h3><p>It is read on this device and never uploaded. Its key is nudged to the nearest of the nine tones, which changes the speed slightly. Turn that off under Pause.</p><input type="file" id="own" accept="audio/*"></label>
<details><summary>About the tones</summary><p>174, 285, 396, 417, 528, 639, 741, 852 and 963 Hz are the “solfeggio frequencies” of sound-healing circles. The meanings are that tradition’s, not proven medicine. In gematria’s digit sums every one reduces to 3, 6 or 9. Each song’s home note, drone and bowl sit on its tone.</p></details>
<details><summary>Music credits</summary><p>All nine tracks are CC0 (public domain), retuned here with an added drone and singing bowl. From the <a href="https://github.com/SoundSafari/CC0-1.0-Music">SoundSafari CC0 music collection</a>, first released on <a href="https://freemusicarchive.org">Free Music Archive</a>.</p><ul>{credits}</ul></details>"#));
        let q = doc().query_selector_all("#sheet canvas[data-t]").unwrap();
        for i in 0..q.length() { thumb(&q.item(i).unwrap().unchecked_into(), &songs[i as usize]) }
    }
    pub fn results(&mut self, win: bool, next: Rc<Song>, news: &str) {
        let r = self.run.as_ref().unwrap();
        let mut by: Vec<(Shape, f64)> = vec![];
        for (c, d) in self.sv.crew.iter().zip(r.dealt) { if let Some(c) = c { match by.iter_mut().find(|b| b.0 == c.id) { Some(b) => b.1 += d, None => by.push((c.id, d)) } } }
        by.sort_by(|a, b| b.1.total_cmp(&a.1));
        let gy = r.by_gyro;
        let top = by.first().map_or(1.0, |b| b.1.max(1.0)).max(gy);
        let bars: String = by.iter().map(|(s, v)| format!(r#"<div>{}<i style="width:{:.1}%;background:{}"></i></div>"#, s.spec().name, v / top * 100.0, hex(s.spec().col))).chain((gy > 0.0).then(|| format!(r#"<div>Perfect notes<i style="width:{:.1}%;background:#ffcf5c"></i></div>"#, gy / top * 100.0))).collect();
        let (name, rank, earned, kills, best) = (esc(self.song.title()), r.rank, r.earned + self.bonus, r.kills, r.best);
        let cur = self.sv.rank(self.song.id).cur;
        let same = Rc::ptr_eq(&next, &self.song);
        let html = format!(r#"<div class="hd"><h2>{}</h2></div><p>{} {news}</p><div class="stats num"><div><b>{}</b>starlight</div><div><b>{kills}</b>notes resolved</div><div><b>{best}</b>best streak</div></div><div class="bars">{bars}</div>{}<div class="row"><button class="btn" data-a="next">{}<small id="cd" class="num"></small></button>{}<button class="btn alt" data-a="set">Setlist</button></div>"#,
            if win { "In perfect tune" } else { "The tone was lost" },
            if win && is_trial(rank) { format!("You cleared the rank {rank} trial on {name}.") } else if win { format!("{name} cleared at rank {rank}.") } else if is_trial(rank) { format!("The rank {rank} trial holds. Level up and take it again.") } else { format!("{name} {} rank {cur}. Level up and take it again.", if cur < rank { "drops to" } else { "stays at" }) },
            fmt(earned),
            if let Some(k) = self.sv.ready() { format!(r#"<div class="row" style="margin-bottom:10px"><button class="btn gold" data-a="rebirth">Rebirth<small>Damage ×{}, on to map {}</small></button></div>"#, times(self.sv.rebirth_gain(k).1), k + 1) } else { String::new() },
            if !same { format!("Next: {}", esc(next.title())) } else if win { format!("Play rank {cur}") } else { "Try again".into() },
            if same { String::new() } else { format!(r#"<button class="btn alt" data-a="again">Same song, rank {cur}</button>"#) });
        self.texts.remove("cd");
        self.show(Sheet::Results, &html);
        self.next = Some(next);
        self.countdown = Some(if win && is_trial(rank) && self.sv.ready().is_some() { 30.0 } else { 8.0 });
    }
    pub fn rebirth_sheet(&mut self) {
        let Some(to) = self.sv.ready() else { return };
        self.paused = true;
        let _ = self.audio.el.pause();
        let (f, mult) = self.sv.rebirth_gain(to);
        let i = self.songs.iter().position(|s| Rc::ptr_eq(s, &self.song)).map_or(0, |i| (i + 1) % (self.sv.un + 1));
        let gold = legacy(to, self.songs[i].pay, mult);
        self.show(Sheet::Rebirth, &format!(r#"<div class="hd"><h2>Rebirth</h2>{CLOSE}</div><div class="pf"><canvas data-p="gyro"></canvas><div><p>Let the geometry dissolve, and begin map {} far stronger.</p><dl><dt>Damage</dt><dd class="num">×{} → <b style="color:var(--gold)">×{}</b></dd><dt>Followers</dt><dd class="num">+{}</dd><dt>Begin with</dt><dd class="num">{} starlight</dd><dt>All songs</dt><dd class="num">start at rank {}</dd></dl></div></div><p>You keep your followers and open songs. Shapes, levels, talents, tuning and starlight are let go.</p><div class="row"><button class="btn gold" data-a="reborn">Begin map {}</button><button class="btn alt" data-a="close">Not yet</button></div>"#,
            to + 1, times(self.sv.mult()), times(mult), fmt(f), fmt(gold), to * crate::maps::STEP + 1, to + 1));
    }
    fn pause_sheet(&mut self) {
        self.paused = true;
        let _ = self.audio.el.pause();
        let s: Settings = self.sv.set.clone();
        let (ready, goal) = (self.sv.ready(), (self.sv.maps + 1) * crate::maps::STEP);
        let sub = |t: &str| if t.is_empty() { String::new() } else { format!("<small>{t}</small>") };
        let range = |id: &str, l: &str, v: f64, lo: i32, hi: i32, st: i32, t: &str| format!(r#"<label for="s-{id}">{l}{}</label><input type="range" id="s-{id}" data-s="{id}" min="{lo}" max="{hi}" step="{st}" value="{v}">"#, sub(t));
        let check = |id: &str, l: &str, v: bool, t: &str| format!(r#"<label for="s-{id}">{l}{}</label><input type="checkbox" id="s-{id}" data-s="{id}" {}>"#, sub(t), if v { "checked" } else { "" });
        let set = range("music", "Music", s.music, 0, 100, 1, "") + &range("sfx", "Shape notes", s.sfx, 0, 100, 1, "Each shot plays a note built on the stage’s tone") + &range("sync", "Beat timing", s.sync, -250, 250, 10, "Raise it if Bluetooth sound arrives late") + &range("shake", "Screen shake", s.shake, 0, 100, 5, "")
            + &check("chorus", "Auto chorus", s.chorus, "Saves it for a loud passage") + &check("next", "Auto next song", s.next, "") + &check("tune", "Retune my songs", s.tune, "Shifts your own files to the nearest tone") + &check("calm", "Reduce motion", s.calm, "Stops pulses, shake and flashes, at every speed");
        self.show(Sheet::Pause, &format!(r#"<div class="hd"><h2>Paused</h2>{CLOSE}</div><div class="row"><button class="btn" data-a="close">Resume</button><button class="btn alt" data-a="again">Restart song</button></div><div class="set">{set}</div>
<h3>Rebirth</h3><p style="margin:4px 0 10px">{}</p><div class="row"><button class="btn gold" data-a="rebirth" {}>{}</button></div>
<details><summary>How it works</summary><ul><li>Bass brings Flats, mids bring Discords, treble brings Sharps. The louder the song, the more arrive.</li><li>Cacophony comes at the biggest rise in energy.</li><li>Match a shape’s band to a note for 1.5× damage. Each hits harder when the song is strong in its band.</li><li>A shape earns a talent point every 5 levels. A gold diamond means one is waiting.</li><li>Tune Ophanim and it sends perfect notes up the staff as the chorus fills.</li><li>Drag a shape onto another circle to trade places.</li><li>Pinch or scroll to zoom, and drag an empty part of the map to look around.</li><li>Every song has its own map, and every 5 ranks it grows: more staff, more circles, then further gates.</li><li>The fifth rank of each map is a trial, far tougher than the rest. Clear one and Rebirth is ready: it carries 10 times the damage into the next map, where the notes are too strong without it.</li><li>Shapes beyond a small map’s nine circles wait for a bigger one. Where the staff divides, the notes take turns.</li><li>Tap the stage on the beat to strike and fill the chorus.</li><li>At 2×, 4× and 8× every wave comes that many times over. The song keeps its pace, and the stage lasts as long as it does.</li><li>Keys: Space taps, C starts the chorus, 1–9 open the first nine circles, Z zooms, arrows move the map, P pauses, S changes the speed.</li><li>Progress is saved in this browser only.</li></ul></details>
<details><summary>Erase progress</summary><div class="row"><button class="btn alt" data-a="wipe">Erase everything</button></div></details>"#,
            if ready.is_some() { format!("You are ready to leave map {} behind.", self.sv.maps + 1) } else { format!("Clear the rank {goal} trial on any song. Rebirth then carries {REBORN} times the damage into the next map.") },
            if ready.is_none() { "disabled" } else { "" }, if ready.is_some() { "See what Rebirth brings".into() } else { format!("Opens at the rank {goal} trial") }));
    }
    fn action(&mut self, b: &HtmlElement) {
        let num = |k: &str| b.get_attribute(k).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
        // destructive buttons ask for a second tap
        let sure = |t: &str| { let was = b.has_attribute("data-sure"); let _ = b.set_attribute("data-sure", "1"); if !was { b.set_text_content(Some(t)) } was };
        match b.get_attribute("data-a").unwrap_or_default().as_str() {
            "close" => self.close(),
            "song" => { let s = self.songs[num("data-i")].clone(); self.play(s, None) }
            "again" => { let s = self.song.clone(); self.play(s, None) }
            "next" => if let Some(s) = self.next.clone() { self.play(s, None) },
            "set" => { self.countdown = None; self.setlist() }
            "up" => if let Some(Sheet::Slot(i)) = self.sheet {
                let n = num("data-n") as u32;
                let Some(c) = &mut self.sv.crew[i] else { return };
                let q = cost_n(c.lvl, n);
                if n == 0 || q > self.sv.gold { return }
                c.lvl += n;
                let lvl = c.lvl;
                self.sv.gold -= q;
                if let Some(p) = self.ports.first_mut() { p.lvl = lvl }
                self.level_flash(i);
                self.bought();
                self.hud();
                self.save();
            },
            "tal" => {
                let i = num("data-i").min(2);
                match self.sheet {
                    Some(Sheet::Slot(s)) => {
                        let Some(c) = &mut self.sv.crew[s] else { return };
                        if c.unspent() == 0 || c.tal[i] >= 3 { return }
                        c.tal[i] += 1;
                        let tal = c.tal;
                        if let Some(p) = self.ports.first_mut() { p.tal = tal }
                        self.level_flash(s);
                    }
                    Some(Sheet::Gyro) => {
                        let q = gyro_cost(self.sv.gyro.iter().map(|g| *g as u32).sum());
                        if self.sv.gold < q || self.sv.gyro[i] >= 3 || (i > 0 && self.sv.gyro[0] == 0) { return }
                        self.sv.gold -= q;
                        self.sv.gyro[i] += 1;
                        if let Some(r) = &mut self.run { r.gyro = self.sv.gyro }
                    }
                    _ => return,
                }
                self.bought();
                self.hud();
                self.refresh_prices();
                self.save();
            }
            "reset" => if let Some(Sheet::Slot(s)) = self.sheet {
                if let Some(c) = &mut self.sv.crew[s] { c.tal = [0; 3] }
                if let Some(p) = self.ports.first_mut() { p.tal = [0; 3] }
                self.refresh_prices();
                self.save();
            },
            "move" => if let Some(Sheet::Slot(i)) = self.sheet { self.ask_move(i) },
            "swap" => if let Some(Sheet::Slot(i)) = self.sheet { self.hire_sheet(i, true) },
            "hire" => if let Some(Sheet::Hire { slot, swap }) = self.sheet {
                let id = Shape::ALL[num("data-id")];
                if swap { if let Some(c) = &mut self.sv.crew[slot] { if c.id != id { c.tal = [0; 3] } c.id = id } }
                else { let q = hire_cost(self.sv.hired()); if self.sv.gold < q { return } self.sv.gold -= q; self.sv.crew[slot] = Some(Tower::new(id, 1)) }
                self.level_flash(slot);
                self.bought();
                self.close();
                self.save();
            },
            "heart" => {
                let q = heart_cost(self.sv.heart);
                if self.sv.gold < q { return }
                self.sv.gold -= q;
                self.sv.heart += 1;
                if let Some(r) = &mut self.run { if !r.broken { r.max_hp += 6.0; r.hp += 6.0 } }
                self.bought();
                self.gyro_sheet();
                self.save();
            }
            "rebirth" => self.rebirth_sheet(),
            "reborn" => {
                let Some(to) = self.sv.ready() else { return };
                // on to the next song along, so a new life starts somewhere new
                let i = self.songs.iter().position(|s| Rc::ptr_eq(s, &self.song)).map_or(0, |i| (i + 1) % (self.sv.un + 1));
                let first = self.songs[i].clone();
                self.sv.reborn(to, first.pay);
                self.reborn = true;
                self.save();
                self.paused = false;
                let msg = format!("{} starlight to begin with. Draw your first shape, free.", fmt(self.sv.gold));
                self.play(first, Some(msg));
            }
            "wipe" => if sure("Tap again to erase") { self.wiped = true; Save::erase(); let _ = window().location().reload(); },
            _ => {}
        }
    }
    fn setting(&mut self, i: &HtmlInputElement) {
        let Some(k) = i.get_attribute("data-s") else { return };
        let v = i.value().parse::<f64>().unwrap_or(0.0);
        let c = i.checked();
        let s = &mut self.sv.set;
        match k.as_str() { "music" => s.music = v, "sfx" => s.sfx = v, "sync" => s.sync = v, "shake" => s.shake = v, "chorus" => s.chorus = c, "next" => s.next = c, "tune" => s.tune = c, "calm" => s.calm = c, _ => {} }
        self.audio.volume(self.sv.set.music, self.sv.set.sfx);
        if let Some(r) = &mut self.run { r.auto_chorus = self.sv.set.chorus }
        if k == "sfx" { self.blip() }
        self.save();
    }
    fn world(&self, cx: f32, cy: f32) -> (f32, f32) { ((cx - self.ox) / self.sc, (cy - self.oy) / self.sc) }
    /// A finger or button goes down. It may be a tap, the start of carrying a shape, or of moving the map, so wait and see.
    fn press(&mut self, id: i32, cx: f32, cy: f32) -> bool {
        if self.title || self.sheet.is_some() || self.run.is_none() { self.hands.clear(); return false }
        self.hands.retain(|h| h.0 != id);
        self.hands.push((id, cx, cy));
        if self.hands.len() > 1 { (self.drag, self.pan) = (None, None); return true }
        let (x, y) = self.world(cx, cy);
        let hit = self.slot_at(x, y, (26.0 / self.sc).max(84.0));
        if let Some(from) = self.moving { if let Some(i) = hit { self.moving = None; self.trade(from, i, None); return false } }
        self.cam.to = None;
        let h = self.lay.heart;
        let open = if let Some(i) = hit {
            if self.sv.crew[i].is_some() { self.drag = Some(Drag { from: i, x, y, start: (cx, cy), at: (cx, cy), moved: false }); return true }
            Some(i)
        } else if (h.0 as f32 - x).hypot(h.1 as f32 - y) < (26.0 / self.sc).max(150.0) { Some(SLOTS) } else { if self.moving.is_none() { self.beat_tap(Some((x, y))) } None };
        self.pan = Some(Pan { open, start: (cx, cy), moved: false });
        true
    }
    fn carry(&mut self, id: i32, cx: f32, cy: f32) {
        let Some(k) = self.hands.iter().position(|h| h.0 == id) else { return };
        let was = (self.hands[k].1, self.hands[k].2);
        (self.hands[k].1, self.hands[k].2) = (cx, cy);
        if self.hands.len() == 2 {
            // two fingers: the map follows the point between them and grows with the gap
            let o = self.hands[1 - k];
            let gap = |a: (f32, f32)| (a.0 - o.1).hypot(a.1 - o.2).max(12.0);
            self.slew((cx - was.0) / 2.0, (cy - was.1) / 2.0);
            return self.zoom_at(gap((cx, cy)) / gap(was), (cx + o.1) / 2.0, (cy + o.2) / 2.0);
        }
        let at = self.world(cx, cy);
        if let Some(d) = &mut self.drag { (d.x, d.y, d.at) = (at.0, at.1, (cx, cy)); if (cx - d.start.0).hypot(cy - d.start.1) > 9.0 { d.moved = true } }
        let Some(p) = &mut self.pan else { return };
        let first = !p.moved;
        if (cx - p.start.0).hypot(cy - p.start.1) > 9.0 { p.moved = true }
        if p.moved { let from = if first { p.start } else { was }; self.slew(cx - from.0, cy - from.1) }
    }
    fn drop(&mut self, id: i32) {
        self.hands.retain(|h| h.0 != id);
        // one finger left after a pinch goes on moving the map
        if let Some(h) = self.hands.first() { self.pan = Some(Pan { open: None, start: (h.1, h.2), moved: true }); return }
        if let Some(p) = self.pan.take() { if !p.moved { match p.open { Some(SLOTS) => self.gyro_sheet(), Some(i) => self.slot_sheet(i), None => {} } } }
        let Some(d) = self.drag.take() else { return };
        if !d.moved { return self.slot_sheet(d.from) }
        match self.slot_at(d.x, d.y, 130.0f32.max(30.0 / self.sc)) {
            Some(i) if i != d.from => self.trade(d.from, i, Some((d.x, d.y))),
            _ => {}
        }
    }
    fn ask_move(&mut self, i: usize) { self.close(); self.moving = Some(i); self.toast("Tap the circle it should move to.") }
    fn chorus_button(&mut self) { if let Some(r) = &mut self.run { if !r.start_chorus() && r.chorus == 0 { self.toast("Chorus fills as notes resolve and when you tap on the beat.") } } }
    fn key(&mut self, e: &KeyboardEvent) {
        let k = e.key();
        if k == "Escape" && self.sheet.is_some_and(|s| s != Sheet::Results) { return self.close() }
        if self.title { return }
        if k == "Escape" { self.moving = None; self.drag = None }
        let active = doc().active_element();
        if self.sheet.is_some() {
            if k == "Tab" {
                let sheet: Element = el("sheet");
                let q = sheet.query_selector_all("button:not(:disabled),input,summary,a").unwrap();
                if q.length() == 0 { return }
                let (first, last): (Element, Element) = (q.item(0).unwrap().unchecked_into(), q.item(q.length() - 1).unwrap().unchecked_into());
                let to = if e.shift_key() && (active.as_ref() == Some(&first) || active.as_ref() == Some(&sheet)) { last } else if !e.shift_key() && active.as_ref() == Some(&last) { first } else { return };
                e.prevent_default();
                let _ = to.unchecked_into::<HtmlElement>().focus();
            }
            return;
        }
        if e.repeat() { return }
        match k.as_str() {
            " " if active.as_ref().map_or(true, |a| a.tag_name() == "BODY") => { e.prevent_default(); let h = self.lay.heart; self.beat_tap(Some((h.0 as f32, h.1 as f32 - 190.0))) }
            "c" | "C" => self.chorus_button(),
            "p" | "P" => self.pause_sheet(),
            "s" | "S" => self.next_speed(),
            "z" | "Z" => self.toggle_zoom(),
            "+" | "=" | "-" | "_" => { let (x, y) = (self.gfx.w / 2.0, self.cam.top + self.cam.room / 2.0); self.zoom_at(if k == "+" || k == "=" { 1.25 } else { 0.8 }, x, y) }
            "ArrowLeft" => self.slew(70.0, 0.0),
            "ArrowRight" => self.slew(-70.0, 0.0),
            "ArrowUp" => self.slew(0.0, 70.0),
            "ArrowDown" => self.slew(0.0, -70.0),
            _ => if let Ok(n @ 1..=9) = k.parse::<usize>() { if let Some(from) = self.moving.take() { self.trade(from, n - 1, None) } else { self.slot_sheet(n - 1) } },
        }
    }
    fn start(&mut self) {
        if !self.title { return }
        self.audio.unlock(self.sv.set.music, self.sv.set.sfx);
        let away = (js_sys::Date::now() - self.sv.last) / 1000.0;
        let off = self.sv.rate * 0.2 * away.clamp(0.0, 28800.0);
        let msg = (self.sv.last > 0.0 && away > 300.0 && off >= 1.0).then(|| { self.sv.gold += off; self.sv.total += off; format!("While you were away the shapes hummed up {} starlight.", fmt(off)) });
        self.save();
        let s = self.songs.iter().find(|s| s.id == self.sv.song).unwrap_or(&self.songs[0]).clone();
        self.play(s, msg);
    }
}

fn on<E: JsCast + 'static>(t: &EventTarget, name: &str, f: impl FnMut(E) + 'static) {
    let mut f = f;
    let c = Closure::<dyn FnMut(Event)>::new(move |e: Event| f(e.unchecked_into()));
    let _ = t.add_event_listener_with_callback(name, c.as_ref().unchecked_ref());
    c.forget();
}
pub fn bind() {
    let win = window();
    let click = |id: &str, f: fn(&mut App)| on::<Event>(&el(id), "click", move |_| { app(f); });
    click("start", |a| a.start());
    click("bSet", |a| a.setlist());
    click("bSpeed", |a| a.next_speed());
    click("bZoom", |a| a.toggle_zoom());
    click("bReb", |a| a.rebirth_sheet());
    click("bMenu", |a| a.pause_sheet());
    click("cho", |a| a.chorus_button());
    click("bAuto", |a| { let v = !a.sv.set.auto; a.sv.set.auto = v; pressed("bAuto", v); a.toast(if v { "Starlight now goes to the cheapest level." } else { "Auto-level is off." }); a.save() });
    click("veil", |a| if a.sheet != Some(Sheet::Results) { a.close() });
    on::<Event>(&el("sheet"), "click", |e| {
        let Some(b) = e.target().and_then(|t| t.dyn_into::<Element>().ok()).and_then(|t| t.closest("[data-a]").ok().flatten()) else { return };
        if !b.has_attribute("disabled") { app(|a| a.action(b.unchecked_ref())); }
    });
    on::<Event>(&el("sheet"), "input", |e| { if let Some(i) = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) { app(|a| a.setting(&i)); } });
    on::<Event>(&el("sheet"), "change", |e| {
        let Some(i) = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()).filter(|i| i.id() == "own") else { return };
        if let Some(f) = i.files().and_then(|f| f.get(0)) { wasm_bindgen_futures::spawn_local(own_song(f)) }
    });
    on::<PointerEvent>(&el("cv"), "pointerdown", |e| {
        // keep following the finger even if it leaves the canvas
        if app(|a| a.press(e.pointer_id(), e.client_x() as f32, e.client_y() as f32)) == Some(true) { let _ = el::<Element>("cv").set_pointer_capture(e.pointer_id()); }
    });
    on::<PointerEvent>(&el("cv"), "pointermove", |e| { app(|a| a.carry(e.pointer_id(), e.client_x() as f32, e.client_y() as f32)); });
    on::<PointerEvent>(&el("cv"), "pointerup", |e| { app(|a| { a.carry(e.pointer_id(), e.client_x() as f32, e.client_y() as f32); a.drop(e.pointer_id()) }); });
    on::<PointerEvent>(&el("cv"), "pointercancel", |_| { app(|a| { a.hands.clear(); (a.drag, a.pan) = (None, None) }); });
    on::<WheelEvent>(&el("cv"), "wheel", |e| {
        e.prevent_default();
        let d = e.delta_y() as f32 * if e.delta_mode() == 1 { 30.0 } else { 1.0 } * if e.ctrl_key() { 6.0 } else { 1.0 };
        app(|a| if a.sheet.is_none() && !a.title { a.zoom_at((-d * 0.0016).clamp(-0.5, 0.5).exp(), e.client_x() as f32, e.client_y() as f32) });
    });
    on::<KeyboardEvent>(&win, "keydown", |e| { app(|a| a.key(&e)); });
    on::<Event>(&win, "resize", |_| { app(|a| a.resize()); });
    on::<Event>(&win, "pagehide", |_| { app(|a| a.save()); });
    on::<Event>(&doc(), "visibilitychange", |_| { app(|a| { a.save(); a.audio.resume() }); });

    // with the tab in the background the song keeps playing and the rules keep running
    let mut last = now();
    let bg = Closure::<dyn FnMut()>::new(move || {
        let t = now();
        if hidden() { app(|a| { let dt = (t - last).min(2.0); a.step(dt); if let Some(r) = &mut a.run { r.events.clear() } a.chores(dt) }); }
        last = t;
    });
    let _ = win.set_interval_with_callback_and_timeout_and_arguments_0(bg.as_ref().unchecked_ref(), 400);
    bg.forget();
    let sv = Closure::<dyn FnMut()>::new(|| { app(|a| if !a.title { a.save() }); });
    let _ = win.set_interval_with_callback_and_timeout_and_arguments_0(sv.as_ref().unchecked_ref(), 10_000);
    sv.forget();

    type Loop = Rc<std::cell::RefCell<Option<Closure<dyn FnMut()>>>>;
    let f: Loop = Default::default();
    let g = f.clone();
    *g.borrow_mut() = Some(Closure::new(move || { let _ = window().request_animation_frame(f.borrow().as_ref().unwrap().as_ref().unchecked_ref()); app(|a| a.frame()); }));
    let _ = win.request_animation_frame(g.borrow().as_ref().unwrap().as_ref().unchecked_ref());
}
pub fn fail(e: &JsValue) {
    console::error_1(e);
    let b: HtmlElement = el("start");
    b.set_hidden(true);
    text("intro", "Gematria needs WebGL2, which this browser has turned off or does not support. Any current version of Chrome, Safari, Firefox or Edge will run it.");
}
