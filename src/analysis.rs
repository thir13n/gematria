//! Song -> beat map. Tempo, beats, key, and how loud each beat is overall and in the bass, mids and treble.
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub const RATE: f32 = 22050.0;
const N: usize = 1024;
const HOP: usize = 256;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct BeatMap {
    pub dur: f64,
    pub bpm: f64,
    pub down: usize,
    /// Pitch class of the home note, 0 = C
    pub key: i32,
    pub minor: i32,
    /// Beat times in milliseconds
    pub beats: Vec<f64>,
    /// 0..99 per beat: energy, bass, mids, treble
    pub e: Vec<f64>,
    pub l: Vec<f64>,
    pub m: Vec<f64>,
    pub h: Vec<f64>,
}

pub fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut b = n >> 1;
        while j & b != 0 {
            j ^= b;
            b >>= 1;
        }
        j ^= b;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let a = -2.0 * PI / len as f64;
        let (wi, wr) = a.sin_cos();
        let h = len / 2;
        for i in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0, 0.0);
            for k in i..i + h {
                let q = k + h;
                let xr = re[q] * cr - im[q] * ci;
                let xi = re[q] * ci + im[q] * cr;
                re[q] = re[k] - xr;
                im[q] = im[k] - xi;
                re[k] += xr;
                im[k] += xi;
                let t = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = t;
            }
        }
        len <<= 1;
    }
}

fn pct(a: &[f64], p: f64) -> f64 {
    let mut s = a.to_vec();
    s.sort_by(f64::total_cmp);
    s[((p * s.len() as f64) as usize).min(s.len() - 1)]
}

/// The spectrum pass runs in slices so a page can show progress; `finish` does the rest.
pub struct Analyser {
    x: Vec<f32>,
    nf: usize,
    f: usize,
    win: Vec<f64>,
    prev: Vec<f64>,
    onset: Vec<f64>,
    low_onset: Vec<f64>,
    bands: [Vec<f64>; 3],
}

