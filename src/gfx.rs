//! WebGL2 renderer. Everything on stage is one stream of instances (strokes, glows, triangles, glyphs) drawn in order
//! with one shader, then a bloom pass turns bright lines into light.
use js_sys::Uint32Array;
use std::collections::HashMap;
use std::f32::consts::TAU;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, WebGl2RenderingContext as GL, *};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Col { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }
pub const fn rgb(h: u32) -> Col { Col { r: (h >> 16 & 255) as f32 / 255.0, g: (h >> 8 & 255) as f32 / 255.0, b: (h & 255) as f32 / 255.0, a: 1.0 } }
impl Col {
    pub const WHITE: Col = rgb(0xffffff);
    pub fn a(self, a: f32) -> Col { Col { a: self.a * a, ..self } }
    fn pack(self, alpha: f32) -> u32 {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u32;
        q(self.r) | q(self.g) << 8 | q(self.b) << 16 | q(self.a * alpha) << 24
    }
}

/// A 2D affine transform
#[derive(Clone, Copy)]
pub struct Mat { a: f32, b: f32, c: f32, d: f32, x: f32, y: f32 }
impl Mat {
    pub const ID: Mat = Mat { a: 1.0, b: 0.0, c: 0.0, d: 1.0, x: 0.0, y: 0.0 };
    #[inline] fn ap(&self, x: f32, y: f32) -> (f32, f32) { (self.a * x + self.c * y + self.x, self.b * x + self.d * y + self.y) }
}

