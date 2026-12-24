//! Materials, scene graph and the GLB writer.
use crate::{mesh::Mesh, tex::TexSet, web};
use glam::{Affine3A, Vec3};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Mat { pub col: Vec3, pub rough: f32, pub metal: f32, pub coat: f32, pub trans: f32, pub sheen: f32, pub emit: Vec3, pub emit_s: f32, pub tex: Option<usize>, pub tile: (f32, f32), pub bump: f32, pub emit_tex: bool }
impl Mat {
    pub fn new(r: f32, g: f32, b: f32, rough: f32, metal: f32) -> Self { Mat { col: Vec3::new(r, g, b), rough, metal, coat: 0., trans: 0., sheen: 0., emit: Vec3::ZERO, emit_s: 0., tex: None, tile: (1., 1.), bump: 1., emit_tex: false } }
    pub fn coat(mut self, c: f32) -> Self { self.coat = c; self }
    pub fn glass(mut self, t: f32) -> Self { self.trans = t; self }
    pub fn sheen(mut self, t: f32) -> Self { self.sheen = t; self }
    pub fn glow(mut self, c: Vec3, s: f32) -> Self { self.emit = c; self.emit_s = s; self }
}
pub struct Entry { pub part: String, pub layer: &'static str, pub mat: String, pub mesh: Mesh, pub inst: Vec<Affine3A> }
#[derive(Default)]
pub struct Scene { pub tex: Vec<TexSet>, pub mats: BTreeMap<String, Mat>, pub items: Vec<Entry>, /** web build: lighter textures */ pub web: bool }

impl Scene {
    pub fn mat(&mut self, n: &str, m: Mat) { self.mats.insert(n.into(), m); }
    /// Textured material: colour comes from the texture, so the factor is white.
    pub fn tmat(&mut self, n: &str, t: TexSet, tile: (f32, f32), mut m: Mat) { self.tex.push(t); m.tex = Some(self.tex.len() - 1); m.tile = tile; m.col = Vec3::ONE; m.rough = 1.; m.metal = 1.; self.mats.insert(n.into(), m); }
    pub fn a(&mut self, part: &str, layer: &'static str, mat: &str, mut m: Mesh) {
        m.orient(); assert!(self.mats.contains_key(mat), "no material {mat}"); if m.i.is_empty() { eprintln!("warning: empty mesh for {part}/{mat}"); return; }
        if let Some(e) = self.items.iter_mut().find(|e| e.part == part && e.layer == layer && e.mat == mat && e.inst.is_empty()) { e.mesh.add(m); return; }
        self.items.push(Entry { part: part.into(), layer, mat: mat.into(), mesh: m, inst: vec![] }); }
    pub fn many(&mut self, part: &str, layer: &'static str, mat: &str, mut m: Mesh, inst: Vec<Affine3A>) { m.orient(); assert!(self.mats.contains_key(mat), "no material {mat}"); self.items.push(Entry { part: part.into(), layer, mat: mat.into(), mesh: m, inst }); }

    pub fn write(&self, path: &str) -> std::io::Result<()> {
        let mut bin: Vec<u8> = vec![]; let (mut views, mut acc, mut meshes, mut nodes, mut images, mut textures) = (vec![], vec![], vec![], vec![], vec![], vec![]);
        let mut view = |bin: &mut Vec<u8>, d: &[u8], target: Option<u32>| -> usize { while bin.len() % 4 != 0 { bin.push(0); } let o = bin.len(); bin.extend_from_slice(d);
            let mut j = json!({"buffer":0,"byteOffset":o,"byteLength":d.len()}); if let Some(t) = target { j["target"] = json!(t); } views.push(j); views.len() - 1 };
        // tex_ids[t] = ([base, normal, orm] texture indices, roughness/metal factors when the ORM map was constant)
        let mut tex_ids: Vec<([Option<usize>; 3], Option<(f32, f32)>)> = vec![]; let mut seen: std::collections::HashMap<Vec<u8>, usize> = Default::default();
        for t in &self.tex { let t = if self.web { web::shrink(t, 1024) } else { TexSet { base: t.base.clone(), normal: t.normal.clone(), orm: t.orm.clone(), n: t.n } };
            let orm_k = if self.web { web::constant_orm(&t.orm) } else { None }; let drop_n = self.web && web::flat_normal(&t.normal);
            let mut ids = [None; 3]; for (k, (d, q)) in [(&t.base, 88u8), (&t.normal, 92), (&t.orm, 85)].iter().enumerate() { if d.is_empty() || (k == 1 && drop_n) || (k == 2 && orm_k.is_some()) { continue; }
            let mut o = vec![]; image::codecs::jpeg::JpegEncoder::new_with_quality(&mut o, *q).encode(d, t.n.0, t.n.1, image::ExtendedColorType::Rgb8).expect("jpeg");
            if let Some(&ti) = seen.get(&o) { ids[k] = Some(ti); continue; }
            let bv = view(&mut bin, &o, None); images.push(json!({"bufferView":bv,"mimeType":"image/jpeg"})); textures.push(json!({"source":images.len()-1,"sampler":0})); ids[k] = Some(textures.len() - 1); seen.insert(o, textures.len() - 1); } tex_ids.push((ids, orm_k)); }
        let names: Vec<&String> = self.mats.keys().collect();
        let mats: Vec<Value> = self.mats.iter().map(|(n, m)| { let mut pbr = json!({"baseColorFactor":[m.col.x,m.col.y,m.col.z,1.0],"roughnessFactor":m.rough,"metallicFactor":m.metal}); let mut j = json!({"name":n}); let mut ext = json!({});
            if let Some(t) = m.tex { let (i, k) = tex_ids[t]; if let Some((r, mt)) = k { pbr["roughnessFactor"] = json!(m.rough * r); pbr["metallicFactor"] = json!(m.metal * mt); } pbr["baseColorTexture"] = json!({"index":i[0]}); if let Some(o) = i[2] { pbr["metallicRoughnessTexture"] = json!({"index":o}); } if let Some(q) = i[1] { j["normalTexture"] = json!({"index":q,"scale":m.bump}); } if m.emit_tex { j["emissiveTexture"] = json!({"index":i[0]}); } }
            j["pbrMetallicRoughness"] = pbr; if m.emit_s > 0. { j["emissiveFactor"] = json!([m.emit.x,m.emit.y,m.emit.z]); ext["KHR_materials_emissive_strength"] = json!({"emissiveStrength":m.emit_s}); }
            if m.coat > 0. { ext["KHR_materials_clearcoat"] = json!({"clearcoatFactor":m.coat,"clearcoatRoughnessFactor":0.04}); } if m.trans > 0. { ext["KHR_materials_transmission"] = json!({"transmissionFactor":m.trans}); }
            if m.sheen > 0. { ext["KHR_materials_sheen"] = json!({"sheenColorFactor":[m.sheen,m.sheen,m.sheen],"sheenRoughnessFactor":0.5}); } if ext != json!({}) { j["extensions"] = ext; } j }).collect();
        for e in &self.items { let m = &e.mesh; let mt = &self.mats[&e.mat]; let yup = |p: &Vec3| [p.x, p.z, -p.y];
            let f = |it: Vec<[f32; 3]>| -> Vec<u8> { it.iter().flatten().flat_map(|x| x.to_le_bytes()).collect() };
            let pos: Vec<[f32; 3]> = m.p.iter().map(yup).collect(); let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]); for p in &pos { for k in 0..3 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); } }
            let nrm: Vec<[i8; 4]> = m.n.iter().map(|n| { let q = yup(&n.normalize_or(Vec3::Z)); [(q[0] * 127.) as i8, (q[1] * 127.) as i8, (q[2] * 127.) as i8, 0] }).collect(); let _ = &nrm;
            let bp = view(&mut bin, &f(pos), Some(34962)); let bn = view(&mut bin, &f(m.n.iter().map(|n| yup(&n.normalize_or(Vec3::Z))).collect()), Some(34962));
            let uv: Vec<u8> = m.uv.iter().flat_map(|u| [u.x / mt.tile.0, 1. - u.y / mt.tile.1]).flat_map(|x| x.to_le_bytes()).collect(); let bu = view(&mut bin, &uv, Some(34962));
            let bi = view(&mut bin, &m.i.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>(), Some(34963)); let a = acc.len(); let n = m.p.len();
            acc.push(json!({"bufferView":bp,"componentType":5126,"count":n,"type":"VEC3","min":lo,"max":hi})); acc.push(json!({"bufferView":bn,"componentType":5126,"count":n,"type":"VEC3"})); acc.push(json!({"bufferView":bu,"componentType":5126,"count":n,"type":"VEC2"})); acc.push(json!({"bufferView":bi,"componentType":5125,"count":m.i.len(),"type":"SCALAR"}));
            meshes.push(json!({"name":format!("{}.{}",e.part,e.mat),"primitives":[{"attributes":{"POSITION":a,"NORMAL":a+1,"TEXCOORD_0":a+2},"indices":a+3,"material":names.iter().position(|q| **q == e.mat)}]}));
            let ex = json!({"part":e.part,"layer":e.layer}); let base = json!({"name":format!("{}.{}",e.part,e.mat),"mesh":meshes.len()-1,"extras":ex});
            if e.inst.is_empty() { nodes.push(base.clone()); } for x in &e.inst { let c = |q: Vec3| [q.x, q.z, -q.y]; let q = |a: Vec3| Vec3::from(x.matrix3 * glam::Vec3A::from(a));
                let (cx, cy, cz, t) = (c(q(Vec3::X)), c(q(Vec3::Z)), c(q(Vec3::NEG_Y)), c(Vec3::from(x.translation))); let mut b = base.clone();
                b["matrix"] = json!([cx[0],cx[1],cx[2],0.0,cy[0],cy[1],cy[2],0.0,cz[0],cz[1],cz[2],0.0,t[0],t[1],t[2],1.0]); nodes.push(b); } }
        while bin.len() % 4 != 0 { bin.push(0); }
        let j = json!({"asset":{"version":"2.0","generator":"vanforge"},"scene":0,"scenes":[{"nodes":(0..nodes.len()).collect::<Vec<_>>()}],"nodes":nodes,"meshes":meshes,"accessors":acc,"bufferViews":views,"buffers":[{"byteLength":bin.len()}],"materials":mats,"images":images,"textures":textures,
            "samplers":[{"magFilter":9729,"minFilter":9987,"wrapS":10497,"wrapT":10497}],"extensionsUsed":["KHR_materials_clearcoat","KHR_materials_transmission","KHR_materials_sheen","KHR_materials_emissive_strength"]});
        let mut js = serde_json::to_vec(&j)?; while js.len() % 4 != 0 { js.push(b' '); }
        let mut out = vec![]; out.extend(b"glTF"); for x in [2u32, (28 + js.len() + bin.len()) as u32, js.len() as u32] { out.extend(x.to_le_bytes()); } out.extend(b"JSON"); out.extend(js); out.extend((bin.len() as u32).to_le_bytes()); out.extend(b"BIN\0"); out.extend(bin);
        std::fs::write(path, out)
    }
}
