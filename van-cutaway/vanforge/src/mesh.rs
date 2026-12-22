//! Mesh building blocks. Units are metres; UVs are metres too and are divided
//! by the material's tile size on export, so grain and weave stay true to scale.
use glam::{Affine3A, Vec2, Vec3};
use rayon::prelude::*;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Default)]
pub struct Mesh { pub p: Vec<Vec3>, pub n: Vec<Vec3>, pub uv: Vec<Vec2>, pub i: Vec<u32> }

pub fn v(x: f32, y: f32, z: f32) -> Vec3 { Vec3::new(x, y, z) }
pub fn v2(x: f32, y: f32) -> Vec2 { Vec2::new(x, y) }
pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0., 1.); t * t * (3. - 2. * t) }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// Texture coordinates for a point from its dominant normal axis.
pub fn box_uv(p: Vec3, n: Vec3) -> Vec2 {
    let a = n.abs();
    if a.z >= a.x && a.z >= a.y { v2(p.x, p.y) } else if a.y >= a.x { v2(p.x, p.z) } else { v2(p.y, p.z) }
}

impl Mesh {
    pub fn push(&mut self, p: Vec3, n: Vec3, uv: Vec2) -> u32 { self.p.push(p); self.n.push(n); self.uv.push(uv); self.p.len() as u32 - 1 }
    pub fn add(&mut self, o: Mesh) -> &mut Self {
        let b = self.p.len() as u32;
        self.p.extend(o.p); self.n.extend(o.n); self.uv.extend(o.uv); self.i.extend(o.i.iter().map(|i| i + b)); self
    }
    pub fn plus(mut self, o: Mesh) -> Self { self.add(o); self }
    pub fn xf(mut self, a: Affine3A) -> Self {
        let nm = a.matrix3.inverse().transpose();
        for p in &mut self.p { *p = a.transform_point3(*p); }
        for n in &mut self.n { *n = Vec3::from(nm * glam::Vec3A::from(*n)).normalize_or_zero(); }
        if a.matrix3.determinant() < 0. { for t in self.i.chunks_mut(3) { t.swap(1, 2); } }
        self
    }
    pub fn at(self, x: f32, y: f32, z: f32) -> Self { self.xf(Affine3A::from_translation(v(x, y, z))) }
    pub fn rot(self, axis: Vec3, deg: f32) -> Self { self.xf(Affine3A::from_axis_angle(axis, deg.to_radians())) }
    pub fn scale(self, s: Vec3) -> Self { self.xf(Affine3A::from_scale(s)) }
    pub fn flip_y(self) -> Self { self.scale(v(1., -1., 1.)) }
    pub fn swap_uv(mut self) -> Self { for u in &mut self.uv { *u = v2(u.y, u.x); } self }
    pub fn renormal(&mut self) {
        let mut n = vec![Vec3::ZERO; self.p.len()];
        for t in self.i.chunks(3) {
            let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let f = (self.p[b] - self.p[a]).cross(self.p[c] - self.p[a]);
            n[a] += f; n[b] += f; n[c] += f;
        }
        self.n = n.into_iter().map(|x| x.normalize_or(Vec3::Z)).collect();
    }
    /// Make every triangle wind the way its vertex normals point.
    pub fn orient(&mut self) { let (p, n) = (&self.p, &self.n); for t in self.i.chunks_mut(3) { let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize); if (p[b] - p[a]).cross(p[c] - p[a]).dot(n[a] + n[b] + n[c]) < 0. { t.swap(1, 2); } } }
    pub fn reuv(mut self) -> Self { for k in 0..self.p.len() { self.uv[k] = box_uv(self.p[k], self.n[k]); } self }

    /// Keep the part where f > 0, cutting triangles exactly along f = 0.
    pub fn clip<F: Fn(Vec3) -> f32 + Sync>(&self, f: F) -> Mesh {
        let d: Vec<f32> = self.p.par_iter().map(|&p| f(p)).collect();
        let mut o = Mesh::default();
        let mut keep: HashMap<u32, u32> = HashMap::new();
        let mut cut: HashMap<(u32, u32), u32> = HashMap::new();
        for t in self.i.chunks(3) {
            let mut poly: [u32; 4] = [0; 4]; let mut k = 0;
            for e in 0..3 {
                let (a, b) = (t[e], t[(e + 1) % 3]);
                let (da, db) = (d[a as usize], d[b as usize]);
                if da > 0. { poly[k] = *keep.entry(a).or_insert_with(|| o.push(self.p[a as usize], self.n[a as usize], self.uv[a as usize])); k += 1; }
                if (da > 0.) != (db > 0.) {
                    let key = (a.min(b), a.max(b));
                    poly[k] = *cut.entry(key).or_insert_with(|| {
                        let (a, b) = (key.0 as usize, key.1 as usize); let w = d[a] / (d[a] - d[b]);
                        o.push(self.p[a].lerp(self.p[b], w), self.n[a].lerp(self.n[b], w).normalize_or(Vec3::Z), self.uv[a].lerp(self.uv[b], w))
                    });
                    k += 1;
                }
            }
            if k >= 3 { o.i.extend([poly[0], poly[1], poly[2]]); }
            if k == 4 { o.i.extend([poly[0], poly[2], poly[3]]); }
        }
        o
    }
    /// (inside f<0, outside f>0)
    pub fn split<F: Fn(Vec3) -> f32 + Sync>(&self, f: F) -> (Mesh, Mesh) { (self.clip(|p| -f(p)), self.clip(&f)) }

    /// Give a skin thickness inwards. Returns (both faces, the exposed edge).
    pub fn thicken(&self, t: f32) -> (Mesh, Mesh) {
        let mut inner = self.clone();
        for k in 0..inner.p.len() { inner.p[k] -= inner.n[k] * t; inner.n[k] = -inner.n[k]; }
        for tr in inner.i.chunks_mut(3) { tr.swap(1, 2); }
        let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
        for tr in self.i.chunks(3) { for e in 0..3 { *edges.entry((tr[e], tr[(e + 1) % 3])).or_default() += 1; } }
        let mut rim = Mesh::default();
        for &(a, b) in edges.keys().filter(|(a, b)| !edges.contains_key(&(*b, *a))) {
            let (pa, pb) = (self.p[a as usize], self.p[b as usize]);
            let (qa, qb) = (pa - self.n[a as usize] * t, pb - self.n[b as usize] * t);
            let n = (qa - pa).cross(pb - pa).normalize_or_zero();
            let l = (pb - pa).length();
            let k = rim.push(pa, n, v2(0., 0.)); rim.push(qa, n, v2(0., t)); rim.push(qb, n, v2(l, t)); rim.push(pb, n, v2(l, 0.));
            rim.i.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
        }
        (self.clone().plus(inner), rim)
    }
    pub fn solid(self, t: f32) -> Mesh { let (a, b) = self.thicken(t); a.plus(b) }
}

