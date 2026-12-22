//! Bakes tileable PBR textures (colour, normal, roughness/metal) and printed labels.
use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use glam::{Vec2, Vec3};
use rayon::prelude::*;
use std::f32::consts::TAU;

pub struct TexSet { pub base: Vec<u8>, pub normal: Vec<u8>, pub orm: Vec<u8>, pub n: (u32, u32) }

fn hash(x: i32, y: i32, s: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77) ^ (s as u32).wrapping_mul(0xC2B2AE3D);
    h ^= h >> 15; h = h.wrapping_mul(0x2C1B3C6D); h ^= h >> 12; h = h.wrapping_mul(0x297A2D39); h ^= h >> 15; h as f32 / u32::MAX as f32
}
/// Value noise repeating every (px, py) cells.
pub fn noise(x: f32, y: f32, px: i32, py: i32, s: i32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor()); let (fx, fy) = (x - xi, y - yi);
    let (u, w) = (fx * fx * fx * (fx * (fx * 6. - 15.) + 10.), fy * fy * fy * (fy * (fy * 6. - 15.) + 10.));
    let g = |a: i32, b: i32| hash((xi as i32 + a).rem_euclid(px), (yi as i32 + b).rem_euclid(py), s);
    let (a, b) = (g(0, 0) + (g(1, 0) - g(0, 0)) * u, g(0, 1) + (g(1, 1) - g(0, 1)) * u); a + (b - a) * w
}
pub fn fbm(u: f32, w: f32, fx: i32, fy: i32, oct: i32, s: i32) -> f32 {
    let (mut a, mut t, mut k) = (0.5, 0., 0.); let (mut px, mut py) = (fx, fy);
    for o in 0..oct { t += a * noise(u * px as f32, w * py as f32, px, py, s + o * 17); k += a; a *= 0.5; px *= 2; py *= 2; } t / k
}
/// Nearest and second-nearest feature distance on a tiling grid.
pub fn worley(u: f32, w: f32, f: i32, s: i32) -> (f32, f32, f32) {
    let (x, y) = (u * f as f32, w * f as f32); let (xi, yi) = (x.floor() as i32, y.floor() as i32); let (mut a, mut b, mut id) = (9f32, 9f32, 0.);
    for j in -1..=1 { for i in -1..=1 { let (cx, cy) = ((xi + i).rem_euclid(f), (yi + j).rem_euclid(f));
        let d = Vec2::new((xi + i) as f32 + hash(cx, cy, s) - x, (yi + j) as f32 + hash(cx, cy, s + 1) - y).length();
        if d < a { b = a; a = d; id = hash(cx, cy, s + 2); } else if d < b { b = d; } } } (a, b, id)
}
pub struct Px { pub c: Vec3, pub h: f32, pub r: f32, pub m: f32 }
fn srgb(x: f32) -> u8 { let x = x.clamp(0., 1.); ((if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1. / 2.4) - 0.055 }) * 255. + 0.5) as u8 }
/// Colours are linear; heights are metres; `size` is the tile size in metres.
pub fn bake<F: Fn(f32, f32) -> Px + Sync>(nx: u32, ny: u32, size: (f32, f32), f: F) -> TexSet {
    let px: Vec<Px> = (0..nx * ny).into_par_iter().map(|k| f(((k % nx) as f32 + 0.5) / nx as f32, 1. - ((k / nx) as f32 + 0.5) / ny as f32)).collect();
    let at = |x: i32, y: i32| px[(y.rem_euclid(ny as i32) as u32 * nx + x.rem_euclid(nx as i32) as u32) as usize].h;
    let nrm = (0..nx * ny).into_par_iter().flat_map_iter(|k| { let (x, y) = ((k % nx) as i32, (k / nx) as i32);
        let dx = (at(x + 1, y) - at(x - 1, y)) / (2. * size.0 / nx as f32); let dy = (at(x, y - 1) - at(x, y + 1)) / (2. * size.1 / ny as f32);
        let q = Vec3::new(-dx, -dy, 1.).normalize() * 0.5 + 0.5; [(q.x * 255.) as u8, (q.y * 255.) as u8, (q.z * 255.) as u8] }).collect();
    TexSet { base: px.iter().flat_map(|p| [srgb(p.c.x), srgb(p.c.y), srgb(p.c.z)]).collect(), normal: nrm,
        orm: px.iter().flat_map(|p| [255, (p.r.clamp(0.03, 1.) * 255.) as u8, (p.m.clamp(0., 1.) * 255.) as u8]).collect(), n: (nx, ny) }
}
fn c(r: f32, g: f32, b: f32) -> Vec3 { Vec3::new(r, g, b) }
fn sm(a: f32, b: f32, x: f32) -> f32 { crate::mesh::smooth(a, b, x) }

