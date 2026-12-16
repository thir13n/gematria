//! Menus, the timeline and input.
use crate::app::{app, fmt, times, Drag, Pan, hidden, mmss, now, own_song, window, App, Song, BAND_COL};
use crate::art::{build, PALETTES};
use crate::forms::{self, Item, GOLD};
use crate::save::{Save, Settings};
use crate::sim::*;
use crate::talents::{branches, gyro_cost, Branch};
use std::rc::Rc;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Sheet { Slot(usize), Hire { slot: usize, swap: bool }, Gyro, Setlist, Pause, Rebirth, Results, Week, Poster, Account, Gate, Studio(u8), Item(Item), Skins, Sell(u8), Note(u8), Reveal, Owner, Players, Ban }
pub struct Port { pub canvas: HtmlCanvasElement, pub ctx: CanvasRenderingContext2d, pub w: f32, pub h: f32, /// None is the Ophanim
    pub item: Option<Item>, /// shown in this skin, whatever it wears
    pub skin: Option<u8>, pub lvl: u32, pub tal: [u8; 3] }

// ---- small DOM helpers ----
pub fn doc() -> Document { window().document().unwrap() }
pub fn el<T: JsCast>(id: &str) -> T { doc().get_element_by_id(id).unwrap_or_else(|| panic!("no #{id}")).unchecked_into() }
pub fn text(id: &str, v: &str) { if let Some(e) = doc().get_element_by_id(id) { e.set_text_content(Some(v)) } }
pub fn css_var(k: &str, c: u32) { let _ = doc().document_element().unwrap().unchecked_into::<HtmlElement>().style().set_property(k, &format!("#{c:06x}")); }
pub fn progress(v: f64) { let _ = el::<HtmlElement>("lb").style().set_property("transform", &format!("scaleX({v})")); }
pub fn loading(t: Option<&str>) { el::<HtmlElement>("load").set_hidden(t.is_none()); if let Some(t) = t { text("lt", t); progress(0.0) } }
/// Show on the button whether a tap zooms in or out
pub fn start_label(s: &Save) { text("start", if s.hired() > 0 { "Resume the tone" } else { "Spin it up" }) }
pub fn zoomed(on: bool) { let b: Element = el("bZoom"); if b.class_list().contains("in") != on { let _ = b.class_list().toggle_with_force("in", on); let _ = b.set_attribute("aria-label", if on { "Show the whole map" } else { "Zoom in" }); } }
pub fn shown(id: &str, on: bool) { let b: HtmlElement = el(id); if b.hidden() == on { b.set_hidden(!on) } }
pub fn dot(id: &str, on: bool) { let b: Element = el(id); if b.class_list().contains("dot") != on { let _ = b.class_list().toggle_with_force("dot", on); } }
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
/// The shapes of a plant's best run. Circles open in a fixed order, so they still fit once it has grown.
fn shapes_of(p: &crate::weekly::Plant) -> Vec<Option<Item>> { p.crew.iter().map(|k| (*k > 0).then(|| if *k >= 10 { (*k - 10).min(forms::ITEMS as u8 - 1) } else { GOLD + (*k - 1) % 9 })).collect() }
fn time_left() -> String { let h = (crate::weekly::left(js_sys::Date::now()) / 3_600_000.0).ceil() as u32; if h >= 48 { format!("{} days left", h / 24) } else { format!("{h} hours left") } }
fn week_date(w: u32) -> String { let d = js_sys::Date::new(&((w as f64 * 7.0 + 4.0) * 86_400_000.0).into()); let m = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"][d.get_utc_month() as usize]; format!("{} {m} {}", d.get_utc_date(), d.get_utc_full_year()) }
pub fn esc(s: &str) -> String { s.chars().map(|c| if "&<>\"'".contains(c) { format!("&#{};", c as u32) } else { c.to_string() }).collect() }
fn ctx2d(c: &HtmlCanvasElement) -> CanvasRenderingContext2d { c.get_context("2d").unwrap().unwrap().unchecked_into() }
fn fit_canvas(c: &HtmlCanvasElement) -> (f64, f64, f64) {
    let d = window().device_pixel_ratio().min(2.0);
    let (w, h) = (c.client_width().max(1) as f64, c.client_height().max(1) as f64);
    c.set_width((w * d) as u32);
    c.set_height((h * d) as u32);
    (w, h, d)
}
pub fn hex(c: u32) -> String { format!("#{c:06x}") }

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
/// A shape's figure in its own colour, on a small canvas that never moves
fn still(c: &HtmlCanvasElement, i: Item) {
    let (w, h, d) = fit_canvas(c);
    let x = ctx2d(c);
    let _ = x.scale(d, d);
    let (cx, cy, r) = (w / 2.0, h / 2.0, w.min(h) * 0.42);
    let col = hex(forms::col(i));
    x.begin_path();
    for s in crate::glyph::glyph(i).subs { for (k, (a, b)) in s.iter().enumerate() { let (a, b) = (cx + *a as f64 * r, cy + *b as f64 * r); if k == 0 { x.move_to(a, b) } else { x.line_to(a, b) } } }
    x.set_line_join("round");
    x.set_line_cap("round");
    x.set_stroke_style_str(&col);
    x.set_shadow_color(&col);
    x.set_shadow_blur(r * 0.16 * d);
    x.set_line_width((r * 0.055).clamp(1.2, 3.2) * if forms::simple(i) { 1.25 } else { 1.0 });
    x.stroke();
}
/// Draw in a skin's colours, corner to corner of a circle this size
pub fn dyed(x: &CanvasRenderingContext2d, k: u8, r: f64) {
    let c = forms::SKINS[(k.clamp(1, 3) - 1) as usize].1;
    let g = x.create_linear_gradient(-r * 0.8, -r * 0.8, r * 0.8, r * 0.8);
    for (i, c) in c.iter().enumerate() { let _ = g.add_color_stop(i as f32 / 2.0, &hex(*c)); }
    x.set_stroke_style_canvas_gradient(&g);
    x.set_shadow_color(&hex(c[1]));
}
/// A perfect form in a skin, or with 0 its own colours
fn painted(c: &HtmlCanvasElement, i: Item, k: u8) {
    let (w, h, d) = fit_canvas(c);
    let x = ctx2d(c);
    let _ = x.scale(d, d);
    let _ = x.translate(w / 2.0, h / 2.0);
    let r = w.min(h) * 0.44;
    let own = hex(forms::shape(i).spec().col);
    x.set_stroke_style_str(&own);
    x.set_shadow_color(&own);
    if k > 0 { dyed(&x, k, r) }
    x.set_shadow_blur(r * 0.16 * d);
    x.set_line_width((r * 0.05).clamp(1.1, 3.0));
    x.set_line_join("round");
    x.begin_path();
    for s in crate::glyph::glyph(i).subs { for (k, (a, b)) in s.iter().enumerate() { let (a, b) = (*a as f64 * r, *b as f64 * r); if k == 0 { x.move_to(a, b) } else { x.line_to(a, b) } } }
    x.stroke();
}
/// A piece of gear, in its own colour
fn marked(c: &HtmlCanvasElement, p: crate::gear::Piece) {
    let (w, h, d) = fit_canvas(c);
    let x = ctx2d(c);
    let _ = x.scale(d, d);
    let _ = x.translate(w / 2.0, h / 2.0);
    let r = w.min(h) * 0.44;
    let col = hex(crate::gear::col(p));
    x.set_line_cap("round");
    x.set_line_join("round");
    x.set_stroke_style_str(&col);
    x.set_fill_style_str(&col);
    x.set_shadow_color(&col);
    x.set_shadow_blur(r * 0.18 * d);
    x.set_line_width((r * 0.11).min(6.0));
    let (q, dots) = crate::glyph::mark(crate::gear::slot(p));
    x.begin_path();
    for s in q.subs { for (k, (a, b)) in s.iter().enumerate() { let (a, b) = (*a as f64 * r, *b as f64 * r); if k == 0 { x.move_to(a, b) } else { x.line_to(a, b) } } }
    x.stroke();
    for (a, b, z) in dots { x.begin_path(); let _ = x.arc(a as f64 * r, b as f64 * r, z as f64 * r, 0.0, std::f64::consts::TAU); x.fill() }
}
/// A note as it is written, in its own colour
fn written(c: &HtmlCanvasElement, n: crate::notes::Note) {
    let (w, h, d) = fit_canvas(c);
    let x = ctx2d(c);
    let _ = x.scale(d, d);
    let r = h * 0.4;
    let _ = x.translate(w / 2.0, h / 2.0);
    let col = hex(crate::notes::col(n));
    x.set_line_cap("round");
    x.set_line_join("round");
    x.set_stroke_style_str(&col);
    x.set_fill_style_str(&col);
    x.set_shadow_color(&col);
    x.set_shadow_blur(r * 0.2 * d);
    let (p, heads) = crate::glyph::note(crate::notes::kind(n));
    x.set_line_width(r * 0.1);
    x.begin_path();
    for s in p.subs { for (k, (a, b)) in s.iter().enumerate() { let (a, b) = (*a as f64 * r, *b as f64 * r); if k == 0 { x.move_to(a, b) } else { x.line_to(a, b) } } }
    x.stroke();
    let big = if crate::notes::kind(n) == crate::notes::WHOLE { 1.4 } else { 1.0 };
    for (a, b, full) in heads { x.begin_path(); let _ = x.ellipse(a as f64 * r, b as f64 * r, crate::glyph::HEAD as f64 * r * big, crate::glyph::HEAD as f64 * r * 0.74 * big, -0.38, 0.0, std::f64::consts::TAU); if full { x.fill() } else { x.stroke() } }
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

pub const STAR: &str = r#"<svg class="star" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 1l3 8 8 3-8 3-3 8-3-8-8-3 8-3z"/></svg>"#;
pub const CLOSE: &str = r#"<button class="x" data-a="close" aria-label="Close"><svg viewBox="0 0 24 24"><path d="M5 5l14 14M19 5L5 19"/></svg></button>"#;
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
    pub fn show(&mut self, s: Sheet, html: &str) {
        let e: HtmlElement = el("sheet");
        self.sheet = Some(s);
        let _ = e.class_list().toggle_with_force("skip", self.sv.set.calm);
        let _ = e.class_list().remove_1("made");
        e.set_inner_html(html);
        self.ports.clear();
        let q = e.query_selector_all("canvas[data-p]").unwrap();
        for i in 0..q.length() {
            let c: HtmlCanvasElement = q.item(i).unwrap().unchecked_into();
            let (w, h, _) = fit_canvas(&c);
            let item = c.get_attribute("data-p").and_then(|p| p.parse::<Item>().ok());
            let lvl = c.get_attribute("data-l").and_then(|l| l.parse().ok()).unwrap_or(0);
            let tal = match s { Sheet::Slot(i) => self.sv.crew[i].map_or([0; 3], |c| c.tal), _ => [0; 3] };
            let skin = c.get_attribute("data-k").and_then(|k| k.parse().ok());
            self.ports.push(Port { skin, tal, ctx: ctx2d(&c), canvas: c, w: w as f32, h: h as f32, item, lvl });
        }
        let q = e.query_selector_all("canvas[data-g]").unwrap();
        for i in 0..q.length() { let c: HtmlCanvasElement = q.item(i).unwrap().unchecked_into(); if let Some(i) = c.get_attribute("data-g").and_then(|g| g.parse().ok()) { still(&c, i) } }
        let q = e.query_selector_all("canvas[data-s]").unwrap();
        for i in 0..q.length() { let c: HtmlCanvasElement = q.item(i).unwrap().unchecked_into(); let at = |k: &str| c.get_attribute(k).and_then(|g| g.parse::<u8>().ok()); if let (Some(i), Some(k)) = (at("data-s"), at("data-k")) { painted(&c, i, k) } }
        let q = e.query_selector_all("canvas[data-n]").unwrap();
        for i in 0..q.length() { let c: HtmlCanvasElement = q.item(i).unwrap().unchecked_into(); if let Some(n) = c.get_attribute("data-n").and_then(|g| g.parse().ok()) { written(&c, n) } }
        let q = e.query_selector_all("canvas[data-m]").unwrap();
        for i in 0..q.length() { let c: HtmlCanvasElement = q.item(i).unwrap().unchecked_into(); if let Some(p) = c.get_attribute("data-m").and_then(|g| g.parse().ok()) { marked(&c, p) } }
        let _ = e.class_list().add_1("on");
        let _ = el::<Element>("veil").class_list().add_1("on");
        let _ = el::<Element>("hud").set_attribute("inert", "");
        if let Some(h) = e.query_selector("h2").unwrap() { let _ = e.set_attribute("aria-label", &h.text_content().unwrap_or_default()); }
        e.set_scroll_top(0);
        let _ = e.focus();
    }
    pub fn close(&mut self) {
        if self.sheet == Some(Sheet::Account) && !self.account_closing() { return }
        let Some(was) = self.sheet.take() else { return };
        self.ports.clear();
        self.countdown = None;
        let _ = el::<Element>("sheet").class_list().remove_1("on");
        let _ = el::<Element>("veil").class_list().remove_1("on");
        let _ = el::<Element>("hud").remove_attribute("inert");
        // leaving the challenge or a poster from its results goes back to the setlist's song
        // except that someone's map, opened from the leaderboard, goes back to the leaderboard
        if was == Sheet::Poster && self.peeking { self.peeking = false; return self.week_sheet() }
        if was == Sheet::Account && !self.wiped { let from = self.account_from(); if from == Some(Sheet::Week) || (self.ended && self.song.week) { return self.week_sheet() } if self.ended { return self.home_song() } }
        if matches!(was, Sheet::Week | Sheet::Poster) && self.ended { return self.home_song() }
        // the Studio, opened from the results, does the same
        if matches!(was, Sheet::Studio(_) | Sheet::Item(_) | Sheet::Skins | Sheet::Sell(_) | Sheet::Note(_) | Sheet::Reveal) && self.ended { if let Some(n) = self.next.clone() { self.play(n, None) } return }
        if matches!(was, Sheet::Owner | Sheet::Players | Sheet::Ban) { if self.ended { return self.home_song() } if self.paused { self.resume() } }
        // turning Rebirth down from the results goes on to the next song
        if was == Sheet::Rebirth && self.ended { if let Some(n) = self.next.clone() { self.play(n, None) } return }
        if matches!(was, Sheet::Pause | Sheet::Rebirth | Sheet::Week | Sheet::Poster | Sheet::Account) && self.paused { self.resume() }
    }
    pub fn slot_sheet(&mut self, i: usize) {
        let Some(c) = self.sv.crew[i] else { return self.spare_sheet(i, false) };
        let k = c.id.spec();
        self.texts.remove("ub");
        self.texts.remove("sl");
        self.texts.remove("sd");
        self.texts.remove("tal");
        let gift = self.lay.gift(i).map_or(String::new(), |g| format!(r#"<p class="gift" style="--g:{}"><b>{}</b> {}.</p>"#, hex(crate::poster::gift_col(g)), g.name(), g.what()));
        self.show(Sheet::Slot(i), &format!(r#"<div class="hd"><h2>{}</h2>{CLOSE}</div>{gift}<div class="pf"><canvas data-p="{}" data-l="{}"></canvas><div><p>{}. {}.</p><dl><dt>Plays</dt><dd>{}</dd><dt>Level</dt><dd id="sl" class="num"></dd><dt>Damage</dt><dd id="sd" class="num"></dd><dt>Strong on</dt><dd>{} and {}</dd></dl></div></div><div class="row" id="ub"></div><div id="tal"></div><div class="row" style="margin-top:14px"><button class="btn alt" data-a="move">Move<small>Or hold it on the stage</small></button><button class="btn alt" data-a="swap">Swap shape<small>The circle keeps its level</small></button><button class="btn alt" data-a="auto" id="bAuto" aria-pressed="{}">Auto-level<small>{}</small></button></div>"#,
            forms::title(c.item), c.item, c.lvl, if forms::perfect(c.item) || forms::simple(c.item) { k.sub.to_string() } else { format!("On its way to the {}", k.name) }, k.what, k.rhythm, BANDS[k.band], ["Flats", "Discords", "Sharps"][k.band], self.sv.set.auto, if self.sv.set.auto { "On for every circle" } else { "Off" }));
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
                let note = if c.id == Shape::Tree { format!(", lends +{:.0}%", c.lends() * 100.0) } else if lent > 0.0 { format!(" (+{:.0}% from a Tree)", lent * 100.0) } else { String::new() };
                self.put("sd", format!("{} a hit{note}", fmt((c.id.spec().dmg * c.might() * SHOWN * self.sv.mult() * (1.0 + blessing(&self.sv.crew, &self.lay, i))).round())));
                let b = |n: u32, t: String| { let q = cost_n(c.lvl, n.max(1)); format!(r#"<button class="btn gold" data-a="up" data-n="{n}" {}>{t}<small class="num">{STAR}{}</small></button>"#, if n < 1 || q > gold { "disabled" } else { "" }, fmt(q)) };
                if !forms::perfect(c.item) { self.fill("tal", format!(r#"<button class="lnk" data-a="item" data-i="{}">See what {} can become</button>"#, c.item, forms::title(c.item))) } else {
                let free = c.unspent();
                let head = if c.points() == 0 { format!("First point at level {}", crate::talents::LEVELS_PER_POINT) } else if free > 0 { format!("{free} point{} to spend", if free == 1 { "" } else { "s" }) } else if c.points() == 9 { "All points spent".into() } else { format!("Next point at level {}", (c.points() + 1) * crate::talents::LEVELS_PER_POINT) };
                let reset = if c.tal == [0; 3] { "" } else { r#"<button class="lnk" data-a="reset">Reset talents, free</button>"# };
                self.fill("tal", format!(r#"<div class="th"><h3>Talents</h3><span{}>{head}</span></div>{}{reset}"#, if free > 0 { " class=\"hot\"" } else { "" }, branch_cards(branches(c.id), c.tal, |_| free > 0, "1 point", |_| None)));
                }
                let html = b(1, "+1 level".into()) + &b(10, "+10".into()) + &b(m, if m > 1 { format!("Max +{m}") } else { "Max".into() });
                self.fill("ub", html);
            }
            Some(Sheet::Hire { swap, .. }) => {
                let ok = swap || self.open_at(self.sheet) || self.sv.gold >= hire_cost(self.sv.hired());
                let q = doc().query_selector_all("#sheet .who").unwrap();
                for i in 0..q.length() { let _ = q.item(i).unwrap().unchecked_into::<Element>().toggle_attribute_with_force("disabled", !ok); }
            }
            Some(Sheet::Gyro) => {
                let _ = el::<Element>("hb").toggle_attribute_with_force("disabled", self.sv.gold < heart_cost(self.sv.heart));
                let have = self.sv.gyro;
                let cost = gyro_cost(have.iter().map(|g| *g as u32).sum());
                let ok = self.sv.gold >= cost;
                self.fill("tal", format!(r#"<div class="th"><h3>Tuning</h3><span>{}</span></div>{}"#, "For the notes you send out", branch_cards(&crate::talents::ARMY, have, |_| ok, &format!("{STAR}{}", fmt(cost)), |i| (i > 0 && have[0] == 0).then_some("Opens with Perfect pitch"))));
            }
            _ => {}
        }
    }
    /// The circle this sheet is about is already open
    fn open_at(&self, s: Option<Sheet>) -> bool { matches!(s, Some(Sheet::Hire { slot, .. }) if self.sv.lv[slot] > 0) }
    /// Choose which of the shapes to spare goes on a circle
    fn spare_sheet(&mut self, slot: usize, swap: bool) {
        let open = self.sv.lv[slot] > 0;
        let c = hire_cost(self.sv.hired());
        let busy = self.sv.busy();
        let mut have: Vec<Item> = (0..forms::ITEMS as u8).filter(|i| self.sv.own[*i as usize] > busy[*i as usize]).collect();
        have.sort_by(|a, b| forms::power(*b).total_cmp(&forms::power(*a)));
        let cards: String = have.iter().map(|i| { let k = forms::shape(*i).spec(); format!(r#"<button class="who" data-a="hire" data-id="{i}" style="--k:{}">{}<b>{}</b><em>{}</em>{}. Strong on {}.</button>"#, hex(forms::col(*i)), crate::studio::pic(*i), forms::title(*i), k.rhythm, k.what, BANDS[k.band]) }).collect();
        let note = if open { format!("This circle is at level {}. Whatever stands here plays at it.", self.sv.lv[slot]) } else if c > 0.0 { format!(r#"Opening this circle costs <b class="num" style="color:var(--gold)">{} starlight</b>. Each one costs more than the last."#, fmt(c)) } else { "Your first circle is free.".into() };
        let gift = self.gift_line(slot);
        let none = if have.is_empty() && self.home.is_some() { r#"<p style="margin-top:12px">Every shape you own is already on the map.</p>"# } else if have.is_empty() { r#"<p style="margin-top:12px">Every shape you own is already on the map. Draw more in the Studio, or move one here: hold it, then tap this circle.</p><div class="row" style="margin-top:12px"><button class="btn gold" data-a="studio" data-i="3">Open the Studio</button></div>"# } else { "" };
        self.show(Sheet::Hire { slot, swap }, &format!(r#"<div class="hd"><h2>{}</h2>{CLOSE}</div>{gift}<p>{note}</p>{none}<div class="crew">{cards}</div>"#, if swap { "Swap in" } else if open { "Place a shape" } else { "Open a circle" }));
        self.refresh_prices();
    }
    fn gift_line(&self, slot: usize) -> String { self.lay.gift(slot).map_or(String::new(), |g| format!(r#"<p class="gift" style="--g:{}"><b>{}</b> A shape here {}.</p>"#, hex(crate::poster::gift_col(g)), g.name(), g.what())) }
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
        let credits: String = songs.iter().chain(&self.weeks).map(|s| format!("<li>{}, {}</li>", s.name, s.by)).collect();
        self.sv.season();
        let (wk, plant) = (self.week_song(self.sv.plant.week), self.sv.plant.clone());
        let week = format!(r#"<button class="song week" data-a="week"><canvas id="wkc"></canvas><span><b class="hz">Weekly challenge</b><b>{}</b><span class="sd">{}</span><span class="m num">{}</span></span></button>"#, wk.title(), if plant.tries == 0 { format!("{} league", crate::weekly::LEAGUES[if self.cloud.signed_in() { self.cloud.meta.tier.min(4) } else { 0 }].0) } else { format!("Growth {} \u{b7} best {}", plant.gen + 1, fmt(plant.best)) }, time_left());
        self.show(Sheet::Setlist, &format!(r#"<div class="hd"><h2>Setlist</h2>{CLOSE}</div>{week}{cards}
<label class="file"><h3>Play your own song</h3><p>It grows a map of its own from the music and your seed, and keeps growing as you climb. The file is read on this device and never uploaded. Its key is nudged to the nearest of the nine tones, which changes the speed slightly. Turn that off under Pause.</p><input type="file" id="own" accept="audio/*"></label>
<details><summary>About the tones</summary><p>174, 285, 396, 417, 528, 639, 741, 852 and 963 Hz are the “solfeggio frequencies” of sound-healing circles. The meanings are that tradition’s, not proven medicine. In gematria’s digit sums every one reduces to 3, 6 or 9. Each song’s home note, drone and bowl sit on its tone.</p></details>
<details><summary>Music credits</summary><p>All tracks are CC0 (public domain), retuned here with an added drone and singing bowl. From the <a href="https://github.com/SoundSafari/CC0-1.0-Music">SoundSafari CC0 music collection</a>, first released on <a href="https://freemusicarchive.org">Free Music Archive</a>.</p><ul>{credits}</ul></details>"#));
        Self::paint_soon(vec![("wkc".into(), plant, true)]);
        let q = doc().query_selector_all("#sheet canvas[data-t]").unwrap();
        for i in 0..q.length() { thumb(&q.item(i).unwrap().unchecked_into(), &songs[i as usize]) }
    }
    pub fn results(&mut self, win: bool, next: Rc<Song>, news: &str, ot: u32) {
        let r = self.run.as_ref().unwrap();
        let mut by: Vec<(Item, f64)> = vec![];
        for (c, d) in self.sv.crew.iter().zip(r.dealt) { if let Some(c) = c { match by.iter_mut().find(|b| b.0 == c.item) { Some(b) => b.1 += d, None => by.push((c.item, d)) } } }
        by.sort_by(|a, b| b.1.total_cmp(&a.1));
        by.truncate(8);
        let gy = r.by_gyro;
        let top = by.first().map_or(1.0, |b| b.1.max(1.0)).max(gy);
        let bars: String = by.iter().map(|(s, v)| format!(r#"<div>{}<i style="width:{:.1}%;background:{}"></i></div>"#, forms::title(*s), v / top * 100.0, hex(forms::look(*s)))).chain((gy > 0.0).then(|| format!(r#"<div>Your notes<i style="width:{:.1}%;background:#ffcf5c"></i></div>"#, gy / top * 100.0))).collect();
        let (name, rank, earned, kills) = (esc(self.song.title()), r.rank, r.earned + self.bonus, r.kills);
        let draws = self.sv.ot / forms::DRAW;
        let cur = self.sv.rank(self.song.id).cur;
        let same = Rc::ptr_eq(&next, &self.song);
        let html = format!(r#"<div class="hd"><h2>{}</h2></div><p>{} {news}</p><div class="stats num"><div><b>{}</b>starlight</div><div><b>{kills}</b>notes resolved</div><div><b>+{ot}</b>Overtones</div></div><div class="row" style="margin-bottom:14px"><button class="btn alt" data-a="studio" data-i="3">Studio<small>{draws} draw{} waiting</small></button></div><div class="bars">{bars}</div>{}<div class="row"><button class="btn" data-a="next">{}<small id="cd" class="num"></small></button>{}<button class="btn alt" data-a="set">Setlist</button><button class="btn alt" data-a="mapposter">Poster</button></div>"#,
            if win { "In perfect tune" } else { "The tone was lost" },
            if win && is_trial(rank) { format!("You cleared the rank {rank} trial on {name}.") } else if win { format!("{name} cleared at rank {rank}.") } else if is_trial(rank) { format!("The rank {rank} trial holds. Level up and take it again.") } else { format!("{name} {} rank {cur}. Level up and take it again.", if cur < rank { "drops to" } else { "stays at" }) },
            fmt(earned), if draws == 1 { "" } else { "s" },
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
        self.show(Sheet::Rebirth, &format!(r#"<div class="hd"><h2>Rebirth</h2>{CLOSE}</div><div class="pf"><canvas data-p="gyro"></canvas><div><p>Let the geometry dissolve, and begin map {} far stronger.</p><dl><dt>Damage</dt><dd class="num">×{} → <b style="color:var(--gold)">×{}</b></dd><dt>Followers</dt><dd class="num">+{}</dd><dt>Begin with</dt><dd class="num">{} starlight</dd><dt>All songs</dt><dd class="num">start at rank {}</dd></dl></div></div><p>You keep every shape, your Overtones, followers and open songs, and 200 Overtones come with it. Circles and their levels, talents, tuning and starlight are let go.</p><div class="row"><button class="btn gold" data-a="reborn">Begin map {}</button><button class="btn alt" data-a="close">Not yet</button></div>"#,
            to + 1, times(self.sv.mult()), times(mult), fmt(f), fmt(gold), to * crate::maps::STEP + 1, to + 1));
    }
    /// Paint maps one at a time once the sheet is up, so opening it never waits for them to grow
    fn paint_soon(list: Vec<(String, crate::weekly::Plant, bool)>) {
        wasm_bindgen_futures::spawn_local(async move { for (id, p, card) in list { sleep(24).await; app(|a| a.paint(&id, &p, card)); } });
    }
    /// Paint a plant's map onto a canvas already on the page
    fn paint(&mut self, id: &str, p: &crate::weekly::Plant, card: bool) {
        let Some(c) = doc().get_element_by_id(id) else { return };
        let c: HtmlCanvasElement = c.unchecked_into();
        let s = self.week_song(p.week);
        let lay = self.grow(&s, (p.seed, p.gen, crate::weekly::twist(p.week).bonus()));
        let (w, h, d) = fit_canvas(&c);
        let x = ctx2d(&c);
        let _ = x.scale(d, d);
        let pal = &PALETTES[s.pal];
        crate::poster::ground(&x, pal, w, h, h / 2.0);
        let shapes = shapes_of(p);
        let mine = forms::wearing();
        if id.starts_with("lb") { forms::wear([0; 9]) }
        crate::poster::map(&x, &lay, pal, &shapes, if card { (w - h * 1.15, h * 0.04, h * 1.1, h * 0.92) } else { (8.0, 8.0, w - 16.0, h - 16.0) }, 10.0);
        forms::wear(mine);
    }
    pub fn week_sheet(&mut self) {
        self.sv.season();
        if self.playing && !self.paused { self.paused = true; let _ = self.audio.el.pause(); }
        let (p, t) = (self.sv.plant.clone(), crate::weekly::twist(self.sv.plant.week));
        let s = self.week_song(p.week);
        let garden: Vec<crate::weekly::Plant> = self.sv.garden.iter().take(12).cloned().collect();
        let cards: String = garden.iter().enumerate().map(|(i, g)| { let s = self.week_song(g.week); format!(r#"<button class="plot" data-a="poster" data-i="{}" aria-label="Poster of {}"><canvas id="gp{i}"></canvas><b>{}</b><small class="num">Growth {} · {}</small></button>"#, i + 1, esc(s.title()), esc(s.title()), g.gen + 1, fmt(g.best)) }).collect();
        let full = p.gen >= crate::organic::FULL;
        let tier = if self.cloud.signed_in() { self.cloud.meta.tier.min(4) } else { 0 };
        let l = crate::weekly::LEAGUES[tier];
        let ladder: String = crate::weekly::LEAGUES.iter().enumerate().map(|(i, l)| format!(r#"<span class="{}" title="{}"><b>{}</b>{}</span>"#, if i == tier { "on" } else if i < tier { "past" } else { "" }, l.0, l.1, l.0)).collect();
        let news = self.league.last.as_ref().filter(|q| q.week + 1 == p.week).map_or(String::new(), |q| format!(r#"<p class="place">Last week: {} of {} in {}, for {} Overtones. {}</p>"#, crate::app::nth(q.place), q.of, crate::weekly::LEAGUES[q.tier].0, fmt(q.prize as f64), match q.now.cmp(&q.tier) { std::cmp::Ordering::Greater => format!("You moved up to {}.", crate::weekly::LEAGUES[q.now].0), std::cmp::Ordering::Less => format!("You moved down to {}.", crate::weekly::LEAGUES[q.now].0), _ => format!("You stay in {}.", crate::weekly::LEAGUES[q.now].0) }));
        let prizes: String = crate::weekly::PRIZES.iter().map(|(who, by)| format!(r#"<dt>{who}</dt><dd class="num">{}</dd>"#, fmt(by[tier] as f64))).collect();
        self.show(Sheet::Week, &format!(r#"<div class="hd"><h2>{} league</h2>{CLOSE}</div><div class="ladder" role="img" aria-label="League {} of 5">{ladder}</div>{news}<p><b style="color:{}">{} Hz · {}</b> by {}. {}.</p><canvas id="wkm" class="plant" role="img" aria-label="Your map for this week, growth {}"></canvas><p>Everyone here gets the same song, and plays it with their own shapes, notes and gear. Starlight, levels and tuning start from nothing. {}</p><div class="stats num"><div><b>{} of {}</b>growth</div><div><b>{}</b>best score</div><div><b>{}</b>seed</div></div><p><b>{}.</b> {}</p><div class="row"><button class="btn gold" data-a="playweek">{}</button><button class="btn alt" data-a="poster" data-i="0">Poster</button>{}</div>{}{}{}"#,
            l.0, tier + 1, hex(PALETTES[s.pal].c), s.hz, esc(s.title()), s.by, time_left(), p.gen + 1,
            if full { "Your map is fully grown: play on for a better score." } else { "Survive the song and your map grows, which makes every point worth more." },
            p.gen + 1, crate::organic::FULL + 1, if p.best > 0.0 { fmt(p.best) } else { "None yet".into() }, crate::weekly::tag(p.seed), t.name(), t.what(),
            if p.tries == 0 { "Play" } else { "Play again" },
            if p.tries > 0 { r#"<button class="btn alt" data-a="reseed">New seed<small>Starts at growth 1</small></button>"# } else { "" },
            r#"<h3>Your group</h3><div id="lead"><p>Looking up this week’s scores…</p></div>"#,
            format!(r#"<h3>Overtones by place</h3><dl class="facts">{prizes}</dl><p class="fine">Paid when the week ends, at midnight UTC on Sunday. The top tenth of a group moves up a league and the bottom tenth moves down. With fewer than 20 players, only first place moves. Sitting a week out costs nothing.</p>"#),
            if garden.is_empty() { String::new() } else { format!(r#"<h3>Your garden</h3><div class="garden">{cards}</div>"#) }));
        crate::board::load(p.week);
        Self::paint_soon(std::iter::once(("wkm".to_string(), p, false)).chain(garden.into_iter().enumerate().map(|(i, g)| (format!("gp{i}"), g, false))).collect());
    }
    /// Fill in the board on the challenge sheet, if that is still what is open
    pub fn show_board(&mut self, b: Option<crate::board::Board>) {
        let Some(at) = doc().get_element_by_id("lead") else { return };
        let Some(b) = b else { at.set_inner_html(r#"<p>The leaderboard is at <a href="https://gematria.monstrdev.com" target="_blank" rel="noopener">gematria.monstrdev.com</a>. If that is where you are, it cannot be reached right now.</p>"#); return };
        if self.cloud.signed_in() && b.league.tier != self.cloud.meta.tier { self.cloud.set_tier(b.league.tier); self.league = b.league.clone(); return self.week_sheet() }
        self.league = b.league.clone();
        let line = |r: &crate::board::Row, n: Option<u32>, i: usize| format!(r#"<li{}><button data-a="peek" data-i="{i}"><b class="num">{}</b>{}<span>{}{}</span><small class="num">{}Growth {}</small><strong class="num">{}</strong></button></li>"#, if r.me { r#" class="me""# } else { "" }, n.map_or("\u{2013}".into(), |n| n.to_string()), if i < 3 { format!(r#"<canvas id="lb{i}"></canvas>"#) } else { String::new() }, esc(&r.name), if r.me { " (you)" } else { "" }, if r.out { "Not placed \u{b7} " } else { "" }, r.gen + 1, fmt(r.score));
        let (up, down) = crate::weekly::moving(b.total);
        let tier = b.league.tier.min(4);
        let mut n = 0;
        let mut rows = String::new();
        for (i, r) in b.rows.iter().enumerate() {
            if !r.out {
                n += 1;
                if n == up + 1 && tier < 4 && b.total > 1 { rows += &format!(r#"<li class="cut up">Up to {}</li>"#, crate::weekly::LEAGUES[tier + 1].0) }
                if down > 0 && n == b.total - down + 1 && tier > 0 { rows += &format!(r#"<li class="cut down">Down to {}</li>"#, crate::weekly::LEAGUES[tier - 1].0) }
            }
            rows += &line(r, (!r.out).then_some(n), i);
        }
        let mine = match &b.mine { Some(m) if !b.rows.iter().any(|r| r.me) => format!(r#"<ol class="lead">{}</ol>"#, line(m, b.rank, 99)), _ => String::new() };
        at.set_inner_html(&format!(r#"{}{}"#,
            if b.rows.is_empty() { "<p>No scores yet this week. Yours could be the first.</p>".into() } else { format!(r#"<p>{} placed so far. Tap anyone to see the map they grew.</p><ol class="lead">{rows}</ol>{mine}"#, if b.total == 1 { "1 player".into() } else { format!("{} players", fmt(b.total as f64)) }) },
            if self.cloud.signed_in() { format!(r#"<p>You play as <b>{}</b>. <button class="link" data-a="account">Your account</button></p>"#, esc(&self.cloud.meta.name)) } else { r#"<div class="row" style="margin-top:12px"><button class="btn alt" data-a="account">Sign in or create an account<small>To take a place in a league</small></button></div>"#.into() }));
        Self::paint_soon(b.rows.iter().take(3).enumerate().map(|(i, r)| (format!("lb{i}"), crate::weekly::Plant { week: b.week, seed: r.seed, gen: r.gen, crew: r.crew.clone(), ..Default::default() }, false)).collect());
        self.board = Some(b);
    }
    /// Tell the player where the run they just finished puts them
    pub fn ranked(&mut self, b: Option<crate::board::Board>) {
        let Some(at) = doc().get_element_by_id("place") else { return };
        if let Some(b) = &b { self.league = b.league.clone() }
        at.set_text_content(Some(&match b.map(|b| (b.rank, b.total, b.league.tier.min(4), b.mine.is_some_and(|m| m.out))) {
            Some((_, _, t, true)) => format!("Your score is up in {}, without a place.", crate::weekly::LEAGUES[t].0),
            Some((Some(r), n, t, _)) => format!("{} of {} in your {} group. Worth {} Overtones if it holds.", crate::app::nth(r), fmt(n as f64), crate::weekly::LEAGUES[t].0, crate::weekly::PRIZES[match r { 1..=3 => r as usize - 1, 4..=10 => 3, 11..=25 => 4, _ => 5 }].1[t]),
            _ => "Your score is saved here, but the leaderboard could not be reached.".into(),
        }));
    }
    /// Another player's map
    fn peek(&mut self, i: usize) {
        let Some((r, w)) = self.board.as_ref().and_then(|b| Some((if i == 99 { b.mine.clone()? } else { b.rows.get(i)?.clone() }, b.week))) else { return };
        let s = self.week_song(w);
        let p = crate::weekly::Plant { week: w, seed: r.seed, gen: r.gen, crew: r.crew.clone(), ..Default::default() };
        let who = r.name.clone();
        let mine = forms::wearing();
        if !r.me { forms::wear([0; 9]) }
        let lay = self.grow(&s, (p.seed, p.gen.min(crate::organic::FULL), crate::weekly::twist(w).bonus()));
        let c = crate::poster::poster(&lay, &PALETTES[s.pal], &shapes_of(&p), &crate::poster::Sheet { title: s.title(), over: who.clone(), stats: vec![(fmt(r.score), "score".into()), (format!("{} of {}", r.gen + 1, crate::organic::FULL + 1), "growth".into()), (crate::weekly::tag(r.seed), "seed".into())], foot: format!("Week of {}. No two maps are alike.", week_date(w)) });
        forms::wear(mine);
        self.poster_sheet(c, &who, if r.me { "Your map" } else { "Their map" });
        self.peeking = true;
    }
    pub fn week_results(&mut self, win: bool, score: f64, record: bool, gen: u32, sent: Option<bool>) {
        let (kills, best) = self.run.as_ref().map_or((0, 0), |r| (r.kills, r.best));
        let p = self.sv.plant.clone();
        let grew = p.gen > gen;
        let line = if grew { let (a, b) = (crate::organic::stage(gen, crate::organic::Bonus::None), crate::organic::stage(gen + 1, crate::organic::Bonus::None)); let mut v = vec![]; if b.lanes > a.lanes { v.push("another ring of staff") } if b.gates > a.gates { v.push("a new gate") } if b.circles > a.circles { v.push("more circles") } if b.gifts > a.gifts { v.push("another gift") } format!("You held the tone, and your map grew: {}.", v.join(", ")) } else if win { "You held the tone on a fully grown map.".into() } else { "The tone was lost. Your map waits as it is.".to_string() };
        let html = format!(r#"<div class="hd"><h2>{}</h2></div><p>{line}{}</p><canvas id="wkm" class="plant" role="img" aria-label="Your map"></canvas><div class="stats num"><div><b>{}</b>{}</div><div><b>{kills}</b>notes resolved</div><div><b>{best}</b>best streak</div></div>{}<div class="row"><button class="btn gold" data-a="playweek">{}</button><button class="btn alt" data-a="week">League</button><button class="btn alt" data-a="poster" data-i="0">Poster</button><button class="btn alt" data-a="home">Back to setlist</button></div>"#,
            if win { "In perfect tune" } else { "So close" }, if self.sped && !record { " Scores made at high speed are not kept." } else { "" }, fmt(score), if record { "new best score" } else { "score" }, match sent { Some(true) => r#"<p id="place" class="place" role="status">Finding your place…</p>"#, Some(false) => r#"<div class="row" style="margin-bottom:10px"><button class="btn gold" data-a="account">Enter this in the league<small>Takes a username and a tap</small></button></div>"#, None => "" }, if grew { format!("Play growth {}", p.gen + 1) } else { "Try again".into() });
        self.show(Sheet::Results, &html);
        self.next = None;
        self.countdown = None;
        Self::paint_soon(vec![("wkm".into(), p, false)]);
    }
    /// Show a poster, ready to save or share
    fn poster_sheet(&mut self, c: HtmlCanvasElement, name: &str, head: &str) {
        if self.playing && !self.paused { self.paused = true; let _ = self.audio.el.pause(); }
        let Ok(url) = c.to_data_url() else { return };
        let file = format!("gematria-{}.png", name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>());
        self.show(Sheet::Poster, &format!(r#"<div class="hd"><h2>{head}</h2>{CLOSE}</div><img class="poster" id="pimg" alt="Poster of the map for {}" src="{url}"><div class="row" style="margin-top:12px"><a class="btn gold" id="psave" download="{file}" href="{url}">Save image</a><button class="btn alt" id="pshare" hidden>Share</button></div><p>You can also press and hold the picture to save it.</p>"#, esc(name)));
        // sharing needs a small piece of the page's own script, where the browser allows it
        let _ = js_sys::Reflect::get(&window(), &"gemShare".into()).ok().and_then(|f| f.dyn_into::<js_sys::Function>().ok()).map(|f| f.call2(&window(), &el::<Element>("pshare"), &file.into()));
    }
    fn week_poster(&mut self, i: usize) {
        let Some(mut p) = (if i == 0 { Some(self.sv.plant.clone()) } else { self.sv.garden.get(i - 1).cloned() }) else { return };
        let s = self.week_song(p.week);
        // the map as it stands, dressed in the shapes of its best run
        let shapes = shapes_of(&p);
        let lay = self.grow(&s, (p.seed, p.gen, crate::weekly::twist(p.week).bonus()));
        p.gen += 1;
        let c = crate::poster::poster(&lay, &PALETTES[s.pal], &shapes, &crate::poster::Sheet { title: s.title(), over: format!("Week of {}", week_date(p.week)), stats: vec![(fmt(p.best), "best score".into()), (format!("{} of {}", p.gen, crate::organic::FULL + 1), "growth".into()), (crate::weekly::tag(p.seed), "seed".into())], foot: format!("Grown from {} Hz by {}. No two maps are alike.", s.hz, s.by) });
        self.poster_sheet(c, s.title(), "Your map");
    }
    /// A poster of whatever stage was just played
    fn song_poster(&mut self) {
        self.countdown = None;
        let s = self.song.clone();
        let Some(r) = &self.run else { return };
        let shapes: Vec<Option<Item>> = self.sv.crew.iter().map(|c| c.map(|c| c.item)).collect();
        let c = crate::poster::poster(&self.lay, &PALETTES[s.pal], &shapes, &crate::poster::Sheet { title: s.title(), over: if s.file.is_some() { "My song".into() } else { s.place.into() }, stats: vec![(format!("{}", r.rank), "rank".into()), (format!("{}", r.kills), "notes resolved".into()), self.plot.map_or((format!("{}", r.best), "best streak".into()), |p| (crate::weekly::tag(p.0), "seed".into()))], foot: if self.plot.is_some() { "Grown from the music and one player's seed. No two maps are alike.".into() } else { format!("{} Hz. Music by {}.", s.hz, s.by) } });
        self.poster_sheet(c, s.title(), "Your map");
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
            + &check("chorus", "Auto chorus", s.chorus, "Saves it for a loud passage") + &check("next", "Auto next song", s.next, "") + &check("tune", "Retune my songs", s.tune, "Shifts your own files to the nearest tone") + &check("calm", "Reduce motion", s.calm, "Stops pulses, shake and flashes");
        self.show(Sheet::Pause, &format!(r#"<div class="hd"><h2>Paused</h2>{CLOSE}</div><div class="row"><button class="btn" data-a="close">Resume</button><button class="btn alt" data-a="again">Restart song</button></div><div class="set">{set}</div>
<h3>Account</h3><p style="margin:4px 0 10px">{}</p><div class="row"><button class="btn alt" data-a="account">{}</button></div>
{}
<details><summary>How it works</summary><ul><li>Bass brings Flats, mids bring Discords, treble brings Sharps. The louder the song, the more arrive.</li><li>Cacophony comes at the biggest rise in energy.</li><li>Match a shape’s band to a note for 1.5× damage. Each hits harder when the song is strong in its band.</li><li>Starlight comes in every second a song plays: your map’s number times the song’s rank. Losing is part of it, and every song leaves you stronger.</li><li>Finish any song for 10 Overtones. They pay for draws in the Studio, where shapes combine: grey, green, blue, purple, then gold.</li><li>Levels belong to the circle, so a better shape plays at full level straight away.</li><li>A better shape counts towards a recipe as the simpler ones it was made from. It breaks down by itself when a form needs it, or whenever you ask.</li><li>A perfect form earns a talent point every 5 levels. A gold diamond means one is waiting.</li><li>Write music in the Studio. As the chorus fills, each quarter of it sends one of your bars up the staff to fight, and a chorus sends them all at once, twice as strong. A new bar opens on maps 2, 3 and 4.</li><li>Tune Ophanim to send them more often and make them stronger.</li><li>The Foundry casts gear for Ophanim: eight musical markings, each doing what it means. The best piece of each is always worn.</li><li>Some circles carry gifts. A blue Lens sees further, a gold Amplifier hits harder, a pink Echo repeats its shots.</li><li>Notes linger at a green fermata. They rush a red accent, but pay more if caught there.</li><li>Tap a shape to open it. Hold it to pick it up, then drag it to another circle, or let go and tap where it should go. Two shapes trade places.</li><li>Pinch or scroll to zoom, and drag an empty part of the map to look around.</li><li>Every song has its own map, and every 5 ranks it grows: more staff, more circles, then further gates.</li><li>The fifth rank of each map is a trial, far tougher than the rest. Clear one and Rebirth is ready: it carries 10 times the damage into the next map, where the notes are too strong without it.</li><li>Shapes beyond a small map’s nine circles wait for a bigger one. Where the staff divides, the notes take turns.</li><li>Tap the stage on the beat to strike and fill the chorus.</li><li>Keys: Space taps, C starts the chorus, 1–9 open the first nine circles, Z zooms, arrows move the map, P pauses.</li><li>Progress is saved in this browser, and to your account if you have one.</li></ul></details>
<details><summary>Erase progress</summary><div class="row"><button class="btn alt" data-a="wipe">Erase everything</button></div></details>"#,
            if self.cloud.signed_in() { format!("You play as <b>{}</b>.", esc(&self.cloud.meta.name)) } else { "Progress is only on this device. An account keeps it safe and takes it anywhere.".into() }, if self.cloud.signed_in() { "Your account" } else { "Sign in or create an account" },
            if self.song.week { r#"<h3>Weekly challenge</h3><div class="row"><button class="btn alt" data-a="home">Leave the challenge</button></div>"#.to_string() } else { format!(r#"<h3>Rebirth</h3><p style="margin:4px 0 10px">{}</p><div class="row"><button class="btn gold" data-a="rebirth" {}>{}</button></div>"#,
            if ready.is_some() { format!("You are ready to leave map {} behind.", self.sv.maps + 1) } else { format!("Clear the rank {goal} trial on any song. Rebirth then carries {REBORN} times the damage into the next map.") },
            if ready.is_none() { "disabled" } else { "" }, if ready.is_some() { "See what Rebirth brings".into() } else { format!("Opens at the rank {goal} trial") }) }));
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
                self.level_up();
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
            "swap" => if let Some(Sheet::Slot(i)) = self.sheet { self.spare_sheet(i, true) },
            "hire" => if let Some(Sheet::Hire { slot, .. }) = self.sheet {
                let item = num("data-id") as Item;
                if item as usize >= forms::ITEMS || (self.sv.lv[slot] == 0 && !self.sv.open(slot)) { return }
                self.sv.place(slot, item);
                self.level_flash(slot);
                self.bought();
                self.close();
                self.save();
                if self.sv.luck.pulls == 0 && self.home.is_none() { self.toast("Five draws are waiting for you in the Studio.") }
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
                self.deed(crate::vault::Deed::Rebirth { to, pay: crate::save::REBIRTH_OT });
                self.sv.reborn(to, first.pay);
                self.reborn = true;
                self.save();
                self.paused = false;
                let msg = format!("{} starlight to begin with. Tap a circle to place your first shape, free.", fmt(self.sv.gold));
                self.play(first, Some(msg));
            }
            "week" => self.week_sheet(),
            "playweek" => { if self.title { self.leave_title(); } self.play_week() }
            "home" => self.home_song(),
            "studio" => self.studio(num("data-i") as u8),
            "tab" => self.studio(num("data-i") as u8),
            "item" => { self.skin = None; self.item_sheet((num("data-i") as Item).min(forms::ITEMS as u8 - 1)) }
            "combine" => self.combine((num("data-i") as Item).min(forms::ITEMS as u8 - 1)),
            "split" => { let i = (num("data-i") as Item).min(forms::ITEMS as u8 - 1); if !forms::perfect(i) || sure("Tap again to break down a perfect form") { self.split(i) } }
            "skins" => self.skins_sheet(),
            "tryon" => { let i = (num("data-i") as Item).clamp(GOLD, forms::ITEMS as u8 - 1); self.skin = Some(num("data-k").min(3) as u8); if self.sheet == Some(Sheet::Item(i)) { self.item_stay(i) } else { self.item_sheet(i) } }
            "wear" => self.wear(num("data-i") as Item, num("data-k").min(3) as u8),
            "unlock" => if sure("Tap again to unlock") { self.unlock(num("data-i") as Item, num("data-k").min(3) as u8) },
            "best" => self.place_best(),
            "buy" => self.buy_shapes(num("data-n") as u32),
            "sellers" => self.sell_sheet(num("data-i") as u8),
            "sell" => { let (t, i, n) = (num("data-b") as u8, num("data-i") as u8, num("data-n") as u32); if (n == 1 && crate::studio::tier_of(t, i) < 3) || sure("Sure?") { self.sell(t, i, n) } }
            "selltier" => if sure("Tap again to sell") { self.sell_tier(num("data-i") as u8, num("data-k")) },
            "keep" => { self.sv.set.keep = !self.sv.set.keep; self.save(); self.studio_stay(3) }
            "draw" => if self.tool == 1 { self.draw_notes(num("data-n") as u32) } else if self.tool == 2 { self.draw_gear(num("data-n") as u32) } else { self.draw_shapes(num("data-n") as u32) },
            "tool" => { self.tool = num("data-i").min(2) as u8; self.studio(3) }
            "bar" => { self.bar = num("data-i").min(3); self.studio(1) }
            "slot" => { self.slot = num("data-i").min(7); self.studio_stay(2) }
            "clef" => { self.sv.clef = num("data-i").min(2); self.dressed(); self.studio_stay(2) }
            "forge" => self.forge(num("data-i") as u8),
            "forgeall" => self.forge_all(),
            "write" => self.write_note(num("data-i") as u8),
            "unwrite" => self.unwrite(num("data-b"), num("data-i")),
            "note" => self.note_sheet((num("data-i") as u8).min(47)),
            "merge" => self.merge(num("data-i") as u8),
            "mergeall" => self.merge_all(),
            "compose" => { self.sv.compose(); self.rewritten("Your strongest notes are written down.") }
            "hear" => self.hear(),
            "owner" => self.owner_sheet(),
            "speed" => { self.set_speed(num("data-n") as u32); self.owner_sheet() }
            "players" => self.players_sheet(),
            "p-name" => if sure("Sure?") { self.player_action("p-name", num("data-i")) },
            "p-unban" => if sure("Sure?") { self.player_action("p-unban", num("data-i")) },
            "p-gift" => self.player_action("p-gift", num("data-i")),
            "p-ban" => self.player_action("p-ban", num("data-i")),
            "grant" => self.grant(),
            "auto" => { let v = !self.sv.set.auto; self.sv.set.auto = v; self.toast(if v { "Starlight now goes to the cheapest level." } else { "Auto-level is off." }); self.save(); if let Some(Sheet::Slot(i)) = self.sheet { self.slot_sheet(i) } }
            "poster" => self.week_poster(num("data-i")),
            "peek" => self.peek(num("data-i")),
            "agree" => self.agree(),
            "account" => self.account_sheet(),
            a if a.starts_with("acc-") => self.account_action(a),
            "mapposter" => self.song_poster(),
            "reseed" => if sure("Tap again to start over") {
                let p = &mut self.sv.plant;
                *p = crate::weekly::Plant { week: p.week, seed: p.seed.wrapping_mul(0x9e37_79b1).wrapping_add(0x7f4a_7c15), best: p.best, tries: p.tries, ..Default::default() };
                self.save();
                self.week_sheet();
            },
            "wipe" => if sure("Tap again to erase") { self.wipe() },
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
    /// A finger or button goes down. Let go soon and it was a tap, which opens what is under it. Held, it picks a shape up.
    /// It may be a tap, the start of carrying a shape, or of moving the map, so wait and see.
    fn press(&mut self, id: i32, cx: f32, cy: f32, touch: bool) -> bool {
        if self.title || self.sheet.is_some() || self.run.is_none() { self.hands.clear(); return false }
        self.hands.retain(|h| h.0 != id);
        self.hands.push((id, cx, cy));
        if self.hands.len() > 1 { (self.drag, self.pan) = (None, None); return true }
        let (x, y) = self.world(cx, cy);
        let hit = self.slot_at(x, y, (26.0 / self.sc).max(84.0));
        self.cam.to = None;
        let h = self.lay.heart;
        let open = if let Some(i) = hit {
            if self.sv.crew[i].is_some() && self.moving.is_none() { self.drag = Some(Drag { from: i, x, y, start: (cx, cy), at: (cx, cy), moved: false, far: false, since: crate::app::now(), touch }); return true }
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
        if let Some(d) = &mut self.drag {
            (d.x, d.y, d.at) = (at.0, at.1, (cx, cy));
            if (cx - d.start.0).hypot(cy - d.start.1) > SLOP {
                d.far = true;
                // a finger that slides off before the shape is picked up is moving the map; a mouse has the wheel for that
                if d.touch && !d.moved { self.pan = Some(Pan { open: None, start: d.start, moved: false }); self.drag = None } else { d.moved = true }
            }
        }
        let Some(p) = &mut self.pan else { return };
        let first = !p.moved;
        if (cx - p.start.0).hypot(cy - p.start.1) > SLOP { p.moved = true }
        if p.moved { let from = if first { p.start } else { was }; self.slew(cx - from.0, cy - from.1) }
    }
    fn drop(&mut self, id: i32) {
        self.hands.retain(|h| h.0 != id);
        // one finger left after a pinch goes on moving the map
        if let Some(h) = self.hands.first() { self.pan = Some(Pan { open: None, start: (h.1, h.2), moved: true }); return }
        if let Some(p) = self.pan.take() { if !p.moved { if let Some(from) = self.moving.take() { if let Some(i) = p.open.filter(|i| *i < SLOTS) { self.trade(from, i, None) } return } match p.open { Some(SLOTS) => self.gyro_sheet(), Some(i) => self.slot_sheet(i), None => {} } } }
        let Some(d) = self.drag.take() else { return };
        if !d.moved { return self.slot_sheet(d.from) }
        // picked up and let go on the spot: the next circle tapped is where it goes
        if !d.far { self.moving = Some(d.from); return self.toast("Tap the circle it should move to.") }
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
        if k == "Enter" && self.sheet == Some(Sheet::Owner) && doc().active_element().is_some_and(|a| a.id() == "gnum") { e.prevent_default(); return self.grant() }
        if k == "Enter" && self.sheet == Some(Sheet::Account) && self.submit() { return e.prevent_default() }
        if self.title && self.sheet.is_none() { return }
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
            "s" | "S" if self.cloud.owner() => { let s = self.sv.set.speed; self.set_speed(if s >= 8 { 1 } else { s * 2 }) }
            "z" | "Z" => self.toggle_zoom(),
            "+" | "=" | "-" | "_" => { let (x, y) = (self.gfx.w / 2.0, self.cam.top + self.cam.room / 2.0); self.zoom_at(if k == "+" || k == "=" { 1.25 } else { 0.8 }, x, y) }
            "ArrowLeft" => self.slew(70.0, 0.0),
            "ArrowRight" => self.slew(-70.0, 0.0),
            "ArrowUp" => self.slew(0.0, 70.0),
            "ArrowDown" => self.slew(0.0, -70.0),
            _ => if let Ok(n @ 1..=9) = k.parse::<usize>() { if let Some(from) = self.moving.take() { self.trade(from, n - 1, None) } else { self.slot_sheet(n - 1) } },
        }
    }
    /// Something is happening that is worth saving. Whatever is done while paused saves itself.
    fn busy_now(&self) -> bool { self.playing && !self.paused }
    fn leave_title(&mut self) { self.audio.unlock(self.sv.set.music, self.sv.set.sfx) }
    fn home_song(&mut self) { let s = self.songs.iter().find(|s| s.id == self.sv.song).unwrap_or(&self.songs[0]).clone(); self.play(s, None) }
    pub fn start(&mut self) {
        if !self.title { return }
        self.leave_title();
        let away = (js_sys::Date::now() - self.sv.last) / 1000.0;
        let off = self.sv.away(away);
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
/// How far a press may wander, in screen pixels, and still be a tap
const SLOP: f32 = 12.0;
/// A tap on the stage opens a sheet as the finger lifts. The phone then sends a click to whatever is now under that
/// spot, which is the sheet or the veil behind it, and would close it again. A click only counts where its press began.
fn no_ghosts(win: &Window) {
    let from = Rc::new(std::cell::Cell::new(false));
    let f = from.clone();
    let on_stage = |e: &Event| e.target().and_then(|t| t.dyn_into::<Element>().ok()).is_some_and(|t| t.id() == "cv");
    let down = Closure::<dyn FnMut(Event)>::new(move |e: Event| f.set(on_stage(&e)));
    let click = Closure::<dyn FnMut(Event)>::new(move |e: Event| if from.take() && !on_stage(&e) { e.prevent_default(); e.stop_propagation() });
    let _ = win.add_event_listener_with_callback_and_bool("pointerdown", down.as_ref().unchecked_ref(), true);
    let _ = win.add_event_listener_with_callback_and_bool("click", click.as_ref().unchecked_ref(), true);
    down.forget();
    click.forget();
}
pub fn bind() {
    let win = window();
    no_ghosts(&win);
    on::<Event>(&el("cv"), "contextmenu", |e| e.prevent_default());
    let click = |id: &str, f: fn(&mut App)| on::<Event>(&el(id), "click", move |_| { app(f); });
    click("start", |a| a.enter("start"));
    click("bSet", |a| a.setlist());
    click("bOwn", |a| a.owner_sheet());
    click("bZoom", |a| a.toggle_zoom());
    click("bReb", |a| a.rebirth_sheet());
    click("week", |a| a.enter("week"));
    click("who", |a| a.enter("who"));
    click("bMenu", |a| a.pause_sheet());
    click("cho", |a| a.chorus_button());
    click("bStu", |a| { let t = if a.sv.makeable() { 0 } else if a.sv.mergeable() > 0 { 1 } else if a.sv.forgeable() > 0 { 2 } else if a.sv.ot >= forms::DRAW { 3 } else { 0 }; a.studio(t) });
    click("veil", |a| if !a.ended || a.sheet != Some(Sheet::Results) { a.close() });
    on::<Event>(&el("sheet"), "click", |e| {
        // a tap anywhere hurries a draw along
        let _ = el::<Element>("sheet").class_list().add_1("skip");
        let Some(b) = e.target().and_then(|t| t.dyn_into::<Element>().ok()).and_then(|t| t.closest("[data-a]").ok().flatten()) else { return };
        if !b.has_attribute("disabled") { app(|a| a.action(b.unchecked_ref())); }
    });
    // the one button that has to be held: by finger, mouse, or the Enter or Space key. Anything that breaks the hold starts it over.
    fn holds(e: &Event) -> Option<Element> { e.target()?.dyn_into::<Element>().ok()?.closest("#hold").ok()? }
    on::<PointerEvent>(&el("sheet"), "pointerdown", |e| if let Some(b) = holds(&e) { let _ = b.set_pointer_capture(e.pointer_id()); app(|a| a.hold_start()); });
    for name in ["pointerup", "pointercancel", "lostpointercapture", "focusout", "keyup"] { on::<Event>(&el("sheet"), name, |_| { app(|a| a.hold_stop()); }) }
    on::<KeyboardEvent>(&el("sheet"), "keydown", |e| if matches!(e.key().as_str(), "Enter" | " ") && holds(&e).is_some() { e.prevent_default(); if !e.repeat() { app(|a| a.hold_start()); } });
    on::<Event>(&el("sheet"), "contextmenu", |e| if holds(&e).is_some() { e.prevent_default() });
    on::<Event>(&win, "blur", |_| { app(|a| a.hold_stop()); });
    on::<Event>(&el("sheet"), "input", |e| { if let Some(i) = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) { app(|a| a.setting(&i)); } });
    on::<Event>(&el("sheet"), "change", |e| {
        let Some(i) = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()).filter(|i| i.id() == "own") else { return };
        if let Some(f) = i.files().and_then(|f| f.get(0)) { wasm_bindgen_futures::spawn_local(own_song(f)) }
    });
    on::<PointerEvent>(&el("cv"), "pointerdown", |e| {
        // keep following the finger even if it leaves the canvas
        if app(|a| a.press(e.pointer_id(), e.client_x() as f32, e.client_y() as f32, e.pointer_type() != "mouse")) == Some(true) { let _ = el::<Element>("cv").set_pointer_capture(e.pointer_id()); }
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
    on::<Event>(&win, "pagehide", |_| { app(|a| if !a.title { if a.busy_now() { a.save() } a.push_new() }); });
    on::<Event>(&doc(), "visibilitychange", |_| { app(|a| { if !hidden() { a.cloud_back(); a.audio.resume() } else if !a.title { if a.busy_now() { a.save() } a.push_new() } }); });

    // with the tab in the background the song keeps playing and the rules keep running
    let mut last = now();
    let bg = Closure::<dyn FnMut()>::new(move || {
        let t = now();
        if hidden() { app(|a| { let dt = (t - last).min(2.0); a.step(dt); if let Some(r) = &mut a.run { r.events.clear() } a.chores(dt) }); }
        last = t;
    });
    let _ = win.set_interval_with_callback_and_timeout_and_arguments_0(bg.as_ref().unchecked_ref(), 400);
    bg.forget();
    let sv = Closure::<dyn FnMut()>::new(|| { app(|a| { if !a.title && a.busy_now() { a.save() } a.cloud_tick() }); });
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