/// Box with rounded edges.
pub fn rbox(a: Vec3, b: Vec3, r: f32) -> Mesh {
    let (c, h) = ((a + b) / 2., ((b - a) / 2.).abs());
    let r = r.min(h.min_element() * 0.98).max(1e-5);
    let seg = if r > 0.02 { 7 } else if r > 0.004 { 4 } else { 2 };
    let mut m = Mesh::default();
    for ax in 0..3 { for s in [-1f32, 1.] {
        let (ua, va) = ((ax + 1) % 3, (ax + 2) % 3);
        let line = |half: f32| -> Vec<f32> {
            let mut l: Vec<f32> = (0..=seg).map(|k| -half + r - r * ((seg - k) as f32 / seg as f32 * PI / 4.).tan()).collect();
            let q: Vec<f32> = l.iter().rev().map(|x| -x).collect(); l.extend(q); l };
        let (lu, lv) = (line(h[ua]), line(h[va]));
        let base = m.p.len() as u32;
        for &vv in &lv { for &uu in &lu {
            let mut q = Vec3::ZERO; q[ax] = s * h[ax]; q[ua] = uu; q[va] = vv;
            let core = q.clamp(-h + Vec3::splat(r), h - Vec3::splat(r));
            let n = (q - core).normalize(); let mut f = Vec3::ZERO; f[ax] = s;
            let p = core + n * r + c; m.push(p, n, box_uv(p, f));
        } }
        let w = lu.len() as u32;
        for y in 0..lv.len() as u32 - 1 { for x in 0..w - 1 {
            let k = base + y * w + x;
            if s > 0. { m.i.extend([k, k + 1, k + w + 1, k, k + w + 1, k + w]); } else { m.i.extend([k, k + w + 1, k + 1, k, k + w, k + w + 1]); }
        } }
    } }
    m
}
pub fn bx(x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32, r: f32) -> Mesh { rbox(v(x0, y0, z0), v(x1, y1, z1), r) }

