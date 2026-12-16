//! The stage: loads songs, keeps time, turns game events into light, and runs the heads-up display.
use crate::analysis::{Analyser, BeatMap};
use crate::art::{blink, dashes, drift, Art, FoeLook, GyroLook, Palette, TowerLook, BAD, GOLD, INK, PALETTES};
use crate::audio::{Audio, Cue};
use crate::maps;
use crate::gfx::{rgb, Col, Gfx, Path};
use crate::forms;
use crate::gear;
use crate::notes;
use crate::save::{Bag, Save, RANK_OT, SONG_OT, TRIAL_OT};
use crate::organic::{self, Bonus};
use crate::weekly;
use crate::board::{self, Board};
use crate::cloud::Cloud;
use crate::vault::{Deed, Ledger};
use crate::sim::*;
use crate::ui::{self, el, Sheet};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::rc::Rc;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::*;

pub struct Song { pub id: &'static str, pub hz: u32, pub name: String, pub short: Option<&'static str>, pub by: &'static str, pub place: &'static str, pub said: &'static str, pub base: f64, pub pay: f64, pub map: Rc<BeatMap>, pub pal: usize, pub rate: f64, pub file: Option<Blob>, /// one of the weekly challenge's songs
    pub week: bool }
impl Song { pub fn title(&self) -> &str { self.short.unwrap_or(&self.name) } }
pub const BAND_COL: [u32; 3] = [0xff6a5c, 0xffd23e, 0x6ff0ff];

pub fn songs() -> Vec<Rc<Song>> {
    let maps: HashMap<String, BeatMap> = serde_json::from_str(include_str!("../assets/maps.json")).unwrap();
    type Row = (&'static str, u32, &'static str, Option<&'static str>, &'static str, &'static str, &'static str, f64, f64);
    const ROWS: [Row; 9] = [
        ("dreaming", 396, "Dreaming of you", None, "Komiku", "Seed of Life", "Said to release fear and guilt", 1.15, 0.8),
        ("sunflower", 417, "Champ de tournesol", None, "Komiku", "Golden Spiral", "Said to undo what is stuck", 1.9, 1.5),
        ("decisive", 528, "Decisive battle with the childhood friend", Some("Decisive battle"), "Komiku", "Flower of Life", "The \u{201c}miracle\u{201d} or \u{201c}love\u{201d} tone", 3.0, 2.2),
        ("frozen", 639, "Frozen Jungle", None, "Komiku", "Torus", "Said to mend relationships", 4.6, 3.1),
        ("cyber", 741, "Cyber Anxiety", None, "HoliznaCC0", "Sri Yantra", "Said to wake intuition", 6.6, 4.2),
        ("techno", 852, "Action Techno", None, "Komiku", "Metatron\u{2019}s Cube", "Said to restore inner order", 9.5, 5.6),
        ("space", 963, "Space!", None, "HoliznaCC0", "Tree of Life", "Said to reach the divine", 13.0, 7.2),
        ("gear", 174, "Cyber-Gear", None, "Koi-discovery", "Enneagram", "Said to dull pain", 17.5, 9.2),
        ("scope", 285, "Electroscope", None, "Koi-discovery", "64 Tetrahedra", "Said to restore the body", 23.0, 11.5),
    ];
    ROWS.iter().enumerate().map(|(i, r)| Rc::new(Song { id: r.0, hz: r.1, name: r.2.into(), short: r.3, by: r.4, place: r.5, said: r.6, base: r.7, pay: r.8, map: Rc::new(maps[r.0].clone()), pal: [0, 1, 2, 3, 4, 5, 9, 7, 8][i], rate: 1.0, file: None, week: false })).collect()
}
pub fn week_songs() -> Vec<Rc<Song>> {
    let maps: HashMap<String, BeatMap> = serde_json::from_str(include_str!("../assets/weekly.json")).unwrap();
    weekly::SONGS.iter().map(|s| Rc::new(Song { id: s.0, hz: s.1, name: s.2.into(), short: None, by: s.3, place: "Weekly", said: "", base: 1.0, pay: 1.0, map: Rc::new(maps[s.0].clone()), pal: s.4, rate: 1.0, file: None, week: true })).collect()
}

enum FxKind {
    Ring { x: f32, y: f32, r: f32, c: Col },
    Bloom { x: f32, y: f32, r: f32 },
    Vortex { x: f32, y: f32, r: f32 },
    Shot { x: f32, y: f32, foe: u32, tx: f32, ty: f32, shape: Shape, r: f32, big: bool, c: Col },
    Beam { x: f32, y: f32, a: f32, l: f32, c: Col },
    Chain { x: f32, y: f32, to: Vec<(u32, f32, f32)>, c: Col },
}
struct Fx { k: FxKind, t: f32, d: f32 }
struct Spark { x: f32, y: f32, vx: f32, vy: f32, l: f32, d: f32, r: f32, c: Col }
struct Float { x: f32, y: f32, s: String, c: Col, z: f32, l: f32 }
struct Mote { x: f32, y: f32, s: f32, p: f32, n: usize }
enum CutKind { Gyro, Banner(String, String, Col) }
struct Cut { k: CutKind, t: f32, d: f32 }
#[derive(Clone, Copy, Default)]
struct Pose { hit: f32, pop: f32, n: f32, spin: f32, aim: f32, to: f32 }

/// A shape being carried from one circle to another, in world units
pub struct Drag { pub from: usize, pub x: f32, pub y: f32, pub start: (f32, f32), /// on the screen
    pub at: (f32, f32), /// off its circle and in the hand
    pub moved: bool, /// it has left where it was picked up
    pub far: bool, /// when the press began, and whether it was a finger
    pub since: f64, pub touch: bool }
/// Seconds a press lasts before it picks the shape up
pub const HOLD: f64 = 0.4;

/// A finger on open ground: `open` is the circle under it, or SLOTS for the Ophanim
pub struct Pan { pub open: Option<usize>, pub start: (f32, f32), pub moved: bool }
/// Where the stage is being looked at from: `z` is 1 with the whole map in view
#[derive(Default)]
pub struct Cam { pub z: f32, pub x: f32, pub y: f32, /// scale that fits the whole map, then the space it has to fit in
    pub fit: f32, pub top: f32, pub room: f32, pub to: Option<(f32, f32, f32)> }

pub struct App {
    pub gfx: Gfx, art: Art, pub audio: Audio, pub sv: Save, pub songs: Vec<Rc<Song>>, pub song: Rc<Song>, pub run: Option<Run>, credited: f64, pub bonus: f64,
    pub title: bool, pub playing: bool, pub ended: bool, pub paused: bool, silent: bool, pub est: f64, token: u32, url: Option<String>, cache: HashMap<&'static str, Blob>, pub wiped: bool,
    pub lay: Rc<Layout>, lays: HashMap<(usize, bool, u32), Rc<Layout>>, /// which step of its growth the stage is on
    pub step_no: u32, pub drag: Option<Drag>, pub moving: Option<usize>, pub pan: Option<Pan>, /// every finger down: id and place
    pub hands: Vec<(i32, f32, f32)>, slide: [(f32, f32); SLOTS], pub sc: f32, pub ox: f32, pub oy: f32, pub cam: Cam, pub weeks: Vec<Rc<Song>>, /// what was set aside to play the challenge
    pub home: Option<Bag>, /// the account, and the server's name for the challenge run under way, and the board last shown
    pub cloud: Cloud, /// what the server has yet to hear of, the league being played in, and the one this run was begun in
    pub ledger: crate::vault::Ledger, pub league: crate::vault::League, tier: usize, /// both boxes ticked, and where to go once they are
    pub agreed: bool, pub going: &'static str,
    pub run_id: Option<(u32, String)>, pub board: Option<Board>, /// looking at a map from the leaderboard
    pub peeking: bool, /// the seed, age and twist of the map being played, if it grew from its song
    pub plot: Option<(u32, u32, Bonus)>, grown: HashMap<(u32, u32, u8), Rc<Layout>>, /// fast-forward was used, so a score would not count
    sped: bool, taps: Vec<f64>, /// the next stage is the first of a new life
    pub reborn: bool, density: f32, slow: f32,
    fx: Vec<Fx>, sparks: Vec<Spark>, floats: Vec<Float>, motes: Vec<Mote>, cut: Option<Cut>, shake: f32, pose: [Pose; SLOTS], gyro_a: f32, gyro_hit: f32, gaze: (f32, f32),
    t: f64, last: f64, frames: u32, last_buy: i64, soft: [f32; 4], pub pal: usize, bars: Vec<(f32, usize)>,
    pub sheet: Option<Sheet>, /// in the Studio: which tool draws, and which bar is being written
    pub tool: u8, pub bar: usize, pub slot: usize, /// a skin being looked at before it is worn
    pub skin: Option<u8>, pub ports: Vec<ui::Port>, pub next: Option<Rc<Song>>, pub countdown: Option<f64>, toast_off: f64, hint_at: Option<f64>, pub texts: HashMap<&'static str, String>,
}
thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) } }
/// Run something with the app; does nothing if it is already in use
pub fn app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> { APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f))) }

pub fn window() -> Window { web_sys::window().unwrap() }
pub fn now() -> f64 { window().performance().unwrap().now() / 1000.0 }
pub fn hidden() -> bool { window().document().unwrap().hidden() }
fn rnd() -> f32 { js_sys::Math::random() as f32 }
fn ease(u: f32) -> f32 { 1.0 - (1.0 - u).powi(4) }
/// 1st, 2nd, 3rd, 4th
pub fn nth(n: u32) -> String { format!("{n}{}", match (n % 10, n % 100) { (_, 11..=13) => "th", (1, _) => "st", (2, _) => "nd", (3, _) => "rd", _ => "th" }) }
/// A multiplier, with decimals only while they matter
pub fn times(n: f64) -> String { if n < 100.0 { let s = format!("{n:.2}"); s.trim_end_matches('0').trim_end_matches('.').into() } else { fmt(n) } }
pub fn fmt(n: f64) -> String {
    let mut n = n.floor();
    if n < 1e4 { let s = format!("{n}"); return if n >= 1000.0 { format!("{},{}", &s[..s.len() - 3], &s[s.len() - 3..]) } else { s } }
    const U: [&str; 9] = ["K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc"];
    let mut i = 0;
    n /= 1000.0;
    while n >= 1000.0 && i < U.len() + 675 { n /= 1000.0; i += 1 }
    // past the named ones, aa, ab, ac and so on
    let u = U.get(i).map_or_else(|| { let k = i - U.len(); [k / 26, k % 26].map(|k| (b'a' + k as u8) as char).iter().collect() }, |u| u.to_string());
    format!("{:.*}{u}", if n < 10.0 { 2 } else if n < 100.0 { 1 } else { 0 }, n)
}
pub fn mmss(s: f64) -> String { let s = s.max(0.0).round() as u32; format!("{}:{:02}", s / 60, s % 60) }

