//! The 2020 Transit 350 high roof, 148 in: skin, structure, glass, doors, wheels, cab.
use crate::{mesh::*, scene::Scene, tex::Label};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub const REAR: f32 = 1.03; pub const FRONT: f32 = REAR + 3.749; pub const TR: f32 = 0.382; // 147.6 in wheelbase, 30.1 in tire
pub const F: f32 = 0.702;

/// Natural cubic spline.
pub struct Sp { x: Vec<f32>, y: Vec<f32>, m: Vec<f32> }
impl Sp { pub fn new(p: &[(f32, f32)]) -> Self { let n = p.len(); let (x, y): (Vec<f32>, Vec<f32>) = p.iter().copied().unzip(); let (mut m, mut c, mut d) = (vec![0.; n], vec![0.; n], vec![0.; n]);
        for i in 1..n - 1 { let (h0, h1) = (x[i] - x[i - 1], x[i + 1] - x[i]); let b = 2. * (h0 + h1) - h0 * c[i - 1]; c[i] = h1 / b; d[i] = (6. * ((y[i + 1] - y[i]) / h1 - (y[i] - y[i - 1]) / h0) - h0 * d[i - 1]) / b; }
        for i in (1..n - 1).rev() { m[i] = d[i] - c[i] * m[i + 1]; } Sp { x, y, m } }
    pub fn at(&self, q: f32) -> f32 { let n = self.x.len(); if q <= self.x[0] { return self.y[0]; } if q >= self.x[n - 1] { let h = self.x[n - 1] - self.x[n - 2]; let s = (self.y[n - 1] - self.y[n - 2]) / h + h * self.m[n - 2] / 6.; return self.y[n - 1] + s * (q - self.x[n - 1]); }
        let i = self.x.iter().rposition(|&a| a <= q).unwrap().min(n - 2); let h = self.x[i + 1] - self.x[i]; let (a, b) = ((self.x[i + 1] - q) / h, (q - self.x[i]) / h);
        a * self.y[i] + b * self.y[i + 1] + ((a * a * a - a) * self.m[i] + (b * b * b - b) * self.m[i + 1]) * h * h / 6. } }

pub struct Shape { top: Sp, tum: Sp, plan: Sp, nose: Sp }
impl Shape {
    pub fn new() -> Self { Shape {
        top: Sp::new(&[(-0.1, 2.60), (0.0, 2.655), (0.25, 2.722), (0.8, 2.757), (1.8, 2.780), (2.8, 2.770), (3.45, 2.728), (3.9, 2.640), (4.2, 2.485), (4.48, 2.19), (4.78, 1.835), (5.00, 1.575), (5.16, 1.440), (5.38, 1.345), (5.62, 1.245), (5.82, 1.13), (5.98, 1.00)]),
        tum: Sp::new(&[(0.3, 0.950), (0.6, 0.984), (0.9, 1.0), (1.3, 1.003), (1.7, 0.990), (2.1, 0.955), (2.5, 0.905), (2.8, 0.86)]),
        plan: Sp::new(&[(-0.1, 0.955), (0.4, 0.985), (1.2, 1.0), (3.6, 1.0), (4.3, 0.990), (4.9, 0.965), (5.4, 0.925), (6.0, 0.86)]),
        nose: Sp::new(&[(0.3, 5.90), (0.45, 5.965), (0.65, 5.985), (0.85, 5.972), (1.0, 5.935), (1.2, 5.84), (1.5, 5.6)]) } }
    pub fn half(&self, x: f32, z: f32) -> f32 { 1.029 * self.tum.at(z) * self.plan.at(x) }
    /// Signed distance to the smooth outer form.
    pub fn d(&self, p: Vec3) -> f32 { let (x, y, z) = (p.x, p.y.abs(), p.z);
        let e = 0.01; let ts = (self.top.at(x + e) - self.top.at(x - e)) / (2. * e); let crown = 0.05 * y * y; let dt = (z - self.top.at(x) + crown) / (1. + ts * ts).sqrt();
        let dw = y - self.half(x, z); let ns = (self.nose.at(z + e) - self.nose.at(z - e)) / (2. * e); let df = (x - self.nose.at(z) + 0.19 * y * y * y) / (1. + ns * ns).sqrt();
        let w = smax(dt, dw, lerp(0.30, 0.16, smooth(3.6, 4.6, x))); let w = smax(w, df, 0.12); let w = smax(w, 0.015 - x, 0.07); smax(w, 0.40 - z, 0.07) }
    /// Outer skin with pressed panels, belt crease and arch lips.
    pub fn skin(&self, p: Vec3) -> f32 { let mut d = self.d(p); let side = smooth(0.80, 0.90, p.y.abs()); if side > 0. {
        let q = v2(p.x, p.z); for (x0, x1) in [(0.30, 1.40), (1.56, 2.52), (2.68, 3.62)] { let r = rrect(q, v2((x0 + x1) / 2., 1.86), v2((x1 - x0) / 2., 0.41), 0.10); d += 0.009 * smooth(0.012, -0.012, r) * side; }
        d += 0.007 * (-((p.z - 1.30) / 0.016).powi(2)).exp() * side * smooth(5.2, 4.9, p.x); for ax in [REAR, FRONT] { let r = v2(p.x - ax, p.z - TR).length(); d -= 0.016 * (-((r - 0.475) / 0.035).powi(2)).exp() * side * smooth(0.42, 0.56, p.z); } } d }
}
fn affine(o: Vec3) -> Affine3A { Affine3A::from_translation(o) }