/// Revolve (radius, height) pairs about Z. Corners sharper than ~35 degrees stay crisp.
pub fn lathe(prof: &[(f32, f32)], segs: usize) -> Mesh {
    let mut m = Mesh::default();
    let dir = |k: usize| { let (a, b) = (prof[k], prof[k + 1]); v2(b.1 - a.1, -(b.0 - a.0)).normalize_or_zero() };
    let mut run = 0.;
    for k in 0..prof.len() - 1 {
        let (a, b) = (prof[k], prof[k + 1]); let d = dir(k); let l = v2(b.0 - a.0, b.1 - a.1).length(); if l < 1e-7 { continue; }
        let na = if k > 0 && dir(k - 1).dot(d) > 0.8 { (dir(k - 1) + d).normalize() } else { d };
        let nb = if k + 2 < prof.len() && dir(k + 1).dot(d) > 0.8 { (dir(k + 1) + d).normalize() } else { d };
        let base = m.p.len() as u32; let rr = a.0.max(b.0);
        for s in 0..=segs { let t = s as f32 / segs as f32 * TAU; let (sn, cs) = t.sin_cos();
            m.push(v(a.0 * cs, a.0 * sn, a.1), v(na.x * cs, na.x * sn, na.y), v2(t * rr, run));
            m.push(v(b.0 * cs, b.0 * sn, b.1), v(nb.x * cs, nb.x * sn, nb.y), v2(t * rr, run + l)); }
        for s in 0..segs as u32 { let q = base + s * 2; m.i.extend([q, q + 2, q + 3, q, q + 3, q + 1]); }
        run += l;
    }
    m
}
/// Capped cylinder between two points, with a small edge radius.
pub fn rod(a: Vec3, b: Vec3, r: f32) -> Mesh {
    let l = (b - a).length(); let e = (r * 0.18).min(l * 0.2).min(0.003);
    let s = if r < 0.004 { 10 } else if r < 0.03 { 24 } else { 56 };
    lathe(&[(0., 0.), (r - e, 0.), (r - e * 0.3, e * 0.3), (r, e), (r, l - e), (r - e * 0.3, l - e * 0.3), (r - e, l), (0., l)], s)
        .xf(Affine3A::from_rotation_translation(glam::Quat::from_rotation_arc(Vec3::Z, (b - a).normalize()), a))
}
/// Lathe placed with its axis along `d` starting at `o`.
pub fn lathe_at(prof: &[(f32, f32)], segs: usize, o: Vec3, d: Vec3) -> Mesh {
    lathe(prof, segs).xf(Affine3A::from_rotation_translation(glam::Quat::from_rotation_arc(Vec3::Z, d.normalize()), o))
}