pub fn boot() -> Result<(), JsValue> {
    let doc = window().document().unwrap();
    let canvas: HtmlCanvasElement = doc.get_element_by_id("cv").unwrap().unchecked_into();
    let mut gfx = Gfx::new(canvas)?;
    gfx.build_atlas(&doc);
    let calm = window().match_media("(prefers-reduced-motion:reduce)").ok().flatten().is_some_and(|m| m.matches());
    let songs = songs();
    let pose = Pose { aim: -FRAC_PI_2, to: -FRAC_PI_2, ..Default::default() };
    let mut a = App { gfx, art: Art::new(), audio: Audio::new(), sv: { let s = Save::load(calm); forms::wear(s.skin); s }, song: songs[0].clone(), songs, run: None, credited: 0.0, bonus: 0.0, title: true, playing: false, ended: false, paused: false, silent: false, est: 0.0, token: 0, url: None,
        cache: HashMap::new(), wiped: false, lay: maps::build(0, false, 0), lays: HashMap::new(), step_no: 0, drag: None, moving: None, pan: None, hands: vec![], slide: [(0.0, 0.0); SLOTS], sc: 1.0, ox: 0.0, oy: 0.0, cam: Cam::default(), weeks: week_songs(), home: None, cloud: Cloud::load(), ledger: Ledger::load(), league: Default::default(), tier: 0, agreed: crate::gate::load(), going: "start", run_id: None, board: None, peeking: false, plot: None, grown: HashMap::new(), sped: false, taps: vec![], reborn: false, density: 2.0, slow: 0.0, fx: vec![], sparks: vec![], floats: vec![],
        motes: (0..30).map(|i| Mote { x: rnd(), y: rnd(), s: 0.5 + rnd(), p: rnd() * 9.0, n: 3 + i % 4 }).collect(), cut: None, shake: 0.0, pose: [pose; SLOTS], gyro_a: 2.0, gyro_hit: 0.0, gaze: (0.0, 0.0), t: 0.0, last: now(), frames: 0, last_buy: -1, soft: [0.3; 4], pal: 0, bars: vec![],
        sheet: None, tool: 0, bar: 0, slot: 0, skin: None, ports: vec![], next: None, countdown: None, toast_off: 0.0, hint_at: None, texts: HashMap::new() };
    a.resize();
    a.theme();
    ui::speed(a.sv.set.speed);
    ui::shown("bSpeed", a.sv.set.testing);
    ui::start_label(&a.sv);
    el::<HtmlElement>("start").remove_attribute("disabled")?;
    a.cloud_boot();
    APP.with(|c| *c.borrow_mut() = Some(a));
    // the glyph atlas is redrawn once the display face has arrived
    spawn_local(async move {
        if let Ok(f) = js_sys::Reflect::get(&doc, &"fonts".into()) { let f: FontFaceSet = f.unchecked_into(); let _ = JsFuture::from(f.load("400 56px 'Dela Gothic One'")).await; }
        app(|a| a.gfx.build_atlas(&window().document().unwrap()));
    });
    ui::bind();
    Ok(())
}

async fn fetch_song(id: &'static str, dur: f64) -> Result<Blob, JsValue> {
    let r: Response = JsFuture::from(window().fetch_with_str(&format!("music/{id}.mp3"))).await?.unchecked_into();
    if !r.ok() { return Err("missing".into()) }
    let parts = js_sys::Array::new();
    if let Some(body) = r.body() {
        let rd: ReadableStreamDefaultReader = body.get_reader().unchecked_into();
        let mut n = 0.0;
        loop {
            let c = JsFuture::from(rd.read()).await?;
            if js_sys::Reflect::get(&c, &"done".into())?.is_truthy() { break }
            let v: js_sys::Uint8Array = js_sys::Reflect::get(&c, &"value".into())?.unchecked_into();
            n += v.length() as f64;
            parts.push(&v);
            ui::progress((n / (dur * 16000.0)).min(0.97));
        }
    } else { parts.push(&JsFuture::from(r.array_buffer()?).await?); }
    let o = BlobPropertyBag::new();
    o.set_type("audio/mpeg");
    Blob::new_with_u8_array_sequence_and_options(&parts, &o)
}
async fn start(tk: u32, s: Rc<Song>, after: Option<String>) {
    let live = || app(|a| a.token == tk).unwrap_or(false);
    let blob = match &s.file { Some(f) => Some(f.clone()), None => match app(|a| a.cache.get(s.id).cloned()).flatten() { Some(b) => Some(b), None => fetch_song(s.id, s.map.dur).await.ok() } };
    if !live() { return }
    let p = app(|a| {
        let b = blob?;
        if s.file.is_none() { a.cache.insert(s.id, b.clone()); }
        if let Some(u) = a.url.take() { let _ = Url::revoke_object_url(&u); }
        let u = Url::create_object_url_with_blob(&b).ok()?;
        a.audio.el.set_src(&u);
        a.url = Some(u);
        a.audio.rate(s.rate);
        a.audio.el.play().ok()
    }).flatten();
    let ok = match p { Some(p) => JsFuture::from(p).await.is_ok(), None => false };
    if live() { app(|a| a.begin(s, !ok, after)); }
}
/// Decode the player's own file, read its beat map, and nudge its key to the nearest tone
pub async fn own_song(f: File) {
    let Some(tk) = app(|a| { a.token += 1; let _ = a.audio.el.pause(); a.playing = false; a.close(); ui::loading(Some("Listening to your song")); a.token }) else { return };
    let r: Result<Option<Song>, JsValue> = async {
        let b: js_sys::ArrayBuffer = JsFuture::from(f.array_buffer()).await?.unchecked_into();
        let d: AudioBuffer = JsFuture::from(OfflineAudioContext::new_with_number_of_channels_and_length_and_sample_rate(1, 1, 22050.0)?.decode_audio_data(&b)?).await?.unchecked_into();
        if !(30.0..=900.0).contains(&d.duration()) { return Err("Pick a song between 30 seconds and 15 minutes long.".into()) }
        let mut x = d.get_channel_data(0)?;
        if d.number_of_channels() > 1 { for (a, b) in x.iter_mut().zip(d.get_channel_data(1)?) { *a = (*a + b) / 2.0 } }
        let mut an = Analyser::new(x);
        loop { let p = an.step(1500); ui::progress(p); ui::sleep(0).await; if p >= 1.0 { break } }
        let mut map = an.finish();
        Ok(app(|a| {
            if a.token != tk { return None }
            let k = &a.songs[a.sv.un.min(a.songs.len() - 1)];
            let (mut hz, mut rate, mut pal) = (0, 1.0, 6);
            if a.sv.set.tune {
                let home = 440.0 * 2f64.powf((map.key as f64 - 9.0) / 12.0);
                let mut best = 9.0f64;
                for q in &a.songs { let mut d = (q.hz as f64 / home).log2(); d -= d.round(); if d.abs() < best.abs() { best = d; hz = q.hz; pal = q.pal } }
                rate = 2f64.powf(best);
                map.beats.iter_mut().for_each(|b| *b = (*b / rate).round());
                map.dur /= rate;
                map.bpm *= rate;
            }
            let n = f.name();
            Some(Song { id: "custom", hz, name: n.rsplit_once('.').map_or(n.clone(), |n| n.0.into()), short: None, by: "You", place: "Your song", said: "", base: k.base, pay: k.pay, map: Rc::new(map), pal, rate, file: Some(f.clone().unchecked_into()), week: false })
        }).flatten())
    }.await;
    app(|a| {
        if a.token != tk { return }
        match r {
            Ok(Some(s)) => a.play(Rc::new(s), None),
            Ok(None) => {}
            Err(e) => {
                ui::loading(None);
                if a.run.is_some() && !a.ended { a.playing = true; if !a.silent { a.audio.play() } }
                let m = e.as_string().unwrap_or_default();
                a.toast(if m.starts_with("Pick") { &m } else { "That file could not be read as audio. Try an MP3 or WAV." });
            }
        }
    });
}

