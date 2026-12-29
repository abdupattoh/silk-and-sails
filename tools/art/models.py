"""Our own low-poly models, built in code. One Blender unit is about a house's width.

Houses face -y (towards the viewer). Ships and carts head along +x.
Each function adds objects to the current scene.
"""
import math
import random

import bmesh
import bpy
from mathutils import Matrix, Vector

_mats = {}


def rgb(hexa):
    def lin(c):
        c = int(c, 16) / 255
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    return (lin(hexa[0:2]), lin(hexa[2:4]), lin(hexa[4:6]), 1.0)


def mat(colour, kind="plain", rough=0.85):
    """A material. `kind` picks the grain: plain, tiles, planks, stone, thatch, cloth."""
    key = (colour, kind, rough)
    if key in _mats:
        return _mats[key]
    m = bpy.data.materials.new(f"{kind}-{colour}")
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    bsdf = nodes["Principled BSDF"]
    bsdf.inputs["Roughness"].default_value = rough
    base = rgb(colour)
    dark = tuple(c * 0.55 for c in base[:3]) + (1.0,)
    light = tuple(min(1, c * 1.35) for c in base[:3]) + (1.0,)
    geo = nodes.new("ShaderNodeTexCoord")
    mapping = nodes.new("ShaderNodeMapping")
    links.new(geo.outputs["Object"], mapping.inputs["Vector"])
    ramp = nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].color = dark
    ramp.color_ramp.elements[1].color = light
    ramp.color_ramp.elements.new(0.5).color = base
    def calc(op, a, b=None):
        n = nodes.new("ShaderNodeMath")
        n.operation = op
        for k, v in enumerate((a, b)):
            if isinstance(v, (int, float)):
                n.inputs[k].default_value = v
            elif v is not None:
                links.new(v, n.inputs[k])
        return n.outputs[0]

    def blotches(scale, low, high):
        n = nodes.new("ShaderNodeTexNoise")
        links.new(mapping.outputs["Vector"], n.inputs["Vector"])
        n.inputs["Scale"].default_value = scale
        n.inputs["Detail"].default_value = 4.0
        r = nodes.new("ShaderNodeMapRange")
        r.inputs["From Min"].default_value = 0.36
        r.inputs["From Max"].default_value = 0.64
        r.inputs["To Min"].default_value = low
        r.inputs["To Max"].default_value = high
        links.new(n.outputs["Fac"], r.inputs["Value"])
        return r.outputs[0]

    def finish(colour_out, shade):
        times = nodes.new("ShaderNodeVectorMath")
        times.operation = "SCALE"
        links.new(colour_out, times.inputs[0])
        links.new(shade, times.inputs["Scale"])
        links.new(times.outputs[0], bsdf.inputs["Base Color"])

    if kind in ("tiles", "brick"):
        # Courses of tiles or bricks, running across whichever face it is.
        add = nodes.new("ShaderNodeVectorMath")
        add.operation = "ADD"
        sep = nodes.new("ShaderNodeSeparateXYZ")
        links.new(mapping.outputs["Vector"], sep.inputs[0])
        comb = nodes.new("ShaderNodeCombineXYZ")
        links.new(sep.outputs["X"], add.inputs[0])
        links.new(sep.outputs["Y"], add.inputs[1])
        links.new(add.outputs[0], comb.inputs["X"])
        links.new(sep.outputs["Z"], comb.inputs["Y"])
        row = 0.075 if kind == "tiles" else 0.06
        brick = nodes.new("ShaderNodeTexBrick")
        links.new(comb.outputs[0], brick.inputs["Vector"])
        brick.inputs["Color1"].default_value = tuple(min(1, c * 1.3) for c in base[:3]) + (1.0,)
        brick.inputs["Color2"].default_value = tuple(c * 0.55 for c in base[:3]) + (1.0,)
        brick.inputs["Mortar"].default_value = dark
        brick.inputs["Scale"].default_value = 1.0
        brick.inputs["Brick Width"].default_value = 0.085 if kind == "tiles" else 0.14
        brick.inputs["Row Height"].default_value = row
        brick.inputs["Mortar Size"].default_value = 0.007
        shade = blotches(3.5, 0.7, 1.22)
        if kind == "tiles":
            # Each course shades the top of the one below it.
            within = calc("FRACT", calc("DIVIDE", sep.outputs["Z"], row))
            shade = calc("MULTIPLY", shade, calc("SUBTRACT", 1.25, calc("MULTIPLY", within, 0.55)))
        finish(brick.outputs["Color"], shade)
    elif kind == "stone":
        # Rough blocks of every shape, set in mortar.
        mapping.inputs["Scale"].default_value = (9.0, 9.0, 13.0)
        cells = nodes.new("ShaderNodeTexVoronoi")
        links.new(mapping.outputs["Vector"], cells.inputs["Vector"])
        cells.inputs["Scale"].default_value = 1.0
        edges = nodes.new("ShaderNodeTexVoronoi")
        links.new(mapping.outputs["Vector"], edges.inputs["Vector"])
        edges.inputs["Scale"].default_value = 1.0
        edges.feature = "DISTANCE_TO_EDGE"
        grey = nodes.new("ShaderNodeSeparateColor")
        links.new(cells.outputs["Color"], grey.inputs[0])
        tone = calc("ADD", 0.42, calc("MULTIPLY", grey.outputs[0], 0.75))
        mortar = calc("ADD", 0.45, calc("MULTIPLY", calc("MINIMUM", calc("MULTIPLY", edges.outputs["Distance"], 9.0), 1.0), 0.55))
        flat = nodes.new("ShaderNodeRGB")
        flat.outputs[0].default_value = base
        finish(flat.outputs[0], calc("MULTIPLY", calc("MULTIPLY", tone, mortar), 1.0))
    else:
        noise = nodes.new("ShaderNodeTexNoise")
        links.new(mapping.outputs["Vector"], noise.inputs["Vector"])
        scale = {"plain": (6, 6, 6), "planks": (18, 18, 1.5), "thatch": (30, 30, 4), "cloth": (3, 3, 3)}[kind]
        mapping.inputs["Scale"].default_value = scale
        noise.inputs["Scale"].default_value = 1.0
        noise.inputs["Detail"].default_value = 3.0
        remap = nodes.new("ShaderNodeMapRange")
        spread = {"plain": 0.22, "planks": 0.16, "thatch": 0.14, "cloth": 0.3}[kind]
        remap.inputs["From Min"].default_value = 0.5 - spread
        remap.inputs["From Max"].default_value = 0.5 + spread
        links.new(noise.outputs["Fac"], remap.inputs["Value"])
        links.new(remap.outputs[0], ramp.inputs["Fac"])
        links.new(ramp.outputs["Color"], bsdf.inputs["Base Color"])
    _mats[key] = m
    return m


def reset_materials():
    _mats.clear()


def mesh(verts, faces, material, smooth=False):
    me = bpy.data.meshes.new("m")
    me.from_pydata([tuple(v) for v in verts], [], faces)
    me.update()
    ob = bpy.data.objects.new("o", me)
    bpy.context.scene.collection.objects.link(ob)
    me.materials.append(material)
    if smooth:
        for p in me.polygons:
            p.use_smooth = True
    return ob


