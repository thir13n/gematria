//! Gematria: an idle tower defense game conducted by music.
//!
//! `analysis` and `sim` are plain Rust and run anywhere, which is how the tests replay whole songs.
//! Everything else talks to the browser and only builds for WebAssembly.
pub mod analysis;
pub mod forms;
pub mod gear;
pub mod maps;
pub mod notes;
pub mod organic;
pub mod save;
pub mod sim;
pub mod sync;
pub mod talents;
pub mod weekly;

#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
mod art;
#[cfg(target_arch = "wasm32")]
mod audio;
#[cfg(target_arch = "wasm32")]
mod board;
#[cfg(target_arch = "wasm32")]
mod cloud;
#[cfg(target_arch = "wasm32")]
mod fx;
#[cfg(target_arch = "wasm32")]
mod gate;
#[cfg(target_arch = "wasm32")]
mod gfx;
#[cfg(target_arch = "wasm32")]
mod glyph;
#[cfg(target_arch = "wasm32")]
mod owner;
#[cfg(target_arch = "wasm32")]
mod studio;
#[cfg(target_arch = "wasm32")]
mod vault;
#[cfg(target_arch = "wasm32")]
mod poster;
#[cfg(target_arch = "wasm32")]
mod ui;

#[cfg(target_arch = "wasm32")]
mod entry {
    use crate::{app::app, sim::*, ui};
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(start)]
    pub fn main() {
        std::panic::set_hook(Box::new(|p| web_sys::console::error_1(&p.to_string().into())));
        if let Err(e) = crate::app::boot() { ui::fail(&e) }
    }
    /// For the browser tests in `tools/`: read the state, jump around a song
    #[wasm_bindgen]
    pub fn probe(cmd: &str, v: f64) -> String {
        app(|a| {
            match cmd {
                "seek" => { a.audio.el.set_current_time(v * a.song.rate); a.est = v }
                "gold" => a.sv.gold = v,
                "open" => a.sv.un = v as usize,
                "crew" => for (i, s) in Shape::ALL.iter().enumerate() { let t = Tower::new(*s, [3, 12, 5, 24, 3, 2, 6, 4, 8][i] * v as u32); a.sv.lv[i] = t.lvl; if a.home.is_none() { a.sv.own[t.item as usize] = 1 } a.sv.crew[i] = Some(t) },
                "play" => { let s = a.songs[v as usize].clone(); a.play(s, None) }
                "talents" => for c in a.sv.crew.iter_mut().flatten() { c.tal = [v as u8; 3] },
                "gyro" => { a.sv.gyro = [v as u8; 3]; if let Some(r) = &mut a.run { r.gyro = a.sv.gyro } }
                "speed" => while a.sv.set.speed != v as u32 { a.next_speed() },
                "rank" => { let id = a.song.id; a.sv.rank(id).cur = v as u32 }
                "week" => a.play_week(),
                "grow" => { a.sv.plant.gen = v as u32 }
                "hp" => if let Some(r) = &mut a.run { r.hp = v },
                "boss" => if let Some(r) = &mut a.run { r.spawn(FoeKind::Cacophony, v) },
                "flats" => if let Some(r) = &mut a.run { for _ in 0..3 { r.spawn(FoeKind::Flat, v) } },
                "chorus" => if let Some(r) = &mut a.run { r.meter = 100.0; r.start_chorus(); },
                _ => {}
            }
            if cmd == "slots" { return (0..a.lay.slots.len()).map(|i| { let p = a.lay.slots[i]; format!("{:.0},{:.0},{}", p.0 as f32 * a.sc + a.ox, p.1 as f32 * a.sc + a.oy, a.sv.crew[i].map_or("-".into(), |c| format!("{:?}{}", c.id, c.lvl))) }).collect::<Vec<_>>().join(" ") }
            if cmd == "clock" { let c = a.audio.el.current_time() / a.song.rate; let r = a.run.as_ref(); return format!("{:.3} {:.3} {:.3} {:.3} {} {}", c, a.est, r.map_or(0.0, |r| r.clock), a.audio.el.playback_rate() / a.song.rate, a.ended, r.map_or(0, |r| r.kills)) }
            let r = a.run.as_ref();
            format!("est {:.2} t {:.2} kills {} broken {} rank {} bpm {:.1} rate {:.3} gold {:.0} foes {}", a.est, r.map_or(0.0, |r| r.t), r.map_or(0, |r| r.kills), r.is_some_and(|r| r.broken), r.map_or(0, |r| r.rank), a.song.map.bpm, a.song.rate, a.sv.gold, r.map_or(0, |r| r.foes.len()))
        }).unwrap_or_default()
    }
}