impl App {
    pub fn palette(&self) -> &'static Palette { &PALETTES[self.pal] }
    pub fn theme(&self) { ui::css_var("--ac", self.palette().c); ui::css_var("--ac2", self.palette().d) }
    pub fn toast(&mut self, s: &str) { let t: HtmlElement = el("toast"); t.set_text_content(Some(s)); let _ = t.class_list().add_1("on"); self.toast_off = now() + 4.2 }
    /// What is saved is always the main game, even in the middle of a challenge
    pub fn save(&mut self) {
        if self.wiped { return }
        if let Some(b) = &mut self.home { self.sv.swap(b) }
        self.sv.store();
        if let Some(b) = &mut self.home { self.sv.swap(b) }
    }
    /// The map for a song, a seed and an age, grown once and kept
    pub fn grow(&mut self, s: &Song, (seed, gen, bonus): (u32, u32, Bonus)) -> Rc<Layout> {
        if self.grown.len() > 24 { self.grown.clear() }
        self.grown.entry((seed, gen, bonus as u8)).or_insert_with(|| organic::grow(&s.map, seed, gen, bonus)).clone()
    }
    pub fn week_song(&self, week: u32) -> Rc<Song> { self.weeks[weekly::song(week)].clone() }
    pub fn play_week(&mut self) { self.sv.season(); let s = self.week_song(self.sv.plant.week); self.play(s, None) }
    pub fn resize(&mut self) {
        let w = window().inner_width().unwrap().as_f64().unwrap() as f32;
        let h = window().inner_height().unwrap().as_f64().unwrap() as f32;
        self.gfx.resize(w, h, (window().device_pixel_ratio() as f32).min(self.density));
        let key = (self.pal, w / h > 1.05, self.step_no.min(maps::TOP));
        let lay = match self.plot { Some(p) => { let s = self.song.clone(); self.grow(&s, p) } None => self.lays.entry(key).or_insert_with(|| maps::build(key.0, key.1, key.2)).clone() };
        // a drag survives a change of size or sharpness, but not a change of map
        let fresh = !Rc::ptr_eq(&lay, &self.lay) || self.cam.z == 0.0;
        if fresh { self.drag = None }
        self.lay = lay;
        if let Some(r) = &mut self.run { if Rc::ptr_eq(&r.map, &self.song.map) { r.lay = self.lay.clone() } }
        let height = |id: &str, d: f32| { let v = el::<HtmlElement>(id).offset_height() as f32; if v > 0.0 { v } else { d } };
        let (top, bot) = (height("top", 100.0), height("bar", 84.0));
        let room = h - top - bot + 14.0;
        let (lw, lh) = (self.lay.w as f32, self.lay.h as f32);
        (self.cam.fit, self.cam.top, self.cam.room) = ((w / lw).min(room / lh), top - 4.0, room);
        if fresh { (self.cam.z, self.cam.x, self.cam.y, self.cam.to) = (1.0, lw / 2.0, lh / 2.0, None) }
        self.look();
        self.timeline_bars();
    }
    /// The closest view: shapes a comfortable size under a thumb
    pub fn near(&self) -> f32 { (0.75 / self.cam.fit).max(1.6) }
    /// Settle the camera: never past the edges of the map, and centred on any side with room to spare
    pub fn look(&mut self) {
        let (w, lw, lh) = (self.gfx.w, self.lay.w as f32, self.lay.h as f32);
        let far = self.near();
        let c = &mut self.cam;
        c.z = c.z.clamp(1.0, far);
        let sc = c.fit * c.z;
        let hold = |v: f32, size: f32, view: f32| { let half = view / sc / 2.0; if size <= half * 2.0 { size / 2.0 } else { v.clamp(half, size - half) } };
        (c.x, c.y) = (hold(c.x, lw, w), hold(c.y, lh, c.room));
        self.sc = sc;
        self.ox = w / 2.0 - c.x * sc;
        self.oy = c.top + c.room / 2.0 - c.y * sc;
        ui::zoomed(c.z > 1.02);
    }
    /// Zoom by `k`, keeping whatever is under this point of the screen where it is
    pub fn zoom_at(&mut self, k: f32, sx: f32, sy: f32) {
        self.cam.to = None;
        let (wx, wy) = ((sx - self.ox) / self.sc, (sy - self.oy) / self.sc);
        self.cam.z = (self.cam.z * k).clamp(1.0, self.near());
        let sc = self.cam.fit * self.cam.z;
        self.cam.x = wx + (self.gfx.w / 2.0 - sx) / sc;
        self.cam.y = wy + (self.cam.top + self.cam.room / 2.0 - sy) / sc;
        self.look();
    }
    pub fn slew(&mut self, dx: f32, dy: f32) { self.cam.to = None; self.cam.x -= dx / self.sc; self.cam.y -= dy / self.sc; self.look() }
    /// The whole map, or in close on the Ophanim
    pub fn toggle_zoom(&mut self) {
        let h = self.lay.heart;
        let to = if self.cam.z > 1.02 { (1.0, self.lay.w as f32 / 2.0, self.lay.h as f32 / 2.0) } else { ((0.36 / self.cam.fit).max(1.5), h.0 as f32, h.1 as f32) };
        self.cam.to = Some((to.0.max(1.0), to.1, to.2));
    }
    fn fly(&mut self, dt: f32) {
        // carrying a shape to the edge of the screen brings the rest of the map along
        if let Some((sx, sy)) = self.drag.as_ref().filter(|d| d.moved).map(|d| d.at) {
            let push = |v: f32, lo: f32, hi: f32| if v < lo + 44.0 { 1.0 } else if v > hi - 44.0 { -1.0 } else { 0.0 };
            let (px, py) = (push(sx, 0.0, self.gfx.w), push(sy, self.cam.top, self.cam.top + self.cam.room));
            if self.cam.z > 1.02 && (px != 0.0 || py != 0.0) { self.slew(px * 520.0 * dt, py * 520.0 * dt) }
            let at = ((sx - self.ox) / self.sc, (sy - self.oy) / self.sc);
            if let Some(d) = &mut self.drag { (d.x, d.y) = at }
        }
        let Some((z, x, y)) = self.cam.to else { return };
        let k = if self.sv.set.calm { 1.0 } else { 1.0 - (-dt * 11.0).exp() };
        let c = &mut self.cam;
        c.z *= (z / c.z).powf(k);
        c.x += (x - c.x) * k;
        c.y += (y - c.y) * k;
        if (c.z / z - 1.0).abs() < 0.004 && (c.x - x).hypot(c.y - y) < 3.0 { (c.z, c.x, c.y, c.to) = (z, x, y, None) }
        self.look();
    }

    // ---- a song begins and ends ----
    pub fn play(&mut self, s: Rc<Song>, after: Option<String>) {
        self.token += 1;
        (self.ended, self.paused) = (false, false);
        self.close();
        if s.file.is_none() && !s.week { self.sv.song = s.id.into() }
        self.playing = false;
        let _ = self.audio.el.pause();
        ui::loading(Some(&format!("Tuning up: {}", s.title())));
        spawn_local(start(self.token, s, after));
    }
    fn begin(&mut self, s: Rc<Song>, silent: bool, after: Option<String>) {
        ui::loading(None);
        self.silent = silent;
        self.song = s.clone();
        self.pal = s.pal;
        self.audio.tune(if s.hz > 0 { s.hz as f64 } else { 440.0 * 2f64.powf((s.map.key as f64 - 9.0) / 12.0) }, s.map.minor == 1);
        self.audio.muffle(false);
        self.title = false;
        el::<HtmlElement>("hud").set_hidden(false);
        let _ = el::<HtmlElement>("title").class_list().add_1("out");
        // a challenge starts from nothing; anything else gets back what it set aside
        if let Some(mut b) = self.home.take() { self.sv.swap(&mut b); self.sv.settle() }
        // a challenge is played with the same collection, but starts from no starlight, levels or tuning
        let (music, worn, clef) = (self.sv.music(), self.sv.worn(), self.sv.clef);
        let (mut base, mut pay) = (s.base, s.pay);
        let twist = weekly::twist(self.sv.plant.week);
        let gen = self.sv.plant.gen;
        if s.week {
            let r = weekly::rules(gen, twist);
            self.tier = if self.cloud.signed_in() { self.cloud.meta.tier.min(4) } else { 0 };
            (base, pay) = (r.0 * weekly::LEAGUES[self.tier].2, r.1);
            let mut b = Save::fresh_bag(r.2);
            self.sv.swap(&mut b);
            self.home = Some(b);
        }
        self.sped = false;
        self.run_id = None;
        if s.week { board::begin(self.sv.plant.week) }
        let rank = if s.week { 1 } else { self.sv.rank(s.id).cur };
        self.step_no = maps::step(rank);
        self.plot = if s.week { Some((self.sv.plant.seed, gen, twist.bonus())) } else if s.file.is_some() { Some((organic::hash(&s.name) ^ self.sv.seed, (self.step_no * 2).min(organic::FULL), Bonus::None)) } else { None };
        self.run = None;
        self.resize();
        let mut run = Run::new(RunConfig { map: s.map.clone(), layout: self.lay.clone(), rank, base, pay, mult: self.sv.mult(), heart: self.sv.heart, gyro: self.sv.gyro, collect: true });
        run.auto_chorus = self.sv.set.chorus;
        (run.music, run.worn, run.clef) = (music, worn, clef);
        if s.week { run.steady = 0.0; run.climb = weekly::climb(gen); run.quick_chorus = twist == weekly::Twist::Chorus }
        self.run = Some(run);
        self.resize();
        self.credited = 0.0;
        self.bonus = 0.0;
        self.fx.clear();
        self.sparks.clear();
        self.floats.clear();
        self.last_buy = -1;
        self.est = 0.0;
        self.playing = true;
        self.theme();
        let hz = if s.hz > 0 { format!("{} Hz", s.hz) } else { String::new() };
        self.put("sn", if s.hz > 0 { format!("{hz} \u{b7} {}", s.title()) } else { s.title().into() });
        let mark = if is_trial(rank) { " trial" } else { "" };
        let second = format!("{} \u{b7} rank {rank}{mark}", s.title());
        self.banner(format!("{hz} {}", s.place).trim().into(), if self.gfx.can_write(&second) { second } else { format!("Rank {rank}{mark}") }, if is_trial(rank) { rgb(0xff4d7d) } else { rgb(self.palette().c) });
        if s.week { self.banner("Weekly challenge".into(), format!("{} \u{b7} growth {}", weekly::LEAGUES[self.tier].0, gen + 1), GOLD) }
        if std::mem::take(&mut self.reborn) {
            self.banner(format!("Map {}", self.sv.maps + 1), format!("Reborn: damage \u{d7}{}", times(self.sv.mult())), GOLD);
            let h = self.lay.heart;
            for (k, c) in [GOLD, rgb(self.palette().c), GOLD, rgb(self.palette().d), GOLD].into_iter().enumerate() { self.ring(h.0 as f32, h.1 as f32, 420.0 + 380.0 * k as f32, c, 0.7 + 0.35 * k as f32) }
            self.audio.cue(Cue::Chorus, -1);
            self.audio.cue(Cue::Perfect, -2);
            self.shake = 0.8;
        }
        self.hud();
        if let Some(t) = after { self.toast(&t) } else if silent { self.toast("The audio could not start, so this stage runs in silence.") }
        self.hint_at = (self.sv.hired() == 0).then(|| now() + 1.2);
    }
    pub fn sim_time(&self) -> f64 { (self.est - self.sv.set.sync / 1000.0).max(0.0) }
    /// Five quick taps on the song's name bring out the speed button, or put it away
    pub fn name_tap(&mut self) {
        let n = now();
        self.taps.retain(|t| n - t < 2.0);
        self.taps.push(n);
        if self.taps.len() < 5 { return }
        self.taps.clear();
        self.sv.set.testing = !self.sv.set.testing;
        self.sv.set.speed = 1;
        ui::speed(1);
        ui::shown("bSpeed", self.sv.set.testing);
        self.toast(if self.sv.set.testing { "Testing on: the speed button is out." } else { "Testing off: back to normal speed." });
        self.save();
    }
    /// 1, 2, 4, 8 and round again
    pub fn next_speed(&mut self) {
        self.sv.set.speed = if self.sv.set.speed >= 8 { 1 } else { self.sv.set.speed * 2 };
        ui::speed(self.sv.set.speed);
        self.save();
    }
    /// Follow the audio clock smoothly: it only ticks a few times a second on some browsers
    pub fn step(&mut self, dt: f64) {
        if !self.playing || self.paused { return }
        self.est += dt;
        let dur = self.song.map.dur;
        if !self.silent {
            let c = self.audio.el.current_time() / self.song.rate;
            let d = c - self.est;
            self.est = if d.abs() > 0.12 { c } else { self.est + d * 0.06 };
        }
        let t = self.sim_time().min(dur);
        let Some(run) = &mut self.run else { return };
        self.sped |= self.sv.set.speed > 1;
        run.pace(self.sv.set.speed);
        run.advance(&self.sv.crew, t);
        let g = run.earned - self.credited;
        self.credited = run.earned;
        self.sv.gold += g;
        self.sv.total += g;
        let step = run.step;
        if self.sv.set.auto && step != self.last_buy && step % 8 == 0 { self.last_buy = step; for i in auto_buy(&mut self.sv.gold, &mut self.sv.crew) { self.level_flash(i) } self.level_up() }
        if if self.silent { self.est >= dur } else { self.audio.el.ended() || self.est >= dur + 0.3 } { self.finish() }
    }
    /// Circles learn the levels their shapes have just gained
    pub fn level_up(&mut self) { for (l, c) in self.sv.lv.iter_mut().zip(&self.sv.crew) { if let Some(c) = c { *l = c.lvl } } }
    fn finish_week(&mut self) {
        let (Some(run), Some((seed, gen, _))) = (&self.run, self.plot) else { return };
        let win = !run.broken;
        let score = (run.score * weekly::worth(gen)).round() + if win { weekly::balance_bonus(gen, run.hp / run.max_hp) } else { 0.0 };
        let shapes: Vec<u8> = self.sv.crew.iter().map(|c| c.map_or(0, |c| c.item + 10)).collect();
        let (sped, stood) = (self.sped, shapes.clone());
        let p = &mut self.sv.plant;
        let mut record = false;
        // the week may have turned, or a new seed been planted, while the song played
        if p.seed == seed {
            p.tries += 1;
            record = !sped && score > p.best;
            if record { p.best = score }
            if record || p.crew.is_empty() || gen > p.shown { p.crew = shapes; p.shown = gen }
            if win { p.gen = p.gen.max(gen + 1).min(organic::FULL) }
        }
        let sent = match self.run_id.take() {
            // every run counts, not only a best: one made before there was an account may have been better
            Some((week, run)) if !sped && score >= 1.0 => {
                let e = board::Entry { week, run, seed, gen, score, crew: stood, tier: self.tier };
                if self.cloud.signed_in() { board::finish(e); Some(true) } else { self.cloud.waiting = Some(e); Some(false) }
            }
            _ => None,
        };
        self.save();
        self.cloud_soon();
        self.week_results(win, score, record, gen, sent);
    }
    fn finish(&mut self) {
        self.ended = true;
        self.playing = false;
        if self.song.week { return self.finish_week() }
        let Some(run) = &self.run else { return };
        let (win, rank, earned, lasted) = (!run.broken, run.rank, run.earned, run.clock.max(self.song.map.dur));
        let at = self.songs.iter().position(|s| Rc::ptr_eq(s, &self.song));
        let mut news = String::new();
        let was = self.sv.ready();
        let floor = self.sv.first_rank();
        let r = self.sv.rank(self.song.id);
        let mut ot = SONG_OT;
        if win {
            if rank > r.best { ot += if is_trial(rank) { TRIAL_OT } else { RANK_OT } }
            r.best = r.best.max(rank);
            r.cur = rank + 1;
            if at == Some(self.sv.un) && self.sv.un + 1 < self.songs.len() { self.sv.un += 1; let n = format!("New stage open: {}.", self.songs[self.sv.un].title()); news = n }
            if let Some(k) = self.sv.ready().filter(|k| Some(*k) != was) { news = format!("Rebirth is ready: carry {} times the damage into map {}. {news}", crate::sim::REBORN, k + 1) } else if let Some(g) = maps::growth(rank + 1) { news = format!("{g} {news}") }
            if self.sv.worn()[gear::CODA].is_some_and(gear::gold) { ot += forms::DRAW }
            self.bonus = (earned * 0.25).round();
            self.sv.gold += self.bonus;
            self.sv.total += self.bonus;
        } else { r.cur = rank.saturating_sub(1).max(floor) }
        // a file too short to be a song is no way to earn
        if self.song.map.dur < 100.0 { ot = 0 } else { self.deed(Deed::Song { song: self.song.id.into(), rank, win, pay: ot }) }
        self.sv.ot += ot;
        self.sv.rate = earned / lasted;
        self.save();
        let next = match (win, at) { // climb one song to its trial, then move along the setlist
            (true, Some(i)) if is_trial(rank) => self.songs[(i + 1) % (self.sv.un + 1)].clone(), _ => self.song.clone() };
        self.results(win, next, &news, ot);
    }
    pub fn resume(&mut self) { self.paused = false; self.last = now(); if !self.silent && self.playing { self.audio.play() } }
    /// Timers that must also run while the tab is hidden
    pub fn chores(&mut self, dt: f64) {
        let t = now();
        if self.toast_off > 0.0 && t > self.toast_off { self.toast_off = 0.0; let _ = el::<HtmlElement>("toast").class_list().remove_1("on"); }
        if self.hint_at.is_some_and(|h| t > h) { self.hint_at = None; self.toast("Tap a circle to place your first shape.") }
        if let Some(c) = self.countdown {
            if !matches!(self.sheet, Some(Sheet::Results)) || !self.sv.set.next { self.countdown = None; self.put("cd", String::new()); return }
            let c = c - dt * (self.sv.set.speed as f64).sqrt();
            self.countdown = Some(c);
            self.put("cd", format!("in {}", c.max(0.0).ceil()));
            if c <= 0.0 { self.countdown = None; if let Some(n) = self.next.clone() { self.play(n, None) } }
        }
    }