def box(x, y, z, sx, sy, sz, material, turn=0.0, bevel=0.008):
    """A box standing on z, centred on x and y."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    bmesh.ops.scale(bm, vec=(sx, sy, sz), verts=bm.verts)
    if bevel and min(sx, sy, sz) > bevel * 3:
        bmesh.ops.bevel(bm, geom=bm.edges[:], offset=bevel, segments=1, affect="EDGES")
    me = bpy.data.meshes.new("b")
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new("b", me)
    bpy.context.scene.collection.objects.link(ob)
    me.materials.append(material)
    ob.location = (x, y, z + sz / 2)
    ob.rotation_euler = (0, 0, turn)
    return ob


def rod(a, b, r, material, sides=8, r2=None):
    """A round bar from a to b, tapering to r2."""
    a, b = Vector(a), Vector(b)
    d = b - a
    n = d.normalized()
    side = n.orthogonal().normalized()
    other = n.cross(side)
    r2 = r if r2 is None else r2
    verts = []
    for end, radius in ((a, r), (b, r2)):
        for k in range(sides):
            t = k / sides * math.tau
            verts.append(end + (side * math.cos(t) + other * math.sin(t)) * radius)
    faces = [(k, (k + 1) % sides, (k + 1) % sides + sides, k + sides) for k in range(sides)]
    faces.append(tuple(range(sides))[::-1])
    faces.append(tuple(range(sides, 2 * sides)))
    return mesh(verts, faces, material, smooth=False)


def ball(x, y, z, r, material, squash=1.0, rough=0.0, seed=0, detail=2):
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=detail, radius=r)
    rnd = random.Random(seed)
    for v in bm.verts:
        v.co *= 1 + (rnd.random() - 0.5) * rough
        v.co.z *= squash
    me = bpy.data.meshes.new("s")
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new("s", me)
    bpy.context.scene.collection.objects.link(ob)
    me.materials.append(material)
    ob.location = (x, y, z)
    return ob


def gable(x, y, z, w, d, h, roof, wall, eave=0.07, along="x", thick=0.045, flare=0.0, hip=0.0):
    """A pitched roof on walls of w by d whose tops are at z. The ridge runs
    along `along`. `flare` makes the eaves kick out; `hip` slopes the ends in."""
    if along == "y":
        span, length = w, d
        put = lambda u, v, up: Vector((x + u, y + v, z + up))
    else:
        span, length = d, w
        put = lambda u, v, up: Vector((x + v, y + u, z + up))
    half, end = span / 2 + eave, length / 2 + eave * 0.6
    drop = eave * h / (span / 2)
    top = end - hip * span / 2
    up = Vector((0, 0, thick))

    def slab(pts):
        n = len(pts)
        verts = list(pts) + [p + up for p in pts]
        faces = [tuple(range(n)), tuple(range(n, 2 * n))[::-1]]
        faces += [(i, i + n, (i + 1) % n + n, (i + 1) % n) for i in range(n)]
        mesh(verts, faces, roof)

    # Each slope in two pitches: flatter near the eaves, steeper above.
    turn = 0.62
    knee_u, knee_h = span / 2 * turn, h * (1 - turn) - flare * h
    knee_v = top + (end - top) * turn
    for side in (-1, 1):
        a, b = put(side * half, -end, -drop * (1 - flare)), put(side * half, end, -drop * (1 - flare))
        k0, k1 = put(side * knee_u, -knee_v, knee_h), put(side * knee_u, knee_v, knee_h)
        r0, r1 = put(0, -top, h), put(0, top, h)
        slab([a, b, k1, k0])
        slab([k0, k1, r1, r0])
    for v in (-1, 1):
        if hip:
            # The sloping end of a hipped roof.
            slab([put(-half, v * end, -drop * (1 - flare)), put(half, v * end, -drop * (1 - flare)),
                  put(knee_u, v * knee_v, knee_h), put(0, v * top, h), put(-knee_u, v * knee_v, knee_h)])
        else:
            mesh([put(-span / 2, v * length / 2, 0), put(span / 2, v * length / 2, 0), put(knee_u * 0.96, v * length / 2, knee_h),
                  put(0, v * length / 2, h), put(-knee_u * 0.96, v * length / 2, knee_h)], [(0, 1, 2, 3, 4)], wall)
    rod(put(0, -top, h + thick), put(0, top, h + thick), 0.022, roof, 6)


def dormer(x, y, z, roof, wall, lit=False):
    """A small window standing out of a roof slope, looking towards -y."""
    box(x, y, z, 0.16, 0.16, 0.14, wall)
    gable(x, y, z + 0.14, 0.16, 0.16, 0.1, roof, wall, eave=0.035, along="y", thick=0.025)
    window(x, y - 0.08, z + 0.03, 0.08, 0.08, lit=lit)


def window(x, y, z, w=0.11, h=0.14, face="y", out=-1, lit=False):
    frame = mat("4a3524", "planks")
    glass = mat("e8b45a" if lit else "34404e", "plain", 0.25)
    if face == "y":
        box(x, y + out * 0.008, z - 0.012, w + 0.035, 0.02, h + 0.024, frame)
        box(x, y + out * 0.018, z, w, 0.012, h, glass, bevel=0)
        box(x, y + out * 0.028, z, 0.012, 0.01, h, frame, bevel=0)
        box(x, y + out * 0.028, z + h * 0.48, w, 0.01, 0.012, frame, bevel=0)
    else:
        box(x + out * 0.008, y, z - 0.012, 0.02, w + 0.035, h + 0.024, frame)
        box(x + out * 0.018, y, z, 0.012, w, h, glass, bevel=0)
        box(x + out * 0.028, y, z, 0.01, 0.012, h, frame, bevel=0)


def door(x, y, z=0.0, w=0.15, h=0.27, out=-1):
    box(x, y + out * 0.008, z, w + 0.05, 0.02, h + 0.035, mat("8c8478", "plain"))
    box(x, y + out * 0.02, z, w, 0.016, h, mat("5a3a22", "planks"))


def chimney(x, y, z, h=0.28):
    box(x, y, z, 0.1, 0.1, h, mat("9a5038", "brick"))
    box(x, y, z + h, 0.125, 0.125, 0.03, mat("6a6258", "plain"))


def timbering(w, d, z0, z1, faces=(-1, 1), shift=0.0):
    """Dark beams over plaster, front and back and on the ends."""
    beam = mat("4a301c", "planks")
    t = 0.028
    for s in faces:
        y = shift + s * (d / 2 + 0.008)
        for z in (z0, z1 - t):
            box(0, y, z, w + 0.02, 0.018, t, beam)
        n = max(2, round(w / 0.24))
        for i in range(n + 1):
            x = -w / 2 + i * w / n
            box(x, y, z0, t, 0.02, z1 - z0, beam)
        for i in (0, n - 1):
            x0 = -w / 2 + i * w / n
            a, b = (x0, x0 + w / n) if i == 0 else (x0 + w / n, x0)
            rod((a, y, z0 + 0.02), (b, y, z1 - 0.02), 0.012, beam, 4)
    for s in (-1, 1):
        x = s * (w / 2 + 0.008)
        for z in (z0, z1 - t):
            box(x, shift, z, 0.018, d + 0.02, t, beam)
        for y in (-d / 2, 0, d / 2):
            box(x, shift + y, z0, 0.02, t, z1 - z0, beam)


def logwork(w, d, z0, z1, wall):
    """Round logs laid one on another, their ends crossing at the corners."""
    logs = [mat(wall, "planks"), mat("6a553e", "planks")]
    thick, k = 0.037, 0
    z = z0 + thick
    while z < z1 - thick / 2:
        for y in (-d / 2, d / 2):
            rod((-w / 2 - 0.06, y, z), (w / 2 + 0.06, y, z), thick, logs[k % 2], 8)
        for x in (-w / 2, w / 2):
            rod((x, -d / 2 - 0.06, z + thick * 0.5), (x, d / 2 + 0.06, z + thick * 0.5), thick * 0.92, logs[(k + 1) % 2], 8)
        z += thick * 1.85
        k += 1


def kind_of_yard(wall, roof):
    return sum(map(ord, wall + roof)) % 3


def house(wall, roof, w=1.0, d=0.72, storeys=1, pitch=0.45, frame=False, roof_kind="tiles",
          wall_kind="plain", ridge="x", stepped=False, chimneys=1, jetty=0.0, lit=0,
          flare=0.07, hip=0.0, dormers=0, wing=0, leanto=0, turret=False, logs=False, trim=None):
    wm, rm = mat(wall, wall_kind), mat(roof, roof_kind)
    box(0, 0, 0, w + 0.04, d + 0.04, 0.07, mat("8a8274", "stone"))
    floor = 0.36
    for s in range(storeys):
        grow = jetty * s
        box(0, -grow / 2, 0.07 + s * floor, w, d + grow, floor, wm)
        if frame:
            timbering(w, d + grow, 0.07 + s * floor, 0.07 + (s + 1) * floor, shift=-grow / 2)
    top = 0.07 + storeys * floor
    if logs:
        logwork(w, d, 0.07, top, wall)
    if trim:
        # Painted boards at the corners and under the eaves.
        white = mat(trim, "planks")
        for x in (-w / 2 - 0.006, w / 2 + 0.006):
            for y in (-d / 2 - 0.006, d / 2 + 0.006):
                box(x, y, 0.07, 0.045, 0.045, top - 0.07, white)
        for y in (-d / 2 - 0.008, d / 2 + 0.008):
            box(0, y, top - 0.04, w + 0.03, 0.018, 0.04, white)
    if frame and ridge == "y":
        # Beams across the gable that faces the street.
        front, rise_ = -d / 2 - jetty * (storeys - 1) - 0.008, pitch * w
        beam = mat("4a301c", "planks")
        for side in (-1, 1):
            rod((side * w / 2, front, top), (0, front, top + rise_), 0.018, beam, 4)
            rod((side * w / 4, front, top), (side * w / 4, front, top + rise_ / 2), 0.012, beam, 4)
        rod((-w / 4, front, top + rise_ / 2), (w / 4, front, top + rise_ / 2), 0.012, beam, 4)
    deep = d + jetty * (storeys - 1)
    rise = pitch * (w if ridge == "y" else deep)
    gable(0, -jetty * (storeys - 1) / 2, top, w, deep, rise, rm, wm, along=ridge,
          flare=0.0 if stepped else flare, hip=hip, eave=0.09 if not stepped else 0.06)
    rnd = random.Random(wall + roof)
    for s in range(storeys):
        z = 0.2 + s * floor
        front = -d / 2 - jetty * s
        n = max(2, int(w / 0.3))
        for i in range(n):
            x = -w / 2 + (i + 0.5) * w / n
            if not (s == 0 and i == n // 2):
                window(x, front, z, lit=rnd.random() < 0.15 + lit)
            window(x, d / 2, z, out=1)
        for side in (-1, 1):
            window(side * w / 2, 0, z, face="x", out=side)
    n = max(2, int(w / 0.3))
    door(-w / 2 + (n // 2 + 0.5) * w / n, -d / 2)
    if ridge == "y":
        window(0, -d / 2 - jetty * (storeys - 1), top + rise * 0.28, 0.1, 0.11)
    if stepped:
        # The stepped gables of the merchant towns.
        for v in (-1, 1):
            y = v * (deep / 2 + 0.01) - jetty * (storeys - 1) / 2
            steps = 4
            for k in range(steps):
                half = (w / 2) * (1 - k / steps)
                box(0, y, top + k * rise / steps, half * 2 + 0.04, 0.05, rise / steps + 0.04, wm)
                for side in (-1, 1):
                    box(side * half, y, top + (k + 1) * rise / steps + 0.03, 0.09, 0.07, 0.03, mat("e8dcc0"))
        window(0, -d / 2 - jetty * (storeys - 1) - 0.035, top + 0.03, 0.12, 0.13)
    if wing:
        # A cross wing with its own roof, stepping forward at one side.
        ww, wd = w * 0.44, 0.34
        wx, wy = wing * (w / 2 - ww / 2 + 0.03), -d / 2 - wd / 2 + 0.1
        tall = top - 0.04
        box(wx, wy, 0.07, ww, wd, tall - 0.07, wm)
        box(wx, wy, 0, ww + 0.04, wd + 0.04, 0.07, mat("8a8274", "stone"))
        if frame:
            timbering(ww, wd, 0.07, tall, faces=(-1,), shift=wy) if wx == 0 else None
            beam = mat("4a301c", "planks")
            for bx in (wx - ww / 2, wx, wx + ww / 2):
                box(bx, wy - wd / 2 - 0.008, 0.07, 0.028, 0.02, tall - 0.07, beam)
            for bz in (0.4, tall - 0.03):
                box(wx, wy - wd / 2 - 0.008, bz, ww + 0.02, 0.018, 0.028, beam)
        gable(wx, wy + 0.06, tall, ww, wd + 0.12, pitch * ww * 1.15, rm, wm, along="y", flare=flare, eave=0.06)
        for s in range(storeys):
            window(wx + ww * 0.2 * -wing, wy - wd / 2 - 0.012, 0.2 + s * floor, lit=rnd.random() < 0.3)
    if leanto:
        # A lower shed against one end.
        lx = leanto * (w / 2 + 0.13)
        box(lx, 0.04, 0, 0.26, d * 0.72, 0.26, mat("8a6844", "planks"))
        a, b = d * 0.4, leanto * 0.15
        mesh([(lx - b, 0.04 - a, 0.42), (lx + b, 0.04 - a, 0.25), (lx + b, 0.04 + a, 0.25), (lx - b, 0.04 + a, 0.42)], [(0, 1, 2, 3)], rm)
        door(lx, 0.04 - d * 0.36, w=0.1, h=0.19)
    if dormers and ridge == "x":
        for k in range(dormers):
            dx = (k - (dormers - 1) / 2) * w * 0.36
            dormer(dx, -deep / 4 - jetty * (storeys - 1) / 2 - 0.04, top + rise * 0.28, rm, wm, lit=rnd.random() < 0.3)
    if turret:
        tx, ty = w / 2 - 0.02, -d / 2 - 0.02
        rod((tx, ty, 0.34), (tx, ty, top + 0.18), 0.12, wm, 8)
        rod((tx, ty, 0.2), (tx, ty, 0.34), 0.02, wm, 8, 0.12)
        rod((tx, ty, top + 0.18), (tx, ty, top + 0.56), 0.17, rm, 8, 0.0)
        window(tx, ty - 0.11, top - 0.14, 0.06, 0.12)
    if kind_of_yard(wall, roof) == 0:
        shrub(-w / 2 - 0.04, -d / 2 - 0.08, 0.07, 3)
        barrel(w / 2 + 0.02, -d / 2 - 0.07, 0, 0.85)
    elif kind_of_yard(wall, roof) == 1:
        woodpile(-w / 2 + 0.02, -d / 2 - 0.22, 3)
        tool(w / 2 - 0.08, -d / 2 - 0.09, kind=1)
    else:
        ivy(-w / 2 + 0.07, -d / 2 - 0.015, top, 5)
        shrub(w / 2 - 0.02, -d / 2 - 0.09, 0.075, 9)
    for c in range(chimneys):
        cx = (-0.3 + 0.6 * c) * w
        chimney(cx, 0.08, top + rise * 0.35, rise * 0.75 + 0.08)


HOUSES = {
    # Timber, plaster and thatch, for the older towns.
    "cottage": dict(wall="e4d6b4", roof="b8944e", roof_kind="thatch", w=0.95, pitch=0.62, frame=True, hip=0.5, leanto=1, flare=0.1),
    "halftimber": dict(wall="efe6d0", roof="a4492e", storeys=2, w=0.9, pitch=0.7, frame=True, ridge="y", jetty=0.06, leanto=-1),
    "townhouse": dict(wall="d9a66a", roof="8e3c2a", storeys=2, w=1.05, pitch=0.68, frame=True, wing=1, dormers=1),
    "stepgable": dict(wall="a8553c", wall_kind="brick", roof="4c5260", storeys=2, w=0.85, d=0.8, pitch=0.8, ridge="y", stepped=True, turret=True),
    "stonehouse": dict(wall="b9b0a0", wall_kind="stone", roof="5a606c", w=1.15, pitch=0.6, chimneys=2, wing=-1, hip=0.35),
    # Logs, for the north: low under turf or shingle.
    "logcabin": dict(wall="8a7256", roof="6f6a3e", roof_kind="thatch", w=0.95, pitch=0.5, logs=True, flare=0.04, leanto=1),
    "loghouse": dict(wall="7d6950", roof="6e6256", roof_kind="planks", w=1.25, d=0.76, pitch=0.55, logs=True, chimneys=2, flare=0.04),
    # Painted red with white corners, as came later.
    "redcottage": dict(wall="96342a", wall_kind="planks", roof="55504c", roof_kind="planks", w=0.98, pitch=0.58, trim="ece8dc", leanto=-1, flare=0.04),
    "redhouse": dict(wall="8e2e26", wall_kind="planks", roof="454a54", storeys=2, w=1.15, pitch=0.52, trim="ece8dc", chimneys=2, flare=0.03),
    # Whitewash and curved tiles, for the south.
    "casa": dict(wall="f4efe2", wall_kind="plain", roof="bc6a3c", w=0.98, pitch=0.34, flare=0.05, leanto=1),
    "casona": dict(wall="efe2c4", wall_kind="plain", roof="a8562f", storeys=2, w=1.15, d=0.82, pitch=0.34, chimneys=1, wing=-1, hip=0.7),
    "torrecasa": dict(wall="d9b57e", wall_kind="stone", roof="b4623a", storeys=3, w=0.72, d=0.7, pitch=0.3, hip=1.0),
    # Brick and slate, for the age of steam.
    "terrace": dict(wall="9c4a36", wall_kind="brick", roof="49505e", storeys=2, w=1.2, pitch=0.42, chimneys=2, dormers=2, flare=0.02),
    "tenement": dict(wall="7e3c2e", wall_kind="brick", roof="3c424e", storeys=3, w=0.95, pitch=0.38, chimneys=2, hip=0.4, wing=1, flare=0.02),
    "villa": dict(wall="d8bc88", roof="50586a", storeys=2, w=1.1, d=0.85, pitch=0.46, chimneys=2, hip=0.9, dormers=1, leanto=1, flare=0.03),
    "works_cottage": dict(wall="a86650", wall_kind="brick", roof="6a4438", w=0.95, pitch=0.55, leanto=-1, flare=0.04),
}


def church(brick=False):
    wm = mat("a0533c", "brick") if brick else mat("c9c0ac", "stone")
    rm = mat("3f4a5c" if brick else "57606e", "tiles")
    box(0.18, 0, 0, 1.5, 0.82, 0.85, wm)
    gable(0.18, 0, 0.85, 1.5, 0.82, 0.62, rm, wm)
    for i in range(4):
        x = -0.35 + i * 0.36
        window(x, -0.41, 0.3, 0.1, 0.36)
        box(x + 0.18, -0.44, 0, 0.07, 0.12, 0.66, wm)
    box(-0.78, 0, 0, 0.52, 0.56, 1.75, wm)
    for z in (0.95, 1.4):
        window(-0.78, -0.28, z, 0.12, 0.2)
    door(-0.78, -0.28, w=0.2, h=0.36)
    rod((-0.78, -0.27, 1.2), (-0.78, -0.3, 1.2), 0.105, mat("4a3524"), 16)
    rod((-0.78, -0.3, 1.2), (-0.78, -0.31, 1.2), 0.085, mat("f0e8d0"), 16)
    rod((-0.78, -0.32, 1.2), (-0.74, -0.32, 1.24), 0.008, mat("2c2c2c"), 4)
    base, tip = 1.75, 2.85
    h = 0.3
    mesh([(-0.78 - h, -h, base), (-0.78 + h, -h, base), (-0.78 + h, h, base), (-0.78 - h, h, base), (-0.78, 0, tip)],
         [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)], rm)
    gold = mat("e8b830", "plain", 0.3)
    rod((-0.78, 0, tip - 0.02), (-0.78, 0, tip + 0.22), 0.014, gold)
    rod((-0.85, 0, tip + 0.14), (-0.71, 0, tip + 0.14), 0.012, gold)


def headstone():
    stone = mat("b9b3a4", "stone")
    box(0, 0, 0, 0.12, 0.04, 0.15, stone, bevel=0.012)
    rod((0, -0.02, 0.15), (0, 0.02, 0.15), 0.06, stone, 12)
    box(0, -0.11, 0, 0.12, 0.17, 0.018, mat("6d7f3c"))


def gravecross():
    wood = mat("6f5236", "planks")
    box(0, 0, 0, 0.028, 0.028, 0.24, wood)
    box(0, 0, 0.15, 0.13, 0.026, 0.028, wood)
    box(0, -0.11, 0, 0.12, 0.17, 0.018, mat("6d7f3c"))


def gravenew():
    """A grave just dug: bare earth heaped, a cross, a few flowers."""
    wood = mat("9a744a", "planks")
    box(0, -0.12, 0, 0.14, 0.2, 0.045, mat("6e4f34"), bevel=0.02)
    box(0, 0, 0, 0.028, 0.028, 0.22, wood)
    box(0, 0, 0.14, 0.12, 0.026, 0.028, wood)
    for x, y, c in ((-0.03, -0.1, "e8e4da"), (0.02, -0.15, "d8485a"), (0.0, -0.07, "e8c84a")):
        box(x, y, 0.045, 0.03, 0.03, 0.02, mat(c))


def hall():
    wm, rm = mat("e6ddc4"), mat("5b4282", "tiles")
    box(0, 0, 0, 1.55, 0.8, 0.82, wm)
    gable(0, 0, 0.82, 1.55, 0.8, 0.45, rm, wm)
    for s in (0.16, 0.52):
        for i in range(5):
            if not (s < 0.3 and i == 2):
                window(-0.6 + i * 0.3, -0.4, s, 0.11, 0.18)
    door(0, -0.4, w=0.22, h=0.34)
    for side in (-1, 1):
        x = side * 0.86
        rod((x, -0.28, 0), (x, -0.28, 1.25), 0.2, mat("cfc6b0", "stone"), 10)
        rod((x, -0.28, 1.25), (x, -0.28, 1.75), 0.26, rm, 10, 0.0)
        window(x, -0.48, 0.75, 0.08, 0.16)
    rod((0, 0, 1.2), (0, 0, 1.95), 0.014, mat("4a3524"))
    mesh([(0, 0, 1.95), (0.34, 0, 1.87), (0, 0, 1.75)], [(0, 1, 2)], mat("e8b830", "cloth"))


def barrel(x, y, z=0.0, s=1.0):
    wood, iron = mat("8a5c32", "planks"), mat("3a3a3e", "plain", 0.5)
    rod((x, y, z), (x, y, z + 0.075 * s), 0.055 * s, wood, 10, 0.066 * s)
    rod((x, y, z + 0.075 * s), (x, y, z + 0.15 * s), 0.066 * s, wood, 10, 0.055 * s)
    for h in (0.03, 0.115):
        rod((x, y, z + h * s), (x, y, z + (h + 0.012) * s), 0.066 * s, iron, 10)


def crate(x, y, z=0.0, s=0.12, turn=0.0):
    box(x, y, z, s, s, s, mat("a87c48", "planks"), turn)


def warehouse(brick=False):
    wm = mat("8c4634", "brick") if brick else mat("c8a878", "planks")
    rm = mat("4a5060" if brick else "7c4a34", "tiles")
    box(0, 0, 0, 1.3, 0.85, 0.72, wm)
    gable(0, 0, 0.72, 1.3, 0.85, 0.5, rm, wm, along="y")
    box(0, -0.43, 0, 0.4, 0.03, 0.46, mat("4e3320", "planks"))
    box(0, -0.45, 0.22, 0.42, 0.02, 0.03, mat("303034"))
    door(0, -0.425, 0.74, 0.16, 0.18)
    rod((0, -0.42, 1.08), (0, -0.66, 1.08), 0.022, mat("5a3a22", "planks"))
    rod((0, -0.64, 1.08), (0, -0.64, 0.72), 0.006, mat("2c2c2c"))
    crate(0, -0.64, 0.62, 0.11)
    for x in (-0.44, 0.44):
        window(x, -0.425, 0.4)
    for i, (x, y) in enumerate([(-0.62, -0.55), (-0.48, -0.58), (-0.55, -0.55)]):
        crate(x, y, 0.12 if i == 2 else 0, 0.12, i * 0.4)
    barrel(0.5, -0.55)
    barrel(0.64, -0.52)
    broken_wheel(0.3, -0.66)
    sacks(-0.28, -0.58, 4, 31)
    rubbish(0.78, -0.45, 23)


def shed(x, y, w, d, h, wall, roof, roof_kind="thatch", pitch=0.45):
    wm, rm = mat(wall, "planks"), mat(roof, roof_kind)
    box(x, y, 0, w, d, h, wm)
    gable(x, y, h, w, d, pitch * d, rm, wm)
    door(x - w * 0.2, y - d / 2, w=0.13, h=min(0.24, h * 0.75))
    window(x + w * 0.22, y - d / 2, h * 0.4, 0.09, 0.1)


def bakery():
    house("efd4a4", "a4492e", w=0.95, d=0.7, pitch=0.55, frame=True, chimneys=0)
    stone = mat("a86048", "brick")
    ball(0.68, -0.08, 0.14, 0.26, stone, squash=0.85)
    box(0.68, -0.08, 0, 0.5, 0.46, 0.14, mat("8a8274", "stone"))
    chimney(0.7, 0.02, 0.3, 0.36)
    box(0.68, -0.33, 0.1, 0.13, 0.03, 0.1, mat("f08020", "plain", 0.3))
    for i in range(3):
        ball(-0.62 + i * 0.09, -0.45, 0.19, 0.04, mat("c8883c"), squash=0.6)
    box(-0.53, -0.45, 0, 0.34, 0.13, 0.16, mat("8a5c32", "planks"))
    woodpile(-0.95, 0.0, 4)
    sacks(0.36, -0.5, 4, 11)
    tool(0.93, -0.22, -0.1, 0)
    rubbish(0.9, -0.45, 2)


def weaver():
    house("cfc2d6", "6c5468", w=1.0, d=0.72, pitch=0.48, frame=True)
    post = mat("5a3a22", "planks")
    for x in (0.62, 1.05):
        rod((x, -0.25, 0), (x, -0.25, 0.5), 0.022, post)
    rod((0.62, -0.25, 0.48), (1.05, -0.25, 0.48), 0.012, post)
    for i, c in enumerate(["b83848", "3870a8", "d8a830"]):
        box(0.69 + i * 0.14, -0.25, 0.17, 0.11, 0.015, 0.31, mat(c, "cloth"))
    tub(-0.62, -0.42, "b83848")
    tub(-0.4, -0.5, "3870a8")
    basket(0.45, -0.5, "eee8da")
    rubbish(0.95, -0.45, 4)
    shrub(-0.66, -0.05, 0.08, 4)


def salter():
    house("b4c4bc", "b0904c", roof_kind="thatch", w=0.95, pitch=0.55)
    for i, (x, y) in enumerate([(0.62, -0.3), (0.76, -0.3), (0.69, -0.16), (0.69, -0.23)]):
        barrel(x, y, 0.15 if i == 3 else 0)
    sacks(-0.66, -0.42, 4, 3)
    tub(-0.35, -0.5, "d8e4e8")
    tool(-0.85, -0.18, kind=0)
    rubbish(0.2, -0.55, 8)


def furnace():
    wm = mat("6a3428", "brick")
    box(0, 0, 0, 1.15, 0.8, 0.6, wm)
    gable(0, 0, 0.6, 1.15, 0.8, 0.26, mat("34343c", "tiles"), wm)
    box(-0.3, -0.41, 0, 0.3, 0.03, 0.3, mat("ff8a20", "plain", 0.3))
    for x, h in ((0.34, 1.7), (0.66, 1.3)):
        rod((x, 0.22, 0), (x, 0.22, h), 0.13, mat("8a4232", "brick"), 10, 0.09)
        rod((x, 0.22, h), (x, 0.22, h + 0.06), 0.115, mat("3a3438"), 10)
    window(0.2, -0.4, 0.22)
    for i in range(7):
        ball(-0.72 + (i % 3) * 0.08, -0.4 + (i // 3) * 0.07, 0.05, 0.07, mat("2a282c"), rough=0.5, seed=i, detail=1)
    rubbish(0.15, -0.6, 12, 0.3)
    rubbish(0.85, -0.3, 13)
    tool(-0.02, -0.48, kind=0)
    tool(0.55, -0.5, -0.12, 2)
    broken_wheel(0.82, -0.55)
    tub(-0.6, -0.62)


def smithy():
    house("b0a89a", "4c5260", w=0.95, d=0.7, pitch=0.3, wall_kind="stone", chimneys=1)
    iron = mat("2e3036", "plain", 0.4)
    box(0.68, -0.3, 0, 0.1, 0.1, 0.14, mat("5a3a22", "planks"))
    box(0.68, -0.3, 0.14, 0.24, 0.09, 0.07, iron)
    crate(0.66, 0.0, 0, 0.16)
    broken_wheel(-0.6, -0.55)
    broken_wheel(0.9, -0.05)
    tub(0.4, -0.52)
    rubbish(0.75, -0.52, 6)
    woodpile(-0.95, -0.1, 3)
    for i in range(5):
        rod((-0.2 + i * 0.03, -0.42, 0.0), (-0.16 + i * 0.03, -0.39, 0.26), 0.007, mat("3a3c42", "plain", 0.4), 4)


def workshop():
    house("e8ddc4", "57606e", w=1.15, d=0.72, pitch=0.42, frame=True, chimneys=1)
    crate(0.72, -0.3, 0, 0.14, 0.3)
    crate(0.72, -0.3, 0.14, 0.1, 0.8)
    barrel(-0.72, -0.3)
    woodpile(0.55, -0.62, 4)
    sacks(-0.6, -0.55, 3, 5)
    tool(-0.45, -0.45, kind=2)
    rubbish(-0.15, -0.6, 9, 0.25)


def barn():
    wm, rm = mat("9a4c34", "planks"), mat("b8944e", "thatch")
    box(0, 0, 0, 1.0, 0.72, 0.5, wm)
    gable(0, 0, 0.5, 1.0, 0.72, 0.5, rm, wm, eave=0.1)
    box(0, -0.37, 0, 0.34, 0.02, 0.38, mat("4e3320", "planks"))
    for s in (-1, 1):
        rod((-0.16, -0.39, 0.03), (0.16, -0.39, 0.35) if s > 0 else (0.16, -0.39, 0.03), 0.014, mat("e8dcc0"), 4)
    for i, (x, y) in enumerate([(0.66, -0.22), (0.68, 0.06)]):
        ball(x, y, 0.1, 0.17, mat("d8b450", "thatch"), squash=0.8, rough=0.15, seed=i)
    woodpile(-0.82, -0.15, 3)
    tool(-0.36, -0.44, kind=1)
    tool(0.32, -0.44, -0.1, 2)
    sacks(-0.58, -0.46, 3, 21)
    broken_wheel(0.5, -0.5)
    rubbish(0.2, -0.6, 3)


def windmill(sails_at=0.0):
    wm = mat("d8ccb0", "stone")
    rod((0, 0, 0), (0, 0, 1.05), 0.42, wm, 10, 0.3)
    rod((0, 0, 1.05), (0, 0, 1.45), 0.36, mat("6a4434", "tiles"), 10, 0.0)
    door(0, -0.4, w=0.15)
    window(0, -0.36, 0.55, 0.09, 0.11)
    hub = Vector((0, -0.45, 1.08))
    wood, cloth = mat("5a3a22", "planks"), mat("e8e0c8", "cloth")
    rod((0, -0.28, 1.08), hub, 0.04, wood)
    for k in range(4):
        a = sails_at + k * math.pi / 2 + math.pi / 4
        along = Vector((math.cos(a), 0, math.sin(a)))
        across = Vector((-math.sin(a), 0, math.cos(a)))
        rod(hub, hub + along * 0.92, 0.014, wood, 4)
        q = [hub + along * 0.2, hub + along * 0.9, hub + along * 0.9 + across * 0.22, hub + along * 0.2 + across * 0.22]
        mesh([p + Vector((0, -0.012, 0)) for p in q], [(0, 1, 2, 3)], cloth)


def mine():
    stone = mat("8a8076", "plain")
    for i, (x, y, r) in enumerate([(-0.45, 0.1, 0.38), (-0.2, 0.28, 0.45), (-0.72, 0.0, 0.26)]):
        ball(x, y, 0.0, r, stone, squash=0.85, rough=0.35, seed=i + 3, detail=2)
    box(-0.42, -0.24, 0, 0.26, 0.1, 0.28, mat("0c0a0a"))
    wood = mat("6a4a2c", "planks")
    for x in (-0.58, -0.26):
        box(x, -0.3, 0, 0.05, 0.06, 0.33, wood)
    box(-0.42, -0.3, 0.31, 0.42, 0.07, 0.05, wood)
    for x in (0.1, 0.5):
        for y in (-0.14, 0.16):
            rod((x, y, 0), (0.3, y * 0.3, 0.95), 0.022, wood, 6)
    iron = mat("2e3036", "plain", 0.4)
    c = Vector((0.3, 0, 0.98))
    for k in range(12):
        a, b = k / 12 * math.tau, (k + 1) / 12 * math.tau
        rod(c + Vector((math.cos(a), 0, math.sin(a))) * 0.15, c + Vector((math.cos(b), 0, math.sin(b))) * 0.15, 0.014, iron, 4)
        if k % 3 == 0:
            rod(c, c + Vector((math.cos(a), 0, math.sin(a))) * 0.15, 0.008, iron, 4)
    for i in range(10):
        ball(0.62 + (i % 4) * 0.08, -0.3 + (i // 4) * 0.08, 0.04 + 0.03 * (i // 8), 0.06, mat("35302e"), rough=0.6, seed=i, detail=1)
    tool(-0.14, -0.34, kind=0)
    tool(-0.72, -0.3, -0.1, 2)
    rubbish(0.0, -0.45, 25, 0.3)
    broken_wheel(-0.75, -0.48)


def woodcutter():
    shed(-0.3, 0.1, 0.7, 0.55, 0.4, "8a6438", "8a7038")
    bark, cut = mat("6a4626", "planks"), mat("d8ac6c", "plain")
    for row, n in enumerate((4, 3, 2)):
        for i in range(n):
            y = -0.34 + row * 0.0
            x = 0.3 + i * 0.11 + row * 0.055
            z = 0.055 + row * 0.095
            rod((x, y, z), (x, y + 0.42, z), 0.053, bark, 8)
            rod((x, y - 0.004, z), (x, y, z), 0.043, cut, 8)
    rod((-0.1, -0.42, 0), (-0.1, -0.42, 0.1), 0.08, bark, 10)
    rubbish(-0.45, -0.38, 15, 0.25)
    rubbish(0.1, -0.5, 16, 0.2)
    tool(-0.62, -0.22, kind=0)
    woodpile(-0.95, -0.05, 3)


def trapper():
    shed(-0.25, 0.08, 0.66, 0.55, 0.38, "7a5c3c", "6a5430")
    post = mat("5a3a22", "planks")
    for x in (0.22, 0.72):
        rod((x, -0.2, 0), (x, -0.2, 0.46), 0.022, post)
    rod((0.22, -0.2, 0.45), (0.72, -0.2, 0.45), 0.014, post)
    for i, c in enumerate(["7a5030", "4c3424", "9a7048"]):
        box(0.31 + i * 0.15, -0.2, 0.2, 0.11, 0.025, 0.24, mat(c, "thatch"))
    basket(-0.62, -0.3, "8a6844")
    woodpile(-0.55, -0.45, 3)
    rubbish(0.45, -0.45, 17)


def fisher():
    shed(-0.3, 0.1, 0.68, 0.55, 0.4, "8c7862", "b0904c")
    post, net = mat("5a3a22", "planks"), mat("4a4840")
    for x in (0.2, 0.75):
        rod((x, -0.1, 0), (x, -0.1, 0.45), 0.02, post)
    rod((0.2, -0.1, 0.43), (0.75, -0.1, 0.43), 0.012, post)
    for i in range(10):
        x = 0.23 + i * 0.055
        rod((x, -0.1, 0.43), (x + 0.03, -0.28, 0.03), 0.004, net, 4)
    for k in range(4):
        t = k / 4
        rod((0.22, -0.1 - 0.18 * t, 0.43 - 0.4 * t), (0.78, -0.1 - 0.18 * t, 0.43 - 0.4 * t), 0.004, net, 4)
    barrel(0.05, -0.34)
    basket(-0.62, -0.32)
    basket(-0.46, -0.45)
    tub(0.35, -0.5)
    rubbish(0.75, -0.45, 19)
    for x in (-0.2, -0.12):
        rod((x, -0.5, 0.01), (x + 0.5, -0.4, 0.03), 0.009, mat("8a6438", "planks"), 5)


def stall(awning_only=False, roofed=True):
    wood = mat("9a7446", "planks")
    if not awning_only:
        box(0, -0.12, 0, 0.72, 0.28, 0.2, wood)
        for x in (-0.36, 0.36):
            for y in (-0.26, 0.2):
                rod((x, y, 0), (x, y, 0.68) if y > 0 else (x, y, 0.2), 0.02, wood)
        for i in range(9):
            ball(-0.28 + (i % 5) * 0.13, -0.17 + (i // 5) * 0.1, 0.23, 0.045, mat(["c89040", "a84830", "d8c060"][i % 3]), rough=0.2, seed=i, detail=1)
        crate(0.5, -0.1, 0, 0.13, 0.4)
        barrel(-0.5, -0.05)
    # Striped, the white stripes apart from the coloured ones. It shades the
    # back of the stall only, so that the goods show.
    n = 6
    for i in range(n):
        if not roofed or awning_only != (i % 2 == 0):
            continue
        x0, x1 = -0.42 + i * 0.84 / n, -0.42 + (i + 1) * 0.84 / n
        m = mat("f4f0e6", "cloth")
        mesh([(x0, -0.04, 0.56), (x1, -0.04, 0.56), (x1, 0.24, 0.7), (x0, 0.24, 0.7)], [(0, 1, 2, 3)], m)
        mesh([(x0, -0.04, 0.56), (x1, -0.04, 0.56), (x1, -0.05, 0.5), (x0, -0.05, 0.5)], [(0, 1, 2, 3)], m)


def table():
    """A bare trestle with its wares."""
    stall(roofed=False)


def countinghouse():
    """A merchant's house at the quay: tall, stepped, with a hoist in the
    gable."""
    house("8c4634", "7c4a34", w=0.95, d=0.85, storeys=3, pitch=0.6, wall_kind="brick", ridge="y", stepped=True)
    door(0, -0.45, w=0.26, h=0.3)
    wood = mat("4a3524", "planks")
    rod((0, -0.38, 1.38), (0, -0.66, 1.38), 0.022, wood)
    rod((0, -0.64, 1.38), (0, -0.64, 1.02), 0.006, wood)
    crate(0, -0.64, 0.9, 0.12)
    barrel(0.3, -0.55)


def weighhouse():
    """Where lots are weighed and taxed: the great scales hang before an open
    arch."""
    wm, rm, dark = mat("a85a3c", "brick"), mat("7c4a34", "tiles"), mat("2c2622")
    trim = mat("e0d4b4", "stone")
    box(0, 0, 0, 1.3, 0.85, 0.95, wm)
    gable(0, 0, 0.95, 1.3, 0.85, 0.6, rm, wm)
    box(0, -0.43, 0, 0.6, 0.02, 0.45, dark)
    for x in (-0.45, -0.15, 0.15, 0.45):
        window(x, -0.43, 0.62, 0.12, 0.2)
    for z in (0.5, 0.9):
        box(0, -0.435, z, 1.34, 0.02, 0.04, trim)
    iron = mat("34323a", "plain", 0.4)
    rod((0, -0.45, 0.5), (0, -0.68, 0.5), 0.018, iron)
    rod((-0.3, -0.68, 0.46), (0.3, -0.68, 0.46), 0.014, iron)
    for x in (-0.3, 0.3):
        rod((x, -0.68, 0.46), (x, -0.68, 0.16), 0.005, iron)
        box(x, -0.68, 0.13, 0.2, 0.2, 0.025, mat("8a6a44", "planks"))
    crate(0.3, -0.68, 0.155, 0.11)
    barrel(-0.3, -0.68, 0.155)


def cornexchange():
    """Where grain is sold by sample: a stone front with columns and a clock."""
    stone, lead = mat("d8ccb0", "stone"), mat("5a626c", "tiles")
    box(0, 0, 0, 1.55, 0.8, 0.7, stone)
    for i in range(6):
        x = -0.6 + i * 0.24
        rod((x, -0.48, 0), (x, -0.48, 0.62), 0.035, stone, 10)
    box(0, -0.45, 0.62, 1.4, 0.14, 0.1, stone)
    gable(0, -0.3, 0.72, 0.9, 0.36, 0.3, lead, stone, along="y")
    gable(0, 0.05, 0.7, 1.55, 0.7, 0.25, lead, stone)
    rod((0, -0.49, 0.84), (0, -0.47, 0.84), 0.09, mat("f4f0e6"), 14)
    door(0, -0.4, w=0.2, h=0.36)


def heap():
    """A heap of loose stuff, to be tinted: coal, ore or grain."""
    stuff = mat("d8d4cc", "plain")
    rnd = random.Random(7)
    ball(0, 0, 0.02, 0.22, stuff, squash=0.6, rough=0.25, seed=3)
    for i in range(22):
        a, r = rnd.random() * math.tau, 0.1 + rnd.random() * 0.2
        ball(math.cos(a) * r, math.sin(a) * r * 0.8, 0.02, 0.03 + rnd.random() * 0.03, stuff, rough=0.4, seed=i, detail=1)


def station():
    """A country town's railway station: a brick house with a clock and a long
    canopy over the platform."""
    wm, rm = mat("a0563a", "brick"), mat("46505e", "tiles")
    trim, iron = mat("e0d4b4", "stone"), mat("2e3a34", "plain", 0.5)
    box(0, 0.15, 0, 1.9, 0.6, 0.55, wm)
    gable(0, 0.15, 0.55, 1.9, 0.6, 0.28, rm, wm)
    box(0, 0.12, 0, 0.55, 0.68, 0.8, wm)
    gable(0, 0.12, 0.8, 0.55, 0.68, 0.34, rm, wm, along="y")
    rod((0, -0.23, 0.86), (0, -0.21, 0.86), 0.09, mat("f4f0e6"), 14)
    for x in (-0.75, -0.5, 0.5, 0.75):
        window(x, -0.15, 0.2, 0.12, 0.22)
    door(0, -0.22, w=0.2, h=0.34)
    box(0, -0.55, 0, 2.2, 0.42, 0.05, trim)
    for i in range(7):
        x = -0.96 + i * 0.32
        rod((x, -0.68, 0.05), (x, -0.68, 0.42), 0.016, iron)
    mesh([(-1.06, -0.76, 0.4), (1.06, -0.76, 0.4), (1.06, -0.16, 0.5), (-1.06, -0.16, 0.5)], [(0, 1, 2, 3)], rm)
    for i in range(22):
        box(-1.01 + i * 0.096, -0.76, 0.34, 0.06, 0.012, 0.07, trim)


def tilt():
    """A plain cloth over a stall, to be tinted: hemp or waxed linen."""
    cloth = mat("eeeae0", "cloth")
    wood = mat("8a6a44", "planks")
    mesh([(-0.43, -0.03, 0.55), (0, -0.04, 0.52), (0.43, -0.03, 0.55), (0.4, 0.24, 0.7), (0, 0.25, 0.68), (-0.4, 0.24, 0.7)],
         [(0, 1, 4, 5), (1, 2, 3, 4)], cloth)
    rod((-0.43, -0.03, 0.55), (0.43, -0.03, 0.55), 0.012, wood)


def booth():
    """A lock-up wooden booth with a roof of planks, its shutter down to sell
    from."""
    wall, roof = mat("8a6a46", "planks"), mat("6e5a44", "tiles")
    box(0, 0.12, 0, 0.74, 0.06, 0.6, wall)
    for x in (-0.37, 0.37):
        box(x, -0.05, 0, 0.05, 0.34, 0.5, wall)
    box(0, -0.2, 0, 0.74, 0.05, 0.22, wall)
    box(0, -0.27, 0.22, 0.74, 0.14, 0.025, mat("a88456", "planks"))
    mesh([(-0.45, -0.3, 0.52), (0.45, -0.3, 0.52), (0.45, 0.2, 0.74), (-0.45, 0.2, 0.74)], [(0, 1, 2, 3)], roof)
    for i in range(6):
        ball(-0.25 + i * 0.1, -0.27, 0.27, 0.04, mat(["c89040", "a84830", "d8c060"][i % 3]), rough=0.2, seed=i, detail=1)


def markethall():
    """A covered market of brick and iron: arched all along, lit from a raised
    roof."""
    wm, rm, dark = mat("9a5038", "brick"), mat("4a5260", "tiles"), mat("2c2622")
    trim = mat("d8ccb0", "stone")
    box(0, 0, 0, 1.8, 0.85, 0.5, wm)
    for i in range(7):
        x = -0.75 + i * 0.25
        box(x, -0.43, 0, 0.14, 0.02, 0.3, dark)
        rod((x, -0.44, 0.3), (x, -0.42, 0.3), 0.07, dark, 12)
        box(x + 0.125, -0.44, 0, 0.03, 0.02, 0.5, trim)
    box(0, 0, 0.5, 1.86, 0.91, 0.04, trim)
    gable(0, 0, 0.54, 1.8, 0.85, 0.22, rm, wm)
    box(0, 0, 0.66, 1.3, 0.3, 0.2, mat("8fa8b8", "plain", 0.3))
    for i in range(9):
        box(-0.64 + i * 0.16, -0.155, 0.66, 0.025, 0.02, 0.2, trim)
    gable(0, 0, 0.86, 1.36, 0.36, 0.13, rm, wm)


def oak(seed, season="summer"):
    rnd = random.Random(seed)
    bark = mat("5c442c", "planks")
    rod((0, 0, 0), (0, 0, 0.4), 0.055, bark, 8, 0.035)
    if season == "bare":
        for i in range(11):
            a, r = i * 2.4 + seed, 0.12 + rnd.random() * 0.18
            fork = (math.cos(a) * r * 0.5, math.sin(a) * r * 0.5, 0.46 + rnd.random() * 0.14)
            rod((0, 0, 0.27 + rnd.random() * 0.12), fork, 0.022, bark, 5, 0.012)
            for k in (-1, 1):
                end = (math.cos(a + k * 0.5) * r, math.sin(a + k * 0.5) * r, fork[2] + 0.1 + rnd.random() * 0.14)
                rod(fork, end, 0.012, bark, 4, 0.003)
        return
    greens = ["4c7a2c", "5c8a34", "6a9440", "3f6a2a"]
    if season == "fall":
        greens = [["c8781c", "d89c24", "a85420", "b88820"], ["d8ac28", "c89420", "e0bc3c", "a87818"], ["a83c20", "c05c24", "8c3420", "b87020"]][seed % 3]
    for i in range(11):
        a, r = rnd.random() * math.tau, rnd.random() * 0.26
        ball(math.cos(a) * r, math.sin(a) * r, 0.5 + rnd.random() * 0.34 - r * 0.3, 0.17 + rnd.random() * 0.07,
             mat(greens[(seed + i) % 4], "thatch"), rough=0.35, seed=seed * 31 + i)
    if season == "blossom":
        petals = [mat("f6ecec"), mat("eeb4c4")]
        for i in range(150):
            a, h = rnd.random() * math.tau, rnd.random()
            r = 0.36 * math.sqrt(1 - (h - 0.5) ** 2 * 2.6)
            ball(math.cos(a) * r, math.sin(a) * r, 0.42 + h * 0.52, 0.022, petals[i % 2], seed=i, detail=1)


def birch(seed, season="summer"):
    """A slim white trunk with dark marks and a light, loose head."""
    rnd = random.Random(seed * 7)
    bark, mark = mat("e4e0d4", "plain"), mat("34302a", "plain")
    lean = (rnd.random() - 0.5) * 0.08
    rod((0, 0, 0), (lean, 0, 0.62), 0.04, bark, 8, 0.02)
    for i in range(6):
        z = 0.06 + i * 0.09
        box(lean * z / 0.62, -0.036 + z * 0.02, z, 0.045, 0.012, 0.012, mark, bevel=0)
    if season == "bare":
        for i in range(10):
            a, z = i * 2.4 + seed, 0.4 + i * 0.035
            end = (lean + math.cos(a) * 0.2, math.sin(a) * 0.2, z + 0.16 + rnd.random() * 0.1)
            rod((lean * z / 0.62, 0, z), end, 0.011, bark, 4, 0.003)
            rod(end, (end[0] * 1.15, end[1] * 1.15, end[2] - 0.08), 0.004, mat("5a4a3c"), 3, 0.002)
        return
    greens = ["d8b424", "e4c83c", "c89c1c"] if season == "fall" else ["78a43c", "8cb44a", "668c34"]
    for i in range(16):
        a, h = rnd.random() * math.tau, rnd.random()
        r = 0.2 * (1 - abs(h - 0.45))
        ball(lean + math.cos(a) * r, math.sin(a) * r, 0.46 + h * 0.52, 0.085 + rnd.random() * 0.045,
             mat(greens[(seed + i) % 3], "thatch"), rough=0.45, seed=seed * 17 + i)


def olive(seed):
    """Short and gnarled, with a grey-green head; green all year."""
    rnd = random.Random(seed * 11)
    bark = mat("6a5a44", "planks")
    rod((0, 0, 0), (0.05, 0, 0.16), 0.07, bark, 7, 0.05)
    for side in (-1, 1):
        rod((0.04, 0, 0.14), (0.04 + side * 0.12, 0.02 * side, 0.34), 0.038, bark, 6, 0.02)
    greens = ["7a8a5a", "8c9a6c", "68784c"]
    for i in range(14):
        a, r = rnd.random() * math.tau, rnd.random() * 0.26
        ball(0.04 + math.cos(a) * r, math.sin(a) * r, 0.36 + rnd.random() * 0.2 - r * 0.2, 0.09 + rnd.random() * 0.06,
             mat(greens[(seed + i) % 3], "thatch"), rough=0.45, seed=seed * 13 + i)


def cypress():
    rod((0, 0, 0), (0, 0, 0.14), 0.03, mat("4c3824", "planks"))
    g = mat("33512f", "thatch")
    for i in range(9):
        z = 0.16 + i * 0.1
        ball(0, 0, z, 0.13 * (1 - (i / 10) ** 2) + 0.02, g, rough=0.3, seed=i)


def pine(seed):
    rnd = random.Random(seed)
    rod((0, 0, 0), (0, 0, 0.3), 0.045, mat("4c3824", "planks"))
    g = mat(["2f5a34", "39663a"][seed % 2], "thatch")
    for k in range(4):
        z, r = 0.2 + k * 0.22, 0.34 - k * 0.065
        sides = 10
        verts = [(math.cos(i / sides * math.tau) * r * (0.85 + 0.3 * rnd.random()),
                  math.sin(i / sides * math.tau) * r * (0.85 + 0.3 * rnd.random()), z) for i in range(sides)]
        verts.append((0, 0, z + 0.36))
        mesh(verts, [(i, (i + 1) % sides, sides) for i in range(sides)], g)


def stump():
    bark, cut = mat("5c442c", "planks"), mat("cfa56a")
    for x, y, r in ((0.0, 0.0, 0.075), (0.22, 0.12, 0.05), (-0.2, -0.1, 0.055)):
        rod((x, y, 0), (x, y, r * 1.3), r, bark, 8, r * 0.85)
        rod((x, y, r * 1.3), (x, y, r * 1.3 + 0.008), r * 0.78, cut, 8)
    rod((0.02, -0.24, 0.03), (0.3, -0.14, 0.035), 0.03, bark, 6)


def crops(seed, colour, tall):
    """A tuft of standing crop."""
    rnd = random.Random(seed)
    m = mat(colour, "thatch")
    for i in range(46):
        x, y = rnd.uniform(-0.45, 0.45), rnd.uniform(-0.28, 0.28)
        lean = rnd.uniform(-0.04, 0.04)
        rod((x, y, 0), (x + lean, y, tall * rnd.uniform(0.8, 1.15)), 0.006, m, 4, 0.02)


def sheep():
    wool, dark = mat("eee8da", "thatch"), mat("2c2622")
    ball(0, 0, 0.15, 0.11, wool, squash=0.8, rough=0.2, seed=2)
    ball(-0.08, 0, 0.15, 0.085, wool, rough=0.2, seed=3)
    ball(0.13, -0.01, 0.19, 0.045, dark)
    for x in (-0.09, 0.07):
        for y in (-0.05, 0.05):
            rod((x, y, 0), (x, y, 0.1), 0.012, dark, 5)


def cow():
    hide, patch, horn, dark = mat("8a4a2c", "thatch"), mat("e8e0d0", "thatch"), mat("e4d8b0"), mat("2c2019")
    rod((-0.16, 0, 0.23), (0.12, 0, 0.23), 0.105, hide, 10)
    ball(-0.16, 0, 0.23, 0.105, hide)
    ball(0.12, 0, 0.23, 0.11, hide)
    ball(-0.05, -0.055, 0.27, 0.075, patch, squash=0.8, rough=0.15, seed=4)
    rod((0.14, 0, 0.27), (0.25, 0, 0.23), 0.06, hide, 8, 0.045)
    ball(0.28, 0, 0.22, 0.05, hide)
    ball(0.315, 0, 0.2, 0.032, patch)
    for y in (-0.03, 0.03):
        rod((0.27, y, 0.26), (0.28, y * 2.6, 0.31), 0.01, horn, 5, 0.003)
    for x in (-0.13, 0.1):
        for y in (-0.06, 0.06):
            rod((x, y, 0), (x, y, 0.17), 0.022, hide, 6, 0.03)
    rod((-0.26, 0, 0.27), (-0.3, 0, 0.08), 0.012, dark, 5, 0.006)


def pig():
    skin, dark = mat("c89078"), mat("7a5448")
    rod((-0.08, 0, 0.11), (0.06, 0, 0.11), 0.065, skin, 10)
    ball(-0.08, 0, 0.11, 0.068, skin)
    ball(0.07, 0, 0.11, 0.062, skin)
    ball(0.135, 0, 0.11, 0.038, skin)
    rod((0.15, 0, 0.1), (0.19, 0, 0.09), 0.018, dark, 6)
    for y in (-0.025, 0.025):
        rod((0.13, y, 0.14), (0.14, y * 1.6, 0.175), 0.014, dark, 4, 0.002)
    for x in (-0.07, 0.05):
        for y in (-0.035, 0.035):
            rod((x, y, 0), (x, y, 0.07), 0.013, dark, 5)


def goose():
    white, beak = mat("f0ece0"), mat("d8862c")
    ball(0, 0, 0.085, 0.055, white, squash=0.75)
    rod((-0.03, 0, 0.09), (-0.085, 0, 0.11), 0.03, white, 6, 0.004)
    rod((0.035, 0, 0.1), (0.075, 0, 0.17), 0.014, white, 6, 0.011)
    ball(0.08, 0, 0.175, 0.018, white)
    rod((0.09, 0, 0.175), (0.125, 0, 0.165), 0.008, beak, 4, 0.002)
    for y in (-0.02, 0.02):
        rod((0, y, 0), (0, y, 0.05), 0.007, beak, 4)


def plough(horses=False):
    """A pair of beasts in the yoke, the plough behind them and its ploughman."""
    wood, iron = mat("6a4a2c", "planks"), mat("3a3a3e")
    for y, coat in ((-0.1, "5a3a26"), (0.1, "7c5a40" if horses else "a08060")):
        start = len(bpy.context.scene.collection.objects)
        beast(0.27, coat, 0.9 if horses else 0.85, ears=horses)
        for ob in list(bpy.context.scene.collection.objects)[start:]:
            ob.location.y += y
    rod((0.44, -0.15, 0.33), (0.44, 0.15, 0.33), 0.016, wood, 6)
    rod((0.44, 0, 0.3), (-0.24, 0, 0.09), 0.016, wood, 6)
    rod((-0.24, 0, 0.09), (-0.34, 0, 0.2), 0.014, wood, 5)
    rod((-0.18, 0, 0.1), (-0.27, 0, 0.0), 0.022, iron, 5, 0.006)
    man(-0.4, 0.0, 0.08, "6a5a38")
    for y in (-0.03, 0.03):
        rod((-0.4, y, 0.0), (-0.4, y, 0.09), 0.018, mat("3c2c20"), 6)


def pens():
    wood = mat("8a6438", "planks")
    pts = [(-0.8, -0.45), (0.8, -0.45), (0.8, 0.45), (-0.8, 0.45)]
    for k in range(4):
        a, b = Vector((*pts[k], 0)), Vector((*pts[(k + 1) % 4], 0))
        n = 5
        for i in range(n):
            p = a.lerp(b, i / n)
            box(p.x, p.y, 0, 0.035, 0.035, 0.18, wood)
        for z in (0.08, 0.15):
            rod(a + Vector((0, 0, z)), b + Vector((0, 0, z)), 0.01, wood, 4)


def wall():
    """A length of town wall one unit long, running along x."""
    stone = mat("aaa290", "stone")
    box(0, 0, 0, 1.04, 0.2, 0.5, stone, bevel=0.004)
    for x in (-0.36, -0.02, 0.32):
        box(x, -0.07, 0.5, 0.17, 0.07, 0.11, stone)
        box(x, 0.07, 0.5, 0.17, 0.07, 0.11, stone)


def tower():
    stone, roof = mat("b0a894", "stone"), mat("a4492e", "tiles")
    rod((0, 0, 0), (0, 0, 0.95), 0.3, stone, 12, 0.27)
    rod((0, 0, 0.95), (0, 0, 1.05), 0.34, stone, 12)
    rod((0, 0, 1.05), (0, 0, 1.58), 0.36, roof, 12, 0.0)
    for z in (0.35, 0.66):
        window(0, -0.28, z, 0.06, 0.13)


def fountain():
    stone, water = mat("b0a894", "stone"), mat("4a8cb0", "plain", 0.12)
    rod((0, 0, 0), (0, 0, 0.13), 0.36, stone, 16)
    rod((0, 0, 0.13), (0, 0, 0.14), 0.3, water, 16)
    rod((0, 0, 0.1), (0, 0, 0.45), 0.05, stone, 8)
    rod((0, 0, 0.42), (0, 0, 0.47), 0.13, stone, 12)
    ball(0, 0, 0.53, 0.06, mat("e8b830", "plain", 0.3))


def pier():
    wood = mat("8a6440", "planks")
    for i in range(14):
        box(-1.0 + i * 0.15, 0, 0.12, 0.135, 0.5, 0.04, wood)
    for x in (-0.9, -0.3, 0.3, 0.95):
        for y in (-0.22, 0.22):
            rod((x, y, -0.05), (x, y, 0.24), 0.035, wood, 8)


def crane():
    wood = mat("7a5634", "planks")
    box(0, 0, 0, 0.45, 0.4, 0.34, wood)
    gable(0, 0, 0.34, 0.45, 0.4, 0.2, mat("6a4434", "tiles"), wood)
    rod((0, 0, 0.4), (0, 0, 1.15), 0.045, wood)
    rod((-0.25, 0, 0.95), (0.72, 0, 1.22), 0.03, wood)
    rod((0.7, 0, 1.21), (0.7, 0, 0.62), 0.007, mat("2c2c2c"))
    crate(0.7, 0, 0.48, 0.14, 0.3)


def cargo_pile():
    crate(0, 0, 0, 0.16, 0.2)
    crate(0.18, 0.02, 0, 0.14, -0.3)
    crate(0.07, 0.01, 0.15, 0.12, 0.5)
    barrel(-0.17, -0.02)
    barrel(-0.1, 0.13)


# ---- What lies about a yard ----

def woodpile(x, y, n=4):
    bark, cut = mat("6a4626", "planks"), mat("d8ac6c")
    for row in range(3):
        for i in range(n - row):
            px, z = x + i * 0.075 + row * 0.0375, 0.038 + row * 0.065
            rod((px, y, z), (px, y + 0.2, z), 0.036, bark, 7)
            rod((px, y - 0.004, z), (px, y, z), 0.029, cut, 7)


def sacks(x, y, n=3, seed=0):
    for i in range(n):
        ball(x + (i % 2) * 0.09, y + (i // 2) * 0.07, 0.05, 0.065, mat(["c8b084", "b09468"][i % 2], "cloth"), squash=0.85, rough=0.25, seed=seed + i)


def tool(x, y, lean=0.1, kind=0):
    """A shovel, rake or fork leaning on a wall behind it."""
    wood, iron = mat("8a6438", "planks"), mat("4a4c52", "plain", 0.4)
    top = (x + lean, y + 0.07, 0.36)
    rod((x, y, 0.01), top, 0.009, wood, 5)
    if kind == 0:
        box(x, y, 0, 0.07, 0.02, 0.08, iron)
    elif kind == 1:
        box(x, y, 0.01, 0.13, 0.02, 0.025, wood)
        for k in range(5):
            rod((x - 0.055 + k * 0.028, y, 0.01), (x - 0.055 + k * 0.028, y - 0.04, 0.0), 0.004, iron, 4)
    else:
        for k in (-1, 0, 1):
            rod((x, y, 0.06), (x + k * 0.03, y - 0.02, -0.01), 0.005, iron, 4)


def rubbish(x, y, seed=0, spread=0.16):
    """Offcuts, stones and bits of broken pot."""
    rnd = random.Random(seed)
    for i in range(9):
        px, py = x + rnd.uniform(-spread, spread), y + rnd.uniform(-spread, spread) * 0.6
        which = i % 3
        if which == 0:
            box(px, py, 0, rnd.uniform(0.07, 0.15), 0.025, 0.014, mat("7a5a38", "planks"), rnd.uniform(0, 3.1), bevel=0)
        elif which == 1:
            ball(px, py, 0.015, rnd.uniform(0.018, 0.035), mat("8a8478"), squash=0.6, rough=0.4, seed=seed + i, detail=1)
        else:
            ball(px, py, 0.012, 0.022, mat("a85c3c"), squash=0.4, rough=0.6, seed=seed + i, detail=1)


def broken_wheel(x, y):
    wood = mat("5a3e26", "planks")
    for k in range(11):
        a, b = k / 14 * math.tau, (k + 1) / 14 * math.tau
        rod((x + math.cos(a) * 0.11, y + math.sin(a) * 0.09, 0.02), (x + math.cos(b) * 0.11, y + math.sin(b) * 0.09, 0.02), 0.013, wood, 5)
        if k % 3 == 0:
            rod((x, y, 0.02), (x + math.cos(a) * 0.11, y + math.sin(a) * 0.09, 0.02), 0.007, wood, 4)


def tub(x, y, water="3c6c84"):
    rod((x, y, 0), (x, y, 0.09), 0.08, mat("7a5430", "planks"), 12, 0.095)
    rod((x, y, 0.082), (x, y, 0.086), 0.08, mat(water, "plain", 0.15), 12)


def basket(x, y, fill="8c9cb0"):
    rod((x, y, 0), (x, y, 0.07), 0.05, mat("a88448", "thatch"), 10, 0.068)
    for i in range(5):
        ball(x + math.cos(i * 1.26) * 0.028, y + math.sin(i * 1.26) * 0.028, 0.075, 0.022, mat(fill), squash=0.6, seed=i, detail=1)


def shrub(x, y, r=0.09, seed=0):
    rnd = random.Random(seed)
    for i in range(6):
        ball(x + rnd.uniform(-r, r), y + rnd.uniform(-r, r) * 0.6, r * 0.6 + rnd.uniform(0, r * 0.4), r * 0.62,
             mat(["4c7a2c", "5f8c36", "3f6a2a"][i % 3], "thatch"), rough=0.45, seed=seed * 7 + i, detail=2)


def ivy(x, y, high, seed=0):
    """Creeper up a wall that faces -y."""
    rnd = random.Random(seed)
    for i in range(38):
        t = rnd.random()
        ball(x + rnd.uniform(-0.09, 0.09) * (1 - t), y, t * high, 0.028, mat(["4c7a2c", "3a6028"][i % 2], "thatch"), squash=0.8, rough=0.5, seed=seed + i, detail=1)


# ---- Townspeople ----

def person(kind, step):
    """Someone walking towards +x: a man, a woman, a labourer or a merchant.
    The parts in their trade's colour are marked "coat"."""
    skin, leather = mat("e0b490"), mat("4a3020")
    hair = mat(["3c2818", "a8783c", "5a3a20", "2c2420"][kind])
    hose = mat(["5a4636", "6a5844", "7c6c50", "34303a"][kind], "cloth")
    white = mat("f0ece4", "cloth", 0.9)

    def coat(ob):
        ob["coat"] = 1
        return ob

    swing = 0.055 if step == 0 else -0.055
    if kind == 1:
        coat(rod((0, 0, 0.03), (0, 0, 0.23), 0.095, white, 10, 0.05))
        box(0.052, 0, 0.08, 0.015, 0.08, 0.14, mat("e4dcc8", "cloth"), bevel=0)
        for side in (-1, 1):
            rod((swing * side, side * 0.035, 0.035), (swing * side, side * 0.035, 0.0), 0.022, leather, 6)
    else:
        for side in (-1, 1):
            rod((0, side * 0.035, 0.21), (swing * side, side * 0.035, 0.02), 0.027, hose, 7, 0.02)
            ball(swing * side + 0.015, side * 0.035, 0.018, 0.026, leather, squash=0.7)
    low = 0.12 if kind == 3 else 0.2
    coat(rod((0, 0, low), (0, 0, 0.36), 0.07 if kind == 3 else 0.062, white, 10, 0.048))
    rod((0, 0, 0.2), (0, 0, 0.222), 0.064, leather, 10)
    for side in (-1, 1):
        hand = (-swing * side * 0.9, side * 0.092, 0.21)
        coat(rod((0, side * 0.062, 0.345), hand, 0.024, white, 7, 0.018))
        ball(*hand, 0.02, skin)
    ball(0, 0, 0.41, 0.048, skin)
    ball(-0.012, 0, 0.425, 0.05, hair)
    if kind == 0:
        ball(0, 0, 0.452, 0.05, mat("7a3c30", "cloth"), squash=0.55)
    elif kind == 1:
        ball(-0.008, 0, 0.437, 0.055, mat("ece6d4", "cloth"), squash=0.8)
    elif kind == 2:
        rod((0, 0, 0.44), (0, 0, 0.475), 0.09, mat("d4ac54", "thatch"), 12, 0.025)
        ball(-0.08, 0, 0.35, 0.075, mat("c8b084", "cloth"), squash=0.9, rough=0.25, seed=3)
    else:
        rod((0, 0, 0.445), (0, 0, 0.455), 0.075, mat("2c2830", "cloth"), 12)
        rod((0, 0, 0.455), (0, 0, 0.51), 0.045, mat("2c2830", "cloth"), 10, 0.038)


