//! The song player and the small notes each shape plays, built on the stage's own tone.
use crate::sim::Shape;
use js_sys::Reflect;
use web_sys::*;

pub enum Cue { Shot(Shape), Perfect, Clash, Tap, Leak, Buy, Chorus, /// a step of the scale, and which kind of note
    Note(i32, u8) }
pub struct Audio { pub el: HtmlAudioElement, ctx: Option<AudioContext>, music: Option<GainNode>, fx: Option<GainNode>, low: Option<BiquadFilterNode>, pub root: f64, pub scale: [f64; 5], voices: u32, last: i64, heard: f64 }

const SILENCE: &str = "data:audio/wav;base64,UklGRiQAAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YQAAAAA=";
fn quiet(p: Result<js_sys::Promise, wasm_bindgen::JsValue>) { if let Ok(p) = p { wasm_bindgen_futures::spawn_local(async move { let _ = wasm_bindgen_futures::JsFuture::from(p).await; }) } }

impl Audio {
    pub fn new() -> Self {
        let el = HtmlAudioElement::new().unwrap();
        el.set_preload("auto");
        Self { el, ctx: None, music: None, fx: None, low: None, root: 110.0, scale: [0.0, 2.0, 4.0, 7.0, 9.0], voices: 0, last: -1, heard: 0.0 }
    }
    /// Must run inside a click: browsers only let sound start from one
    pub fn unlock(&mut self, music: f64, fx: f64) {
        if self.ctx.is_some() { return self.resume() }
        let _ = (|| -> Result<(), wasm_bindgen::JsValue> {
            let c = AudioContext::new()?;
            let src = c.create_media_element_source(&self.el)?;
            let (m, f, l) = (c.create_gain()?, c.create_gain()?, c.create_biquad_filter()?);
            l.set_type(BiquadFilterType::Lowpass);
            l.frequency().set_value(20000.0);
            src.connect_with_audio_node(&l)?;
            l.connect_with_audio_node(&m)?;
            m.connect_with_audio_node(&c.destination())?;
            f.connect_with_audio_node(&c.destination())?;
            quiet(c.resume());
            (self.ctx, self.music, self.fx, self.low) = (Some(c), Some(m), Some(f), Some(l));
            Ok(())
        })();
        self.volume(music, fx);
        self.el.set_src(SILENCE);
        quiet(self.el.play());
    }
    pub fn resume(&self) { if let Some(c) = &self.ctx { quiet(c.resume()) } }
    pub fn play(&self) { quiet(self.el.play()) }
    pub fn volume(&self, music: f64, fx: f64) {
        if let (Some(m), Some(f)) = (&self.music, &self.fx) { m.gain().set_value((music / 100.0).powf(1.5) as f32); f.gain().set_value(((fx / 100.0).powf(1.5) * 0.5) as f32) }
    }
    pub fn muffle(&self, on: bool) {
        if let (Some(c), Some(l)) = (&self.ctx, &self.low) { if on { let _ = l.frequency().set_target_at_time(420.0, c.current_time(), 0.3); } else { let _ = l.frequency().cancel_scheduled_values(0.0); l.frequency().set_value(20000.0) } }
    }
    /// `tune` shifts pitch and tempo together. The game's own speed never touches the music.
    pub fn rate(&self, tune: f64) {
        for k in ["preservesPitch", "webkitPreservesPitch", "mozPreservesPitch"] { if Reflect::has(&self.el, &k.into()).unwrap_or(false) { let _ = Reflect::set(&self.el, &k.into(), &false.into()); } }
        self.el.set_default_playback_rate(tune);
        self.el.set_playback_rate(tune);
    }
    pub fn tune(&mut self, root: f64, minor: bool) {
        self.root = root;
        while self.root > 165.0 { self.root /= 2.0 }
        self.scale = if minor { [0.0, 3.0, 5.0, 7.0, 10.0] } else { [0.0, 2.0, 4.0, 7.0, 9.0] };
    }
    #[allow(clippy::too_many_arguments)]
    fn tone(&self, kind: OscillatorType, f: f64, at: f64, attack: f64, decay: f64, v: f32, to: Option<f64>) {
        let (Some(c), Some(out)) = (&self.ctx, &self.fx) else { return };
        let _ = (|| -> Result<(), wasm_bindgen::JsValue> {
            let t = c.current_time() + at;
            let (o, g) = (c.create_oscillator()?, c.create_gain()?);
            o.set_type(kind);
            o.frequency().set_value_at_time(f as f32, t)?;
            if let Some(f2) = to { o.frequency().exponential_ramp_to_value_at_time(f2 as f32, t + decay)?; }
            g.gain().set_value_at_time(0.0001, t)?;
            g.gain().linear_ramp_to_value_at_time(v, t + attack)?;
            g.gain().exponential_ramp_to_value_at_time(0.0001, t + attack + decay)?;
            o.connect_with_audio_node(&g)?;
            g.connect_with_audio_node(out)?;
            o.start_with_when(t)?;
            o.stop_with_when(t + attack + decay + 0.02)
        })();
    }
    /// One of the player's notes, `at` seconds from now
    pub fn note(&self, pitch: i32, kind: u8, at: f64) {
        use OscillatorType::*;
        let k = pitch as i64;
        let f = self.root * 2f64.powf((self.scale[k.rem_euclid(5) as usize] + 12.0 * k.div_euclid(5) as f64) / 12.0);
        match kind {
            0 => { self.tone(Sine, f / 2.0, at, 0.04, 1.5, 0.28, None); self.tone(Triangle, f, at, 0.06, 1.2, 0.08, None) }
            1 => { self.tone(Triangle, f, at, 0.01, 0.8, 0.2, None); self.tone(Sine, f * 2.0, at, 0.01, 0.4, 0.05, None) }
            5 => self.tone(Sine, f / 2.0, at, 0.12, 0.3, 0.1, Some(f / 3.0)),
            _ => { self.tone(Triangle, f * 2.0, at, 0.004, 0.3, 0.17, None); self.tone(Sine, f * 4.0, at, 0.002, 0.12, 0.05, None) }
        }
    }
    /// `step` is the sixteenth being played; at most four notes sound on each
    pub fn cue(&mut self, c: Cue, step: i64) {
        use OscillatorType::*;
        if step != self.last {
            // at high speed the sixteenths would blur into a buzz: keep the ones an ear can separate
            let t = self.ctx.as_ref().map_or(0.0, |c| c.current_time());
            if step >= 0 && t - self.heard < 0.07 { return }
            if step >= 0 { self.heard = t }
            self.last = step;
            self.voices = 0;
        }
        self.voices += 1;
        if self.voices > 4 { return }
        let n = |k: i64| self.root * 2f64.powf((self.scale[k.rem_euclid(5) as usize] + 12.0 * k.div_euclid(5) as f64) / 12.0);
        let w = [0, 2, 4, 3, 1, 4, 2, 5][(step >> 1).rem_euclid(8) as usize];
        match c {
            Cue::Note(p, k) => self.note(p, k, 0.0),
            Cue::Shot(Shape::Merkaba) => self.tone(Sine, 130.0, 0.0, 0.003, 0.16, 0.5, Some(48.0)),
            Cue::Shot(Shape::Spiral) => self.tone(Triangle, n(5 + w), 0.0, 0.003, 0.14, 0.2, None),
            Cue::Shot(Shape::Vesica) => self.tone(Sawtooth, n(5 + w % 3 * 2), 0.0, 0.03, 0.32, 0.07, None),
            Cue::Shot(Shape::Sri) => self.tone(Sine, n(10 + w), 0.0, 0.02, 0.2, 0.15, None),
            Cue::Shot(Shape::Flower) => { self.tone(Sine, n(10), 0.0, 0.002, 0.7, 0.16, None); self.tone(Sine, n(12) * 2.01, 0.0, 0.002, 0.45, 0.07, None) }
            Cue::Shot(Shape::Metatron) => self.tone(Square, n(w), 0.0, 0.002, 0.06, 0.08, None),
            Cue::Shot(Shape::Torus) => self.tone(Sine, n(0), 0.0, 0.05, 0.5, 0.4, Some(n(5))),
            Cue::Shot(Shape::Dodeca) => { self.tone(Triangle, n(5), 0.0, 0.003, 0.3, 0.26, Some(n(0))); self.tone(Square, n(10 + w), 0.0, 0.002, 0.05, 0.05, None) }
            Cue::Shot(Shape::Circle) => self.tone(Sine, n(5 + w), 0.0, 0.004, 0.18, 0.2, None),
            Cue::Shot(Shape::Line) => self.tone(Triangle, n(10 + w), 0.0, 0.002, 0.09, 0.12, None),
            Cue::Shot(Shape::Triangle) => self.tone(Sine, 150.0, 0.0, 0.003, 0.14, 0.4, Some(60.0)),
            Cue::Shot(Shape::Square) => self.tone(Square, n(w), 0.0, 0.003, 0.1, 0.06, None),
            Cue::Shot(Shape::Pentagon) => self.tone(Triangle, n(5), 0.0, 0.003, 0.24, 0.2, Some(n(2))),
            Cue::Shot(Shape::Tree) => for (i, k) in [5, 7, 9].into_iter().enumerate() { self.tone(Sine, n(k), i as f64 * 0.03, 0.02, 0.35, 0.09, None) },
            Cue::Perfect => { self.tone(Sine, n(10), 0.0, 0.01, 0.6, 0.2, None); self.tone(Sine, n(10) * 1.5, 0.02, 0.01, 0.6, 0.12, None); self.tone(Sine, n(15), 0.04, 0.01, 0.7, 0.1, None) }
            Cue::Clash => self.tone(Sine, n(15), 0.0, 0.002, 0.25, 0.14, None),
            Cue::Tap => self.tone(Triangle, n(15), 0.0, 0.001, 0.08, 0.16, None),
            Cue::Leak => self.tone(Sine, 180.0, 0.0, 0.004, 0.3, 0.4, Some(60.0)),
            Cue::Buy => { self.tone(Triangle, n(10), 0.0, 0.002, 0.1, 0.16, None); self.tone(Triangle, n(12), 0.06, 0.002, 0.16, 0.16, None) }
            Cue::Chorus => for (i, k) in [0, 2, 4, 5].into_iter().enumerate() { self.tone(Triangle, n(10 + k), i as f64 * 0.05, 0.003, 0.4, 0.16, None) },
        }
    }
}
