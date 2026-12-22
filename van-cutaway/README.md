# Van cutaway

`index.html` is an explorable cutaway of the van at ethan.dev/van. Click a part for what it does, what it cost, its size and where those numbers came from. Serve the folder over http; it fetches `van.glb`, `parts.json` and the sky.

## How it is made

`vanforge/` is a Rust program that generates every part: the meshes, the baked colour, normal and roughness textures, and the printed labels. The duvet and dish towel are draped by a small cloth solver.

```bash
cd vanforge && cargo build --release
./target/release/vanforge van-hi.glb 1.0      # for stills, 4.7M triangles
./target/release/vanforge van-web.glb 0.42    # for the page
npx gltfpack@0.24 -i van-web.glb -o ../van.glb -cc -kn -ke -km -vp 14 -vt 14
blender -b --factory-startup --python vf-render.py -- van-hi.glb goegap_4k.hdr out   # SHOTS=hero,rear,...
```

Sky: "Goegap" from Poly Haven (CC0). Prices: ethan.dev/van/costs.

Sizes come from maker spec sheets where one was found; the rest are scaled from the build photos. Each part's record says which. The 148 in regular-length body and the solar panel version are assumptions.
