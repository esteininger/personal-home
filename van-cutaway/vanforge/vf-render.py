"""Light and photograph the Rust-made van. blender -b --factory-startup --python vf-render.py -- GLB HDR OUTDIR"""
import bpy, math, os, sys
from mathutils import Vector
glb, hdr, out = sys.argv[sys.argv.index("--")+1:][:3]
os.makedirs(out, exist_ok=True); E = os.environ.get
for o in list(bpy.data.objects): bpy.data.objects.remove(o, do_unlink=True)
bpy.ops.import_scene.gltf(filepath=glb)
sc = bpy.context.scene
for m in bpy.data.materials:
    if not m.node_tree: continue
    b = m.node_tree.nodes.get("Principled BSDF")
    if not b: continue
    if m.name in ("sheet","pillow","duvet","towel"): b.inputs["Subsurface Weight"].default_value = 0.0
    if m.name in ("tank","whitep"): b.inputs["Subsurface Weight"].default_value = 0.25; b.inputs["Subsurface Scale"].default_value = 0.01
# ground: displaced sand
bpy.ops.mesh.primitive_grid_add(x_subdivisions=700, y_subdivisions=700, size=140); g = bpy.context.object
tex = bpy.data.textures.new("d","CLOUDS"); tex.noise_scale = 2.2
d = g.modifiers.new("d","DISPLACE"); d.texture = tex; d.strength = 0.10; d.mid_level = 0.55; d.texture_coords = "GLOBAL"
gm = bpy.data.materials.new("sand"); gm.use_nodes = True; nt = gm.node_tree; b = nt.nodes["Principled BSDF"]; b.inputs["Roughness"].default_value = 0.95; b.inputs["Specular IOR Level"].default_value = 0.2
tc = nt.nodes.new("ShaderNodeTexCoord")
def noise(s, det=10): n = nt.nodes.new("ShaderNodeTexNoise"); n.inputs["Scale"].default_value = s; n.inputs["Detail"].default_value = det; nt.links.new(tc.outputs["Object"], n.inputs["Vector"]); return n
a, f = noise(0.7), noise(60, 6); r = nt.nodes.new("ShaderNodeValToRGB"); r.color_ramp.elements[0].position = .3; r.color_ramp.elements[0].color = (.13,.080,.044,1); r.color_ramp.elements[1].position = .72; r.color_ramp.elements[1].color = (.27,.175,.10,1)
mx = nt.nodes.new("ShaderNodeMix"); mx.data_type = "FLOAT"; mx.inputs[0].default_value = .35; nt.links.new(a.outputs["Fac"], mx.inputs[2]); nt.links.new(f.outputs["Fac"], mx.inputs[3]); nt.links.new(mx.outputs[0], r.inputs["Fac"]); nt.links.new(r.outputs["Color"], b.inputs["Base Color"])
bp = nt.nodes.new("ShaderNodeBump"); bp.inputs["Strength"].default_value = .7; bp.inputs["Distance"].default_value = .02; nt.links.new(f.outputs["Fac"], bp.inputs["Height"]); nt.links.new(bp.outputs["Normal"], b.inputs["Normal"]); g.data.materials.append(gm)
for p in g.data.polygons: p.use_smooth = True
# scattered stones
import random; random.seed(4); bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=3, radius=1); st = bpy.context.object; rm = bpy.data.materials.new("stone"); rm.use_nodes = True; rm.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (.24,.19,.15,1); rm.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = .9; st.data.materials.append(rm)
dm = st.modifiers.new("d","DISPLACE"); t2 = bpy.data.textures.new("s","VORONOI"); t2.noise_scale = .9; dm.texture = t2; dm.strength = .5; bpy.context.view_layer.objects.active = st; bpy.ops.object.modifier_apply(modifier="d"); st.location.z = -9
for k in range(900):
    x, y = random.gauss(2.5, 7), random.gauss(0, 7)
    if -1.2 < x < 7 and abs(y) < 1.5: continue
    o = bpy.data.objects.new("st", st.data); s = .008 + .045 * random.random()**4; o.scale = (s*random.uniform(.8,1.6), s, s*.6); o.location = (x, y, .0); o.rotation_euler = (random.random(), random.random(), random.random()*6); sc.collection.objects.link(o)