pub fn build(s: &mut Scene, q: f32) {
    let sh = Shape::new(); let h = 0.0125 / q;
    let mut skin = sdf(v(-0.03, -1.1, 0.33), v(6.05, 1.1, 2.86), h, |p| sh.skin(p));
    let band = |m: &Mesh, f: &(dyn Fn(Vec3) -> f32 + Sync), w: f32| -> (Mesh, Mesh) { let (a, rest) = m.split(|p| f(p) - w); let (b, strip) = a.split(|p| f(p) + w); (rest.plus(b), strip) };
    // openings: wheel arches, rear doorway, and the display cut on the passenger side
    let sidecut = |p: Vec3| rrect(v2(p.x, p.z), v2(2.03, 1.6675), v2(1.77, 0.7825), 0.09).max(p.y + 0.45);
    let doorway = |p: Vec3| rrect(v2(p.y, p.z), v2(0., 1.60), v2(0.835, 0.92), 0.13).max(p.x - 0.12);
    for ax in [REAR, FRONT] { skin = skin.clip(|p| (v2(p.x - ax, p.z - TR).length() - 0.452).max(0.62 - p.y.abs())); }
    skin = skin.clip(doorway).clip(sidecut);
    // glass
    let wind = |p: Vec3| rrect(v2(p.y, p.z), v2(0., 1.985), v2(0.80 - 0.10 * (p.z - 1.985), 0.415), 0.11).max(4.12 - p.x);
    let cabw = |p: Vec3| poly(v2(p.x, p.z), &[(3.99, 1.43), (4.95, 1.43), (4.90, 1.55), (4.44, 2.10), (4.28, 2.21), (3.99, 2.21)]).max(0.74 - p.y.abs());
    let (g, r) = skin.split(&wind); let (g2, r) = r.split(&cabw); let (seal, r) = r.split(|p| wind(p).min(cabw(p)) - 0.014); skin = r;
    s.a("glass", "shell", "glass", g.plus(g2).solid(0.005)); s.a("glass", "shell", "rubber", seal.solid(0.006));
    // front: lamps, grille, bumper
    let lamp = |p: Vec3| (poly(v2(p.y.abs(), p.z), &[(0.50, 1.00), (0.56, 1.13), (0.74, 1.215), (1.10, 1.29), (1.10, 1.10), (0.82, 0.995)]) + 0.012).max(5.36 - p.x);
    let grille = |p: Vec3| rrect(v2(p.y, p.z), v2(0., 1.02), v2(0.455, 0.105), 0.05).min(rrect(v2(p.y, p.z), v2(0., 0.60), v2(0.56, 0.075), 0.04)).max(5.5 - p.x);
    let (l, r) = skin.split(&lamp); let (gr, r) = r.split(&grille); let bump = |p: Vec3| (p.z - 0.715 - 0.05 * smooth(0.55, 0.80, p.y.abs())).max(5.27 - p.x); let (bu, r) = r.split(&bump); skin = r;
    s.a("van", "shell", "lens", l.clone().solid(0.004));
    for y in [-1f32, 1.] { for (dy, dz, rr) in [(0.70, 1.09, 0.052f32), (0.85, 1.12, 0.045)] { let x = 5.70 - 0.33 * (dy - 0.70);
        s.a("van", "shell", "chrome", lathe_at(&[(rr * 0.45, -0.06), (rr * 0.8, -0.035), (rr, 0.0), (rr * 1.12, 0.004), (rr * 1.15, -0.01)], 40, v(x, y * dy, dz), Vec3::X)); s.a("van", "shell", "led", lathe_at(&[(0., -0.052), (rr * 0.45, -0.055)], 24, v(x, y * dy, dz), Vec3::X)); s.a("van", "shell", "lens", lathe_at(&[(0., 0.012), (rr * 0.5, 0.008), (rr * 0.86, -0.012)], 32, v(x, y * dy, dz), Vec3::X)); }
        }
    let mut back = l.clone(); for k in 0..back.p.len() { back.p[k] -= back.n[k] * 0.085; } s.a("van", "shell", "black", back.solid(0.004));
    let mut inner = gr.clone(); for k in 0..inner.p.len() { inner.p[k] -= inner.n[k] * 0.045; } s.a("van", "shell", "black", inner);
    for k in 0..5 { let z = 0.945 + k as f32 * 0.037; let c = gr.clip(|p| 0.007 - (p.z - z).abs()); s.a("van", "shell", if k == 2 { "chrome" } else { "black" }, c.solid(0.02)); } for k in 0..4 { let z = 0.55 + k as f32 * 0.034; s.a("van", "shell", "black", gr.clip(|p| 0.006 - (p.z - z).abs()).solid(0.02)); }
    s.a("van", "shell", "black", bu.solid(0.008));
    // badge
    let nx = |y: f32, z: f32| { let mut x = 6.05; for _ in 0..40 { x -= sh.skin(v(x, y, z)).max(0.0002) * 0.9; } x };
    let bd = grid(40, 20, 1., 1., |u, w| { let a = v2((u - 0.5) * 0.24, (w - 0.5) * 0.094); v(nx(a.x, 1.02 + a.y) + 0.022, a.x, 1.02 + a.y) }); s.a("van", "shell", "badge", bd.clip(|p| 1. - v2(p.y / 0.118, (p.z - 1.02) / 0.045).length()).solid(0.02));
    // shut lines, belt moulding, side marker
    let (r, g1) = band(&skin, &|p| if p.y.abs() > 0.6 { poly(v2(p.x, p.z), &[(3.90, 0.56), (3.90, 2.27), (4.31, 2.27), (4.50, 2.15), (5.06, 1.46), (5.09, 0.98), (4.98, 0.80), (4.36, 0.56)]) } else { 1. }, 0.0032);
    let (r, g2) = band(&r, &|p| if p.y > 0.55 && p.x < 3.9 { rrect(v2(p.x, p.z), v2(0.18, 1.05), v2(0.075, 0.09), 0.02) } else { 1. }, 0.0025); let (r, g3) = band(&r, &|p| if p.x > 5.05 && p.z > 1.0 { p.y.abs() - 0.86 + 0.18 * (p.x - 5.1) } else { 1. }, 0.0035); skin = r;
    let mut gaps = g1.plus(g2).plus(g3); for k in 0..gaps.p.len() { gaps.p[k] -= gaps.n[k] * 0.004; } s.a("van", "shell", "black", gaps);
    let strip = |p: Vec3| ((p.z - 0.865).abs() - 0.055).max(0.7 - p.y.abs()).max((p.x - 5.0).max(0.12 - p.x)); let (mut mo, r) = skin.split(&strip); skin = r; for k in 0..mo.p.len() { let e = smooth(0.055, 0.035, (mo.p[k].z - 0.865).abs()); mo.p[k] += mo.n[k] * 0.012 * e; } s.a("van", "shell", "black", mo.solid(0.004));
    let (faces, rim) = skin.thicken(0.0022); s.a("van", "shell", "paint", faces); s.a("van", "shell", "paint", rim);
    // the cut edge, finished in red like a museum section
    let edge: Vec<Vec3> = (0..220).map(|k| { let t = k as f32 / 220.; let (c, hh, r) = (v2(2.03, 1.6675), v2(1.77, 0.7825), 0.09); let per = 4. * (hh.x + hh.y); let mut l = t * per; let mut q = v2(0., 0.);
        for (a, b) in [(v2(-1., -1.), v2(1., -1.)), (v2(1., -1.), v2(1., 1.)), (v2(1., 1.), v2(-1., 1.)), (v2(-1., 1.), v2(-1., -1.))] { let len = ((b - a) * hh).length(); if l <= len { q = (a + (b - a) * (l / len)) * hh; break; } l -= len; }
        let k = hh - Vec2::splat(r); let o = q.clamp(-k, k); let q = o + (q - o).normalize_or_zero() * (q - o).length().min(r); let p = q + c; v(p.x, -sh.half(p.x, p.y) + 0.004, p.y) }).collect();
    s.a("van", "shell", "cutred", tube(&edge, 0.0085, 14, true));
    // mirrors, handles, wipers, bumper, tail lamps
    for y in [-1f32, 1.] { let m = sdf(v(4.62, 1.02, 1.42), v(4.90, 1.36, 1.92), 0.008 / q.min(1.4), |p| { let c = v(4.76 + 0.25 * (p.y - 1.2), 1.22, 1.68); smin(sbox(p, c, v(0.055, 0.105, 0.20), 0.045), scap(p, v(4.78, 0.99, 1.50), v(4.76, 1.16, 1.56), 0.028), 0.05) }); let gl = grid(8, 12, 1., 1., |u, w| v(4.702 + 0.25 * (u - 0.5) * 0.17, 1.22 + (u - 0.5) * 0.17, 1.52 + w * 0.32)); let gl = if y > 0. { gl } else { gl };
        s.a("van", "shell", "black", if y > 0. { m } else { m.flip_y() }); s.a("van", "shell", "mirror", if y > 0. { gl.solid(-0.003) } else { gl.flip_y().solid(-0.003) });
        s.a("van", "shell", "black", { let hx = 4.03; let w = sh.half(hx, 1.22); let t = tube(&spline(&[v(hx - 0.03, w - 0.005, 1.215), v(hx, w + 0.03, 1.22), v(hx + 0.09, w + 0.034, 1.22), v(hx + 0.17, w + 0.028, 1.22), v(hx + 0.20, w - 0.008, 1.215)], 8), 0.013, 14, false); if y > 0. { t } else { t.flip_y() } });
        let yy = 0.94; let tl = sdf(v(-0.01, 0.80, 0.98), v(0.13, 1.06, 1.80), 0.006, |p| (sh.d(p) - 0.008).max(-(sh.d(p) + 0.03)).max(rrect(v2(p.y, p.z), v2(yy, 1.38), v2(0.085, 0.36), 0.03)).max(p.x - 0.10));
        let tl = if y > 0. { tl } else { tl.flip_y() }; let (b, rest) = tl.split(|p| (p.z - 1.30).abs() - 0.055); let (o, rest) = rest.split(|p| (p.z - 1.43).abs() - 0.07); s.a("van", "shell", "lens", b); s.a("van", "shell", "amber", o); s.a("van", "shell", "tail", rest); }
    for (y0, y1) in [(-0.62f32, 0.05f32), (0.05, 0.70)] { let on = |y: f32, z: f32| { let mut x = 5.4; for _ in 0..60 { x -= sh.skin(v(x, y, z)).max(0.0002) * 0.9; } v(x + 0.016, y, z) }; let pts: Vec<Vec3> = (0..14).map(|k| { let t = k as f32 / 13.; on(lerp(y0, y1, t), lerp(1.535, 1.60, t)) }).collect(); s.a("van", "shell", "black", tube(&pts, 0.008, 8, false)); s.a("van", "shell", "black", tube(&[pts[6], on((y0 + y1) / 2. + 0.12, 1.50)], 0.009, 8, false)); }
    s.a("van", "shell", "bumper", bx(-0.135, 0.12, -0.955, 0.955, 0.455, 0.60, 0.035)); for k in 0..26 { let y = -0.80 + k as f32 * 0.064; s.a("van", "shell", "black", bx(-0.125, -0.005, y - 0.012, y + 0.012, 0.597, 0.605, 0.003)); } for y in [-0.74f32, 0.74] { s.a("van", "shell", "tail", bx(-0.142, -0.12, y - 0.06, y + 0.06, 0.50, 0.535, 0.004)); }
    s.a("van", "shell", "tail", bx(-0.004, 0.10, -0.24, 0.24, 2.575, 2.61, 0.012)); 
    // chassis: floor pan, sills, axles, exhaust, arch liners
    s.a("van", "chassis", "under", bx(0.05, 5.35, -0.80, 0.80, 0.56, 0.665, 0.02)); s.a("van", "chassis", "paint", bx(0.13, 3.86, -0.985, -0.88, 0.655, 0.695, 0.008)); for y in [-0.52f32, 0.52] { s.a("van", "chassis", "under", bx(0.10, 5.5, y - 0.04, y + 0.04, 0.44, 0.57, 0.01)); }
    s.a("van", "chassis", "under", rod(v(REAR, -0.8, TR), v(REAR, 0.8, TR), 0.045)); s.a("van", "chassis", "under", lathe_at(&[(0.05, -0.16), (0.13, -0.09), (0.16, 0.), (0.13, 0.09), (0.05, 0.16)], 32, v(REAR, 0., TR), Vec3::X)); s.a("van", "chassis", "under", rod(v(REAR, 0., 0.42), v(FRONT - 0.5, 0., 0.48), 0.035)); s.a("van", "chassis", "under", rod(v(FRONT, -0.8, TR), v(FRONT, 0.8, TR), 0.03)); s.a("van", "chassis", "galv", cable(&[v(4.2, -0.3, 0.45), v(3., -0.32, 0.42), v(1.6, -0.35, 0.43), v(0.6, -0.55, 0.46), v(0.02, -0.62, 0.42)], 0.03));
    for ax in [REAR, FRONT] { for y in [-1f32, 1.] { let l = grid(40, 8, 1.2, 0.34, |u, w| { let a = lerp(-0.12, PI + 0.12, u); v(ax + 0.446 * a.cos(), y * lerp(0.99, 0.64, w), TR + 0.446 * a.sin()) }); s.a("van", "chassis", "black", l.solid(0.004)); s.a("van", "chassis", "black", bx(ax - 0.40, ax + 0.40, y * 0.64 - 0.004, y * 0.64 + 0.004, 0.42, 0.70, 0.002)); } }
    structure(s, &sh, q); rear_doors(s, q); wheels(s, q); cab(s, &sh, q);
}