# ---- Shore ----

def rocks(seed):
    rnd = random.Random(seed)
    for i in range(5):
        ball(rnd.uniform(-0.22, 0.22), rnd.uniform(-0.12, 0.12), 0.01, rnd.uniform(0.04, 0.11),
             mat(["8c867c", "a09a8c", "706a62"][i % 3]), squash=0.65, rough=0.45, seed=seed * 11 + i, detail=2)


def reeds(seed):
    rnd = random.Random(seed)
    for i in range(34):
        x, y = rnd.uniform(-0.18, 0.18), rnd.uniform(-0.1, 0.1)
        h = rnd.uniform(0.14, 0.3)
        rod((x, y, 0), (x + rnd.uniform(-0.05, 0.05), y, h), 0.008, mat(["8c9444", "a8a050", "6c7c34"][i % 3], "thatch"), 4, 0.002)
        if i % 6 == 0:
            rod((x, y, h), (x, y, h + 0.05), 0.012, mat("6c4424"), 6)


# ---- Carts and beasts ----

def beast(x, coat, scale=1.0, ears=False):
    m, dark = mat(coat, "thatch"), mat("2c2019")
    s = scale
    ball(x, 0, 0.27 * s, 0.11 * s, m, squash=0.95)
    rod((x - 0.14 * s, 0, 0.28 * s), (x + 0.1 * s, 0, 0.28 * s), 0.1 * s, m, 10)
    ball(x - 0.14 * s, 0, 0.28 * s, 0.102 * s, m)
    rod((x + 0.1 * s, 0, 0.3 * s), (x + 0.23 * s, 0, 0.45 * s), 0.065 * s, m, 8, 0.042 * s)
    rod((x + 0.21 * s, 0, 0.46 * s), (x + 0.34 * s, 0, 0.39 * s), 0.052 * s, m, 8, 0.03 * s)
    for y in (-0.025, 0.025):
        rod((x + 0.22 * s, y * s, 0.49 * s), (x + 0.2 * s, y * 1.5 * s, (0.6 if ears else 0.55) * s), 0.016 * s, m, 5, 0.004)
    rod((x + 0.12 * s, 0, 0.4 * s), (x + 0.2 * s, 0, 0.51 * s), 0.018 * s, dark, 5)
    for dx in (-0.14, 0.09):
        for y in (-0.06, 0.06):
            rod((x + dx * s, y * s, 0), (x + dx * s, y * s, 0.25 * s), 0.024 * s, m, 6, 0.032 * s)
    rod((x - 0.23 * s, 0, 0.32 * s), (x - 0.3 * s, 0, 0.14 * s), 0.025 * s, dark, 6, 0.008)


