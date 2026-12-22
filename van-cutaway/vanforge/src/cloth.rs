//! A small position-based cloth solver, used to lay the duvet over the bed and to stuff the pillows.
use crate::mesh::*;
use glam::Vec3;
/// `f` is the collision distance; `inflate` pushes along normals. Edges longer than rest are pulled in.
pub fn drape<S: Fn(f32, f32) -> Vec3 + Sync, F: Fn(Vec3) -> f32>(nu: usize, nv: usize, size: (f32, f32), start: S, f: F, steps: usize, thick: f32, stiff: f32) -> Mesh {
    let mut m = grid(nu, nv, size.0, size.1, start); let w = nu + 1; let mut old = m.p.clone();
    let (dx, dy) = (size.0 / nu as f32, size.1 / nv as f32); let mut cons: Vec<(usize, usize, f32, f32)> = vec![];
    for y in 0..=nv { for x in 0..=nu { let k = y * w + x;
        if x < nu { cons.push((k, k + 1, dx, 1.)); } if y < nv { cons.push((k, k + w, dy, 1.)); }
        if x < nu && y < nv { let d = (dx * dx + dy * dy).sqrt(); cons.push((k, k + w + 1, d, 0.6)); cons.push((k + 1, k + w, d, 0.6)); }
        if x + 3 <= nu { cons.push((k, k + 3, dx * 3., stiff)); } if y + 3 <= nv { cons.push((k, k + 3 * w, dy * 3., stiff)); } } }
    for s in 0..steps {
        for k in 0..m.p.len() { let vel = (m.p[k] - old[k]) * 0.97; old[k] = m.p[k]; m.p[k] += vel.clamp_length_max(0.02) + Vec3::NEG_Z * 0.00045; }
        for _ in 0..14 { for &(a, b, r, st) in &cons { let d = m.p[b] - m.p[a]; let l = d.length().max(1e-6); let q = d * (0.5 * st * (l - r) / l); m.p[a] += q; m.p[b] -= q; } }
        let _ = s;
        for k in 0..m.p.len() { let d = f(m.p[k]) - thick; if d < 0. { let e = 0.002; let p = m.p[k];
            let g = v(f(p + Vec3::X * e) - f(p - Vec3::X * e), f(p + Vec3::Y * e) - f(p - Vec3::Y * e), f(p + Vec3::Z * e) - f(p - Vec3::Z * e)).normalize_or(Vec3::Z);
            m.p[k] -= g * d; old[k] = old[k].lerp(m.p[k], 0.6); } }
    }
    m.renormal(); m
}
