"""Renders the models in models.py into picture sheets the app draws from.

    python render.py            every sprite (some minutes)
    python render.py cog house  only those whose names start so, for a look
    python render.py --add cow  renders those named, not yet in the sheets, into
                                one more sheet and leaves the rest as they are

Needs Blender as a Python module: pip install bpy pillow numpy.
Writes crates/app/art/sheet*.png and crates/app/src/sheets.rs.
"""
import math
import os
import sys
import tempfile

import bpy
import numpy as np
from mathutils import Vector
from PIL import Image

import models as m
import textures

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
ELEVATION = math.radians(40)
SUN = Vector((-0.45, -0.38, 0.86)).normalized()
SAMPLES = 24


def jobs():
    """Every sprite as (name, pixels per unit, footprint width, build, turns)."""
    out = []
    # Tilted either way, to follow a street: heading k is (k - 3) * 22.5 degrees.
    house_turns = [(i - 3) * 22.5 for i in range(8)]
    for name, kw in m.HOUSES.items():
        out.append((name, 120, kw.get("w", 1.0), lambda kw=kw: m.house(**kw), house_turns))
    # Seen a little from one side, so that they stand in the round.
    one = [18.0]
    out += [
        ("headstone", 120, 0.6, m.headstone, one), ("gravecross", 120, 0.6, m.gravecross, one), ("gravenew", 120, 0.6, m.gravenew, one),
        ("church", 120, 2.0, m.church, one), ("church_brick", 120, 2.0, lambda: m.church(True), one),
        ("hall", 120, 2.0, m.hall, [10.0]),
        ("warehouse", 120, 1.35, m.warehouse, one), ("warehouse_brick", 120, 1.35, lambda: m.warehouse(True), one),
        ("bakery", 120, 1.3, m.bakery, one), ("weaver", 120, 1.4, m.weaver, one), ("salter", 120, 1.3, m.salter, one),
        ("furnace", 120, 1.35, m.furnace, one), ("smithy", 120, 1.3, m.smithy, one), ("workshop", 120, 1.4, m.workshop, one),
        ("barn", 120, 1.1, m.barn, [25.0]), ("mine", 120, 1.7, m.mine, [0.0]),
        ("woodcutter", 120, 1.5, m.woodcutter, [12.0]), ("trapper", 120, 1.4, m.trapper, [12.0]),
        ("fisher", 120, 1.4, m.fisher, [12.0]), ("pens", 90, 1.6, m.pens, [0.0]), ("sheep", 120, 0.3, m.sheep, [0.0, 180.0]),
        ("stall", 120, 0.85, m.stall, [0.0]), ("awning", 120, 0.85, lambda: m.stall(True), [0.0]),
        ("countinghouse", 120, 1.1, m.countinghouse, [8.0]), ("weighhouse", 120, 1.5, m.weighhouse, [8.0]),
        ("cornexchange", 120, 1.8, m.cornexchange, [8.0]), ("heap", 120, 0.6, m.heap, [0.0]),
        ("station", 120, 2.3, m.station, [6.0]), ("tilt", 120, 0.85, m.tilt, [0.0]), ("table", 120, 0.85, m.table, [0.0]), ("booth", 120, 0.85, m.booth, [0.0]),
        ("markethall", 120, 2.0, m.markethall, [8.0]),
        ("table_cloth", 120, 0.85, m.table_cloth, [0.0]), ("table_bread", 120, 0.85, m.table_bread, [0.0]),
        ("table_fish", 120, 0.85, m.table_fish, [0.0]), ("table_iron", 120, 0.85, m.table_iron, [0.0]),
        ("trestle_bare", 120, 0.85, m.trestle_bare, [0.0]), ("laundry", 120, 0.65, m.laundry, [0.0]),
        ("handcart", 120, 0.6, m.handcart, [18.0]), ("well_pump", 120, 0.45, m.well_pump, [18.0]),
        ("woodstack", 120, 0.55, m.woodstack, [12.0]), ("bench_pots", 120, 0.45, m.bench_pots, [0.0]),
        ("slipway", 110, 1.6, m.slipway, [18.0]),
        ("tower", 100, 0.7, m.tower, [0.0]), ("fountain", 100, 0.75, m.fountain, [0.0]),
        ("pier", 100, 2.0, m.pier, [0.0]), ("crane", 100, 0.6, m.crane, [0.0]),
        ("cargo", 100, 0.5, m.cargo_pile, [20.0]),
        ("wall", 100, 1.0, m.wall, [i * 22.5 for i in range(8)]),
    ]
    for k in range(3):
        out.append((f"oak{k}", 90, 0.7, lambda k=k: m.oak(k + 1), [0.0]))
        for season in ("blossom", "fall", "bare"):
            out.append((f"oak{k}_{season}", 90, 0.7, lambda k=k, s=season: m.oak(k + 1, s), [0.0]))
    for k in range(2):
        out.append((f"birch{k}", 90, 0.7, lambda k=k: m.birch(k + 1), [0.0]))
        for season in ("fall", "bare"):
            out.append((f"birch{k}_{season}", 90, 0.7, lambda k=k, s=season: m.birch(k + 1, s), [0.0]))
    for k in range(2):
        out.append((f"olive{k}", 90, 0.7, lambda k=k: m.olive(k + 1), [0.0]))
    out.append(("cypress", 90, 0.45, m.cypress, [0.0]))
    for k in range(2):
        out.append((f"pine{k}", 90, 0.65, lambda k=k: m.pine(k + 1), [0.0]))
    out.append(("stump", 90, 0.6, m.stump, [0.0]))
    for k in range(2):
        out.append((f"rocks{k}", 110, 0.6, lambda k=k: m.rocks(k + 2), [0.0]))
        out.append((f"reeds{k}", 110, 0.5, lambda k=k: m.reeds(k + 5), [0.0]))
    eighths = [i * 45.0 for i in range(8)]
    for k in range(4):
        for step, tag in enumerate(("a", "b")):
            build = lambda k=k, step=step: m.person(k, step)
            out.append((f"man{k}{tag}", 220, 0.2, build, eighths))
            out.append((f"man{k}{tag}_coat", 220, 0.2, build, eighths))
    both = [0.0, 180.0]
    out += [("cow", 120, 0.6, m.cow, both), ("pig", 160, 0.3, m.pig, both), ("goose", 200, 0.2, m.goose, both)]
    eight = [i * 45.0 for i in range(8)]
    out += [("plough", 110, 1.0, m.plough, eight), ("plough_horse", 110, 1.0, lambda: m.plough(True), eight)]
    out.append(("wheat", 90, 0.9, lambda: m.crops(4, "d8b044", 0.17), [0.0]))
    out.append(("greens", 90, 0.9, lambda: m.crops(9, "5c8c34", 0.11), [0.0]))
    for k in range(4):
        out.append((f"windmill{k}", 110, 0.9, lambda k=k: m.windmill(k * math.pi / 8), [0.0]))
    around = [i * 11.25 for i in range(32)]
    for loaded, tag in ((False, ""), (True, "_full")):
        out += [
            ("cart" + tag, 110, 1.4, lambda l=loaded: m.cart(l), around),
            ("mule" + tag, 110, 0.7, lambda l=loaded: m.mule(l), around),
            ("barge" + tag, 100, 1.8, lambda l=loaded: m.barge(l), around),
            ("steambarge" + tag, 100, 1.85, lambda l=loaded: m.steambarge(l), around),
            ("train" + tag, 100, 1.6, lambda l=loaded: m.train(l), around),
        ]
    out += [("cog", 110, 2.0, m.cog, around), ("fullrig", 110, 2.9, m.fullrig, around), ("steamer", 110, 3.0, m.steamer, around)]
    out += [("cog_moored", 110, 2.0, lambda: m.cog(True), around), ("fullrig_moored", 110, 2.9, lambda: m.fullrig(True), around)]
    # What stands still gathers snow in winter.
    moving = ("cow", "pig", "goose", "plough", "cart", "mule", "barge", "steambarge", "train", "cog", "fullrig", "steamer", "man", "sheep", "wheat", "greens", "windmill", "reeds", "laundry", "cog_moored", "fullrig_moored")
    out += [(f"{n}_snow", p, s, b, t) for n, p, s, b, t in out
            if not n.startswith(moving) and not n.endswith(("_blossom", "_fall")) and not (n.startswith(("oak", "birch")) and "_" not in n)]
    return out