def man(x, y, z, coat="3a5878"):
    rod((x, y, z), (x, y, z + 0.18), 0.05, mat(coat, "cloth"), 8, 0.035)
    ball(x, y, z + 0.23, 0.042, mat("e0b490"))
    rod((x, y, z + 0.26), (x, y, z + 0.29), 0.065, mat("caa450", "thatch"), 10, 0.02)


def wheel(x, y, z, r):
    wood = mat("6a4a2c", "planks")
    for k in range(14):
        a, b = k / 14 * math.tau, (k + 1) / 14 * math.tau
        rod((x + math.cos(a) * r, y, z + math.sin(a) * r), (x + math.cos(b) * r, y, z + math.sin(b) * r), 0.02, wood, 5)
        if k % 2 == 0:
            rod((x, y, z), (x + math.cos(a) * r, y, z + math.sin(a) * r), 0.011, wood, 4)
    rod((x, y - 0.025, z), (x, y + 0.025, z), 0.032, mat("3a3a3e"), 8)


def cart(loaded):
    wood = mat("9a7044", "planks")
    box(-0.34, 0, 0.19, 0.56, 0.34, 0.05, wood)
    for y in (-0.16, 0.16):
        box(-0.34, y, 0.23, 0.56, 0.028, 0.13, wood)
    for x in (-0.61, -0.07):
        box(x, 0, 0.23, 0.028, 0.34, 0.13, wood)
    for y in (-0.21, 0.21):
        wheel(-0.36, y, 0.15, 0.15)
        rod((-0.1, y * 0.55, 0.24), (0.42, y * 0.55, 0.28), 0.014, wood, 5)
    beast(0.34, "6e4a30")
    man(-0.12, 0, 0.3)
    if loaded:
        for i, (x, y) in enumerate([(-0.5, -0.07), (-0.36, 0.06), (-0.3, -0.08)]):
            ball(x, y, 0.32, 0.1, mat("c8b084", "cloth"), squash=0.8, rough=0.25, seed=i)
        barrel(-0.52, 0.07, 0.24)