/// Straight-grained wood along U. `rows` staves across V, broken into boards of 1/`cols`.
pub fn wood(size: (f32, f32), rows: i32, cols: i32, light: Vec3, dark: Vec3, gap: f32, rough: f32, seed: i32) -> TexSet {
    bake(1024, 1024, size, |u, w| {
        let row = (w * rows as f32).floor(); let off = hash(row as i32, 3, seed); let bu = (u + off) * cols as f32; let col = (bu.floor() as i32).rem_euclid(cols);
        let id = hash(row as i32, col, seed + 5); let sh = (id * 7.).floor();
        let warp = fbm(u, w, 3, 6 * rows.max(2), 3, seed + 9) * 0.35;
        let y = w * rows as f32 * (9. + id * 6.) + warp * 9. + sh;
        let ring = (y.fract() - 0.5).abs() * 2.; let ring = ring.powf(1.6) * 0.55 + 0.25 * noise(u * 5., w * 160., 5, 160, seed + 1);
        let pore = sm(0.62, 0.86, noise(u * 34., w * 420., 34, 420, seed + 2)) * sm(0.3, 0.7, noise(u * 6., w * 40., 6, 40, seed + 3));
        let streak = fbm(u, w, 2, 40, 3, seed + 4);
        let t = (ring * 0.6 + streak * 0.45 + (id - 0.5) * 0.5 - 0.05).clamp(0., 1.);
        let mut col3 = light.lerp(dark, t) * (1. - pore * 0.35);
        let fw = (w * rows as f32).fract(); let dw = fw.min(1. - fw) * size.1 / rows as f32; let fu = bu.fract(); let du = fu.min(1. - fu) * size.0 / cols as f32;
        let e = 1. - sm(gap * 0.4, gap, dw.min(du)); let has = if gap > 0. { e } else { 0. }; col3 *= 1. - has * 0.75;
        Px { c: col3, h: -pore * 0.00009 - ring * 0.00003 - has * gap * 0.35, r: rough + pore * 0.15 + (streak - 0.5) * 0.15, m: 0. }
    })
}
/// Birch veneer: pale, wide soft figure.
pub fn birch() -> TexSet { bake(1024, 1024, (0.8, 0.8), |u, w| {
    let wv = fbm(u, w, 2, 5, 4, 71); let l = ((w * 7. + wv * 5.).fract() - 0.5).abs() * 2.; let f = noise(u * 9., w * 260., 9, 260, 72); let fl = sm(0.70, 0.9, noise(u * 40., w * 300., 40, 300, 73));
    let t = l.powf(3.) * 0.4 + f * 0.3 + (fbm(u, w, 3, 3, 3, 74) - 0.5) * 0.4;
    Px { c: c(0.66, 0.47, 0.28).lerp(c(0.46, 0.29, 0.15), t.clamp(0., 1.)) * (1. - fl * 0.18), h: -f * 0.00004 - fl * 0.00005, r: 0.52 + f * 0.12, m: 0. } }) }