def snow_only():
    """Keeps only the snow that would lie on what faces the sky."""
    white, away = bpy.data.materials.new("snow"), bpy.data.materials.new("away")
    white.use_nodes = True
    bsdf = white.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = (0.82, 0.86, 0.92, 1)
    bsdf.inputs["Roughness"].default_value = 0.9
    away.use_nodes = True
    nodes, links = away.node_tree.nodes, away.node_tree.links
    links.new(nodes.new("ShaderNodeHoldout").outputs[0], nodes["Material Output"].inputs["Surface"])
    bpy.context.view_layer.update()
    for ob in bpy.context.scene.collection.objects:
        if ob.type != "MESH":
            continue
        turn = ob.matrix_world.to_3x3()
        ob.data.materials.clear()
        ob.data.materials.append(away)
        ob.data.materials.append(white)
        for p in ob.data.polygons:
            p.material_index = 1 if (turn @ p.normal).normalized().z > 0.3 else 0


AFLOAT = ("cog", "fullrig", "steamer", "barge", "steambarge", "pier")


def stage():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m.reset_materials()
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = SAMPLES
    scene.cycles.use_denoising = True
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.view_settings.view_transform = "Standard"
    world = bpy.data.worlds.new("sky")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes["Background"]
    bg.inputs["Color"].default_value = (0.55, 0.68, 0.9, 1)
    bg.inputs["Strength"].default_value = 0.75
    sun = bpy.data.lights.new("sun", "SUN")
    sun.energy = 3.6
    sun.color = (1.0, 0.92, 0.78)
    sun.angle = math.radians(4)
    ob = bpy.data.objects.new("sun", sun)
    ob.rotation_euler = SUN.to_track_quat("Z", "Y").to_euler()
    scene.collection.objects.link(ob)


