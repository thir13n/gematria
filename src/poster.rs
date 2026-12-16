//! A map as a picture: small on cards, and full size as a poster to save or share.
use crate::art::{build, Palette};
use crate::forms::Item;
use crate::sim::{Gift, Layout, MarkKind};
use crate::ui::{doc, hex};
use std::f64::consts::{PI, TAU};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

pub struct Sheet<'a> { pub title: &'a str, pub over: String, pub stats: Vec<(String, String)>, pub foot: String }
const W: f64 = 1080.0;
const H: f64 = 1350.0;

fn shape(x: &CanvasRenderingContext2d, i: Item, r: f64) {
    x.begin_path();
    for s in crate::glyph::glyph(i).subs { for (k, p) in s.iter().enumerate() { let p = (p.0 as f64 * r, p.1 as f64 * r); if k == 0 { x.move_to(p.0, p.1) } else { x.line_to(p.0, p.1) } } }
    x.stroke();
}
/// Draw a map to fit a box
pub fn map(x: &CanvasRenderingContext2d, lay: &Layout, p: &Palette, shapes: &[Option<Item>], bx: (f64, f64, f64, f64), glow: f64) {
    let z = (bx.2 / lay.w).min(bx.3 / lay.h);
    x.save();
    let _ = x.translate(bx.0 + (bx.2 - lay.w * z) / 2.0, bx.1 + (bx.3 - lay.h * z) / 2.0);
    let _ = x.scale(z, z);
    x.set_line_join("round");
    x.set_line_cap("round");
    let path = |t: &[crate::sim::TrackPoint], v: f64| { x.begin_path(); for q in t.iter().step_by(4).chain(t.last()) { let (a, b) = (q.x + q.nx * v, q.y + q.ny * v); x.line_to(a, b) } };
    let (c, d) = (hex(p.c), hex(p.d));
    x.set_shadow_color(&c);
    for (w, s) in [(112.0, c.as_str()), (102.0, "#07050f")] { for t in &lay.tracks { path(t, 0.0); x.set_shadow_blur(if w > 110.0 { glow } else { 0.0 }); x.set_line_width(w); x.set_stroke_style_str(s); x.stroke() } }
    for t in &lay.tracks { for l in 0..5 { path(t, (l as f64 - 2.0) * 18.0); x.set_line_width(4.0); x.set_stroke_style_str(if l % 2 == 0 { &c } else { &d }); x.set_global_alpha(0.75); x.stroke() } }
    x.set_global_alpha(1.0);
    for m in &lay.marks { x.begin_path(); let _ = x.arc(m.x, m.y, m.r * 0.72, 0.0, TAU); x.set_line_width(6.0); x.set_stroke_style_str(if m.kind == MarkKind::Accent { "#ff4d7d" } else { "#5dffb0" }); x.stroke() }
    for (i, s) in lay.slots.iter().enumerate() {
        x.save();
        let _ = x.translate(s.0, s.1);
        if let Some(g) = lay.gift(i) { x.begin_path(); let _ = x.arc(0.0, 0.0, 104.0, 0.0, TAU); x.set_line_width(7.0); x.set_stroke_style_str(&hex(gift_col(g))); x.stroke() }
        x.begin_path();
        let _ = x.arc(0.0, 0.0, 84.0, 0.0, TAU);
        x.set_fill_style_str("#07050f");
        x.fill();
        let s = shapes.get(i).copied().flatten();
        let col = s.map_or(d.clone(), |s| hex(crate::forms::look(s)));
        x.set_stroke_style_str(&col);
        x.set_shadow_color(&col);
        x.set_shadow_blur(if s.is_some() { glow * 0.6 } else { 0.0 });
        x.set_line_width(if s.is_some() { 5.0 } else { 4.0 });
        x.set_global_alpha(if s.is_some() { 1.0 } else { 0.55 });
        x.stroke();
        if let Some(s) = s { if crate::forms::worn(s) > 0 { crate::ui::dyed(x, crate::forms::worn(s), 70.0) } x.set_line_width(4.0); shape(x, s, 70.0) }
        x.restore();
    }
    // Ophanim, looking straight out
    let _ = x.translate(lay.heart.0, lay.heart.1);
    x.begin_path(); let _ = x.arc(0.0, 0.0, 150.0, 0.0, TAU); x.set_fill_style_str("#07050f"); x.fill();
    x.set_shadow_color(&d); x.set_shadow_blur(glow); x.set_line_width(8.0); x.set_stroke_style_str(&d); x.stroke();
    x.set_line_width(5.0); x.set_stroke_style_str(&c);
    for i in 0..4 { x.begin_path(); let _ = x.ellipse(0.0, 0.0, 128.0, 40.0 + i as f64 * 9.0, i as f64 * PI / 4.0 + 0.3, 0.0, TAU); x.stroke() }
    x.set_shadow_blur(0.0);
    for (r, s) in [(62.0, "#cfc6e2"), (40.0, c.as_str()), (19.0, "#07050f")] { x.begin_path(); let _ = x.arc(0.0, 0.0, r, 0.0, TAU); x.set_fill_style_str(s); x.fill() }
    x.begin_path(); let _ = x.arc(-16.0, -18.0, 8.0, 0.0, TAU); x.set_fill_style_str("#ffffff"); x.fill();
    x.restore();
}
pub fn gift_col(g: Gift) -> u32 { match g { Gift::Lens => 0x35e8ff, Gift::Amplifier => 0xffc53a, Gift::Echo => 0xff7ae0 } }
pub fn ctx(c: &HtmlCanvasElement) -> CanvasRenderingContext2d { c.get_context("2d").unwrap().unwrap().unchecked_into() }
pub fn ground(x: &CanvasRenderingContext2d, p: &Palette, w: f64, h: f64, cy: f64) {
    x.set_fill_style_str(&hex(p.g));
    x.fill_rect(0.0, 0.0, w, h);
    if let Ok(g) = x.create_radial_gradient(w / 2.0, cy, 0.0, w / 2.0, cy, w * 0.75) { let _ = g.add_color_stop(0.0, &hex(p.h)); let _ = g.add_color_stop(1.0, &hex(p.g)); x.set_fill_style_canvas_gradient(&g); x.fill_rect(0.0, 0.0, w, h) }
}
/// The whole poster, 4 by 5
pub fn poster(lay: &Layout, p: &Palette, shapes: &[Option<Item>], t: &Sheet) -> HtmlCanvasElement {
    let c: HtmlCanvasElement = doc().create_element("canvas").unwrap().unchecked_into();
    c.set_width(W as u32);
    c.set_height(H as u32);
    let x = ctx(&c);
    ground(&x, p, W, H, 610.0);
    // the tone's own figure, faint behind the map
    x.begin_path();
    for s in build(p.fig).subs { for (i, (a, b)) in s.iter().enumerate() { let (a, b) = (W / 2.0 + *a as f64 * 640.0, 610.0 + *b as f64 * 640.0); if i == 0 { x.move_to(a, b) } else { x.line_to(a, b) } } }
    x.set_global_alpha(0.16); x.set_line_width(2.0); x.set_stroke_style_str(&hex(p.c)); x.stroke(); x.set_global_alpha(1.0);
    map(&x, lay, p, shapes, (60.0, 190.0, 960.0, 830.0), 26.0);
    let text = |s: &str, at: (f64, f64), font: &str, col: &str, align: &str, max: f64| { x.set_font(font); x.set_text_align(align); x.set_fill_style_str(col); let _ = x.fill_text_with_max_width(s, at.0, at.1, max); };
    let disp = |n: u32| format!("400 {n}px 'Dela Gothic One', sans-serif");
    let body = |n: u32| format!("700 {n}px 'M PLUS Rounded 1c', 'M PLUS 1p', system-ui, sans-serif");
    text("Gematria", (60.0, 108.0), &disp(46), "#ffffff", "left", 400.0);
    text(&t.over, (W - 60.0, 104.0), &body(30), &hex(p.d), "right", 560.0);
    x.set_font(&disp(76));
    let size = (76.0 * (960.0 / x.measure_text(t.title).map_or(960.0, |m| m.width())).min(1.0)).max(38.0) as u32;
    x.set_shadow_color(&hex(p.c)); x.set_shadow_blur(30.0);
    text(t.title, (60.0, 1128.0), &disp(size), &hex(p.c), "left", 960.0);
    x.set_shadow_blur(0.0);
    for (i, (v, k)) in t.stats.iter().enumerate() { let at = 60.0 + i as f64 * 320.0; text(v, (at, 1212.0), &disp(44), "#ffffff", "left", 300.0); text(k, (at, 1248.0), &body(26), "#b9b0d6", "left", 300.0) }
    text(&t.foot, (60.0, 1308.0), &body(24), "#8d84ad", "left", 960.0);
    c
}