/// Inner steel with its pressed cut-outs over the black-faced insulation.
fn structure(s: &mut Scene, sh: &Shape, q: f32) {
    let h = 0.014 / q; let lim = |p: Vec3| p.x > 0.0 && p.x < 3.95; let _ = lim;
    let cut = |p: Vec3| rrect(v2(p.x, p.z), v2(2.03, 1.6675), v2(1.755, 0.7675), 0.09).max(p.y + 0.45);
    let puff = |p: Vec3| 0.012 * ((p.x * 7.1 + (p.z * 3.).sin()).sin() * (p.z * 6.3 + p.x).sin() + 0.5 * (p.x * 17. + p.y * 3.).sin() * (p.z * 19. + p.y * 13.).cos());
    let ins = sdf(v(0.1, -1.0, 0.68), v(3.95, 1.0, 2.80), h * 1.4, |p| sh.d(p) + 0.034 + 0.9 * puff(p)).clip(|p| (p.x - 0.17).min(3.78 - p.x).min(p.z - 0.76)).clip(cut);
    let mut ins = ins; for t in ins.i.chunks_mut(3) { t.swap(1, 2); } for n in &mut ins.n { *n = -*n; } s.a("thinsulate", "layers", "scrim", ins);
    // white fibre shows where the batt is cut back around the openings
    let fib = sdf(v(0.1, -1.0, 0.68), v(3.95, 1.0, 2.80), h * 1.4, |p| sh.d(p) + 0.018).clip(|p| (p.x - 0.15).min(3.86 - p.x).min(p.z - 0.72)).clip(cut); let fib = fib.clip(|p| 0.055 - rrect(v2(p.x, p.z), v2(2.03, 1.6675), v2(1.755, 0.7675), 0.09).abs().max(p.y + 0.3)); if !fib.i.is_empty() { s.a("thinsulate", "layers", "fibre", fib.solid(0.03)); }
    let ribs = [0.16f32, 0.70, 1.24, 1.78, 2.32, 2.86, 3.40, 3.86];
    let holes = |p: Vec3| -> f32 { let side = p.z < 2.42 && p.y.abs() > 0.7; let mut d = 1f32; for w in ribs.windows(2) { let (c, hw) = ((w[0] + w[1]) / 2., (w[1] - w[0]) / 2. - 0.045);
            if side { let a = v2(p.x, p.z); d = d.min(rrect(a, v2(c, 1.86), v2(hw, 0.36), 0.07)); for k in [-1f32, 1.] { d = d.min(rrect(a, v2(c + k * hw * 0.52, 1.10), v2(hw * 0.40, 0.155), 0.035)); } d = d.min(rrect(a, v2(c, 1.385), v2(hw * 0.7, 0.022), 0.02)); for k in 0..4 { d = d.min((a - v2(c - hw + 0.03 + k as f32 * hw * 0.62, 0.865)).length() - 0.013); } }
            else { let a = v2(p.x, p.y); d = d.min(rrect(a, v2(c, 0.), v2(hw, 0.86), 0.03)); } }
        if side { for &x in &ribs[1..7] { for k in 0..9 { d = d.min(rrect(v2(p.x, p.z), v2(x, 0.95 + k as f32 * 0.17), v2(0.011, if k % 2 == 0 { 0.026 } else { 0.011 }), 0.01)); } } } d };
    let fr = sdf(v(0.05, -1.0, 0.68), v(3.95, 1.0, 2.80), h * 0.62, |p| sh.d(p) + 0.062 - 0.012 * smooth(0.03, 0.0, holes(p).abs())).clip(|p| (p.x - 0.13).min(3.90 - p.x).min(p.z - 0.71)).clip(cut).clip(holes);
    s.a("walls", "layers", "steelwhite", fr.solid(0.0025));
    // header rail over the doorway and B-pillar trim
    for (i, x) in [0.42f32, 0.95, 1.50, 2.05, 2.60, 3.12].iter().enumerate() { let z = 0.98 + 0.26 * (i % 2) as f32; let w = sh.half(*x, z) - 0.03; s.a("kilmat", "layers", "foil", grid(10, 10, 0.34, 0.24, |u, t| v(x + 0.17 - u * 0.34, sh.half(*x, z + t * 0.24) - 0.036 - 0.002 * ((u * 17.).sin() * (t * 13.).cos()), z + t * 0.24)).solid(0.0015)); let _ = w; }
}