pub fn weave(size: f32, threads: i32, col: Vec3, rough: f32, fuzz: f32) -> TexSet { bake(1024, 1024, (size, size), |u, w| {
    let (x, y) = (u * threads as f32, w * threads as f32); let over = ((x.floor() + y.floor()) as i32).rem_euclid(2) == 0;
    let (a, b) = ((x.fract() - 0.5) * 2., (y.fract() - 0.5) * 2.); let h = if over { (1. - a * a).max(0.).sqrt() * (0.6 + 0.4 * (1. - b * b)) } else { (1. - b * b).max(0.).sqrt() * (0.6 + 0.4 * (1. - a * a)) };
    let n = fbm(u, w, 6, 6, 5, 11); let sl = noise(x, w * 3., threads, 3, 12) * 0.5 + noise(u * 3., y, 3, threads, 13) * 0.5;
    Px { c: col * (0.74 + h * 0.26) * (0.88 + sl * 0.16 + (n - 0.5) * fuzz), h: h * size / threads as f32 * 0.22, r: rough, m: 0. } }) }
/// Duvet cover: grey hexagon outlines on white, over a fine weave.
pub fn hex_duvet() -> TexSet { let s = (0.52f32, 0.450333f32); bake(1024, 1024, s, |u, w| {
    let p = Vec2::new(u * s.0, w * s.1); let r = 0.13f32; let g = Vec2::new(r, r * 3f32.sqrt()); let q = |o: Vec2| { let a = p - o; Vec2::new(a.x - (a.x / g.x).round() * g.x, a.y - (a.y / g.y).round() * g.y) };
    let hexd = |a: Vec2| { let a = a.abs(); (a.x).max(a.x * 0.5 + a.y * 0.8660254) }; let (a, b) = (hexd(q(Vec2::ZERO)), hexd(q(g * 0.5))); let d = 0.065 - a.min(b);
    let line = 1. - sm(0.010, 0.0115, d); let (x, y) = (u * 520., w * 450.); let th = ((x * TAU / 2.).sin() * (y * TAU / 2.).sin()) * 0.5 + 0.5;
    Px { c: c(0.78, 0.78, 0.77).lerp(c(0.075, 0.09, 0.115), line) * (0.9 + 0.1 * th), h: th * 0.00012, r: 0.92, m: 0. } }) }
pub fn leather() -> TexSet { bake(1024, 1024, (0.12, 0.12), |u, w| { let (a, b, id) = worley(u + 0.01 * noise(u * 9., w * 9., 9, 9, 1), w, 44, 31); let cr = sm(0.02, 0.22, b - a); let n = fbm(u, w, 8, 8, 4, 33);
    Px { c: c(0.018, 0.018, 0.020) * (0.75 + 0.3 * cr + 0.2 * n), h: cr * 0.00016 + id * 0.00003, r: 0.44 + 0.16 * (1. - cr) + 0.1 * n, m: 0. } }) }
/// Moulded plastic / rubber / powder coat: fine pebble.
pub fn pebble(size: f32, f: i32, col: Vec3, rough: f32, depth: f32, dust: f32) -> TexSet { bake(1024, 1024, (size, size), |u, w| { let (a, _, id) = worley(u, w, f, 41); let n = fbm(u, w, 4, 4, 6, 43);
    let k = sm(0.45, 0.75, n) * dust; Px { c: (col * (0.9 + id * 0.15)).lerp(c(0.35, 0.29, 0.22), k), h: (1. - a).max(0.) * depth, r: rough + k * 0.3 + (n - 0.5) * 0.12, m: 0. } }) }
pub fn brushed(col: Vec3, rough: f32, seed: i32) -> TexSet { bake(1024, 1024, (0.3, 0.3), |u, w| { let l = noise(u * 3., w * 700., 3, 700, seed) * 0.6 + noise(u * 9., w * 340., 9, 340, seed + 1) * 0.4; let s = fbm(u, w, 3, 3, 5, seed + 2);
    Px { c: col * (0.9 + 0.12 * l), h: l * 0.000006, r: rough + (l - 0.5) * 0.12 + (s - 0.5) * 0.16, m: 1. } }) }
pub fn galvanised() -> TexSet { bake(1024, 1024, (0.35, 0.35), |u, w| { let (a, b, id) = worley(u, w, 26, 51); let _ = a; let e = sm(0., 0.05, b - a); let n = fbm(u, w, 5, 5, 5, 52);
    Px { c: c(0.52, 0.54, 0.56) * (0.72 + id * 0.42), h: e * 0.000004, r: 0.30 + id * 0.2 + (n - 0.5) * 0.14, m: 1. } }) }