def mule(loaded):
    beast(0.06, "7c6050", 0.92, ears=True)
    man(-0.14, -0.16, 0.0, "8a5030")
    for y in (-0.03, 0.03):
        rod((-0.14, -0.16 + y, 0.0), (-0.14, -0.16 + y, 0.1), 0.018, mat("3c2c20"), 6)
    if loaded:
        for i, y in enumerate((-0.11, 0.11)):
            ball(0.0, y, 0.33, 0.095, mat("c8b084", "cloth"), squash=0.95, rough=0.2, seed=i + 7)
        ball(0.02, 0, 0.42, 0.085, mat("a8503c", "cloth"), squash=0.7, rough=0.2, seed=5)


# ---- Ships ----

def hull(sections, material, deck, z=0.0, bulwark=0.0):
    """A hull lofted through (x, half beam, keel depth, rail height) sections."""
    verts, faces = [], []
    ring = 9
    for x, beam, keel, rail in sections:
        for k in range(ring):
            t = (k / (ring - 1)) * 2 - 1
            a = abs(t)
            y = math.copysign(beam * (a ** 0.55), t)
            zz = keel + (rail - keel) * (a ** 2.4)
            verts.append((x, y, z + zz))
    for i in range(len(sections) - 1):
        for k in range(ring - 1):
            p = i * ring + k
            faces.append((p, p + ring, p + ring + 1, p + 1))
    faces.append(tuple(range(ring)))
    faces.append(tuple(range((len(sections) - 1) * ring, len(sections) * ring))[::-1])
    mesh(verts, faces, material)
    # A deck just below the rail.
    dv = []
    for x, beam, keel, rail in sections:
        dv += [(x, -beam * 0.93, z + rail - bulwark), (x, beam * 0.93, z + rail - bulwark)]
    mesh(dv, [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(len(sections) - 1)], deck)
    rail_m = mat("d0a050", "planks")
    for side in (-1, 1):
        for (x0, b0, _, r0), (x1, b1, _, r1) in zip(sections, sections[1:]):
            rod((x0, side * b0, z + r0), (x1, side * b1, z + r1), 0.014, rail_m, 5)


