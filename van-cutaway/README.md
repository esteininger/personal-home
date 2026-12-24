# Van cutaway

The model and stills behind ethan.dev/van/cutaway. The page itself is `content/van/cutaway.html`, put inside the site's header and styles by `scripts/python/build_van.py`; `index.html` here only redirects to it. It loads `van.glb`, `parts.json`, the light and the stills from this folder.

## How it is made

`vanforge/` is a Rust program that generates every part: the meshes, the baked colour, normal and roughness textures, and the printed labels. The duvet and dish towel are draped by a small cloth solver.

```bash
cd vanforge && cargo build --release
./target/release/vanforge van-hi.glb 1.0      # for stills, 4.7M triangles
./target/release/vanforge van-web.glb 0.42    # for the page: adaptive tessellation + lighter textures
npx gltfpack@0.24 -i van-web.glb -o ../van.glb -cc -kn -ke -km -vp 14 -vt 14
blender -b --factory-startup --python vf-render.py -- van-hi.glb goegap_4k.hdr out   # SHOTS=hero,rear,...
```

Any detail below 1.0 builds the web model (`src/web.rs`). Each mesh is simplified to a world-space error budget, 0.6 mm by default (`VF_ERR=0.0004` to tighten). Flat panels collapse to a few triangles while edges, fillets and silhouettes keep theirs. Tiling textures are halved to 512 px, maps that never vary (flat normals, constant roughness) become material factors, and identical images are stored once. At 0.42 that took the page model from 25.5 MB and 1.58M triangles to 9.5 MB and 593k. The stills build at 1.0 is unchanged.

Sky: "Goegap" from Poly Haven (CC0). Prices: ethan.dev/van/costs.

Sizes come from maker spec sheets where one was found; the rest are scaled from the build photos. Each part's record says which. The 148 in regular-length body and the solar panel version are assumptions.