/// Sweep a circle along a path.
pub fn tube(path: &[Vec3], r: f32, sides: usize, closed: bool) -> Mesh {
    let n = path.len(); let mut m = Mesh::default();
    let tan = |i: usize| -> Vec3 { let (a, b) = if closed { ((i + n - 1) % n, (i + 1) % n) } else { (i.saturating_sub(1), (i + 1).min(n - 1)) }; (path[b] - path[a]).normalize_or(Vec3::X) };
    let mut nrm = tan(0).any_orthonormal_vector(); let mut run = 0.;
    let rings = if closed { n + 1 } else { n };
    for k in 0..rings {
        let i = k % n; let t = tan(i); nrm = (nrm - t * nrm.dot(t)).normalize_or(t.any_orthonormal_vector()); let bn = t.cross(nrm);
        if k > 0 { run += (path[i] - path[(k - 1) % n]).length(); }
        for s in 0..=sides { let a = s as f32 / sides as f32 * TAU; let d = nrm * a.cos() + bn * a.sin(); m.push(path[i] + d * r, d, v2(run, a * r)); }
    }
    let w = sides as u32 + 1;
    for k in 0..rings as u32 - 1 { for s in 0..sides as u32 { let q = k * w + s; m.i.extend([q, q + w, q + w + 1, q, q + w + 1, q + 1]); } }
    if !closed { for (i, s) in [(0usize, -1f32), (n - 1, 1.)] {
        let t = tan(i) * s; let c = m.push(path[i], t, Vec2::ZERO); let ring = if i == 0 { 0 } else { (n as u32 - 1) * w }; let b = m.p.len() as u32;
        for q in 0..w { let p = m.p[(ring + q) as usize]; m.push(p, t, Vec2::ZERO); }
        for q in 0..w - 1 { if s > 0. { m.i.extend([c, b + q, b + q + 1]); } else { m.i.extend([c, b + q + 1, b + q]); } } } }
    m
}
/// Catmull-Rom through control points.
pub fn spline(c: &[Vec3], per: usize) -> Vec<Vec3> {
    let g = |i: i32| c[i.clamp(0, c.len() as i32 - 1) as usize]; let mut o = vec![];
    for k in 0..c.len() as i32 - 1 { let (a, b, d, e) = (g(k - 1), g(k), g(k + 1), g(k + 2));
        for s in 0..per { let t = s as f32 / per as f32; let (t2, t3) = (t * t, t * t * t);
            o.push(0.5 * (2. * b + (d - a) * t + (2. * a - 5. * b + 4. * d - e) * t2 + (3. * b - a - 3. * d + e) * t3)); } }
    o.push(*c.last().unwrap()); o
}
pub fn cable(c: &[Vec3], r: f32) -> Mesh { tube(&spline(c, 10), r, 12, false) }

/// Height-field style patch over [0,1]^2.
pub fn grid<F: Fn(f32, f32) -> Vec3 + Sync>(nu: usize, nv: usize, su: f32, sv: f32, f: F) -> Mesh {
    let mut m = Mesh::default(); let w = nu + 1;
    m.p = (0..w * (nv + 1)).into_par_iter().map(|k| f((k % w) as f32 / nu as f32, (k / w) as f32 / nv as f32)).collect();
    m.uv = (0..w * (nv + 1)).map(|k| v2((k % w) as f32 / nu as f32 * su, (k / w) as f32 / nv as f32 * sv)).collect();
    for y in 0..nv { for x in 0..nu { let k = (y * w + x) as u32; let w = w as u32; m.i.extend([k, k + 1, k + w + 1, k, k + w + 1, k + w]); } }
    m.renormal(); m
}

// ---- 2D distance helpers
pub fn rrect(p: Vec2, c: Vec2, h: Vec2, r: f32) -> f32 { let q = (p - c).abs() - h + Vec2::splat(r); q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.) - r }
pub fn poly(p: Vec2, pts: &[(f32, f32)]) -> f32 {
    let n = pts.len(); let mut d = f32::MAX; let mut s = 1.; let mut j = n - 1;
    for i in 0..n { let (a, b) = (v2(pts[i].0, pts[i].1), v2(pts[j].0, pts[j].1)); let (e, w) = (b - a, p - a);
        d = d.min((w - e * (w.dot(e) / e.length_squared()).clamp(0., 1.)).length_squared());
        let c = [p.y >= a.y, p.y < b.y, e.x * w.y > e.y * w.x]; if c == [true; 3] || c == [false; 3] { s = -s; } j = i; }
    s * d.sqrt()
}
// ---- 3D distance helpers
pub fn smin(a: f32, b: f32, k: f32) -> f32 { let h = (k - (a - b).abs()).max(0.) / k; a.min(b) - h * h * k * 0.25 }
pub fn smax(a: f32, b: f32, k: f32) -> f32 { -smin(-a, -b, k) }
pub fn sbox(p: Vec3, c: Vec3, h: Vec3, r: f32) -> f32 { let q = (p - c).abs() - h + Vec3::splat(r); q.max(Vec3::ZERO).length() + q.max_element().min(0.) - r }
pub fn scap(p: Vec3, a: Vec3, b: Vec3, r: f32) -> f32 { let (w, e) = (p - a, b - a); (w - e * (w.dot(e) / e.length_squared()).clamp(0., 1.)).length() - r }