def render(name, ppu, build, turn, path):
    """Returns the picture and where the model's origin on the ground falls in it."""
    stage()
    build()
    scene = bpy.context.scene
    coat = name.endswith("_coat")
    if coat:
        # Only the parts in the trade's colour, where nothing hides them.
        for ob in scene.collection.objects:
            if ob.type == "MESH" and not ob.get("coat"):
                ob.is_holdout = True
    spin = bpy.data.objects.new("spin", None)
    scene.collection.objects.link(spin)
    for ob in list(scene.collection.objects):
        if ob.type == "MESH":
            ob.parent = spin
    spin.rotation_euler = (0, 0, math.radians(turn))
    bpy.context.view_layer.update()
    sin, cos = math.sin(ELEVATION), math.cos(ELEVATION)
    us, vs = [0.0], [0.0]
    for ob in scene.collection.objects:
        if ob.type != "MESH":
            continue
        for v in ob.data.vertices:
            p = ob.matrix_world @ v.co
            # The point, and where its shadow falls.
            drop = p - SUN * (max(p.z, 0) / SUN.z) * 0.85
            for q in (p, drop):
                us.append(q.x)
                vs.append(q.y * sin + q.z * cos)
    pad = 3 / ppu
    u0, u1, v0, v1 = min(us) - pad, max(us) + pad, min(vs) - pad, max(vs) + pad
    w, h = int((u1 - u0) * ppu) + 1, int((v1 - v0) * ppu) + 1
    uc, vc = (u0 + u1) / 2, (v0 + v1) / 2
    around = name.split("_")[0] in AFLOAT
    snow = name.endswith("_snow")
    if snow:
        snow_only()
    if not around and not coat and not snow:
        ground = m.mesh([(-6, -6, -0.001), (6, -6, -0.001), (6, 6, -0.001), (-6, 6, -0.001)], [(0, 1, 2, 3)], m.mat("808080"))
        ground.is_shadow_catcher = True
    cam = bpy.data.cameras.new("cam")
    cam.type = "ORTHO"
    cam.ortho_scale = max(w, h) / ppu
    eye = bpy.data.objects.new("cam", cam)
    scene.collection.objects.link(eye)
    target = Vector((uc, vc * sin, vc * cos))
    eye.location = target - Vector((0, cos, -sin)) * 30
    eye.rotation_euler = (math.radians(90) - ELEVATION, 0, 0)
    scene.camera = eye
    scene.render.resolution_x, scene.render.resolution_y = w, h
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)
    # The shadow catcher leaves a faint veil over the whole picture; lift it off.
    pixels = np.array(Image.open(path).convert("RGBA"))
    alpha = pixels[:, :, 3].astype(float)
    pixels[:, :, 3] = np.clip((alpha - 22) * 255 / (255 - 22), 0, 255).astype(np.uint8)
    pixels[pixels[:, :, 3] == 0] = 0
    picture = Image.fromarray(pixels)
    anchor = ((0 - (uc - w / ppu / 2)) * ppu, ((vc + h / ppu / 2) - 0) * ppu)
    return picture, anchor


def trim(picture, anchor):
    alpha = np.array(picture)[:, :, 3]
    ys, xs = np.nonzero(alpha > 6)
    box = (max(int(xs.min()) - 1, 0), max(int(ys.min()) - 1, 0), min(int(xs.max()) + 2, picture.width), min(int(ys.max()) + 2, picture.height))
    return picture.crop(box), (anchor[0] - box[0], anchor[1] - box[1])