def sail(x, z_top, z_low, half_top, half_low, belly, material, stripe=None, turn=0.0):
    """A square sail bellying forwards from a yard at x."""
    nx, nz = 10, 8
    rot = Matrix.Rotation(turn, 3, "Z")
    verts = []
    for j in range(nz + 1):
        v = j / nz
        half = half_top + (half_low - half_top) * v
        for i in range(nx + 1):
            u = i / nx * 2 - 1
            out = belly * (1 - u * u * 0.8) * math.sin(math.pi * (0.12 + 0.78 * v))
            local = Vector((out + 0.04, u * half, 0))
            p = rot @ local
            verts.append((x + p.x, p.y, z_top + (z_low - z_top) * v))
    ob = mesh(verts, [], material, smooth=True)
    me = ob.data
    faces = [(j * (nx + 1) + i, j * (nx + 1) + i + 1, (j + 1) * (nx + 1) + i + 1, (j + 1) * (nx + 1) + i)
             for j in range(nz) for i in range(nx)]
    me.clear_geometry()
    me.from_pydata(verts, [], faces)
    for p in me.polygons:
        p.use_smooth = True
    if stripe:
        me.materials.append(stripe)
        for n, p in enumerate(me.polygons):
            if (n % nx) in (2, 7):
                p.material_index = 1
    yard = mat("5a3a22", "planks")
    for z, half in ((z_top, half_top), (z_low, half_low)):
        a, b = rot @ Vector((0.04, -half - 0.05, 0)), rot @ Vector((0.04, half + 0.05, 0))
        rod((x + a.x, a.y, z), (x + b.x, b.y, z), 0.016, yard, 6)