/// Satin wall/cabinet paint with roller stipple and light scuffs.
pub fn paint(col: Vec3, rough: f32, stipple: f32) -> TexSet { bake(1024, 1024, (0.5, 0.5), |u, w| { let n = fbm(u, w, 90, 90, 3, 61); let g = fbm(u, w, 3, 3, 5, 62); let gr = noise(u * 6., w * 200., 6, 200, 63);
    Px { c: col * (0.95 + 0.08 * g), h: (n * 0.7 + gr * 0.3) * stipple, r: rough + (g - 0.5) * 0.16, m: 0. } }) }
/// Black scrim face of the Thinsulate batts: non-woven fibres.
pub fn scrim() -> TexSet { bake(1024, 1024, (0.4, 0.4), |u, w| { let a = noise(u * 220. + 20. * noise(u * 8., w * 8., 8, 8, 3), w * 60., 220, 60, 81); let b = noise(u * 60., w * 220., 60, 220, 82); let f = a.max(b); let g = fbm(u, w, 4, 4, 5, 83);
    Px { c: c(0.012, 0.012, 0.013) * (0.6 + f * 0.9 + g * 0.4), h: f * 0.00025 + g * 0.004, r: 0.85, m: 0. } }) }
pub fn fibre() -> TexSet { bake(512, 512, (0.2, 0.2), |u, w| { let g = fbm(u, w, 9, 9, 6, 91); Px { c: c(0.8, 0.8, 0.78) * (0.72 + 0.35 * g), h: g * 0.006, r: 0.97, m: 0. } }) }
pub fn sand() -> TexSet { bake(2048, 2048, (3., 3.), |u, w| { let g = fbm(u, w, 6, 6, 8, 101); let f = noise(u * 900., w * 900., 900, 900, 102); let (a, _, id) = worley(u, w, 90, 103); let (a2, _, id2) = worley(u, w, 26, 104);
    let st = if id > 0.72 { sm(0.34, 0.16, a) } else { 0. }; let st2 = if id2 > 0.86 { sm(0.30, 0.14, a2) } else { 0. }; let base = c(0.40, 0.29, 0.19) * (0.62 + 0.6 * g) * (0.86 + 0.28 * f);
    Px { c: base.lerp(c(0.26, 0.21, 0.17) * (0.6 + id), st * 0.7).lerp(c(0.30, 0.25, 0.21) * (0.7 + id2 * 0.4), st2 * 0.85), h: g * 0.02 + f * 0.0011 + st * 0.007 + st2 * 0.018, r: 0.95 - st2 * 0.15, m: 0. } }) }
/// One 180 W module face: 4 x 9 cells, busbars, fingers, white backsheet. Uses 0..1 UVs.
pub fn solar(w_m: f32, h_m: f32, cx: i32, cy: i32) -> TexSet { bake(1024, 2048, (w_m, h_m), |u, w| {
    let (x, y) = ((u * w_m - 0.018) / (w_m - 0.036) * cx as f32, (w * h_m - 0.018) / (h_m - 0.036) * cy as f32);
    let inside = x > 0. && y > 0. && x < cx as f32 && y < cy as f32; let (a, b) = ((x.fract() - 0.5).abs(), (y.fract() - 0.5).abs());
    let cell = inside && a < 0.487 && b < 0.487 && a + b < 0.90; let id = hash(x as i32, y as i32, 5);
    let bus = (0..5).any(|k| (x.fract() - (k as f32 + 0.5) / 5.).abs() < 0.006); let fin = ((y.fract() * 60.).fract() - 0.5).abs() < 0.10;
    let col = if cell { if bus { c(0.55, 0.56, 0.58) } else { c(0.006, 0.010, 0.026) * (0.8 + id * 0.5) + if fin { c(0.012, 0.013, 0.016) } else { Vec3::ZERO } } } else { c(0.72, 0.73, 0.74) };
    Px { c: col, h: 0., r: 0.08, m: 0. } }) }