#[derive(Default, Clone)]
pub struct Path { pub subs: Vec<Vec<(f32, f32)>> }
impl Path {
    pub fn new() -> Self { Self::default() }
    pub fn from(p: &[(f32, f32)]) -> Self { Self { subs: vec![p.to_vec()] } }
    pub fn mv(&mut self, x: f32, y: f32) -> &mut Self { self.subs.push(vec![(x, y)]); self }
    pub fn ln(&mut self, x: f32, y: f32) -> &mut Self { if self.subs.is_empty() { return self.mv(x, y) } self.subs.last_mut().unwrap().push((x, y)); self }
    fn cur(&self) -> (f32, f32) { *self.subs.last().unwrap().last().unwrap() }
    pub fn quad(&mut self, cx: f32, cy: f32, x: f32, y: f32) -> &mut Self {
        let (a, b) = self.cur();
        for i in 1..=10 { let t = i as f32 / 10.0; let u = 1.0 - t; self.ln(u * u * a + 2.0 * u * t * cx + t * t * x, u * u * b + 2.0 * u * t * cy + t * t * y); }
        self
    }
    #[allow(clippy::too_many_arguments)]
    pub fn cubic(&mut self, p: f32, q: f32, r: f32, s: f32, x: f32, y: f32) -> &mut Self {
        let (a, b) = self.cur();
        for i in 1..=14 {
            let t = i as f32 / 14.0; let u = 1.0 - t;
            let (k0, k1, k2, k3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            self.ln(k0 * a + k1 * p + k2 * r + k3 * x, k0 * b + k1 * q + k2 * s + k3 * y);
        }
        self
    }
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> &mut Self {
        let n = (((a1 - a0).abs() / TAU * 64.0).ceil() as usize).max(3);
        for i in 0..=n { let a = a0 + (a1 - a0) * i as f32 / n as f32; let (s, c) = a.sin_cos(); if i == 0 { self.mv(cx + c * r, cy + s * r) } else { self.ln(cx + c * r, cy + s * r) }; }
        self
    }
    pub fn circ(&mut self, x: f32, y: f32, r: f32) -> &mut Self { self.arc(x, y, r, 0.0, TAU) }
    pub fn poly(&mut self, n: usize, r: f32, rot: f32, x: f32, y: f32) -> &mut Self {
        for i in 0..=n { let (s, c) = (rot + i as f32 / n as f32 * TAU).sin_cos(); if i == 0 { self.mv(x + c * r, y + s * r) } else { self.ln(x + c * r, y + s * r) }; }
        self
    }
    pub fn close(&mut self) -> &mut Self { if let Some(s) = self.subs.last_mut() { let f = s[0]; s.push(f) } self }
}

const WORDS: usize = 12;
const CAPSULE: u32 = 0;
const GLOW: u32 = 1;
const TRI: u32 = 2;
const GLYPH: u32 = 3;

#[derive(Clone, Copy)]
struct Glyph { u0: f32, v0: f32, u1: f32, v1: f32, /// advance and cell size, in ems
    adv: f32, w: f32, h: f32 }
const EM: f32 = 56.0;

struct Target { fb: WebGlFramebuffer, tex: WebGlTexture, w: i32, h: i32 }
struct Prog { p: WebGlProgram, u: HashMap<&'static str, WebGlUniformLocation> }
pub struct Gfx {
    gl: GL, pub canvas: HtmlCanvasElement, scene: Prog, down: Prog, up: Prog, comp: Prog, vao: WebGlVertexArrayObject, empty: WebGlVertexArrayObject, buf: WebGlBuffer,
    atlas: WebGlTexture, glyphs: HashMap<(char, bool), Glyph>, main: Option<Target>, mips: Vec<Target>,
    data: Vec<u32>, clips: Vec<(usize, [f32; 4])>, m: Mat, stack: Vec<(Mat, f32)>, pub alpha: f32, pub w: f32, pub h: f32, /// clouds for the next frame: deep and bright colours, the time, and how loud the music is
    pub sky: Option<(Col, Col, f32, f32)>, clouds: Prog, noise: WebGlTexture, /// while set, every line takes its colour from where it falls between three: centre, radius, colours
    dye: Option<(f32, f32, f32, [Col; 3])>,
}

const VS: &str = r#"#version 300 es
layout(location=0) in vec4 a; layout(location=1) in vec4 b; layout(location=2) in uvec4 c;
uniform vec2 size; out vec2 pos; out vec2 uv; out vec4 col; flat out vec4 seg; flat out vec3 k;
void main(){
  int v=gl_VertexID; vec2 q=vec2(float(v&1)*2.-1.,float(v>>1)*2.-1.);
  uint p=c.x; col=vec4(float(p&255u),float(p>>8&255u),float(p>>16&255u),float(p>>24))/255.;
  float kind=float(c.w);k=vec3(kind,b.z,b.w); seg=a; uv=vec2(float(c.y),0.);
  if(kind<.5){vec2 d=a.zw-a.xy;float l=length(d);d=l>1e-4?d/l:vec2(1.,0.);vec2 n=vec2(-d.y,d.x);float e=max(b.z,.5)+1.;pos=(q.x<0.?a.xy:a.zw)+d*e*q.x+n*e*q.y;}
  else if(kind<1.5){pos=a.xy+q*b.z;}
  else if(kind<2.5){pos=v==0?a.xy:v==1?a.zw:b.xy;if(v==3)pos=b.xy;}
  else{pos=a.xy+a.zw*q.x+b.xy*q.y;vec2 u0=unpackUnorm2x16(c.y),u1=unpackUnorm2x16(c.z);uv=mix(u0,u1,q*.5+.5);}
  gl_Position=vec4(pos/size*vec2(2.,-2.)+vec2(-1.,1.),0.,1.);
}"#;
const FS: &str = r#"#version 300 es
precision highp float; in vec2 pos; in vec2 uv; in vec4 col; flat in vec4 seg; flat in vec3 k; uniform sampler2D atlas; uniform vec4 clip; out vec4 o;
void main(){
  if(clip.w>0.&&abs(dot(pos,clip.xy)-clip.z)>clip.w)discard;
  if(k.x<.5){vec2 p=pos-seg.xy,d=seg.zw-seg.xy;float h=clamp(dot(p,d)/max(dot(d,d),1e-6),0.,1.),r=length(p-d*h),w=max(k.y,.5);
    float a=clamp(w+.5-r,0.,1.)*min(1.,k.y*2.)*col.a;
    // see-through strokes end square, so neighbours meet without doubling up
    if(uv.x>.5){float l=length(d),q=dot(p,d)/max(l,1e-4);a*=clamp(q+.5,0.,1.)*clamp(l-q+.5,0.,1.);}float core=k.z*(1.-smoothstep(w*.28,w*.62,r));o=vec4(mix(col.rgb,vec3(1.),core)*a,a);}
  else if(k.x<1.5){float r=1.-min(1.,length(pos-seg.xy)/k.y);float a=r*r*(.35+.65*r*r)*col.a;o=vec4(col.rgb*a,a*k.z);}
  else if(k.x<2.5)o=vec4(col.rgb*col.a,col.a);
  else{float a=texture(atlas,uv).a*col.a;o=vec4(col.rgb*a,a);}
}"#;
const VQ: &str = r#"#version 300 es
out vec2 uv;void main(){vec2 p=vec2(float(gl_VertexID&1)*4.-1.,float(gl_VertexID>>1)*4.-1.);uv=p*.5+.5;gl_Position=vec4(p,0.,1.);}"#;
/// Clouds behind everything: one baked sheet of noise read three times, each reading bent by the last, so it folds as it
/// drifts. The last line breaks up the bands that such dark colours would show.
const FSKY: &str = r#"#version 300 es
precision highp float;in vec2 uv;uniform sampler2D t;uniform vec2 size;uniform vec4 c;uniform vec4 d;out vec4 o;
void main(){
  float s=c.a;vec2 p=(uv-.5)*size/max(size.x,size.y);
  vec2 q=texture(t,p*.34+vec2(s*.0031,-s*.0017)).rg-.5;
  vec4 n=texture(t,p*.55+q*.34+vec2(-s*.0023,s*.0029));
  float f=texture(t,p*1.25+q*.5+(n.rg-.5)*.16+vec2(s*.0041,0.)).b;
  float cloud=smoothstep(.36,.82,n.r),vein=smoothstep(.62,.98,f)*cloud;
  vec3 k=c.rgb*cloud*(.45+.55*d.a)+mix(c.rgb,d.rgb,.55)*vein*(.16+.3*d.a);
  k*=1.-.45*dot(p,p);
  float g=fract(sin(dot(gl_FragCoord.xy,vec2(12.9898,78.233)))*43758.5453)-.5;
  o=vec4(max(k+g/170.,0.),0.);}"#;
const FDOWN: &str = r#"#version 300 es
precision mediump float;in vec2 uv;uniform sampler2D t;uniform vec2 px;uniform float first;out vec4 o;
vec3 s(vec2 d){vec3 c=texture(t,uv+d*px).rgb;if(first>.5){float m=max(c.r,max(c.g,c.b));c*=smoothstep(.2,.9,m);}return c;}
void main(){o=vec4((s(vec2(0.))*4.+s(vec2(1.))+s(vec2(-1.))+s(vec2(1.,-1.))+s(vec2(-1.,1.)))/8.,1.);}"#;
const FUP: &str = r#"#version 300 es
precision mediump float;in vec2 uv;uniform sampler2D t;uniform vec2 px;uniform float gain;out vec4 o;
vec3 s(float x,float y){return texture(t,uv+vec2(x,y)*px).rgb;}
void main(){o=vec4((s(-2.,0.)+s(2.,0.)+s(0.,-2.)+s(0.,2.)+2.*(s(-1.,1.)+s(1.,1.)+s(1.,-1.)+s(-1.,-1.)))/12.*gain,1.);}"#;
const FCOMP: &str = r#"#version 300 es
precision mediump float;in vec2 uv;uniform sampler2D t;uniform sampler2D bloom;uniform float gain;uniform float shock;out vec4 o;
void main(){vec2 d=(uv-.5)*shock*.02;vec3 c=texture(t,uv).rgb;if(shock>.001){c.r=texture(t,uv+d).r;c.b=texture(t,uv-d).b;}
 vec3 b=texture(bloom,uv).rgb*gain;c=c+b-c*b*.5;o=vec4(c,1.);}"#;

const SHEET: i32 = 256;
/// The sheet of noise the clouds are read from: soft cloud, a second one to bend by, and ridges for the veins
fn sheet() -> Vec<u8> {
    use fastnoise_lite::*;
    let of = |seed: i32, freq: f32, kind: FractalType, octaves: i32| { let mut n = FastNoiseLite::with_seed(seed); n.set_noise_type(Some(NoiseType::OpenSimplex2)); n.set_frequency(Some(freq)); n.set_fractal_type(Some(kind)); n.set_fractal_octaves(Some(octaves)); n };
    let (a, b, c) = (of(11, 0.011, FractalType::FBm, 4), of(47, 0.009, FractalType::FBm, 3), of(83, 0.014, FractalType::Ridged, 3));
    let mut warp = FastNoiseLite::with_seed(5);
    warp.set_domain_warp_type(Some(DomainWarpType::OpenSimplex2));
    warp.set_domain_warp_amp(Some(26.0));
    warp.set_frequency(Some(0.012));
    let byte = |v: f32| ((v * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
    (0..SHEET * SHEET).flat_map(|i| { let (x, y) = warp.domain_warp_2d((i % SHEET) as f32, (i / SHEET) as f32); [byte(a.get_noise_2d(x, y) * 1.3), byte(b.get_noise_2d(x, y) * 1.3), byte(c.get_noise_2d(x, y)), 255] }).collect()
}

impl Gfx {
    pub fn new(canvas: HtmlCanvasElement) -> Result<Self, JsValue> {
        let opt = js_sys::Object::new();
        for (k, v) in [("antialias", false), ("alpha", false), ("depth", false), ("stencil", false), ("preserveDrawingBuffer", false)] { js_sys::Reflect::set(&opt, &k.into(), &v.into())?; }
        js_sys::Reflect::set(&opt, &"powerPreference".into(), &"high-performance".into())?;
        let gl: GL = canvas.get_context_with_context_options("webgl2", &opt)?.ok_or("WebGL2 is not available")?.dyn_into()?;
        let prog = |vs: &str, fs: &str, names: &[&'static str]| -> Result<Prog, JsValue> {
            let p = gl.create_program().ok_or("program")?;
            for (t, s) in [(GL::VERTEX_SHADER, vs), (GL::FRAGMENT_SHADER, fs)] {
                let sh = gl.create_shader(t).ok_or("shader")?;
                gl.shader_source(&sh, s);
                gl.compile_shader(&sh);
                if !gl.get_shader_parameter(&sh, GL::COMPILE_STATUS).as_bool().unwrap_or(false) { return Err(gl.get_shader_info_log(&sh).unwrap_or_default().into()) }
                gl.attach_shader(&p, &sh);
            }
            gl.link_program(&p);
            if !gl.get_program_parameter(&p, GL::LINK_STATUS).as_bool().unwrap_or(false) { return Err(gl.get_program_info_log(&p).unwrap_or_default().into()) }
            let u = names.iter().filter_map(|n| gl.get_uniform_location(&p, n).map(|l| (*n, l))).collect();
            Ok(Prog { p, u })
        };
        let scene = prog(VS, FS, &["size", "atlas", "clip"])?;
        let down = prog(VQ, FDOWN, &["t", "px", "first"])?;
        let up = prog(VQ, FUP, &["t", "px", "gain"])?;
        let comp = prog(VQ, FCOMP, &["t", "bloom", "gain", "shock"])?;
        let clouds = prog(VQ, FSKY, &["t", "size", "c", "d"])?;
        let noise = gl.create_texture().ok_or("texture")?;
        gl.bind_texture(GL::TEXTURE_2D, Some(&noise));
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(GL::TEXTURE_2D, 0, GL::RGBA8 as i32, SHEET, SHEET, 0, GL::RGBA, GL::UNSIGNED_BYTE, Some(&sheet()))?;
        for (k, v) in [(GL::TEXTURE_MIN_FILTER, GL::LINEAR), (GL::TEXTURE_MAG_FILTER, GL::LINEAR), (GL::TEXTURE_WRAP_S, GL::MIRRORED_REPEAT), (GL::TEXTURE_WRAP_T, GL::MIRRORED_REPEAT)] { gl.tex_parameteri(GL::TEXTURE_2D, k, v as i32) }
        let vao = gl.create_vertex_array().ok_or("vao")?;
        let empty = gl.create_vertex_array().ok_or("vao")?;
        let buf = gl.create_buffer().ok_or("buffer")?;
        gl.bind_vertex_array(Some(&vao));
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&buf));
        for i in 0..3 {
            gl.enable_vertex_attrib_array(i);
            if i < 2 { gl.vertex_attrib_pointer_with_i32(i, 4, GL::FLOAT, false, WORDS as i32 * 4, i as i32 * 16) } else { gl.vertex_attrib_i_pointer_with_i32(i, 4, GL::UNSIGNED_INT, WORDS as i32 * 4, i as i32 * 16) }
            gl.vertex_attrib_divisor(i, 1);
        }
        let atlas = gl.create_texture().ok_or("texture")?;
        Ok(Self { gl, canvas, scene, down, up, comp, vao, empty, buf, atlas, glyphs: HashMap::new(), main: None, mips: vec![], data: Vec::with_capacity(WORDS * 16000), clips: vec![], m: Mat::ID, stack: vec![], alpha: 1.0, w: 0.0, h: 0.0, sky: None, clouds, noise, dye: None })
    }
    pub fn lost(&self) -> bool { self.gl.is_context_lost() }

    fn target(&self, w: i32, h: i32) -> Target {
        let gl = &self.gl;
        let (fb, tex) = (gl.create_framebuffer().unwrap(), gl.create_texture().unwrap());
        gl.bind_texture(GL::TEXTURE_2D, Some(&tex));
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(GL::TEXTURE_2D, 0, GL::RGBA8 as i32, w, h, 0, GL::RGBA, GL::UNSIGNED_BYTE, None).unwrap();
        for (k, v) in [(GL::TEXTURE_MIN_FILTER, GL::LINEAR), (GL::TEXTURE_MAG_FILTER, GL::LINEAR), (GL::TEXTURE_WRAP_S, GL::CLAMP_TO_EDGE), (GL::TEXTURE_WRAP_T, GL::CLAMP_TO_EDGE)] { gl.tex_parameteri(GL::TEXTURE_2D, k, v as i32) }
        gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&fb));
        gl.framebuffer_texture_2d(GL::FRAMEBUFFER, GL::COLOR_ATTACHMENT0, GL::TEXTURE_2D, Some(&tex), 0);
        Target { fb, tex, w, h }
    }
    /// Size the canvas in CSS pixels at a given density
    pub fn resize(&mut self, w: f32, h: f32, density: f32) {
        self.w = w;
        self.h = h;
        let (pw, ph) = (((w * density) as i32).max(1), ((h * density) as i32).max(1));
        if self.main.as_ref().is_some_and(|m| m.w == pw && m.h == ph) { return }
        self.canvas.set_width(pw as u32);
        self.canvas.set_height(ph as u32);
        for t in self.main.take().into_iter().chain(self.mips.drain(..)) { self.gl.delete_framebuffer(Some(&t.fb)); self.gl.delete_texture(Some(&t.tex)) }
        self.main = Some(self.target(pw, ph));
        let (mut a, mut b) = (pw, ph);
        for _ in 0..5 { a = (a / 2).max(1); b = (b / 2).max(1); let t = self.target(a, b); self.mips.push(t) }
    }