w = bpy.data.worlds.new("w"); sc.world = w; w.use_nodes = True; n = w.node_tree; e = n.nodes.new("ShaderNodeTexEnvironment"); e.image = bpy.data.images.load(hdr); mp = n.nodes.new("ShaderNodeMapping"); c = n.nodes.new("ShaderNodeTexCoord"); n.links.new(c.outputs["Generated"], mp.inputs["Vector"]); n.links.new(mp.outputs["Vector"], e.inputs["Vector"]); n.links.new(e.outputs["Color"], n.nodes["Background"].inputs["Color"]); mp.inputs["Rotation"].default_value[2] = math.radians(float(E("SUNROT","0"))); n.nodes["Background"].inputs["Strength"].default_value = float(E("ENV","1.0"))
fill = bpy.data.objects.new("cabin", bpy.data.lights.new("cabin","AREA")); fill.data.energy = float(E("FILL","18")); fill.data.shape = "RECTANGLE"; fill.data.size = 3; fill.data.size_y = .7; fill.data.color = (1,.86,.70); fill.location = (1.9, 0, 2.64); sc.collection.objects.link(fill); fill.visible_camera = False
lamp = bpy.data.objects.new("lamp", bpy.data.lights.new("lamp","AREA")); lamp.data.size = .55; lamp.data.color = (1,.93,.84); sc.collection.objects.link(lamp); lamp.visible_camera = False
sc.render.engine = "CYCLES"; pr = bpy.context.preferences.addons["cycles"].preferences; pr.compute_device_type = "METAL"; pr.get_devices(); [setattr(x,"use",x.type=="METAL") for x in pr.devices]; sc.cycles.device = "GPU"; sc.cycles.samples = int(E("SAMPLES","64")); sc.cycles.use_denoising = True; sc.cycles.max_bounces = 10; sc.cycles.transmission_bounces = 10; sc.render.threads_mode = "FIXED"; sc.render.threads = 6
RX = int(E("RES","1100")); sc.render.resolution_x = RX; sc.render.resolution_y = int(RX*.62); sc.view_settings.view_transform = "AgX"; sc.view_settings.look = "AgX - Medium High Contrast"; sc.view_settings.exposure = float(E("EXPO","0")); sc.render.image_settings.file_format = "JPEG"; sc.render.image_settings.quality = 93
cam = bpy.data.objects.new("c", bpy.data.cameras.new("c")); sc.collection.objects.link(cam); sc.camera = cam
SH = {"hero":((2.0,-7.6,2.15),(2.75,0,1.33),38,9,()),"front":((9.8,-5.0,1.75),(3.0,0,1.25),45,9,()),"rear":((-4.3,-.25,1.62),(1,0,1.42),34,9,()),"galley":((2.35,-1.55,1.95),(3.12,.5,1.52),24,5.6,()),"battery":((.62,-.42,1.42),(.78,.62,1.02),28,5.6,("tubs","bikes","fork-mounts")),"garage":((-.95,-.75,1.45),(.95,.05,1.05),30,5.6,()),"desk":((2.45,-1.15,1.95),(3.72,-.40,1.42),26,5.6,()),"bed":((3.35,-.62,2.22),(1.1,.12,1.70),24,5.6,()),"roof":((-1.6,-4.2,5.3),(2.1,.1,2.72),40,8,()),"bike":((1.75,-1.25,1.28),(.62,.22,1.10),26,5.6,("tubs","water-tank","pump","accumulator","filter","toilet","bed-frame","net","rear-shower")),"top":((1.95,0,11.5),(1.95,0,0),0,0,("ROOF",))}
for k in E("SHOTS","hero").split(","):
    p, t, lens, fs, hide = SH[k]; cam.location = p; dv = Vector(t)-Vector(p); cam.rotation_euler = dv.to_track_quat("-Z","Y").to_euler()
    if lens: cam.data.type = "PERSP"; cam.data.lens = lens; cam.data.dof.use_dof = True; cam.data.dof.focus_distance = dv.length; cam.data.dof.aperture_fstop = fs
    else: cam.data.type = "ORTHO"; cam.data.ortho_scale = 7.2; cam.rotation_euler = (0,0,0); cam.data.dof.use_dof = False
    hid = [o for o in bpy.data.objects if o.get("part") in hide or ("ROOF" in hide and (o.get("layer") in ("roof","shell","layers") or o.get("part") in ("ceiling","lights","fan","shelf")))]
    for o in hid: o.hide_render = True
    fill.hide_render = "ROOF" in hide
    lamp.hide_render = k not in ("battery","garage","bed","bike","desk","galley","rear"); lamp.location = {"battery":(.55,-.15,1.50),"garage":(-.9,.3,1.7),"bed":(3.3,-.3,2.55),"bike":(1.5,-1.0,1.9),"desk":(2.5,-.3,2.5),"galley":(2.6,-.9,2.5),"rear":(-1.9,.2,1.9)}.get(k,(0,0,0)); lamp.data.energy = {"battery":7,"garage":26,"bed":10,"bike":16,"desk":20,"galley":9,"rear":75}.get(k,0); lamp.rotation_euler = (Vector(t)-lamp.location).to_track_quat("-Z","Y").to_euler(); sc.render.filepath = os.path.join(out, k+".jpg"); bpy.ops.render.render(write_still=True)
    for o in hid: o.hide_render = False
    print("RENDERED", k, flush=True)
if E("SAVE"): bpy.ops.file.pack_all(); bpy.ops.wm.save_as_mainfile(filepath=E("SAVE"), compress=True)