def furled_sail(x, z_top, half, turn=0.0):
    """A yard with its canvas rolled up and lashed under it."""
    rot = Matrix.Rotation(turn, 3, "Z")
    at = lambda u, z: (x + (rot @ Vector((0.04, u, 0))).x, (rot @ Vector((0.04, u, 0))).y, z)
    rod(at(-half - 0.05, z_top), at(half + 0.05, z_top), 0.016, mat("5a3a22", "planks"), 6)
    canvas, rope = mat("d8ceb4", "cloth"), mat("6a5434")
    steps = 8
    for i in range(steps):
        a, b = -half + 2 * half * i / steps, -half + 2 * half * (i + 1) / steps
        # It sags a little between the lashings.
        mid = (a + b) / 2
        rod(at(a, z_top - 0.035), at(mid, z_top - 0.055), 0.026, canvas, 8, 0.042)
        rod(at(mid, z_top - 0.055), at(b, z_top - 0.035), 0.042, canvas, 8, 0.026)
        rod(at(a, z_top + 0.015), at(a, z_top - 0.065), 0.007, rope, 4)


def mast(x, h, z=0.1, r=0.028, flag=None):
    wood = mat("6a4626", "planks")
    rod((x, 0, z), (x, 0, h), r, wood, 8, r * 0.55)
    if flag:
        mesh([(x, 0, h + 0.14), (x - 0.3, 0.02, h + 0.1), (x, 0, h + 0.03)], [(0, 1, 2)], mat(flag, "cloth"))
        rod((x, 0, h), (x, 0, h + 0.15), 0.006, wood, 4)


def stays(a, b):
    rod(a, b, 0.0045, mat("3a2c1c"), 4)


def cog(furled=False):
    wood, deck = mat("7a4c2a", "planks"), mat("b88c58", "planks")
    hull([(-0.82, 0.14, 0.12, 0.44), (-0.62, 0.27, 0.0, 0.34), (-0.2, 0.33, -0.08, 0.25),
          (0.3, 0.32, -0.08, 0.25), (0.66, 0.22, -0.01, 0.33), (0.9, 0.02, 0.2, 0.46)], wood, deck, bulwark=0.07)
    # Castles fore and aft.
    for x0, x1, z in ((-0.82, -0.46, 0.38), (0.54, 0.76, 0.34)):
        box((x0 + x1) / 2, 0, z, x1 - x0, 0.42, 0.04, deck)
        for y in (-0.21, 0.21):
            box((x0 + x1) / 2, y, z + 0.04, x1 - x0, 0.025, 0.1, wood)
            for x in (x0, x1):
                box(x, y, z - 0.1, 0.035, 0.035, 0.27, mat("d0a050", "planks"))
    mast(0.0, 1.55, flag="b82820")
    if furled:
        furled_sail(0.0, 1.32, 0.48, turn=0.3)
    else:
        sail(0.0, 1.32, 0.52, 0.46, 0.52, 0.22, mat("ece2c8", "cloth"), mat("a83428", "cloth"), turn=0.3)
    rod((0.84, 0, 0.42), (1.16, 0, 0.62), 0.02, wood, 6)
    for end in ((1.14, 0, 0.6), (-0.8, 0, 0.5)):
        stays((0, 0, 1.52), end)
    for y in (-0.31, 0.31):
        stays((0, 0, 1.45), (-0.16, y, 0.26))
    for i, (x, y) in enumerate([(0.3, -0.12), (0.4, 0.1), (-0.3, 0.1)]):
        crate(x, y, 0.18, 0.11, i * 0.5) if i else barrel(x, y, 0.18, 1.0)


def fullrig(furled=False):
    """A three-masted sailing ship, for around 1800."""
    black, deck, white = mat("2e2620", "planks"), mat("b89466", "planks"), mat("e8e0c8")
    hull([(-1.2, 0.17, 0.08, 0.46), (-0.95, 0.27, -0.03, 0.34), (-0.4, 0.3, -0.09, 0.27),
          (0.4, 0.3, -0.09, 0.27), (0.95, 0.21, -0.03, 0.31), (1.28, 0.02, 0.16, 0.4)], black, deck, bulwark=0.06)
    for side in (-1, 1):
        rod((-1.0, side * 0.29, 0.21), (0.95, side * 0.24, 0.19), 0.022, white, 6)
        for i in range(8):
            box(-0.75 + i * 0.22, side * 0.305, 0.17, 0.05, 0.02, 0.05, mat("181410"))
    box(-0.98, 0, 0.3, 0.38, 0.46, 0.16, black)
    for i, (x, h) in enumerate(((-0.62, 1.7), (0.05, 2.05), (0.7, 1.82))):
        mast(x, h, 0.2, flag="b82820" if i == 1 else None)
        levels = [(0.55, 0.95, 0.36), (1.0, 1.35, 0.3), (1.39, h - 0.08, 0.22)]
        for low, high, half in levels:
            if furled:
                furled_sail(x, high, half * 0.9, turn=0.34)
            else:
                sail(x, high, low, half * 0.86, half, 0.13, mat("e8dfc4", "cloth"), turn=0.34)
        for y in (-0.29, 0.29):
            stays((x, 0, h - 0.05), (x - 0.14, y, 0.28))
    rod((1.18, 0, 0.38), (1.72, 0, 0.66), 0.024, mat("6a4626", "planks"), 6, 0.012)
    for z, x in () if furled else ((1.75, 1.66), (1.3, 1.45)):
        mesh([(0.72, 0, z), (x, 0, 0.64), (0.82, 0.03, 0.5)], [(0, 1, 2)], mat("e8dfc4", "cloth"))


def steamer():
    iron, red, white, deck = mat("26282e", "plain", 0.45), mat("8c2c24", "plain", 0.5), mat("e4ded0"), mat("b08c60", "planks")
    secs = [(-1.3, 0.17, 0.04, 0.34), (-0.95, 0.28, -0.04, 0.29), (-0.2, 0.31, -0.08, 0.28),
            (0.6, 0.3, -0.08, 0.28), (1.08, 0.2, -0.02, 0.32), (1.42, 0.01, 0.14, 0.4)]
    hull(secs, iron, deck, bulwark=0.05)
    hull([(x, b * 1.01, k - 0.005, min(r, 0.075)) for x, b, k, r in secs], red, red)
    box(-0.25, 0, 0.22, 0.82, 0.38, 0.17, white)
    box(-0.25, 0, 0.39, 0.9, 0.44, 0.025, mat("8a6440", "planks"))
    box(0.04, 0, 0.41, 0.26, 0.26, 0.14, white)
    gable(0.04, 0, 0.55, 0.26, 0.26, 0.05, mat("50586a"), white, eave=0.02)
    for i in range(6):
        for side in (-1, 1):
            box(-0.6 + i * 0.14, side * 0.191, 0.27, 0.055, 0.012, 0.06, mat("34404e", "plain", 0.3), bevel=0)
    for x in (-0.38,):
        rod((x, 0, 0.4), (x - 0.06, 0, 1.12), 0.105, mat("b0382c", "plain", 0.5), 12)
        rod((x - 0.052, 0, 1.0), (x - 0.064, 0, 1.17), 0.11, iron, 12)
    # Paddle boxes.
    for side in (-1, 1):
        y = side * 0.34
        verts = [(0.02 + math.cos(a) * 0.3, yy, 0.12 + math.sin(a) * 0.3)
                 for yy in (y - 0.06, y + 0.06) for a in [math.pi * k / 10 for k in range(11)]]
        faces = [(k, k + 1, k + 12, k + 11) for k in range(10)]
        faces += [tuple(range(11)), tuple(range(11, 22))[::-1]]
        mesh(verts, faces, white)
        for k in range(1, 10, 2):
            a = math.pi * k / 10
            rod((0.02, y + side * 0.07, 0.12), (0.02 + math.cos(a) * 0.26, y + side * 0.07, 0.12 + math.sin(a) * 0.26), 0.008, mat("b0382c"), 4)
    for x, h in ((0.72, 1.35), (-0.95, 1.15)):
        mast(x, h, 0.2, 0.02, flag="284878")
        stays((x, 0, h - 0.03), (x + 0.45, 0, 0.3))
        stays((x, 0, h - 0.03), (x - 0.35, 0, 0.32))
    for i, x in enumerate((0.5, 0.66, 0.9)):
        crate(x, (-0.1, 0.09, -0.02)[i], 0.23, 0.12, i * 0.4)
    rod((1.36, 0, 0.38), (1.68, 0, 0.55), 0.016, mat("6a4626", "planks"), 6)