impl Analyser {
    /// `x` is mono audio at 22 050 Hz
    pub fn new(x: Vec<f32>) -> Self {
        let nf = (x.len().saturating_sub(N) / HOP).max(1);
        Self {
            nf,
            f: 0,
            win: (0..N).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / N as f64).cos()).collect(),
            prev: vec![0.0; N / 2],
            onset: vec![0.0; nf],
            low_onset: vec![0.0; nf],
            bands: [vec![0.0; nf], vec![0.0; nf], vec![0.0; nf]],
            x,
        }
    }

    /// Analyse up to `count` more frames; returns progress 0..=1
    pub fn step(&mut self, count: usize) -> f64 {
        let b1 = (180.0 / RATE * N as f32).round() as usize;
        let b2 = (2200.0 / RATE * N as f32).round() as usize;
        let (mut re, mut im) = (vec![0.0; N], vec![0.0; N]);
        for f in self.f..(self.f + count).min(self.nf) {
            for i in 0..N {
                re[i] = *self.x.get(f * HOP + i).unwrap_or(&0.0) as f64 * self.win[i];
                im[i] = 0.0;
            }
            fft(&mut re, &mut im);
            let mut s = [0.0; 3];
            for k in 1..N / 2 {
                let m = re[k].hypot(im[k]);
                let l = (m * 10.0).ln_1p();
                let d = l - self.prev[k];
                if d > 0.0 {
                    self.onset[f] += d;
                    if k <= b1 {
                        self.low_onset[f] += d;
                    }
                }
                self.prev[k] = l;
                s[if k <= b1 { 0 } else if k <= b2 { 1 } else { 2 }] += m * m;
            }
            for b in 0..3 {
                self.bands[b][f] = s[b].sqrt();
            }
        }
        self.f = (self.f + count).min(self.nf);
        self.f as f64 / self.nf as f64
    }

    pub fn finish(mut self) -> BeatMap {
        self.step(usize::MAX / 2);
        let nf = self.nf;
        let sr = RATE as f64;
        let fps = sr / HOP as f64;
        let dur = self.x.len() as f64 / sr;
        // onset envelope minus its local mean
        const W: usize = 44;
        let mut env = vec![0.0; nf];
        let (mut sum, mut c) = (0.0, 0.0);
        for v in self.onset.iter().take(W) {
            sum += v;
            c += 1.0;
        }
        for i in 0..nf {
            env[i] = f64::max(0.0, self.onset[i] - sum / c);
            if i + W < nf {
                sum += self.onset[i + W];
                c += 1.0;
            }
            if i >= W {
                sum -= self.onset[i - W];
                c -= 1.0;
            }
        }
        let sd = (env.iter().map(|b| b * b).sum::<f64>() / nf as f64).sqrt().max(1e-9);
        env.iter_mut().for_each(|v| *v /= sd);
        // tempo by autocorrelation, with a log-normal prior at 118 bpm
        let ac = |lag: f64| {
            let l = lag as usize;
            let r = lag - l as f64;
            let mut s = 0.0;
            let mut i = 0;
            while i + l + 1 < nf {
                s += env[i] * (env[i + l] * (1.0 - r) + env[i + l + 1] * r);
                i += 1;
            }
            s / nf as f64
        };
        let (mut bpm, mut bs) = (118.0, -1.0);
        for k in 0..=192 {
            let b = 76.0 + k as f64 * 0.5;
            let l = fps * 60.0 / b;
            let v = (ac(l) + 0.7 * ac(2.0 * l) + 0.6 * ac(4.0 * l) + 0.3 * ac(l / 2.0)) * (-0.5 * ((b / 118.0f64).log2() / 0.55).powi(2)).exp();
            if v > bs {
                bs = v;
                bpm = b;
            }
        }
        // beat tracking by dynamic programming (Ellis, 2007)
        let p = fps * 60.0 / bpm;
        let sm: Vec<f64> = (0..nf as i64)
            .map(|i| (-4i64..=4).map(|k| env.get((i + k) as usize).copied().unwrap_or(0.0) * (-(k * k) as f64 / 6.0).exp()).sum())
            .collect();
        let (lo, hi) = ((p * 0.6).round() as usize, (p * 1.6).round() as usize);
        let mut d = vec![0.0; nf];
        let mut back = vec![-1i64; nf];
        for i in 0..nf {
            let (mut m, mut a) = (-1e9, -1i64);
            for l in lo..=hi.min(i) {
                let v = d[i - l] - 240.0 * (l as f64 / p).ln().powi(2);
                if v > m {
                    m = v;
                    a = (i - l) as i64;
                }
            }
            d[i] = sm[i] + if a >= 0 { m.max(0.0) } else { 0.0 };
            back[i] = a;
        }
        let mut end = nf - 1;
        let mut m = -1.0;
        for i in nf.saturating_sub(hi)..nf {
            if d[i] > m {
                m = d[i];
                end = i;
            }
        }
        let mut bt = vec![];
        let mut i = end as i64;
        while i >= 0 {
            bt.push((i as f64 * HOP as f64 + N as f64 / 2.0) / sr);
            i = back[i as usize];
        }
        bt.reverse();
        let per = 60.0 / bpm;
        while bt[0] > per * 0.9 {
            bt.insert(0, bt[0] - per);
        }
        while bt[bt.len() - 1] < dur - per {
            bt.push(bt[bt.len() - 1] + per);
        }
        if bt[0] < 0.0 {
            bt.remove(0);
        }
        while bt.len() < 3 {
            bt.push(bt[bt.len() - 1] + per);
        }
        let nb = bt.len() - 1;
        let bpm = (60.0 * nb as f64 / (bt[nb] - bt[0]) * 10.0).round() / 10.0;
        let avg = |a: &[f64], i: usize| {
            let f0 = ((bt[i] * fps) as usize).min(nf);
            let f1 = ((bt[i + 1] * fps).ceil() as usize).min(nf);
            a[f0.min(f1)..f1].iter().sum::<f64>() / (f1.saturating_sub(f0)).max(1) as f64
        };
        let unit = |r: Vec<f64>, lo: f64, hi: f64| {
            let (a, z) = (pct(&r, lo), pct(&r, hi));
            let w = if z - a == 0.0 { 1.0 } else { z - a };
            r.iter().map(|v| ((v - a) / w).clamp(0.0, 1.0)).collect::<Vec<_>>()
        };
        let bands: Vec<Vec<f64>> = self.bands.iter().map(|b| unit((0..nb).map(|i| avg(b, i)).collect(), 0.08, 0.95)).collect();
        let eo = unit((0..nb).map(|i| avg(&self.onset, i)).collect(), 0.05, 0.95);
        let raw: Vec<f64> = (0..nb).map(|i| 0.5 * eo[i] + 0.2 * bands[0][i] + 0.2 * bands[1][i] + 0.1 * bands[2][i]).collect();
        let smooth: Vec<f64> = (0..nb as i64)
            .map(|i| {
                let (mut s, mut w) = (0.0, 0.0);
                for k in -2i64..=2 {
                    if let Some(v) = raw.get((i + k) as usize) {
                        let g = 3.0 - k.abs() as f64;
                        s += v * g;
                        w += g;
                    }
                }
                s / w
            })
            .collect();
        let energy = unit(smooth, 0.03, 0.97);
        // downbeat: the beat of the bar with the strongest low onsets
        let mut ph = [0.0f64; 4];
        for (i, b) in bt.iter().take(nb).enumerate() {
            let f = (b * fps).round() as i64;
            ph[i % 4] += (-3i64..=3).map(|k| self.low_onset.get((f + k - 2) as usize).copied().unwrap_or(0.0)).fold(0.0, f64::max);
        }
        let down = (0..4).rev().max_by(|a, b| ph[*a].total_cmp(&ph[*b])).unwrap();
        let (key, minor) = self.key();
        let q = |a: &[f64]| a.iter().map(|v| (v * 99.0).round()).collect::<Vec<_>>();
        BeatMap {
            dur: (dur * 100.0).round() / 100.0,
            bpm,
            down,
            key,
            minor,
            beats: bt.iter().map(|v| (v * 1000.0).round()).collect(),
            e: q(&energy),
            l: q(&bands[0]),
            m: q(&bands[1]),
            h: q(&bands[2]),
        }
    }

    fn key(&self) -> (i32, i32) {
        const W: usize = 8192;
        const MAJOR: [f64; 12] = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88];
        const MINOR: [f64; 12] = [6.33, 2.68, 3.52, 5.38, 2.6, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];
        let sr = RATE as f64;
        let (mut re, mut im, mut ch) = (vec![0.0; W], vec![0.0; W], [0.0f64; 12]);
        let mut p = 0;
        while p + W < self.x.len() {
            for i in 0..W {
                re[i] = self.x[p + i] as f64 * (0.5 - 0.5 * (2.0 * PI * i as f64 / W as f64).cos());
                im[i] = 0.0;
            }
            fft(&mut re, &mut im);
            for k in (110.0 * W as f64 / sr).ceil() as usize..(1800.0 * W as f64 / sr).ceil() as usize {
                let pc = ((12.0 * (k as f64 * sr / W as f64 / 440.0).log2()).round() as i32 + 9).rem_euclid(12);
                ch[pc as usize] += re[k].hypot(im[k]).sqrt();
            }
            p += W.max(self.x.len() / 240);
        }
        let cor = |t: &[f64; 12], r: usize| {
            let (ma, mb) = (ch.iter().sum::<f64>() / 12.0, t.iter().sum::<f64>() / 12.0);
            let s: f64 = (0..12).map(|i| (ch[(i + r) % 12] - ma) * (t[i] - mb)).sum();
            s / t.iter().map(|b| (b - mb).powi(2)).sum::<f64>().sqrt()
        };
        let (mut best, mut out) = (f64::MIN, (0, 0));
        for r in 0..12 {
            for (minor, t) in [(0, &MAJOR), (1, &MINOR)] {
                let v = cor(t, r);
                if v > best {
                    best = v;
                    out = (r as i32, minor);
                }
            }
        }
        out
    }
}