def pack(sprites, width=2048):
    """Shelves, tallest first. Returns the sheets and where each sprite went."""
    sheets, places = [], {}
    x = y = shelf = 0
    sheet = Image.new("RGBA", (width, width))
    for key, pic in sorted(sprites.items(), key=lambda kv: -kv[1][0].height):
        im = pic[0]
        if x + im.width > width:
            x, y, shelf = 0, y + shelf + 2, 0
        if y + im.height > width:
            sheets.append(sheet.crop((0, 0, width, y)))
            sheet = Image.new("RGBA", (width, width))
            x = y = shelf = 0
        sheet.paste(im, (x, y))
        places[key] = (len(sheets), x, y, im.width, im.height)
        x += im.width + 2
        shelf = max(shelf, im.height)
    sheets.append(sheet.crop((0, 0, width, y + shelf)))
    return sheets, places


def append(sprites, meta):
    """One more sheet, holding these, and their lines at the end of the list."""
    source = os.path.join(ROOT, "crates", "app", "src", "sheets.rs")
    with open(source) as f:
        text = f.read()
    n = int(text.split("SHEETS: [&[u8]; ")[1].split("]")[0])
    sheets, places = pack(sprites)
    assert len(sheets) == 1 and not any(f'("{name}", {k},' in text for name, k in places), "already there, or too large"
    sheets[0].quantize(255, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.FLOYDSTEINBERG).save(
        os.path.join(ROOT, "crates", "app", "art", f"sheet{n}.png"), optimize=True)
    text = text.replace(f"SHEETS: [&[u8]; {n}]", f"SHEETS: [&[u8]; {n + 1}]")
    text = text.replace(f'sheet{n - 1}.png")]', f'sheet{n - 1}.png"), include_bytes!("../art/sheet{n}.png")]')
    lines = []
    for key in sorted(places):
        _, x, y, w, h = places[key]
        ax, ay = sprites[key][1]
        lines.append(f'    ("{key[0]}", {key[1]}, {n}, {x}, {y}, {w}, {h}, {ax:.1f}, {ay:.1f}, {meta[key]}.0),\n')
    head, tail = text.rsplit("];", 1)
    with open(source, "w") as f:
        f.write(head + "".join(lines) + "];" + tail)
    print("added sheet", n, sheets[0].size)


def main():
    only = sys.argv[1:]
    add = "--add" in only
    only = [o for o in only if o != "--add"]
    scratch = os.environ.get("ART_OUT") or tempfile.mkdtemp()
    os.makedirs(scratch, exist_ok=True)
    sprites, meta = {}, {}
    for name, ppu, span, build, turns in jobs():
        if only and not any(name.startswith(o) for o in only):
            continue
        for k, turn in enumerate(turns):
            key = (name, k)
            path = os.path.join(scratch, f"{name}_{k}.png")
            picture, anchor = render(name, ppu, build, turn, path)
            sprites[key] = trim(picture, anchor)
            meta[key] = ppu
        print("rendered", name, len(turns), flush=True)
    if add:
        append(sprites, meta)
        return
    if only:
        print("pictures in", scratch)
        return
    sheets, places = pack(sprites)
    art = os.path.join(ROOT, "crates", "app", "art")
    os.makedirs(art, exist_ok=True)
    for old in os.listdir(art):
        if old.startswith("sheet"):
            os.remove(os.path.join(art, old))
    for i, sheet in enumerate(sheets):
        # A palette of 255 colours keeps the download small.
        sheet.quantize(255, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.FLOYDSTEINBERG).save(
            os.path.join(art, f"sheet{i}.png"), optimize=True)
    textures.write(art)
    lines = ["// Written by tools/art/render.py. Do not edit by hand.", "",
             f"pub const SHEETS: [&[u8]; {len(sheets)}] = [" + ", ".join(f'include_bytes!("../art/sheet{i}.png")' for i in range(len(sheets))) + "];", "",
             "/// Name, heading, sheet, x, y, width, height, the ground point within it, and",
             "/// its pixels to one unit of the models.",
             "#[rustfmt::skip]",
             "pub const SPRITES: &[(&str, u8, u8, u16, u16, u16, u16, f32, f32, f32)] = &["]
    for key in sorted(places):
        sheet, x, y, w, h = places[key]
        ax, ay = sprites[key][1]
        lines.append(f'    ("{key[0]}", {key[1]}, {sheet}, {x}, {y}, {w}, {h}, {ax:.1f}, {ay:.1f}, {meta[key]}.0),')
    lines.append("];")
    with open(os.path.join(ROOT, "crates", "app", "src", "sheets.rs"), "w") as f:
        f.write("\n".join(lines) + "\n")
    print("sheets", [s.size for s in sheets])


if __name__ == "__main__":
    main()