    /// Draw every glyph once on a 2D canvas, plain and fattened for outlines
    pub fn build_atlas(&mut self, doc: &Document) {
        let side = 1024u32;
        let c: HtmlCanvasElement = doc.create_element("canvas").unwrap().unchecked_into();
        c.set_width(side);
        c.set_height(side);
        let x: CanvasRenderingContext2d = c.get_context("2d").unwrap().unwrap().unchecked_into();
        x.set_fill_style_str("#fff");
        x.set_stroke_style_str("#fff");
        x.set_text_baseline("middle");
        x.set_line_join("round");
        x.set_line_width(EM as f64 * 0.26);
        self.glyphs.clear();
        let latin: Vec<char> = (33u8..127).map(|b| b as char).chain("\u{b7}\u{2019}\u{d7}".chars()).collect();
        let hebrew: Vec<char> = ('\u{5d0}'..='\u{5ea}').collect();
        let (pad, cell) = (EM as f64 * 0.2, EM as f64 * 1.45);
        let (mut px, mut py) = (2.0f64, 2.0f64);
        for (outline, ch) in [false, true].into_iter().flat_map(|o| latin.iter().chain(if o { [].iter() } else { hebrew.iter() }).map(move |c| (o, *c))) {
            x.set_font(&if ch >= '\u{5d0}' && ch <= '\u{5ea}' { format!("700 {EM}px 'Noto Sans Hebrew','Arial Hebrew',Arial,sans-serif") } else { format!("400 {EM}px 'Dela Gothic One','Arial Black',sans-serif") });
            let s = ch.to_string();
            let adv = x.measure_text(&s).unwrap().width();
            let w = adv + pad * 2.0;
            if px + w + 2.0 > side as f64 { px = 2.0; py += cell + 2.0 }
            let _ = if outline { x.stroke_text(&s, px + pad, py + cell / 2.0) } else { Ok(()) };
            let _ = x.fill_text(&s, px + pad, py + cell / 2.0);
            let k = side as f64;
            self.glyphs.insert((ch, outline), Glyph { u0: (px / k) as f32, v0: (py / k) as f32, u1: ((px + w) / k) as f32, v1: ((py + cell) / k) as f32, adv: adv as f32 / EM, w: w as f32 / EM, h: cell as f32 / EM });
            px += w + 2.0;
        }
        let gl = &self.gl;
        gl.bind_texture(GL::TEXTURE_2D, Some(&self.atlas));
        let _ = gl.tex_image_2d_with_u32_and_u32_and_html_canvas_element(GL::TEXTURE_2D, 0, GL::RGBA as i32, GL::RGBA, GL::UNSIGNED_BYTE, &c);
        gl.generate_mipmap(GL::TEXTURE_2D);
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MIN_FILTER, GL::LINEAR_MIPMAP_LINEAR as i32);
        gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MAG_FILTER, GL::LINEAR as i32);
    }

    // ---- transforms ----
    pub fn push(&mut self) { self.stack.push((self.m, self.alpha)) }
    pub fn pop(&mut self) { if let Some((m, a)) = self.stack.pop() { self.m = m; self.alpha = a } }
    pub fn translate(&mut self, x: f32, y: f32) { (self.m.x, self.m.y) = self.m.ap(x, y) }
    pub fn scale(&mut self, x: f32, y: f32) { self.m.a *= x; self.m.b *= x; self.m.c *= y; self.m.d *= y }
    pub fn rotate(&mut self, r: f32) { let (s, c) = r.sin_cos(); let m = self.m; self.m = Mat { a: m.a * c + m.c * s, b: m.b * c + m.d * s, c: m.c * c - m.a * s, d: m.d * c - m.b * s, ..m } }
    #[inline] fn k(&self) -> f32 { (self.m.a * self.m.d - self.m.b * self.m.c).abs().sqrt() }
    /// Eight floats, then four integers: colour, two texture corners, kind
    #[inline] fn inst(&mut self, f: [f32; 8], i: [u32; 4]) { let mut d = [0u32; WORDS]; for k in 0..8 { d[k] = f[k].to_bits() } d[8..].copy_from_slice(&i); self.data.extend_from_slice(&d) }

    /// Keep only what lies within `half` of the current x axis, until called again with None
    pub fn clip_band(&mut self, half: Option<f32>) {
        let (m, d) = (self.m, self.density());
        let l = m.c.hypot(m.d).max(1e-6);
        let (nx, ny) = (m.c / l, m.d / l);
        self.clips.push((self.count(), half.map_or([0.0; 4], |h| [nx, ny, (m.x * nx + m.y * ny) * d, (h * self.k() * d).max(0.01)])));
    }
    pub fn can_write(&self, s: &str) -> bool { s.chars().all(|c| c == ' ' || self.glyphs.contains_key(&(c, false))) }

    // ---- primitives ----
    /// `core` whitens the middle of the stroke, the way a tube burns brightest inside
    #[inline]
    pub fn seg(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, lw: f32, c: Col, core: f32) {
        let (a, b) = self.m.ap(x0, y0);
        let (p, q) = self.m.ap(x1, y1);
        let hw = lw * 0.5 * self.k();
        // most of a zooming backdrop is off screen
        if a.max(p) < -hw || b.max(q) < -hw || a.min(p) > self.w + hw || b.min(q) > self.h + hw { return }
        let c = match self.dye {
            Some((x, y, r, k)) if (a, b) != (p, q) => {
                let u = (((a + p) / 2.0 - x + (b + q) / 2.0 - y) / (r * 2.4) + 0.5).clamp(0.0, 1.0) * 2.0;
                let (from, to, u) = if u < 1.0 { (k[0], k[1], u) } else { (k[1], k[2], u - 1.0) };
                Col { r: from.r + (to.r - from.r) * u, g: from.g + (to.g - from.g) * u, b: from.b + (to.b - from.b) * u, a: c.a }
            }
            _ => c,
        };
        let d = self.density();
        self.inst([a * d, b * d, p * d, q * d, 0.0, 0.0, hw * d, core], [c.pack(self.alpha), (c.a * self.alpha < 0.97 && (a, b) != (p, q)) as u32, 0, CAPSULE]);
    }
    #[inline] fn density(&self) -> f32 { self.main.as_ref().map_or(1.0, |m| m.w as f32 / self.w) }
    /// Dye every line drawn from here on, across a circle of this size round where we are. None stops it.
    pub fn dye(&mut self, r: f32, c: Option<[Col; 3]>) { let (x, y) = self.m.ap(0.0, 0.0); self.dye = c.map(|c| (x, y, r * self.k(), c)) }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: Col) { self.seg(x, y, x, y, r * 2.0, c, 0.0) }
    pub fn glow(&mut self, x: f32, y: f32, r: f32, c: Col, a: f32) { self.haze(x, y, r, c, a, 0.0) }
    /// `cover` 0 adds light; 1 paints over
    pub fn haze(&mut self, x: f32, y: f32, r: f32, c: Col, a: f32, cover: f32) {
        let (a0, b0) = self.m.ap(x, y);
        let d = self.density();
        let r = r * self.k() * d;
        self.inst([a0 * d, b0 * d, 0.0, 0.0, 0.0, 0.0, r, cover], [c.pack(self.alpha * a.min(1.0)), 0, 0, GLOW]);
    }
    pub fn tri(&mut self, p: [(f32, f32); 3], c: Col) {
        let d = self.density();
        let q = p.map(|(x, y)| { let (a, b) = self.m.ap(x, y); (a * d, b * d) });
        self.inst([q[0].0, q[0].1, q[1].0, q[1].1, q[2].0, q[2].1, 0.0, 0.0], [c.pack(self.alpha), 0, 0, TRI]);
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Col) { self.tri([(x, y), (x + w, y), (x, y + h)], c); self.tri([(x + w, y), (x + w, y + h), (x, y + h)], c) }
    pub fn stroke(&mut self, p: &Path, lw: f32, c: Col, core: f32) { for s in &p.subs { for w in s.windows(2) { self.seg(w[0].0, w[0].1, w[1].0, w[1].1, lw, c, core) } } }
    /// Fill each subpath as a fan around its middle: right for anything star-shaped
    pub fn fill(&mut self, p: &Path, c: Col) {
        for s in &p.subs {
            let n = s.len() as f32;
            let m = s.iter().fold((0.0, 0.0), |a, b| (a.0 + b.0 / n, a.1 + b.1 / n));
            for w in s.windows(2) { self.tri([m, w[0], w[1]], c) }
            if s[0] != s[s.len() - 1] { self.tri([m, s[s.len() - 1], s[0]], c) }
        }
    }
    fn quad(&mut self, g: Glyph, x: f32, y: f32, ux: (f32, f32), uy: (f32, f32), c: Col) {
        let pk = |u: f32, v: f32| (u * 65535.0) as u32 | ((v * 65535.0) as u32) << 16;
        let d = self.density();
        let o = self.m.ap(x, y);
        let m = self.m;
        let v = |p: (f32, f32)| ((m.a * p.0 + m.c * p.1) * d, (m.b * p.0 + m.d * p.1) * d);
        let (a, b) = (v(ux), v(uy));
        self.inst([o.0 * d, o.1 * d, a.0, a.1, b.0, b.1, 0.0, 0.0], [c.pack(self.alpha), pk(g.u0, g.v0), pk(g.u1, g.v1), GLYPH]);
    }
    /// One character placed by its own axes, for letters engraved on a turning ring
    pub fn glyph(&mut self, ch: char, x: f32, y: f32, ux: (f32, f32), uy: (f32, f32), c: Col) {
        if let Some(&g) = self.glyphs.get(&(ch, false)) { let (w, h) = (g.w * 0.5, g.h * 0.5); self.quad(g, x, y, (ux.0 * w, ux.1 * w), (uy.0 * h, uy.1 * h), c) }
    }
    pub fn text_width(&self, s: &str, z: f32) -> f32 { s.chars().map(|c| self.glyphs.get(&(c, false)).map_or(0.32, |g| g.adv)).sum::<f32>() * z }
    /// Centred text; `outline` draws a dark rim first
    pub fn text(&mut self, s: &str, x: f32, y: f32, z: f32, c: Col, outline: Option<Col>) {
        let w = self.text_width(s, z);
        for (o, col) in [(true, outline), (false, Some(c))] {
            let Some(col) = col else { continue };
            let mut px = x - w / 2.0;
            for ch in s.chars() {
                let Some(&g) = self.glyphs.get(&(ch, o)) else { px += 0.32 * z; continue };
                self.quad(g, px + g.adv * z / 2.0, y, (g.w * z / 2.0, 0.0), (0.0, g.h * z / 2.0), col);
                px += g.adv * z;
            }
        }
    }
    pub fn count(&self) -> usize { self.data.len() / WORDS }

    /// Send the frame to the screen
    pub fn flush(&mut self, clear: Col, bloom: f32, shock: f32) {
        let gl = &self.gl;
        let Some(main) = &self.main else { return };
        let draw = |t: Option<&Target>| { gl.bind_framebuffer(GL::FRAMEBUFFER, t.map(|t| &t.fb)); let (w, h) = t.map_or((main.w, main.h), |t| (t.w, t.h)); gl.viewport(0, 0, w, h) };
        draw(Some(main));
        gl.clear_color(clear.r, clear.g, clear.b, 1.0);
        gl.clear(GL::COLOR_BUFFER_BIT);
        gl.enable(GL::BLEND);
        gl.blend_func(GL::ONE, GL::ONE_MINUS_SRC_ALPHA);
        gl.active_texture(GL::TEXTURE0);
        if let Some((c, d, t, e)) = self.sky.take() {
            gl.use_program(Some(&self.clouds.p));
            gl.bind_vertex_array(Some(&self.empty));
            gl.bind_texture(GL::TEXTURE_2D, Some(&self.noise));
            gl.uniform2f(self.clouds.u.get("size"), main.w as f32, main.h as f32);
            gl.uniform4f(self.clouds.u.get("c"), c.r, c.g, c.b, t);
            gl.uniform4f(self.clouds.u.get("d"), d.r, d.g, d.b, e);
            gl.draw_arrays(GL::TRIANGLES, 0, 3);
        }
        gl.use_program(Some(&self.scene.p));
        gl.bind_texture(GL::TEXTURE_2D, Some(&self.atlas));
        gl.uniform2f(self.scene.u.get("size"), main.w as f32, main.h as f32);
        gl.bind_vertex_array(Some(&self.vao));
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&self.buf));
        // Safety: the view is handed straight to the GPU before anything can grow the heap
        unsafe { let v = Uint32Array::view(&self.data); gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &v, GL::STREAM_DRAW) }
        let total = self.data.len() / WORDS;
        let mut cuts = vec![(0, [0.0f32; 4])];
        cuts.extend(self.clips.iter().copied());
        for (i, (from, clip)) in cuts.iter().enumerate() {
            let to = cuts.get(i + 1).map_or(total, |c| c.0);
            if to <= *from { continue }
            let base = (from * WORDS * 4) as i32;
            for k in 0..3 { if k < 2 { gl.vertex_attrib_pointer_with_i32(k, 4, GL::FLOAT, false, WORDS as i32 * 4, base + k as i32 * 16) } else { gl.vertex_attrib_i_pointer_with_i32(k, 4, GL::UNSIGNED_INT, WORDS as i32 * 4, base + 32) } }
            gl.uniform4f(self.scene.u.get("clip"), clip[0], clip[1], clip[2], clip[3]);
            gl.draw_arrays_instanced(GL::TRIANGLE_STRIP, 0, 4, (to - from) as i32);
        }
        self.clips.clear();
        self.data.clear();
        gl.bind_vertex_array(Some(&self.empty));
        gl.disable(GL::BLEND);
        gl.use_program(Some(&self.down.p));
        let mut src = main;
        for (i, t) in self.mips.iter().enumerate() {
            draw(Some(t));
            gl.bind_texture(GL::TEXTURE_2D, Some(&src.tex));
            gl.uniform2f(self.down.u.get("px"), 1.0 / src.w as f32, 1.0 / src.h as f32);
            gl.uniform1f(self.down.u.get("first"), if i == 0 { 1.0 } else { 0.0 });
            gl.draw_arrays(GL::TRIANGLES, 0, 3);
            src = t;
        }
        gl.enable(GL::BLEND);
        gl.blend_func(GL::ONE, GL::ONE);
        gl.use_program(Some(&self.up.p));
        for i in (1..self.mips.len()).rev() {
            let s = &self.mips[i];
            draw(Some(&self.mips[i - 1]));
            gl.bind_texture(GL::TEXTURE_2D, Some(&s.tex));
            gl.uniform2f(self.up.u.get("px"), 0.5 / s.w as f32, 0.5 / s.h as f32);
            gl.uniform1f(self.up.u.get("gain"), 0.62);
            gl.draw_arrays(GL::TRIANGLES, 0, 3);
        }
        gl.disable(GL::BLEND);
        draw(None);
        gl.use_program(Some(&self.comp.p));
        gl.bind_texture(GL::TEXTURE_2D, Some(&main.tex));
        gl.active_texture(GL::TEXTURE1);
        gl.bind_texture(GL::TEXTURE_2D, Some(&self.mips[0].tex));
        gl.uniform1i(self.comp.u.get("t"), 0);
        gl.uniform1i(self.comp.u.get("bloom"), 1);
        gl.uniform1f(self.comp.u.get("gain"), bloom);
        gl.uniform1f(self.comp.u.get("shock"), shock);
        gl.draw_arrays(GL::TRIANGLES, 0, 3);
        gl.active_texture(GL::TEXTURE0);
        self.m = Mat::ID;
        self.alpha = 1.0;
        self.stack.clear();
    }
}