fn rear_doors(s: &mut Scene, q: f32) {
    // one door in its own frame: X across (0 hinge .. 0.86), Z up, outside faces -Y
    let out = |p: Vec2| { let d = rrect(p, v2(0.425, 1.585), v2(0.418, 1.005), 0.06); d.max((p.y - 2.59) * 0.98 + (0.30 - p.x).max(0.) * 0.30) };
    let st = 0.012 / q; let (a, b) = (v2(-0.02, 0.55), v2(0.88, 2.65)); let g = |y: f32, bow: f32| move |m: Mesh| -> Mesh { let mut m = m.rot(Vec3::X, 90.); for p in &mut m.p { p.y += y - bow * (1. - ((p.z - 1.5) / 1.1).powi(2)); } m };
    let win = |p: Vec2| rrect(p, v2(0.42, 1.93), v2(0.31, 0.33), 0.09);
    let mut parts: Vec<(&str, &str, Mesh)> = vec![];
    parts.push(("rear-doors", "paint", g(0., 0.03)(plate(a, b, st, 0.0025, |p| out(p).max(-win(p)))))); parts.push(("rear-doors", "glass", g(0.004, 0.03)(plate(a, b, st, 0.004, win)))); parts.push(("rear-doors", "rubber", g(-0.001, 0.03)(plate(a, b, st, 0.006, |p| win(p).abs() - 0.012))));
    let holes = |p: Vec2| { let mut d = rrect(p, v2(0.42, 2.32), v2(0.29, 0.085), 0.03); for x in [0.25f32, 0.59] { d = d.min(rrect(p, v2(x, 1.93), v2(0.135, 0.24), 0.05)); d = d.min(rrect(p, v2(x, 1.38), v2(0.13, 0.11), 0.03)); } for k in 0..8 { d = d.min((p - v2(0.06, 0.8 + k as f32 * 0.21)).length() - 0.012).min((p - v2(0.79, 0.8 + k as f32 * 0.21)).length() - 0.012); } d };
    parts.push(("rear-doors", "steelwhite", g(0.075, 0.02)(plate(a, b, st * 0.8, 0.0025, |p| (out(p) + 0.02).max(-holes(p)))))); parts.push(("kilmat", "foil", g(0.03, 0.03)(plate(a, b, 0.03, 0.002, |p| out(p) + 0.06))));
    parts.push(("window-covers", "cover", g(0.062, 0.02)(plate(a, b, 0.03, 0.012, |p| win(p) - 0.05)).swap_uv())); let edge: Vec<Vec3> = (0..120).map(|k| { let a = k as f32 / 120. * TAU; let mut r = 0.2; while out(v2(0.42 + a.cos() * r, 1.6 + a.sin() * r)) < -0.004 { r += 0.004; } v(0.42 + a.cos() * r, 0.036, 1.6 + a.sin() * r) }).collect(); let mut er = Mesh::default(); for k in 0..120 { let (p, q) = (edge[k], edge[(k + 1) % 120]); let n = (q - p).cross(Vec3::Y).normalize_or(Vec3::Z) * -1.; let b = er.push(p - Vec3::Y * 0.06, n, v2(0., 0.)); er.push(q - Vec3::Y * 0.06, n, v2(0.02, 0.)); er.push(q + Vec3::Y * 0.038, n, v2(0.02, 0.1)); er.push(p + Vec3::Y * 0.038, n, v2(0., 0.1)); er.i.extend([b, b + 1, b + 2, b, b + 2, b + 3, b, b + 2, b + 1, b, b + 3, b + 2]); } parts.push(("rear-doors", "paint", er));
    parts.push(("rear-doors", "black", stand(plate(v2(0.05, 0.72), v2(0.80, 1.22), 0.02, 0.008, |p| rrect(p, v2(0.42, 0.97), v2(0.34, 0.22), 0.05)), 0.0).rot(Vec3::Z, 180.).at(0.84, 0.080, 0.))); parts.push(("rear-doors", "amber", bx(0.12, 0.17, 0.076, 0.084, 1.235, 1.275, 0.004)));
    for (i, z) in [0.78f32, 1.55, 2.32].iter().enumerate() { let _ = i; parts.push(("rear-doors", "steelwhite", rod(v(-0.012, 0.01, z - 0.05), v(-0.012, 0.01, z + 0.05), 0.013))); }
    for (part, mat, m) in parts { for y in [-1f32, 1.] { let open = 102f32; // hinge at the body side, leaf swung out past square
        let m2 = if y > 0. { m.clone().flip_y().rot(Vec3::Z, 180.).flip_y().rot(Vec3::Z, -90. + 0.) } else { m.clone() }; let _ = &m2;
        // closed: leaf runs from the hinge toward the centre, outside facing -X
        let closed = m.clone().rot(Vec3::Z, -90.); let closed = if y > 0. { closed } else { closed.flip_y() }; let swung = closed.rot(Vec3::Z, if y > 0. { -open } else { open }); s.a(part, "shell", mat, swung.at(-0.02, y * 0.93, 0.)); } }
}