def barge(loaded):
    wood, deck = mat("6e4628", "planks"), mat("a87c4c", "planks")
    hull([(-0.86, 0.15, 0.07, 0.2), (-0.64, 0.25, -0.03, 0.17), (0.5, 0.25, -0.03, 0.17), (0.92, 0.05, 0.08, 0.24)],
         wood, deck, bulwark=0.04)
    box(-0.62, 0, 0.12, 0.24, 0.32, 0.18, mat("c8b490", "planks"))
    gable(-0.62, 0, 0.3, 0.24, 0.32, 0.09, mat("7c4a34", "tiles"), mat("c8b490", "planks"), eave=0.03)
    man(-0.38, 0.14, 0.14)
    rod((-0.42, 0.18, 0.55), (-0.7, 0.34, -0.05), 0.009, wood, 4)
    if loaded:
        for i in range(8):
            x, y = -0.2 + (i % 4) * 0.22, -0.09 + (i // 4) * 0.18
            if i % 3 == 0:
                barrel(x, y, 0.12, 1.2)
            else:
                ball(x, y, 0.19, 0.11, mat("c8b084", "cloth"), squash=0.75, rough=0.2, seed=i)


def steambarge(loaded):
    iron, deck = mat("2e3036", "plain", 0.45), mat("a87c4c", "planks")
    hull([(-0.9, 0.15, 0.05, 0.22), (-0.66, 0.25, -0.03, 0.19), (0.55, 0.25, -0.03, 0.19), (0.95, 0.04, 0.08, 0.26)],
         iron, deck, bulwark=0.04)
    box(-0.5, 0, 0.15, 0.3, 0.3, 0.17, mat("e4ded0"))
    box(-0.5, 0, 0.32, 0.36, 0.36, 0.02, mat("50586a"))
    rod((-0.7, 0, 0.2), (-0.73, 0, 0.82), 0.065, iron, 10)
    rod((-0.722, 0, 0.66), (-0.726, 0, 0.73), 0.072, mat("b0382c"), 10)
    if loaded:
        for i in range(10):
            x, y = -0.18 + (i % 5) * 0.18, -0.09 + (i // 5) * 0.18
            ball(x, y, 0.19, 0.11, mat("34302e" if i % 2 else "8a6844"), squash=0.6, rough=0.45, seed=i, detail=1)


def train(loaded):
    iron, red = mat("2c2f36", "plain", 0.35), mat("9c3428", "plain", 0.5)
    rod((0.0, 0, 0.26), (0.55, 0, 0.26), 0.13, iron, 12)
    box(-0.14, 0, 0.14, 0.28, 0.3, 0.34, iron)
    box(-0.14, 0, 0.48, 0.34, 0.34, 0.03, red)
    rod((0.44, 0, 0.38), (0.44, 0, 0.62), 0.045, iron, 10, 0.07)
    ball(0.2, 0, 0.39, 0.06, mat("d8a830", "plain", 0.25))
    box(0.18, 0, 0.1, 0.9, 0.22, 0.05, red)
    for x in (-0.18, 0.05, 0.28, 0.5):
        for y in (-0.13, 0.13):
            rod((x, y - 0.02, 0.085), (x, y + 0.02, 0.085), 0.085, iron, 12)
    wood = mat("8a5c38", "planks")
    box(-0.72, 0, 0.13, 0.6, 0.3, 0.17, wood)
    for x in (-0.92, -0.52):
        for y in (-0.14, 0.14):
            rod((x, y - 0.02, 0.075), (x, y + 0.02, 0.075), 0.075, iron, 12)
    rod((-0.44, 0, 0.16), (-0.28, 0, 0.16), 0.015, iron, 5)
    if loaded:
        for i in range(8):
            ball(-0.93 + (i % 4) * 0.14, -0.06 + (i // 4) * 0.12, 0.31, 0.09, mat("2a282c"), squash=0.7, rough=0.4, seed=i, detail=1)


# ---- What lies on a market table ----
def trestle_bare():
    """A plank on two pairs of splayed legs."""
    wood = mat("9a7446", "planks")
    box(0, -0.12, 0.17, 0.72, 0.28, 0.035, wood)
    for x in (-0.28, 0.28):
        for y in (-0.22, -0.02):
            rod((x - 0.05, y, 0), (x, y, 0.18), 0.018, wood, 6)
            rod((x + 0.05, y, 0), (x, y, 0.18), 0.018, wood, 6)


def covered_trestle():
    """A trestle with the two posts behind it that carry a cover."""
    trestle_bare()
    for x in (-0.36, 0.36):
        rod((x, 0.2, 0), (x, 0.2, 0.68), 0.02, mat("9a7446", "planks"))
        rod((x, -0.26, 0), (x, -0.26, 0.2), 0.02, mat("9a7446", "planks"))


def table_cloth():
    covered_trestle()
    colours = ["a8383b", "3b5e8c", "c8963e", "e6dec8"]
    for i in range(6):
        x, z = -0.27 + (i % 3) * 0.27, 0.205 + (i // 3) * 0.05
        box(x, -0.13 + (i // 3) * 0.02, z, 0.22, 0.2, 0.045, mat(colours[(i + i // 3) % 4], "cloth"), turn=(i % 3 - 1) * 0.08, bevel=0.012)


def table_bread():
    covered_trestle()
    for i in range(9):
        ball(-0.28 + (i % 5) * 0.14, -0.19 + (i // 5) * 0.12, 0.235, 0.055, mat(["c8883c", "b06c2c", "d8a050"][i % 3]), squash=0.6, rough=0.12, seed=i)
    for k, x in enumerate((-0.44, 0.45)):
        ball(x, -0.14, 0.07, 0.08, mat("c8b084", "cloth"), squash=1.1, rough=0.2, seed=40 + k)
        ball(x, -0.14, 0.15, 0.045, mat("f0e8d8"), squash=0.4, seed=50 + k)


def table_fish():
    covered_trestle()
    silver, back = mat("b8c4d0", "plain", 0.35), mat("6a7c94", "plain", 0.45)
    for i in range(10):
        x, y = -0.27 + (i % 5) * 0.13, -0.19 + (i // 5) * 0.12
        rod((x - 0.05, y, 0.228), (x, y + 0.012, 0.232), 0.008, silver if i % 3 else back, 6, 0.028)
        rod((x, y + 0.012, 0.232), (x + 0.05, y + 0.02, 0.228), 0.028, silver if i % 3 else back, 6, 0.006)
    barrel(-0.46, -0.12, 0, 1.2)
    basket(0.46, -0.14)


def table_iron():
    covered_trestle()
    iron, dull = mat("4a4c54", "plain", 0.4), mat("6a5a50", "plain", 0.5)
    for k, x in enumerate((-0.27, -0.12)):
        rod((x, -0.16, 0.2), (x, -0.16, 0.27), 0.045, iron, 10, 0.058)
    for k in range(4):
        x = 0.02 + k * 0.055
        rod((x, -0.23, 0.215), (x + 0.02, -0.04, 0.215), 0.01, mat("8a6438", "planks"), 5)
        box(x + 0.02, -0.04, 0.205, 0.05, 0.035, 0.035, iron)
    box(0.28, -0.13, 0.205, 0.12, 0.1, 0.05, dull)
    box(0.29, -0.13, 0.255, 0.18, 0.07, 0.03, iron)


# ---- Small things about a yard and a quay ----
def laundry():
    wood = mat("7a5a34", "planks")
    for x in (-0.32, 0.32):
        rod((x, 0, 0), (x, 0, 0.34), 0.015, wood, 6)
    rod((-0.32, 0, 0.32), (0, 0, 0.29), 0.004, mat("4a3c2c"), 4)
    rod((0, 0, 0.29), (0.32, 0, 0.32), 0.004, mat("4a3c2c"), 4)
    for i, (x, w, h, c) in enumerate(((-0.22, 0.1, 0.14, "f2eee4"), (-0.08, 0.09, 0.11, "d8ccb0"), (0.07, 0.14, 0.17, "f4f0e8"), (0.22, 0.08, 0.1, "8ca0b8"))):
        box(x, 0, 0.29 - h, w, 0.012, h, mat(c, "cloth"), turn=(i % 2) * 0.12)


def handcart():
    wood = mat("8a6438", "planks")
    box(0, 0, 0.1, 0.3, 0.18, 0.025, wood)
    for y in (-0.085, 0.085):
        box(0, y, 0.12, 0.3, 0.018, 0.06, wood)
        rod((-0.14, y, 0.12), (-0.32, y, 0.16), 0.012, wood, 5)
    for y in (-0.11, 0.11):
        wheel(0.05, y, 0.1, 0.09)
    ball(0.04, 0, 0.17, 0.065, mat("c8b084", "cloth"), squash=0.8, rough=0.25, seed=3)


def well_pump():
    stone, wood, iron = mat("9a948a", "stone"), mat("7a5a34", "planks"), mat("3a3a40", "plain", 0.45)
    rod((0, 0, 0), (0, 0, 0.12), 0.14, stone, 12)
    rod((0, 0, 0.1), (0, 0, 0.122), 0.1, mat("1c2830", "plain", 0.3), 12)
    for x in (-0.13, 0.13):
        rod((x, 0, 0.1), (x, 0, 0.38), 0.016, wood, 6)
    rod((-0.15, 0, 0.36), (0.15, 0, 0.36), 0.014, iron, 8)
    rod((0, 0, 0.36), (0, 0, 0.2), 0.004, iron, 4)
    rod((0, 0, 0.15), (0, 0, 0.21), 0.035, wood, 8, 0.042)
    gable(0, 0, 0.38, 0.34, 0.2, 0.09, mat("7c4a34", "tiles"), wood)


def woodstack():
    ends, bark = mat("c89c64", "planks"), mat("6a4a2c", "planks")
    for row in range(4):
        for i in range(7 - row % 2):
            x, z = -0.18 + i * 0.06 + (row % 2) * 0.03, 0.03 + row * 0.052
            rod((x, -0.07, z), (x, 0.07, z), 0.029, bark, 8)
            rod((x, -0.074, z), (x, -0.07, z), 0.026, ends, 8)
    box(0, 0, 0.245, 0.48, 0.2, 0.02, bark)


def bench_pots():
    wood = mat("8a6438", "planks")
    box(0, 0, 0.09, 0.34, 0.11, 0.022, wood)
    for x in (-0.13, 0.13):
        box(x, 0, 0, 0.03, 0.09, 0.09, wood)
    for k, x in enumerate((-0.09, 0.09)):
        rod((x, 0, 0.11), (x, 0, 0.16), 0.028, mat("b05c38"), 9, 0.042)
        for i in range(5):
            ball(x + math.cos(i * 1.3) * 0.022, math.sin(i * 1.3) * 0.022, 0.18 + (i % 2) * 0.015, 0.022, mat(["4c7c30", "c84858" if k else "e0b030"][i % 3 == 0]), seed=i, detail=1)


def slipway():
    """A hull in frame on the stocks."""
    wood, fresh = mat("7a5030", "planks"), mat("c89860", "planks")
    for x in (-0.45, 0.0, 0.45):
        box(x, 0, 0, 0.1, 0.62, 0.08, wood)
    rod((-0.62, 0, 0.12), (0.55, 0, 0.12), 0.03, wood, 8)
    rod((0.55, 0, 0.12), (0.72, 0, 0.42), 0.028, wood, 8)
    rod((-0.62, 0, 0.12), (-0.68, 0, 0.46), 0.028, wood, 8)
    for i in range(7):
        x = -0.48 + i * 0.165
        half = 0.27 - abs(x) * 0.2
        for side in (-1, 1):
            rod((x, 0, 0.12), (x, side * half * 0.75, 0.17), 0.016, fresh, 6)
            rod((x, side * half * 0.75, 0.17), (x, side * half, 0.34), 0.016, fresh, 6)
    for side in (-1, 1):
        rod((-0.66, 0, 0.4), (-0.3, side * 0.21, 0.33), 0.012, fresh, 5)
        rod((-0.3, side * 0.21, 0.33), (0.2, side * 0.23, 0.33), 0.012, fresh, 5)
        rod((0.2, side * 0.23, 0.33), (0.68, 0, 0.4), 0.012, fresh, 5)
        rod((-0.12, side * 0.4, 0), (-0.12, side * 0.25, 0.28), 0.014, wood, 6)