    pub fn slot_at(&self, x: f32, y: f32, pad: f32) -> Option<usize> {
        let far = |s: &(f64, f64)| (s.0 as f32 - x).hypot(s.1 as f32 - y);
        self.lay.slots.iter().enumerate().filter(|(_, s)| far(s) < pad).min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(i, _)| i)
    }
    /// Trade two circles' shapes, or move one to an empty circle. `from_at` is where the carried shape was let go.
    pub fn trade(&mut self, a: usize, b: usize, from_at: Option<(f32, f32)>) {
        if a == b { return }
        let p = |i: usize| (self.lay.slots[i].0 as f32, self.lay.slots[i].1 as f32);
        let (pa, pb) = (p(a), p(b));
        let hand = from_at.unwrap_or(pa);
        self.sv.trade(a, b);
        self.pose.swap(a, b);
        self.slide[b] = (hand.0 - pb.0, hand.1 - pb.1);
        self.slide[a] = (pb.0 - pa.0, pb.1 - pa.1);
        if let Some(r) = &mut self.run { r.traded(a, b) }
        for i in [a, b] { if self.sv.crew[i].is_some() { self.level_flash(i) } }
        self.bought();
        self.save();
    }

    // ---- events become light and sound ----
    fn spark(&mut self, x: f32, y: f32, c: Col, n: usize, v: f32) {
        for _ in 0..n { if self.sparks.len() >= 320 { return } let a = rnd() * TAU; let s = v * (0.3 + rnd()); self.sparks.push(Spark { x, y, vx: a.cos() * s, vy: a.sin() * s, l: 1.0, d: 1.6 + rnd() * 1.6, r: 3.0 + rnd() * 5.0, c }) }
    }
    fn float(&mut self, x: f32, y: f32, s: String, c: Col, z: f32) { if self.floats.len() < 26 { self.floats.push(Float { x, y, s, c, z, l: 1.0 }) } }
    fn ring(&mut self, x: f32, y: f32, r: f32, c: Col, d: f32) { self.fx.push(Fx { k: FxKind::Ring { x, y, r, c }, t: 0.0, d }) }
    pub fn level_flash(&mut self, i: usize) { self.pose[i].pop = 1.0; let (x, y) = self.lay.slots[i]; self.spark(x as f32, y as f32, rgb(0xffe27a), 6, 190.0) }
    fn banner(&mut self, a: String, b: String, c: Col) { self.cut = Some(Cut { k: CutKind::Banner(a, b, c), t: 0.0, d: 2.4 }) }
    pub fn cue(&mut self, c: Cue, step: i64) { if self.sv.set.sfx > 0.0 && !hidden() { self.audio.cue(c, step) } }
    fn events(&mut self) {
        let Some(run) = &mut self.run else { return };
        let (evs, step, kills) = (std::mem::take(&mut run.events), run.step, run.kills as i64);
        let gold = rgb(0xffc53a);
        for e in evs {
            match e {
                GameEvent::Fire { slot, shape, to, r, both } => {
                    let k = shape.spec();
                    let (x, y) = (self.lay.slots[slot].0 as f32, self.lay.slots[slot].1 as f32);
                    let (id, tx, ty) = (to[0].0, to[0].1 as f32, to[0].2 as f32);
                    let a = (ty - y).atan2(tx - x);
                    let p = &mut self.pose[slot];
                    p.hit = 1.0;
                    p.n += 1.0;
                    if k.attack == Attack::Pierce { p.to = a }
                    self.cue(Cue::Shot(shape), step);
                    let c = self.sv.crew[slot].map_or(rgb(k.col), |t| rgb(forms::look(t.item)));
                    let (k, d) = match k.attack {
                        Attack::Pull => (FxKind::Vortex { x, y, r: r as f32 }, 0.6),
                        Attack::Nova => (FxKind::Bloom { x, y, r: r as f32 }, 0.55),
                        Attack::Pierce => (FxKind::Beam { x, y, a, l: r as f32, c }, 0.28),
                        Attack::Chain => (FxKind::Chain { x, y, to: to.iter().map(|t| (t.0, t.1 as f32, t.2 as f32)).collect(), c }, 0.34),
                        _ => (FxKind::Shot { x, y, foe: id, tx, ty, shape, r: r as f32, big: matches!(k.attack, Attack::Splash | Attack::Heavy), c }, 0.12),
                    };
                    // extra targets get their own shots; a beam that looks both ways gets its twin
                    if let FxKind::Shot { big, .. } = k { for o in to.iter().skip(1) { self.fx.push(Fx { k: FxKind::Shot { x, y, foe: o.0, tx: o.1 as f32, ty: o.2 as f32, shape, r: r as f32, big, c }, t: 0.0, d }) } }
                    if both { self.fx.push(Fx { k: FxKind::Beam { x, y, a: a + PI, l: r as f32, c }, t: 0.0, d }) }
                    self.fx.push(Fx { k, t: 0.0, d });
                }
                GameEvent::Hit { x, y, r, dmg, strong, attack, slot } => {
                    let c = slot.and_then(|i| self.sv.crew[i]).map_or(Col::WHITE, |t| rgb(forms::look(t.item)));
                    if self.sparks.len() < 220 { self.spark(x as f32, y as f32, c, if attack == Attack::Splash { 2 } else { 3 }, 170.0) }
                    if attack == Attack::Splash && strong { self.shake = (self.shake + 0.06).min(1.0) }
                    if strong && rnd() < 0.35 { self.float(x as f32, (y - r) as f32, fmt(dmg.max(1.0)), rgb(0xffe27a), 22.0) }
                }
                GameEvent::Kill { x, y, kind, pay } => {
                    let (x, y, boss) = (x as f32, y as f32, kind == FoeKind::Cacophony);
                    let k = kind.spec();
                    self.spark(x, y, BAD, if boss { 60 } else { 6 }, if boss { 460.0 } else { 210.0 });
                    self.ring(x, y, k.r as f32 * 2.0, rgb(0xfff6e4), 0.3);
                    if k.cost > 2.0 { self.float(x, y - 30.0, format!("+{}", fmt(pay.max(1.0))), gold, if boss { 46.0 } else { 26.0 }) }
                    if boss { self.shake = 1.0; self.banner("Cacophony resolved".into(), format!("+{} starlight", fmt(pay)), gold) }
                }
                GameEvent::March { note, pitch, first } => { self.cue(Cue::Note(pitch, notes::kind(note)), -9 - pitch as i64); if first { let h = self.lay.heart; self.ring(h.0 as f32, h.1 as f32, 190.0, rgb(notes::col(note)), 0.4) } }
                GameEvent::Pluck { x, y, pitch } => {
                    let h = self.lay.heart;
                    self.cue(Cue::Note(pitch, notes::SIXTEENTHS), -30 - pitch as i64);
                    self.fx.push(Fx { k: FxKind::Chain { x: h.0 as f32, y: h.1 as f32, to: vec![(u32::MAX, x as f32, y as f32)], c: rgb(gear::col(self.sv.worn()[gear::ARPEGGIO].unwrap_or(0))) }, t: 0.0, d: 0.3 });
                }
                GameEvent::Gear(s) => {
                    let c = rgb(gear::col(self.sv.worn()[s].unwrap_or(0)));
                    let h = self.lay.heart;
                    self.cue(Cue::Perfect, -40);
                    for k in 0..3 { self.ring(h.0 as f32, h.1 as f32, 260.0 + 220.0 * k as f32, c, 0.5 + 0.2 * k as f32) }
                    if s == gear::DA_CAPO { self.banner("Da Capo".into(), "Back to the beginning".into(), c) } else { self.float(h.0 as f32, h.1 as f32 - 190.0, gear::NAMES[s].into(), c, 34.0) }
                }
                GameEvent::Burst { x, y, r } => { self.ring(x as f32, y as f32, r as f32, GOLD, 0.45); self.spark(x as f32, y as f32, GOLD, 16, 320.0) }
                GameEvent::Perfect => { self.cue(Cue::Perfect, -9); let h = self.lay.heart; self.ring(h.0 as f32, h.1 as f32, 190.0, GOLD, 0.4) }
                GameEvent::Clash { x, y, spent } => {
                    let (x, y) = (x as f32, y as f32);
                    self.cue(Cue::Clash, -11);
                    self.spark(x, y, GOLD, if spent { 14 } else { 7 }, 260.0);
                    self.ring(x, y, if spent { 85.0 } else { 55.0 }, GOLD, 0.3);
                }
                GameEvent::Leak => { self.cue(Cue::Leak, -kills); self.shake = (self.shake + 0.45).min(1.0); self.gyro_hit = 1.0; ui::replay("hp", "hurt") }
                GameEvent::Broken => { self.audio.muffle(true); self.banner("Ophanim has fallen".into(), "Half starlight until the song ends".into(), rgb(0xff5a3c)); self.toast("Restart from Pause, or let the song play out.") }
                GameEvent::Chorus => { self.cut = Some(Cut { k: CutKind::Gyro, t: 0.0, d: 1.35 }); self.cue(Cue::Chorus, -1); self.shake = (self.shake + 0.3).min(1.0) }
                GameEvent::Wave(i) => {
                    if i == 0 || self.cut.as_ref().is_some_and(|c| c.t < 0.6) { continue }
                    let w = self.run.as_ref().unwrap().plan.waves[i].clone();
                    self.banner(format!("Wave {}", i + 1), if w.boss { "Cacophony rides the drop".into() } else { format!("{} incoming", w.lead().spec().plural) }, if w.boss { BAD } else { rgb(BAND_COL[w.band]) });
                }
            }
        }
    }
    /// A tap anywhere on the stage, in world units
    pub fn beat_tap(&mut self, at: Option<(f32, f32)>) {
        if !self.playing || self.paused { return }
        let t = self.sim_time();
        let Some(run) = &mut self.run else { return };
        let g = run.tap(&self.sv.crew, t);
        let (gold, cream) = (rgb(0xffc53a), rgb(0xfff6e4));
        let c = if g == 2 { gold } else { cream };
        if let Some((x, y)) = at { self.ring(x, y, [34.0, 60.0, 90.0][g as usize], c, 0.32); if g > 0 { self.float(x, y - 30.0, if g == 2 { "Perfect" } else { "Good" }.into(), c, 34.0) } }
        if g > 0 { self.cue(Cue::Tap, -5) }
    }
    pub fn bought(&mut self) { self.cue(Cue::Buy, -3) }
    pub fn blip(&mut self) { self.cue(Cue::Tap, -2) }

    // ---- one frame ----
    /// A press that has lasted picks the shape up, ready to be dragged, or let go and sent to a circle with a tap
    fn hold(&mut self) {
        let Some(d) = self.drag.as_mut().filter(|d| !d.moved && now() - d.since >= HOLD) else { return };
        d.moved = true;
        let i = d.from;
        self.moving = None;
        self.level_flash(i);
        // a short buzz, where the phone has one
        let nav = js_sys::Reflect::get(&window(), &"navigator".into()).unwrap_or(JsValue::NULL);
        if let Some(f) = js_sys::Reflect::get(&nav, &"vibrate".into()).ok().and_then(|f| f.dyn_into::<js_sys::Function>().ok()) { let _ = f.call1(&nav, &15.into()); }
    }
    pub fn frame(&mut self) {
        let n = now();
        let dt = (n - self.last).min(0.1);
        self.last = n;
        self.t += dt;
        self.frames += 1;
        if !self.title && !hidden() {
            // give up resolution, never smoothness
            self.slow = if dt > 0.024 { self.slow + dt as f32 } else { (self.slow - dt as f32 * 2.0).max(0.0) };
            if self.slow > 2.5 && self.density > 1.0 { self.density -= 0.25; self.slow = 0.0; self.resize() }
        }
        self.hold();
        self.step(dt);
        self.events();
        self.chores(dt);
        if self.gfx.lost() { let _ = window().location().reload(); return }
        let (t, dt) = (self.t as f32, dt as f32);
        if !self.ports.is_empty() && self.frames % 2 == 0 { self.portraits(t) }
        if self.title {
            let (w, h, calm) = (self.gfx.w, self.gfx.h, self.sv.set.calm);
            self.art.title(&mut self.gfx, w, h, if calm { 1.0 } else { t }, calm);
            self.motes(GOLD, rgb(0x2ff3d0), t, dt, 0.3);
            self.gfx.flush(rgb(self.palette().g), 0.42, 0.0);
        } else {
            self.fly(dt);
            self.stage(t, dt);
            if self.frames % 6 == 0 { self.hud() }
            if self.frames % 3 == 0 { self.timeline() }
        }
    }
    fn motes(&mut self, c: Col, d: Col, t: f32, dt: f32, e: f32) {
        let k = if self.sv.set.calm { 0.3 } else { 1.0 };
        let g = &mut self.gfx;
        for m in &mut self.motes {
            m.y -= dt * 0.03 * m.s * (1.0 + e) * k;
            if m.y < -0.05 { m.y = 1.05; m.x = rnd() }
            let mut p = Path::new();
            p.poly(m.n, 5.0 * m.s + 2.0, t * 0.5 * k + m.p, m.x * g.w + (t * m.s * 0.6 + m.p).sin() * 12.0 * k, m.y * g.h);
            g.stroke(&p, 1.3, if m.n % 2 == 1 { c } else { d }.a(0.2 + 0.4 * (t * 1.2 + m.p).sin().abs()), 0.0);
        }
    }

    fn stage(&mut self, t: f32, dt: f32) {
        let pal = self.palette();
        let (pc, pd) = (rgb(pal.c), rgb(pal.d));
        let calm = self.sv.set.calm;
        let Some(run) = &self.run else { return };
        let (e, pos, broken, chorus) = (run.energy() as f32, run.beat.max(0.0) as f32, run.broken, run.chorus > 0);
        let (hp, mut bands) = ((run.hp / run.max_hp) as f32, [0, 1, 2].map(|b| run.band(b) as f32));
        let mut e = e;
        // reduced motion: brightness drifts with the music instead of jumping on every beat
        let k = 1.0 - (-dt * 1.5).exp();
        for (s, v) in self.soft.iter_mut().zip([e, bands[0], bands[1], bands[2]]) { *s += (v - *s) * k }
        if calm { e = self.soft[0]; bands = [self.soft[1], self.soft[2], self.soft[3]] }
        let ph = pos - pos.floor();
        let pulse = if calm { 0.0 } else { (-ph * 4.0).exp() };
        let beat = pulse;
        let lay = self.lay.clone();
        let (w, h) = (self.gfx.w, self.gfx.h);
        self.art.mandala(&mut self.gfx, pal, w, h, self.cam.top + self.cam.room * 0.48, if calm { 0.0 } else { t }, if calm { 0.5 } else { pos / 32.0 }, 0.34 + 0.26 * e, if calm { 0.0 } else { pulse * e });
        self.motes(pc, pd, t, dt, e);
        self.shake *= (-dt * 6.0).exp();
        let sh = if calm { 0.0 } else { self.shake * self.shake * 14.0 * self.sv.set.shake as f32 / 100.0 };
        let (ox, oy, sc) = (self.ox, self.oy, self.sc);
        // seen from far off, shapes and notes are drawn a little larger than life
        let big = (0.3 / sc).clamp(1.0, 1.32);
        self.gfx.push();
        self.gfx.translate(ox + (t * 61.0).sin() * sh, oy + (t * 47.0 + 1.0).sin() * sh);
        self.gfx.scale(sc, sc);

        // the staff: five strings, each moved by its own part of the music
        {
            let g = &mut self.gfx;
            // the figure the map was cut from, resting under the staff
            if lay.under > 0.0 { g.push(); g.translate(lay.heart.0 as f32, lay.heart.1 as f32); self.art.put(g, pal.fig, lay.under as f32, 0.0, 3.0, pc.a(0.3 + 0.14 * pulse * e), 0.2); g.pop() }
            // points as far apart as the eye allows, so short tracks cost no more than long ones
            let gap = |p: &[TrackPoint]| (p[1].x - p[0].x).hypot(p[1].y - p[0].y).max(1.0);
            let stride = |p: &[TrackPoint]| (14.0 / gap(p)).round().max(1.0) as usize;
            // every track runs on past its first point, off the edge of the screen
            let far = |p: &[TrackPoint], v: f32| { let (a, b) = (p[0], p[3]); let l = (b.x - a.x).hypot(b.y - a.y); let (ux, uy) = ((a.x - b.x) / l, (a.y - b.y) / l); ((a.x + ux * 1800.0) as f32 + a.nx as f32 * v, (a.y + uy * 1800.0) as f32 + a.ny as f32 * v) };
            let pt = |p: &[TrackPoint], i: usize, v: f32| (p[i].x as f32 + p[i].nx as f32 * v, p[i].y as f32 + p[i].ny as f32 * v);
            let beds: Vec<Path> = lay.tracks.iter().map(|p| { let mut b = Path::new(); let f = far(p, 0.0); b.mv(f.0, f.1); for i in (0..p.len()).step_by(stride(p)).chain([p.len() - 1]) { let q = pt(p, i, 0.0); b.ln(q.0, q.1); } b }).collect();
            for b in &beds { g.stroke(b, 108.0, Col { a: 1.0, ..mix(rgb(pal.g), pc, 0.3 + 0.25 * pulse * e) }, 0.0) }
            for b in &beds { g.stroke(b, 101.0, rgb(0x06040d), 0.0) }
            let swing = if calm { 0.3 } else { (-ph * 3.4).exp() };
            for p in &lay.tracks {
                for l in 0..5 {
                    let f = l as f32;
                    let b = match l { 0 | 1 => bands[0], 2 => bands[1], 3 => (bands[1] + bands[2]) / 2.0, _ => bands[2] };
                    let amp = (1.0 + 10.0 * b * (0.35 + 0.65 * swing)) * if calm { 0.3 } else { 1.0 } * if broken { 0.2 } else { 1.0 };
                    let (fq, o) = (0.16 + 0.13 * f, (f - 2.0) * 18.0);
                    let mut s = Path::new();
                    let q = far(p, o);
                    s.mv(q.0, q.1);
                    let long = (gap(p) / 10.0) as f32;
                    for i in (0..p.len()).step_by(stride(p)).chain([p.len() - 1]) { let q = &p[i]; let v = o + (i as f32 * long * fq - t * (7.0 + f * 2.4) * if calm { 0.25 } else { 1.0 }).sin() * amp * q.calm as f32 * (i as f32 / p.len() as f32 * PI).sin(); let (x, y) = pt(p, i, v); s.ln(x, y); }
                    g.stroke(&s, 3.4 + 1.8 * b * swing, if l % 2 == 1 { pd } else { pc }.a(if broken { 0.3 } else { 0.5 + 0.5 * b }), 0.6);
                }
                // bar lines of light run down the staff with the beat
                if !broken && !calm { let bars = (6.0 * lay.pace).round() as i32; for k in 0..bars { let d = (pos / (bars * 4) as f32 + k as f32 / bars as f32).fract(); let i = ((d * TRACK_N as f32) as usize).min(TRACK_N - 1); let (a, b) = (pt(p, i, -36.0), pt(p, i, 36.0)); g.seg(a.0, a.1, b.0, b.1, 3.6, pd.a(0.8 * (d * PI).sin()), 0.6) } }
            }
        }
        if let Some(Sheet::Slot(i)) = self.sheet { if let Some(c) = self.sv.crew[i] { let col = rgb(forms::look(c.item)); let reach = lay.reach(i, &c) as f32; let (x, y) = lay.slots[i]; let g = &mut self.gfx; g.disc(x as f32, y as f32, reach, col.a(0.15)); g.push(); g.translate(x as f32, y as f32); dashes(g, reach, 48, 0.55, -t * 0.1, 4.0, col); g.pop() } }

        // places that act on passing notes: a fermata to linger under, an accent to rush past
        for m in &lay.marks {
            let g = &mut self.gfx;
            let rush = m.kind == MarkKind::Accent;
            let c = if rush { rgb(0xff4d7d) } else { rgb(0x5dffb0) };
            g.push();
            g.translate(m.x as f32, m.y as f32);
            g.disc(0.0, 0.0, 118.0, c.a(0.1 + 0.08 * beat));
            let spin = if calm { 0.0 } else { t * if rush { 1.4 } else { 0.25 } };
            dashes(g, 118.0, if rush { 10 } else { 24 }, if rush { 0.7 } else { 0.4 }, spin, 4.0, c);
            let mut p = Path::new();
            if rush { for k in 0..2 { let o = k as f32 * 34.0 - 26.0; p.mv(o, -24.0).ln(o + 26.0, 0.0).ln(o, 24.0); } } else { p.arc(0.0, 14.0, 40.0, PI, TAU); }
            g.stroke(&p, 7.0, Col::WHITE, 0.4);
            if !rush { g.disc(0.0, 6.0, 7.0, Col::WHITE) }
            g.pop();
        }
        // a Tree of Life is joined to every shape it strengthens
        for (i, c) in self.sv.crew.iter().enumerate().take(lay.slots.len()) {
            if !c.is_some_and(|c| c.id == Shape::Tree) { continue }
            let (x, y) = lay.slots[i];
            for (j, o) in self.sv.crew.iter().enumerate().take(lay.slots.len()) { let (a, b) = lay.slots[j]; if j != i && o.is_some() && (a - x).hypot(b - y) < c.map_or(0.0, |c| c.lends_to()) { let g = &mut self.gfx; let c = rgb(Shape::Tree.spec().col); g.seg(x as f32, y as f32, a as f32, b as f32, 3.0, c.a(0.35 + 0.3 * beat), 0.3); if !calm { let u = (pos / 2.0).fract(); g.disc((x + (a - x) * u as f64) as f32, (y + (b - y) * u as f64) as f32, 6.0, Col::WHITE.a(0.8 * (u * PI).sin())) } } }
        }
        // towers
        let afford = self.sv.gold >= hire_cost(self.sv.hired());
        // circles still to come, as faint as a watermark
        if !lay.shut.is_empty() { let g = &mut self.gfx; for s in &lay.shut { g.push(); g.translate(s.0 as f32, s.1 as f32); g.scale(big, big); dashes(g, 46.0, 10, 0.4, 0.0, 2.5, rgb(0x9a93b5).a(0.45)); g.pop() } }
        for i in 0..lay.slots.len() {
            let (mut x, mut y) = (lay.slots[i].0 as f32, lay.slots[i].1 as f32);
            // a traded shape glides to its new circle
            let sl = &mut self.slide[i];
            if calm { *sl = (0.0, 0.0) }
            let k = (-dt * 12.0).exp();
            *sl = (sl.0 * k, sl.1 * k);
            x += sl.0;
            y += sl.1;
            let held = self.drag.as_ref().is_some_and(|d| d.moved && d.from == i);
            let f = &mut self.pose[i];
            f.hit *= (-dt * 9.0).exp();
            f.pop *= (-dt * 4.0).exp();
            f.spin += (f.n - f.spin) * (1.0 - (-dt * 14.0).exp());
            f.aim += ((f.to - f.aim + PI).rem_euclid(TAU) - PI) * (1.0 - (-dt * 16.0).exp());
            let f = *f;
            let g = &mut self.gfx;
            g.push();
            g.translate(x, y);
            g.scale(big, big);
            if let Some(k) = lay.gift(i) { gift(g, k, if calm { 0.0 } else { t }, beat) }
            if held { self.art.seat(g, 74.0, if calm { 0.0 } else { t }, pd, true, 0.0) } else if let Some(c) = self.sv.crew[i] {
                self.art.tower(g, c.id, 78.0 * (1.0 + 0.14 * f.pop), TowerLook { item: c.item, skin: forms::worn(c.item), t: if calm { 0.0 } else { t + i as f32 }, hit: f.hit * if calm { 0.0 } else { 1.0 }, spin: if calm { 0.0 } else { f.spin }, aim: f.aim, lvl: c.lvl, pulse: beat, tal: c.tal });
                let v = format!("Lv {}", c.lvl);
                let hw = g.text_width(&v, 24.0) / 2.0 - 3.0;
                g.seg(-hw, 82.0, hw, 82.0, 35.0, rgb(forms::look(c.item)), 0.0);
                g.seg(-hw, 82.0, hw, 82.0, 31.0, INK, 0.0);
                g.text(&v, 0.0, 82.0, 24.0, Col::WHITE, None);
                // a gold diamond: talent points waiting
                if c.unspent() > 0 { let mut p = Path::new(); p.poly(4, 13.0 + 2.5 * beat, 0.0, hw + 30.0, 82.0); g.fill(&p, GOLD); g.stroke(&p, 3.0, INK, 0.0) }
            } else {
                let open = self.sv.lv[i] > 0;
                self.art.seat(g, 74.0, if calm { 0.0 } else { t }, if afford || open { pd } else { rgb(0x9a93b5) }, afford || open, beat);
                if open { let v = format!("Lv {}", self.sv.lv[i]); let hw = g.text_width(&v, 24.0) / 2.0 - 3.0; g.seg(-hw, 82.0, hw, 82.0, 31.0, INK, 0.0); g.text(&v, 0.0, 82.0, 24.0, Col::WHITE.a(0.75), None) }
            }
            g.pop();
        }
        // where a carried or moving shape may land
        let over = self.drag.as_ref().filter(|d| d.moved).map(|d| (d.from, self.slot_at(d.x, d.y, 130.0f32.max(30.0 / self.sc))));
        if let Some(from) = over.map(|o| o.0).or(self.moving) {
            let g = &mut self.gfx;
            // the one waiting to be sent somewhere wears a solid ring
            if over.is_none() { let s = lay.slots[from]; let mut p = Path::new(); p.circ(0.0, 0.0, 100.0 + if calm { 0.0 } else { 4.0 * (t * 5.0).sin() }); g.push(); g.translate(s.0 as f32, s.1 as f32); g.scale(big, big); g.stroke(&p, 8.0, GOLD, 0.8); g.pop() }
            for (i, s) in lay.slots.iter().enumerate() { if i == from { continue } let hot = over.is_some_and(|o| o.1 == Some(i)); g.push(); g.translate(s.0 as f32, s.1 as f32); g.scale(big, big); dashes(g, if hot { 104.0 } else { 96.0 }, 14, 0.5, if calm { 0.0 } else { t * 0.5 }, if hot { 7.0 } else { 3.0 }, GOLD.a(if hot { 1.0 } else { 0.6 })); g.pop() }
        }
        // the Ophanim, with its balance as a halo
        {
            self.gyro_hit *= (-dt * 3.0).exp();
            // the eye follows a carried shape, else Cacophony, else whichever note has come closest
            let eye = (lay.heart.0 as f32, lay.heart.1 as f32);
            let prey = self.run.as_ref().and_then(|r| r.foes.iter().filter(|f| !f.dead && f.d > 0.0).max_by(|a, b| (a.kind == FoeKind::Cacophony, a.d).partial_cmp(&(b.kind == FoeKind::Cacophony, b.d)).unwrap()).map(|f| (f.x as f32, f.y as f32)));
            let mark = self.drag.as_ref().filter(|d| d.moved).map(|d| (d.x, d.y)).or(prey);
            let aim = mark.map_or_else(|| if calm { (0.0, 0.0) } else { drift(t) }, |m| { let (x, y) = (m.0 - eye.0, m.1 - eye.1); let l = x.hypot(y).max(1.0); let k = (l / 420.0).min(1.0) * 0.6 / l; (x * k, y * k) });
            let k = 1.0 - (-dt * 7.0).exp();
            self.gaze = (self.gaze.0 + (aim.0 - self.gaze.0) * k, self.gaze.1 + (aim.1 - self.gaze.1) * k);
            let lid = if calm { 0.0 } else { blink(t) };
            if !broken && !self.paused { self.gyro_a += dt * if calm { 0.12 } else { 0.35 + 1.5 * e + if chorus { 1.6 } else { 0.0 } } }
            let g = &mut self.gfx;
            g.push();
            g.translate(lay.heart.0 as f32 + if calm { 0.0 } else { (t * 50.0).sin() * self.gyro_hit * 7.0 }, lay.heart.1 as f32);
            self.art.gyro(g, 112.0, GyroLook { a: self.gyro_a, c: pc, d: pd, hit: self.gyro_hit * if calm { 0.3 } else { 1.0 }, pulse: if calm { 0.0 } else { pulse * e }, life: if broken { 0.0 } else { hp.max(0.05) }, letters: false, bold: 1.0, look: self.gaze, lid });
            let mut p = Path::new();
            p.circ(0.0, 0.0, 148.0);
            g.stroke(&p, 9.0, INK.a(0.8), 0.0);
            if hp > 0.0 { let mut p = Path::new(); p.arc(0.0, 0.0, 148.0, -FRAC_PI_2, -FRAC_PI_2 + TAU * hp.min(0.9999)); g.stroke(&p, 5.0, if hp > 0.4 { pc } else { BAD }, 0.7) }
            // what it wears, going round in front of the ring
            {
                let worn = self.sv.worn();
                let n = worn.iter().flatten().count();
                for (k, w) in worn.iter().flatten().enumerate() {
                    let (s, x) = (k as f32 / n as f32 * TAU - FRAC_PI_2 + if calm { 0.0 } else { t * 0.12 }).sin_cos();
                    g.push();
                    g.translate(x * 148.0, s * 148.0);
                    self.art.piece(g, *w, 30.0);
                    g.pop();
                }
            }
            g.pop();
        }
        // the malformed
        let run = self.run.as_ref().unwrap();
        let g = &mut self.gfx;
        let mut order: Vec<&Foe> = run.foes.iter().collect();
        order.sort_by(|a, b| a.y.total_cmp(&b.y));
        for f in order {
            let n = &lay.tracks[f.track.min(lay.tracks.len() - 1)][((f.d * TRACK_N as f64) as usize).min(TRACK_N)];
            let (x, y) = ((f.x + n.nx * f.off) as f32, (f.y + n.ny * f.off) as f32 - 6.0 * beat);
            let z = (f.d as f32 / if lay.pace > 1.0 { 0.008 } else { 0.02 } + 0.2).min(1.0) * 1.12 * big;
            g.push();
            g.translate(x, y);
            g.scale(z, z);
            self.art.foe(g, &FoeLook { kind: f.kind, id: f.id, slow: f.slow > 0.0, flash: f.flash as f32, t, pulse: if calm { 0.0 } else { pulse }, calm });
            g.pop();
            let k = f.kind.spec();
            if f.hp < f.max && k.cost > 2.0 {
                let w = k.r as f32 * 2.1 * big;
                let yy = y - k.r as f32 * big * if f.kind == FoeKind::Cacophony { 2.1 } else { 2.0 };
                g.rect(x - w / 2.0 - 2.0, yy - 2.0, w + 4.0, 10.0, INK);
                g.rect(x - w / 2.0, yy, w * (f.hp / f.max).max(0.0) as f32, 6.0, Col::WHITE);
            }
        }
        // the perfect ones, coming the other way
        for p in &run.perfects {
            if let Some(n) = p.note {
                let c = rgb(notes::col(n));
                if notes::kind(n) != notes::WHOLE { for j in 1..7 { let q = lay.at(p.track, (p.d + j as f64 * 0.007 / lay.pace / lay.pace).min(1.0)); g.disc(q.0 as f32, q.1 as f32, 9.0 - j as f32, c.a(0.45 * (1.0 - j as f32 / 7.0))) } }
                g.push();
                g.translate(p.x as f32, p.y as f32 - 4.0 * beat);
                g.scale(big, big);
                self.art.marcher(g, n, (p.power / p.max) as f32, if calm { 0.0 } else { t });
                g.pop();
                continue;
            }
            for j in 1..9 { let q = lay.at(p.track, (p.d + j as f64 * 0.007 / lay.pace / lay.pace).min(1.0)); g.disc(q.0 as f32, q.1 as f32, 11.0 - j as f32, GOLD.a(0.5 * (1.0 - j as f32 / 9.0))) }
            g.push();
            g.translate(p.x as f32, p.y as f32 - 4.0 * beat);
            self.art.perfect(g, GOLD, if calm { 0.0 } else { t }, (p.power / p.max) as f32);
            g.pop();
        }
        // shots and bursts
        let find = |id: u32, x: f32, y: f32| run.foes.iter().find(|f| f.id == id).map_or((x, y), |f| (f.x as f32, f.y as f32));
        let mut more = vec![];
        let quick = (self.sv.set.speed as f32).sqrt();
        for f in &mut self.fx {
            f.t += dt * quick;
            let u = (f.t / f.d).min(1.0);
            let q = 1.0 - (1.0 - u).powi(3);
            let mut p = Path::new();
            match &mut f.k {
                FxKind::Ring { x, y, r, c } => { p.poly(6, *r * q, u, *x, *y); g.stroke(&p, 7.0 * (1.0 - u) + 1.5, c.a(1.0 - u), 0.3) }
                FxKind::Bloom { x, y, r } => {
                    for i in 0..6 { let a = i as f32 / 6.0 * TAU + u * 0.5; p.circ(*x + a.cos() * *r * q * 0.5, *y + a.sin() * *r * q * 0.5, *r * q * 0.5); }
                    p.circ(*x, *y, *r * q);
                    g.stroke(&p, 3.4, rgb(0x9fe8ff).a((1.0 - u) * 0.9), 0.5);
                }
                FxKind::Vortex { x, y, r } => {
                    // arms that wind inward
                    for i in 0..7 { for j in 0..=12 { let v = j as f32 / 12.0; let a = i as f32 / 7.0 * TAU + v * 1.5 + u * 2.2; let d = *r * (1.0 - u * 0.85) * (0.35 + 0.65 * v); let (px, py) = (*x + a.cos() * d, *y + a.sin() * d); if j == 0 { p.mv(px, py) } else { p.ln(px, py) }; } }
                    g.stroke(&p, 4.0, rgb(0x35e8ff).a((1.0 - u) * 0.9), 0.5);
                }
                FxKind::Shot { x, y, foe, tx, ty, shape, r, big, c } => {
                    (*tx, *ty) = find(*foe, *tx, *ty);
                    self.art.shot(g, *shape, *c, *x + (*tx - *x) * u, *y + (*ty - *y) * u, if *big { 26.0 } else { 17.0 }, f.t * 16.0);
                    if u >= 1.0 && *big { more.push(Fx { k: FxKind::Ring { x: *tx, y: *ty, r: if *shape == Shape::Merkaba { *r } else { 80.0 }, c: *c }, t: 0.0, d: 0.28 }) }
                }
                FxKind::Beam { x, y, a, l, c } => { let (s0, s1) = ((u * 1.5 - 0.5).max(0.0) * *l, (u * 1.5).min(1.0) * *l); let (s, k) = a.sin_cos(); g.seg(*x + k * s0, *y + s * s0, *x + k * s1, *y + s * s1, 14.0 * (1.0 - u * 0.6), *c, 1.0) }
                FxKind::Chain { x, y, to, c } => {
                    p.mv(*x, *y);
                    let mut at = (*x, *y);
                    for (i, t) in to.iter_mut().enumerate() { (t.1, t.2) = find(t.0, t.1, t.2); p.quad((at.0 + t.1) / 2.0, (at.1 + t.2) / 2.0 - if i % 2 == 1 { -50.0 } else { 50.0 }, t.1, t.2); at = (t.1, t.2) }
                    g.stroke(&p, 9.0, c.a(1.0 - u), 1.0);
                }
            }
        }
        self.fx.retain(|f| f.t < f.d);
        self.fx.append(&mut more);
        for p in &mut self.sparks {
            p.l -= dt * p.d;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 260.0 * dt;
            p.vx *= (-1.8 * dt).exp();
            if p.l > 0.0 { let r = p.r * p.l; g.tri([(p.x, p.y - r * 1.5), (p.x + r * 1.3, p.y + r), (p.x - r * 1.3, p.y + r)], p.c.a((p.l * 1.6).min(1.0))) }
        }
        self.sparks.retain(|p| p.l > 0.0);
        if let Some(d) = self.drag.as_ref().filter(|d| d.moved) { if let Some(c) = self.sv.crew[d.from] {
            let to = over.and_then(|o| o.1).map_or((d.x, d.y), |i| (lay.slots[i].0 as f32, lay.slots[i].1 as f32));
            let reach = lay.reach(over.and_then(|o| o.1).unwrap_or(d.from), &c) as f32;
            g.push(); g.translate(to.0, to.1); g.disc(0.0, 0.0, reach, rgb(forms::look(c.item)).a(0.12)); dashes(g, reach, 48, 0.55, 0.0, 4.0, rgb(forms::look(c.item))); g.pop();
            g.push(); g.translate(d.x, d.y - 14.0); self.art.tower(g, c.id, 92.0, TowerLook { item: c.item, skin: forms::worn(c.item), t: if calm { 0.0 } else { t }, hit: 0.0, spin: self.pose[d.from].spin, aim: -FRAC_PI_2, lvl: c.lvl, pulse: 0.0, tal: c.tal }); g.pop();
        } }
        for f in &mut self.floats {
            f.l -= dt * 1.4;
            f.y -= dt * 46.0;
            let a = (f.l * 2.0).clamp(0.0, 1.0);
            g.text(&f.s, f.x, f.y, f.z * (1.0 + 0.3 * (f.l - 0.85).max(0.0) / 0.15), f.c.a(a), Some(INK.a(a)));
        }
        self.floats.retain(|f| f.l > 0.0);
        g.pop();
        self.cut_in(t, dt);
        let shock = if calm { 0.0 } else { self.gyro_hit * self.sv.set.shake as f32 / 100.0 };
        self.gfx.flush(rgb(pal.g), 0.42, shock);
    }
    /// The slanted band that announces waves, bosses and the chorus
    fn cut_in(&mut self, t: f32, dt: f32) {
        let pal = self.palette();
        let calm = self.sv.set.calm;
        let Some(c) = &mut self.cut else { return };
        c.t += dt * (self.sv.set.speed as f32).sqrt();
        if c.t >= c.d { self.cut = None; return }
        let g = &mut self.gfx;
        let (w, h) = (g.w, g.h);
        let inn = ease((c.t / 0.28).min(1.0));
        let out = ((c.t - c.d + 0.2) / 0.2).max(0.0).powi(2);
        let big = matches!(c.k, CutKind::Gyro);
        let bh = if big { (h * 0.2).min(w * 0.3) } else { (h * 0.16).min(96.0) };
        let open = if calm { 1.0 } else { inn * (1.0 - out) };
        g.push();
        g.translate(w / 2.0, h * if big { 0.42 } else { 0.3 });
        g.rotate(-0.09);
        g.alpha = if calm { inn * (1.0 - out) } else { 1.0 };
        g.clip_band(Some(bh / 2.0 * open));
        g.rect(-w * 0.7, -bh / 2.0, w * 1.4, bh, INK.a(if big { 1.0 } else { 0.95 }));
        let streak = |i: usize, sp: f32| ((i as f32 * 0.618).fract() - 0.5, ((i as f32 * 0.73 + t * sp) % 1.4 - 0.7) * w);
        let edge = match &c.k {
            CutKind::Gyro => {
                g.push();
                g.translate(if calm { 0.0 } else { (1.0 - inn) * w * 0.5 }, 0.0);
                self.art.gyro(g, bh * 1.25, GyroLook { a: self.gyro_a * 1.5, c: rgb(pal.c), d: rgb(pal.d), hit: 0.0, pulse: 0.6, life: 1.0, letters: true, bold: 0.8, look: (0.0, 0.0), lid: 0.0 });
                g.pop();
                if !calm { for i in 0..12 { let (y, x) = streak(i, 2.6); let l = w * (0.1 + 0.2 * (i as f32 * 0.37).fract()); if (x + l / 2.0).abs() > w * 0.3 { g.seg(x, y * bh, x + l, y * bh, 1.5 + (i % 3) as f32, Col::WHITE.a(0.8), 0.0) } } }
                rgb(pal.c)
            }
            CutKind::Banner(a, b, col) => {
                if !calm { for i in 0..9 { let (y, x) = streak(i, 1.4); g.seg(x, y * bh, x + w * 0.25, y * bh, 2.0, col.a(0.35), 0.0) } }
                let dx = if calm { 0.0 } else { (1.0 - inn) * w * 0.6 - out * w * 0.5 };
                let fit = |g: &Gfx, s: &str, z: f32| z.min(z * w * 0.9 / g.text_width(s, z).max(1.0));
                let z = fit(g, a, 34f32.min(w / 13.0).min(bh * 0.36));
                g.text(a, dx, -bh * 0.16, z, *col, None);
                let z = fit(g, b, (z * 0.5).max(15.0));
                g.text(b, -dx, bh * 0.22, z, rgb(0xfff6e4), None);
                *col
            }
        };
        g.clip_band(None);
        for s in [-1.0, 1.0] { let y = s * bh / 2.0 * open; g.seg(-w * 0.7, y, w * 0.7, y, if big { 5.0 } else { 3.0 }, edge, 0.4) }
        if big { g.alpha *= 1.0 - out; g.text("Chorus!", w * 0.16 * if calm { 1.0 } else { inn }, bh * 0.5, (w / 8.0).min(54.0), rgb(0xffc53a), Some(INK)) }
        g.pop();
    }
    /// Menus show live towers: draw them on the stage's own context, then copy them out
    fn portraits(&mut self, t: f32) {
        let pos = self.run.as_ref().map_or(t, |r| r.beat.max(0.0) as f32);
        let beat = (-pos.fract() * 5.0).exp();
        let calm = self.sv.set.calm;
        let life = self.run.as_ref().map_or(1.0, |r| if r.broken { 0.0 } else { ((r.hp / r.max_hp) as f32).max(0.05) });
        let (pc, pd) = (rgb(self.palette().c), rgb(self.palette().d));
        let (mut x, mut y, mut row) = (0.0f32, 0.0f32, 0.0f32);
        let mut at = vec![];
        let g = &mut self.gfx;
        for p in &self.ports {
            if x + p.w > g.w { x = 0.0; y += row; row = 0.0 }
            if y + p.h > g.h { break }
            g.push();
            g.translate(x + p.w / 2.0, y + p.h / 2.0);
            let m = p.w.min(p.h);
            match p.item {
                None => self.art.gyro(g, m * 0.39, GyroLook { a: self.gyro_a, c: pc, d: pd, hit: 0.0, pulse: if calm { 0.0 } else { beat * 0.6 }, life, letters: false, bold: 1.0, look: if calm { (0.0, 0.0) } else { drift(t) }, lid: if calm { 0.0 } else { blink(t) } }),
                Some(s) => { let z = m * 0.39 / 78.0; g.scale(z, z); self.art.tower(g, forms::shape(s), 78.0, TowerLook { item: s, skin: p.skin.unwrap_or_else(|| forms::worn(s)), t: if calm { 0.0 } else { t }, hit: if calm { 0.0 } else { beat * 0.6 }, spin: pos.floor() + 1.0 - beat, aim: -0.5, lvl: p.lvl, pulse: 0.0, tal: p.tal }) }
            }
            g.pop();
            at.push((x, y));
            x += p.w;
            row = row.max(p.h);
        }
        g.flush(rgb(0x17122a), 0.35, 0.0);
        let d = g.canvas.width() as f64 / g.w as f64;
        for (p, (x, y)) in self.ports.iter().zip(at) { let _ = p.ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(&g.canvas, x as f64 * d, y as f64 * d, p.w as f64 * d, p.h as f64 * d, 0.0, 0.0, p.canvas.width() as f64, p.canvas.height() as f64); }
    }

    // ---- heads-up display ----
    pub fn put(&mut self, id: &'static str, v: String) { if self.texts.get(id) != Some(&v) { ui::text(id, &v); self.texts.insert(id, v); } }
    pub fn hud(&mut self) {
        let Some(r) = &self.run else { return };
        let on = r.chorus > 0;
        ui::chorus(if on { r.chorus as f64 / 12.0 } else { r.meter / 100.0 }, r.meter >= 100.0 && !on, on);
        let w = r.wave.unwrap_or(0);
        let waves = &r.plan.waves;
        let mut s = format!("Wave {} of {}: {}", w + 1, waves.len(), waves[w].lead().spec().plural); if self.sv.set.speed > 1 { s += &format!(" \u{d7}{}", self.sv.set.speed) }
        if let Some(n) = waves.get(w + 1) { if r.pos > n.from as f64 - 12.0 { s = format!("Next: {} in {} beats", if n.boss { "Cacophony" } else { n.lead().spec().plural }, (n.from as f64 - r.pos).ceil().max(1.0)) } }
        let hp = if r.broken { 0.0 } else { r.hp.ceil() };
        self.put("gv", fmt(self.sv.gold));
        self.put("hpv", format!("{hp}"));
        self.put("w2", format!("{} left", mmss(self.song.map.dur - self.sim_time())));
        let steady = self.run.as_ref().map_or(0.0, |r| r.steady);
        self.put("gs", if steady > 0.0 { format!("+{}/s", fmt(steady)) } else { String::new() });
        ui::dot("bStu", self.home.is_none() && (self.sv.ot >= forms::DRAW || self.sv.makeable() || self.sv.mergeable() > 0 || self.sv.forgeable() > 0));
        self.put("w1", s);
        ui::shown("bReb", !self.song.week && self.sv.ready().is_some());
        self.refresh_prices();
    }
    fn timeline_bars(&mut self) {
        let Some(r) = &self.run else { return };
        let m = &self.song.map;
        let n = (el::<HtmlElement>("tl").client_width() / 4).max(1) as usize;
        self.bars = (0..n).map(|i| {
            let tm = i as f64 / n as f64 * m.dur * 1000.0;
            let b = m.beats.partition_point(|v| *v <= tm).saturating_sub(1);
            ((m.e.get(b).copied().unwrap_or(0.0) / 99.0) as f32, r.plan.waves.iter().find(|z| b >= z.from && b < z.to).map_or(3, |z| z.band))
        }).collect();
        self.timeline();
    }
    fn timeline(&mut self) {
        let Some(r) = &self.run else { return };
        let dur = self.song.map.dur;
        let bosses: Vec<f64> = r.plan.waves.iter().filter(|w| w.boss).map(|w| r.map.beats[w.from] / 1000.0 / dur).collect();
        ui::timeline(&self.bars, &bosses, (self.sim_time() / dur).min(1.0));
    }
}
/// The ornament round a circle that carries a gift: lenses for sight, rays for strength, a double ring for the echo
fn gift(g: &mut Gfx, k: Gift, t: f32, beat: f32) {
    let c = rgb(crate::poster::gift_col(k));
    let mut p = Path::new();
    match k {
        Gift::Lens => { for i in 0..4 { let a = t * 0.2 + i as f32 * FRAC_PI_2; p.arc(0.0, 0.0, 106.0, a - 0.5, a + 0.5); let (s, x) = a.sin_cos(); p.mv(x * 98.0, s * 98.0).ln(x * 122.0, s * 122.0); } }
        Gift::Amplifier => for i in 0..16 { let (s, x) = (i as f32 / 16.0 * TAU + t * 0.1).sin_cos(); let r = 112.0 + if i % 2 == 0 { 12.0 + 8.0 * beat } else { 4.0 }; p.mv(x * 98.0, s * 98.0).ln(x * r, s * r); },
        Gift::Echo => { p.circ(0.0, 0.0, 98.0); p.circ(0.0, 0.0, 110.0 + 8.0 * beat); }
    }
    g.stroke(&p, 4.5, c, 0.6);
}
pub fn mix(a: Col, b: Col, k: f32) -> Col { Col { r: a.r + (b.r - a.r) * k, g: a.g + (b.g - a.g) * k, b: a.b + (b.b - a.b) * k, a: 1.0 } }