fn wheels(s: &mut Scene, q: f32) {
    let txt = Label::new(2048, 128, Vec3::ZERO).text("FALKEN", 0.13, 0.5, 0.86, Vec3::ONE).text("WILDPEAK A/T3W", 0.40, 0.5, 0.62, Vec3::ONE).text("FALKEN", 0.66, 0.5, 0.86, Vec3::ONE).text("255/70R16  M+S", 0.89, 0.5, 0.5, Vec3::ONE);
    let prof = spline(&[v(-0.092, 0., 0.212), v(-0.118, 0., 0.240), v(-0.1295, 0., 0.292), v(-0.124, 0., 0.335), v(-0.110, 0., 0.3655), v(-0.088, 0., 0.3775), v(-0.045, 0., 0.3815), v(0., 0., 0.382), v(0.045, 0., 0.3815), v(0.088, 0., 0.3775), v(0.110, 0., 0.3655), v(0.124, 0., 0.335), v(0.1295, 0., 0.292), v(0.118, 0., 0.240), v(0.092, 0., 0.212)], 12); let np = prof.len() - 1;
    let (na, nc) = ((1500. * q) as usize, (150. * q) as usize);
    let tire = grid(na, nc, TAU * 0.38, 0.40, |u, w| { let k = w * np as f32; let i = (k as usize).min(np - 1); let b = prof[i].lerp(prof[i + 1], k - i as f32); let t = (prof[i + 1] - prof[i]).normalize(); let nr = v(t.z, 0., -t.x) * -1.; let (y, r) = (b.x, b.z); let mut d = 0.;
        let a = u * 46.; let ay = y.abs(); if r > 0.345 { // staggered all-terrain blocks with sipes
            let sgn = y.signum(); let zig = 0.006 * ((a * TAU).sin()); let g1 = (ay - 0.030 - zig).abs(); let g2 = (ay - 0.071 - 0.005 * ((a + 0.25 * sgn) * TAU).sin()).abs(); let g0 = (y - 0.004 * (a * TAU).sin()).abs() - 0.001;
            let lat = |off: f32, sl: f32| { let f = (a + off + y * sl).fract(); f.min(1. - f) * TAU * 0.38 / 46. }; let l = if ay < 0.030 { lat(0.0, 9.) } else if ay < 0.071 { lat(0.5, -11.) } else { lat(0.22 * sgn, 6.) }; let wide = if ay > 0.071 { 0.0055 } else { 0.0032 };
            let gr = smooth(0.0025, 0.0045, g1).min(smooth(0.0028, 0.0048, g2)).min(smooth(wide * 0.6, wide, l)).min(if ay < 0.03 { smooth(0.001, 0.0022, g0) } else { 1. }); let sipe = if ay < 0.095 { let f = (a * 3. + (y * 160.).sin() * 0.12).fract(); smooth(0.02, 0.07, f.min(1. - f)) } else { 1. };
            let fade = smooth(0.345, 0.362, r); d = -0.0105 * (1. - gr) * fade - 0.0022 * (1. - sipe) * gr * fade; }
        else if r > 0.252 { let t = 1. - (r - 0.262) / 0.052; let tt = if (0.0..1.0).contains(&t) { txt.sample(if y > 0. { u } else { 1. - u }, 1. - t) } else { 0. }; d = 0.0014 * tt + 0.0006 * smooth(0.0016, 0.0004, (r - 0.323).abs()) + 0.0008 * smooth(0.0016, 0.0004, (r - 0.250).abs()); let f = (u * 260.).fract(); if r > 0.328 { d += 0.0005 * smooth(0.2, 0.35, f.min(1. - f)); } }
        let ang = u * TAU; let pr = v2(y, r) + v2(nr.x, nr.z) * d; v(pr.y * ang.cos(), pr.x, pr.y * ang.sin()) });
    let mut tire = tire; // make sure it faces outward
    if tire.n[(nc / 2) * (na + 1)].dot(tire.p[(nc / 2) * (na + 1)]) < 0. { for t in tire.i.chunks_mut(3) { t.swap(1, 2); } tire.renormal(); }
    // steel wheel, dished, 16 vents, 5 lugs, plastic centre cap (outer face toward +Z before turning)
    let mut barrel = lathe(&[(0.222, 0.100), (0.226, 0.094), (0.214, 0.086), (0.203, 0.075), (0.197, 0.050), (0.180, 0.030), (0.180, -0.040), (0.200, -0.070), (0.206, -0.090), (0.224, -0.098), (0.222, -0.104)], 96); for n in &mut barrel.n { *n = -*n; } for t in barrel.i.chunks_mut(3) { t.swap(1, 2); }
    let hub = Sp::new(&[(0.0, 0.052), (0.045, 0.052), (0.075, 0.042), (0.095, 0.036), (0.118, 0.056), (0.145, 0.060), (0.170, 0.040), (0.182, 0.026)]); let disc = grid(180, 36, 1., 1., |u, w| { let r = lerp(0.03, 0.183, w); let a = u * TAU; v(r * a.cos(), r * a.sin(), hub.at(r)) });
    let disc = disc.clip(|p| { let r = v2(p.x, p.y).length(); let a = (p.y.atan2(p.x) / TAU * 16. + 16.).fract() - 0.5; rrect(v2(a * TAU / 16. * r, r), v2(0., 0.143), v2(0.0145, 0.018), 0.012) }); let mut disc = disc; if disc.n[0].z < 0. { for t in disc.i.chunks_mut(3) { t.swap(1, 2); } for n in &mut disc.n { *n = -*n; } }
    let turn = |y: f32| Quat::from_rotation_arc(Vec3::Z, Vec3::Y * y); let inst: Vec<Affine3A> = [REAR, FRONT].iter().flat_map(|&x| [1f32, -1.].map(move |y| Affine3A::from_rotation_translation(turn(y), v(x, y * 0.865, TR)))).collect();
    s.many("tires", "wheels", "wheel", barrel.plus(disc.solid(0.004)), inst.clone()); let mut lugs = Mesh::default(); for k in 0..5 { let a = k as f32 / 5. * TAU + 0.3; lugs.add(lathe(&[(0., 0.024), (0.006, 0.024), (0.0095, 0.021), (0.0105, 0.), (0.0135, -0.002)], 6).at(0.080 * a.cos(), 0.080 * a.sin(), 0.040)); } s.many("tires", "wheels", "chrome", lugs, inst.clone());
    s.many("tires", "wheels", "black", lathe(&[(0., 0.075), (0.03, 0.074), (0.042, 0.068), (0.047, 0.050), (0.047, 0.03)], 48), inst.clone()); s.many("tires", "wheels", "brake", lathe(&[(0.06, 0.012), (0.148, 0.012), (0.150, 0.010), (0.150, -0.014), (0.148, -0.016), (0.06, -0.016)], 72).at(0., 0., -0.02).plus(bx(-0.15, -0.07, -0.08, 0.08, -0.05, 0.02, 0.02)), inst.clone());
    let ti: Vec<Affine3A> = [REAR, FRONT].iter().enumerate().flat_map(|(i, &x)| [1f32, -1.].map(move |y| Affine3A::from_rotation_translation(Quat::from_rotation_y(i as f32 * 1.3 + y), v(x, y * 0.865, TR)))).collect(); s.many("tires", "wheels", "tire", tire, ti); let _ = affine;
}

