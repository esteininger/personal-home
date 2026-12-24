//! The web build: adaptive tessellation and lighter textures.
//!
//! Every generator meshes at a fixed step (surface nets on a uniform grid, plates cut from a
//! grid), so a flat door panel gets as many triangles as a curved fender. `simplify` gives each
//! mesh a world-space error budget instead: triangles on flat or gently curved areas collapse,
//! and edges, fillets and silhouettes keep the vertices they need. Shading normals count toward
//! the error, so a surface keeps its shape in the light as well as in outline.
use crate::{mesh::Mesh, tex::TexSet};
use meshopt::SimplifyOptions;

/// Simplify `m` in place so no surface moves more than `err` metres.
pub fn simplify(m: &mut Mesh, err: f32) {
    if m.i.len() < 3 * 48 { return; }
    let pos: Vec<[f32; 3]> = m.p.iter().map(|p| p.to_array()).collect();
    let nrm: Vec<f32> = m.n.iter().flat_map(|n| n.to_array()).collect();
    let lock = vec![false; m.p.len()];
    // Positions are normalised to the mesh extent inside meshoptimizer, so a normal weight is
    // relative to a unit-sized mesh; this keeps creases and keeps smooth curves smooth.
    let idx = meshopt::simplify_with_attributes_and_locks_decoder(&m.i, &pos, &nrm, &[0.02; 3], 12, &lock, 0, err, SimplifyOptions::ErrorAbsolute, None);
    if idx.len() >= m.i.len() { return; }
    let mut remap = vec![u32::MAX; m.p.len()];
    let mut o = Mesh::default();
    for &k in &idx { let k = k as usize; if remap[k] == u32::MAX { remap[k] = o.push(m.p[k], m.n[k], m.uv[k]); } o.i.push(remap[k]); }
    *m = o;
}

/// Halve a texture whose short side is at least `min` pixels. Tiling textures repeat every few
/// centimetres, so at page distance a 512 tile shows the same grain as a 1024 one.
pub fn shrink(t: &TexSet, min: u32) -> TexSet {
    let (w, h) = t.n; if w.min(h) < min || w % 2 == 1 || h % 2 == 1 { return TexSet { base: t.base.clone(), normal: t.normal.clone(), orm: t.orm.clone(), n: t.n }; }
    let (w2, h2) = (w / 2, h / 2);
    let half = |d: &[u8], normal: bool| -> Vec<u8> { if d.is_empty() { return vec![]; }
        let mut o = Vec::with_capacity((w2 * h2 * 3) as usize);
        for y in 0..h2 { for x in 0..w2 {
            let mut s = [0f32; 3];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let i = (((y * 2 + dy) * w + x * 2 + dx) * 3) as usize; for c in 0..3 { s[c] += d[i + c] as f32 / 4.; } }
            if normal { let v = glam::Vec3::new(s[0], s[1], s[2]) / 127.5 - 1.; let v = v.normalize_or(glam::Vec3::Z) * 0.5 + 0.5; s = [v.x * 255., v.y * 255., v.z * 255.]; }
            o.extend(s.map(|c| c.round().clamp(0., 255.) as u8));
        } }
        o };
    TexSet { base: half(&t.base, false), normal: half(&t.normal, true), orm: half(&t.orm, false), n: (w2, h2) }
}

/// A normal map that is flat everywhere does nothing but cost bytes.
pub fn flat_normal(d: &[u8]) -> bool { !d.is_empty() && d.chunks(3).all(|p| p[0].abs_diff(128) <= 2 && p[1].abs_diff(128) <= 2 && p[2] >= 250) }

/// Roughness and metalness that never vary are better as material factors. Returns them.
pub fn constant_orm(d: &[u8]) -> Option<(f32, f32)> {
    let (r, m) = (d.get(1)?, d.get(2)?);
    d.chunks(3).all(|p| p[1].abs_diff(*r) <= 1 && p[2].abs_diff(*m) <= 1).then(|| (*r as f32 / 255., *m as f32 / 255.))
}