/// Flat plate in the XY plane from a 2D distance function (negative inside), z in [-t, 0].
pub fn plate<F: Fn(Vec2) -> f32 + Sync>(a: Vec2, b: Vec2, step: f32, t: f32, f: F) -> Mesh {
    let (nu, nv) = ((((b.x - a.x) / step).ceil() as usize).max(2), (((b.y - a.y) / step).ceil() as usize).max(2));
    let g = grid(nu, nv, 1., 1., |s, q| v(lerp(a.x, b.x, s), lerp(a.y, b.y, q), 0.));
    let mut m = g.clip(|p| -f(v2(p.x, p.y))); for k in 0..m.p.len() { m.uv[k] = v2(m.p[k].x, m.p[k].y); m.n[k] = Vec3::Z; }
    m.solid(t)
}
/// Turn an XY plate to stand in XZ facing -Y (outward normal -Y), y = `y`.
pub fn stand(m: Mesh, y: f32) -> Mesh { m.rot(Vec3::X, 90.).at(0., y, 0.) }

/// Mesh a signed distance function with surface nets, then pull every vertex onto the surface.
pub fn sdf<F: Fn(Vec3) -> f32 + Sync>(a: Vec3, b: Vec3, h: f32, f: F) -> Mesh {
    let n = ((b - a) / h).ceil().as_uvec3() + glam::UVec3::splat(2); let (nx, ny, nz) = (n.x as usize, n.y as usize, n.z as usize);
    let pos = |x: usize, y: usize, z: usize| a + (v(x as f32, y as f32, z as f32) - Vec3::splat(0.5)) * h;
    let val: Vec<f32> = (0..nx * ny * nz).into_par_iter().map(|k| f(pos(k % nx, k / nx % ny, k / (nx * ny)))).collect();
    let id = |x: usize, y: usize, z: usize| x + nx * (y + ny * z);
    let cells: Vec<(usize, Vec3)> = (0..nz - 1).into_par_iter().flat_map_iter(|z| {
        let (val, id) = (&val, &id); let mut o = vec![];
        for y in 0..ny - 1 { for x in 0..nx - 1 {
            let c: [f32; 8] = std::array::from_fn(|k| val[id(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2))]);
            let neg = c.iter().filter(|&&q| q < 0.).count(); if neg == 0 || neg == 8 { continue; }
            let (mut s, mut w) = (Vec3::ZERO, 0.);
            for i in 0..8usize { for bit in [1usize, 2, 4] { let j = i | bit; if j != i && (c[i] < 0.) != (c[j] < 0.) {
                let t = c[i] / (c[i] - c[j]); let q = |k: usize| v((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32); s += q(i).lerp(q(j), t); w += 1.; } } }
            o.push((id(x, y, z), pos(x, y, z) + s / w * h));
        } } o }).collect();
    let idx: HashMap<usize, u32> = cells.iter().enumerate().map(|(k, c)| (c.0, k as u32)).collect();
    let e = h * 0.25;
    let grad = |p: Vec3| v(f(p + Vec3::X * e) - f(p - Vec3::X * e), f(p + Vec3::Y * e) - f(p - Vec3::Y * e), f(p + Vec3::Z * e) - f(p - Vec3::Z * e)) / (2. * e);
    let pn: Vec<(Vec3, Vec3)> = cells.par_iter().map(|c| { let mut p = c.1;
        for _ in 0..3 { let g = grad(p); let l = g.length_squared().max(0.05); p -= (g * (f(p) / l)).clamp_length_max(h * 0.4); }
        (p, grad(p).normalize_or(Vec3::Z)) }).collect();
    let mut m = Mesh::default();
    for (p, n) in pn { m.push(p, n, box_uv(p, n)); }
    for &(k, _) in &cells { let (x, y, z) = (k % nx, k / nx % ny, k / (nx * ny)); let s0 = val[k] < 0.;
        for ax in 0..3 { let q = [x, y, z]; let (u, w) = ((ax + 1) % 3, (ax + 2) % 3); if q[u] == 0 || q[w] == 0 { continue; }
            let mut e = q; e[ax] += 1; let s1 = val[id(e[0], e[1], e[2])] < 0.; if s0 == s1 { continue; }
            let c = |du: usize, dw: usize| { let mut r = q; r[u] -= du; r[w] -= dw; idx.get(&id(r[0], r[1], r[2])).copied() };
            if let (Some(a), Some(b), Some(c2), Some(d)) = (c(0, 0), c(1, 0), c(1, 1), c(0, 1)) {
                if s0 { m.i.extend([a, b, c2, a, c2, d]); } else { m.i.extend([a, c2, b, a, d, c2]); } } } }
    m
}