/// Kilmat foil with diagonal print, embossed.
pub fn foil() -> TexSet { bake(1024, 1024, (0.12, 0.12), |u, w| { let d = (u + w) * 6.; let e = ((d * TAU).sin() * ((u - w) * 6. * TAU).sin()).abs(); let n = fbm(u, w, 6, 6, 5, 7); let st = ((u + w) * 2.).fract(); let t = st > 0.62 && (((u - w) * 22.).fract() < 0.62);
    Px { c: if t { c(0.02, 0.02, 0.02) } else { c(0.74, 0.75, 0.76) }, h: e * 0.0003 + n * 0.0012, r: 0.22 + n * 0.2, m: if t { 0. } else { 1. } } }) }

// ---------------------------------------------------------------- labels
pub struct Label { pub w: u32, pub h: u32, pub px: Vec<Vec3>, font: FontVec }
impl Label {
    pub fn new(w: u32, h: u32, bg: Vec3) -> Self {
        let f = ["/System/Library/Fonts/Supplemental/Arial Bold.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"].iter().find_map(|p| std::fs::read(p).ok()).expect("a bold sans font");
        Label { w, h, px: vec![bg; (w * h) as usize], font: FontVec::try_from_vec(f).unwrap() }
    }
    pub fn rect(mut self, x: f32, y: f32, w: f32, h: f32, col: Vec3) -> Self {
        for j in (y * self.h as f32) as u32..((y + h) * self.h as f32).min(self.h as f32) as u32 { for i in (x * self.w as f32) as u32..((x + w) * self.w as f32).min(self.w as f32) as u32 { self.px[(j * self.w + i) as usize] = col; } } self }
    /// Text centred on (x, y), fractions of the label; `size` is a fraction of its height.
    pub fn text(mut self, s: &str, x: f32, y: f32, size: f32, col: Vec3) -> Self {
        let sc = PxScale::from(size * self.h as f32); let f = self.font.as_scaled(sc); let tw: f32 = s.chars().map(|ch| f.h_advance(f.glyph_id(ch))).sum();
        let (mut cx, by) = (x * self.w as f32 - tw / 2., y * self.h as f32 + f.ascent() * 0.36); let mut hits = vec![];
        for ch in s.chars() { let id = f.glyph_id(ch); let g = id.with_scale_and_position(sc, ab_glyph::point(cx, by)); cx += f.h_advance(id);
            if let Some(o) = self.font.outline_glyph(g) { let b = o.px_bounds(); o.draw(|i, j, a| hits.push((i as f32 + b.min.x, j as f32 + b.min.y, a))); } }
        for (i, j, a) in hits { if i >= 0. && j >= 0. && i < self.w as f32 && j < self.h as f32 { let k = (j as u32 * self.w + i as u32) as usize; self.px[k] = self.px[k].lerp(col, a.clamp(0., 1.)); } } self }
    pub fn bake(self, rough: f32, metal: f32) -> TexSet {
        TexSet { base: self.px.iter().flat_map(|p| [srgb(p.x), srgb(p.y), srgb(p.z)]).collect(), normal: vec![], orm: self.px.iter().flat_map(|_| [255, (rough * 255.) as u8, (metal * 255.) as u8]).collect(), n: (self.w, self.h) } }
    /// Coverage lookup for raised lettering: 0..1 at fractional (u, v), v up.
    pub fn sample(&self, u: f32, w: f32) -> f32 {
        let (x, y) = (u * self.w as f32 - 0.5, (1. - w) * self.h as f32 - 0.5); let g = |i: f32, j: f32| if i < 0. || j < 0. || i >= self.w as f32 || j >= self.h as f32 { 0. } else { self.px[(j as u32 * self.w + i as u32) as usize].x };
        let (a, b) = (x.floor(), y.floor()); let (fx, fy) = (x - a, y - b); (g(a, b) * (1. - fx) + g(a + 1., b) * fx) * (1. - fy) + (g(a, b + 1.) * (1. - fx) + g(a + 1., b + 1.) * fx) * fy }
}