/// A leather captain's chair facing +X, floor pedestal at the origin.
fn seat(q: f32) -> (Mesh, Mesh, Mesh, Mesh) {
    let f = |p: Vec3| { let a = v(p.x, p.y.abs(), p.z);
        let cush = { let t = p.x - 0.03; let c = v(0.03, 0., 0.445 + 0.05 * t); let mut d = sbox(p, c, v(0.27, 0.245, 0.075), 0.06); d += 0.018 * (-(a.y / 0.17).powi(4)).exp() * smooth(0.32, 0.1, (p.x - 0.02).abs()); smin(d, scap(a, v(-0.16, 0.225, 0.475), v(0.24, 0.215, 0.490), 0.052), 0.05) };
        let bx0 = |z: f32| -0.25 - 0.20 * (z - 0.50); let back = { let z = p.z.clamp(0.45, 1.14); let hw = lerp(0.245, 0.205, smooth(0.5, 1.15, z)); let mut d = { let w = (v(p.x - bx0(p.z), p.y, p.z - 0.80)).abs() - v(0.058, hw, 0.35) + Vec3::splat(0.055); w.max(Vec3::ZERO).length() + w.max_element().min(0.) - 0.055 }; d += 0.020 * (-(a.y / 0.15).powi(4)).exp() * smooth(-0.02, 0.05, p.x - bx0(p.z)); smin(d, scap(a, v(bx0(0.56) + 0.045, 0.225, 0.56), v(bx0(0.98) + 0.035, 0.195, 0.98), 0.045), 0.06) };
        let head = sbox(p, v(-0.40, 0., 1.29), v(0.050, 0.130, 0.095), 0.048); let mut d = smin(cush, back, 0.025).min(head);
        for g in [(p.y.abs() - 0.155).abs()] { d += 0.006 * smooth(0.008, 0.0, g) * smooth(1.18, 1.12, p.z); } for z in [0.70f32, 0.98] { if p.x < -0.12 && p.z < 1.15 { d += 0.005 * smooth(0.007, 0.0, (p.z - z).abs()); } } if p.z < 0.56 && p.x > -0.15 { d += 0.005 * smooth(0.007, 0., (p.x - 0.14).abs()); }
        d += 0.0016 * ((p.x * 41. + p.y * 17.).sin() * (p.y * 37. + p.z * 23.).sin()) * smooth(0.0, 0.2, p.z - 0.4); d };
    let body = sdf(v(-0.55, -0.32, 0.33), v(0.36, 0.32, 1.42), 0.0085 / q, f);
    let mut st = Mesh::default(); for y in [-1f32, 1.] { for o in [0.149f32, 0.161] { let mut pts = vec![]; for k in 0..70 { let t = k as f32 / 69.; let z = lerp(0.60, 1.10, t); let mut x = 0.0; for _ in 0..50 { x -= f(v(x, y * o, z)).max(0.0002) * 0.8; } pts.push(v(x + 0.0006, y * o, z)); } st.add(tube(&pts, 0.0011, 5, false)); } }
    let mut ped = bx(-0.24, 0.22, -0.21, 0.21, 0.02, 0.30, 0.02); ped.add(bx(-0.26, 0.24, -0.23, 0.23, 0.0, 0.03, 0.008)); ped.add(bx(-0.27, 0.27, 0.235, 0.275, 0.30, 0.42, 0.018)); ped.add(bx(-0.27, 0.27, -0.275, -0.235, 0.30, 0.42, 0.018)); for y in [-0.055f32, 0.055] { ped.add(rod(v(-0.385, y, 1.12), v(-0.398, y, 1.24), 0.006)); }
    let sw = lathe(&[(0., 0.335), (0.19, 0.335), (0.20, 0.332), (0.20, 0.318), (0.17, 0.316), (0.17, 0.306), (0.21, 0.304), (0.21, 0.297), (0., 0.297)], 64).plus(bx(-0.22, 0.20, -0.19, 0.19, 0.336, 0.348, 0.003)); (body, st, ped, sw)
}

fn cab(s: &mut Scene, sh: &Shape, q: f32) {
    let (b, st, ped, sw) = seat(q); let z = 0.70; for (y, turn, part) in [(0.47f32, 0f32, "van"), (-0.46, 180., "swivel")] { let m = |k: &Mesh| k.clone().rot(Vec3::Z, turn).at(4.12 - if turn > 0. { 0.02 } else { 0. }, y, z); s.a(part, "cab", "leather", m(&b)); s.a(part, "cab", "stitch", m(&st)); s.a(part, "cab", "black", m(&ped)); if turn > 0. { s.a("swivel", "cab", "blacksteel", m(&sw)); } }
    let dash = sdf(v(4.52, -0.93, 0.95), v(5.30, 0.93, 1.66), 0.014 / q, |p| { let d = sbox(p, v(4.98, 0., 1.36), v(0.24, 0.90, 0.17), 0.08); let bin = scap(p, v(4.76, 0.22, 1.545), v(4.80, 0.76, 1.555), 0.075); let st = sbox(p, v(4.83, 0., 1.20), v(0.14, 0.20, 0.26), 0.05); let d = smin(smin(d, bin, 0.09), st, 0.08); d.max(-sbox(p, v(4.70, -0.52, 1.34), v(0.05, 0.24, 0.05), 0.02)).max(sh.d(p) + 0.03) }); s.a("van", "cab", "dash", dash);
    s.a("van", "cab", "screen", grid(2, 2, 1., 1., |u, w| v(4.655 + 0.02 * w, 0.13 - u * 0.26, 1.44 + w * 0.15)).plus(Mesh::default())); s.a("van", "cab", "black", bx(4.665, 4.70, -0.14, 0.14, 1.43, 1.60, 0.008));
    let c = v(4.555, 0.47, 1.42); let tilt = Quat::from_rotation_y((-62f32).to_radians()); let ring: Vec<Vec3> = (0..72).map(|k| { let a = k as f32 / 72. * TAU; c + tilt * v(0.185 * a.cos(), 0.185 * a.sin(), 0.) }).collect(); s.a("van", "cab", "leather", tube(&ring, 0.0155, 18, true)); let hub = sdf(v(-0.2, -0.2, -0.05), v(0.2, 0.2, 0.06), 0.006, |p| { let a = sbox(p, Vec3::ZERO, v(0.055, 0.075, 0.022), 0.02); let b = scap(p, v(0., -0.18, 0.), v(0., 0.18, 0.), 0.014).min(scap(p, v(-0.18, 0.02, 0.), v(0., 0.02, 0.), 0.012)).min(scap(p, v(-0.18, -0.02, 0.), v(0., -0.02, 0.), 0.012)); smin(a, b, 0.03) }); s.a("van", "cab", "black", hub.xf(Affine3A::from_rotation_translation(tilt, c))); s.a("van", "cab", "black", rod(c, c + v(0.35, 0., -0.14), 0.03));
    let card = sdf(v(3.7, -1.05, 0.60), v(5.35, 1.05, 1.52), 0.016 / q, |p| { let arm = 0.045 * (-((p.z - 1.17) / 0.055).powi(2)).exp() * smooth(4.75, 4.6, p.x) * smooth(4.0, 4.1, p.x); sh.d(p) + 0.050 + arm }).clip(|p| (p.x - 3.90).min(5.22 - p.x).min(1.40 + 0.10 * smooth(4.6, 5.0, p.x) - p.z).min(p.z - 0.66)).solid(0.01); s.a("van", "cab", "dash", card);
    for y in [-1f32, 1.] { s.a("van", "cab", "black", bx(4.40, 5.16, y * 0.80 - 0.16, y * 0.80 + 0.13, 0.66, 0.875, 0.05)); let w = sh.half(4.35, 1.05) - 0.055; s.a("van", "cab", "black", bx(4.08, 4.62, y * w - 0.035, y * w + 0.035, 0.80, 0.94, 0.02)); }
    s.a("van", "cab", "carpet", bx(3.88, 5.05, -0.86, 0.86, 0.66, 0.708, 0.01)); let lever = cable(&[v(4.70, 0.02, 1.10), v(4.62, 0.02, 1.18), v(4.60, 0.02, 1.26)], 0.010); s.a("van", "cab", "chrome", lever); s.a("van", "cab", "leather", lathe_at(&[(0., 0.05), (0.016, 0.045), (0.022, 0.025), (0.018, 0.)], 24, v(4.60, 0.02, 1.25), Vec3::Z)); let hl = sdf(v(3.6, -1.0, 2.05), v(4.6, 1.0, 2.80), 0.02 / q, |p| sh.d(p) + 0.045).clip(|p| (p.x - 3.84).min(4.24 - p.x).min(p.z - 2.24)).solid(0.012); s.a("van", "cab", "headliner", hl);
}
