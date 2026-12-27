"""Seamless ground textures: grass, meadow, cobbles, earth, sand, water and
ploughed field."""
import os

import numpy as np
from PIL import Image, ImageDraw

N = 512
rng = np.random.default_rng(7)


def noise(cells):
    """Smooth noise from 0 to 1 that wraps at the edges."""
    g = rng.random((cells, cells))
    t = np.arange(N) * cells / N
    i = t.astype(int) % cells
    f = t - t.astype(int)
    f = f * f * (3 - 2 * f)
    j = (i + 1) % cells
    top = g[np.ix_(i, i)] * (1 - f)[None, :] + g[np.ix_(i, j)] * f[None, :]
    low = g[np.ix_(j, i)] * (1 - f)[None, :] + g[np.ix_(j, j)] * f[None, :]
    return top * (1 - f)[:, None] + low * f[:, None]


def paint(colour, parts):
    base = np.ones((N, N, 3)) * np.array(colour, float)
    shade = 1 + sum((noise(c) - 0.5) * a for c, a in parts)
    return base * shade[..., None]


def picture(img):
    return Image.fromarray(np.clip(img, 0, 255).astype(np.uint8), "RGB")


def strokes(image, count, draw_one):
    """Draws small marks, repeated across the edges so that the tile wraps."""
    pen = ImageDraw.Draw(image)
    for _ in range(count):
        x, y = rng.integers(0, N, 2)
        draw = draw_one()
        for dx in (-N, 0, N):
            for dy in (-N, 0, N):
                if -20 < x + dx < N + 20 and -20 < y + dy < N + 20:
                    draw(pen, int(x + dx), int(y + dy))


def pick(colours):
    return colours[rng.integers(0, len(colours))]


def blade(colours, long):
    def one():
        c, lean, h = pick(colours), int(rng.integers(-3, 4)), int(rng.integers(long // 2, long + 1))
        return lambda pen, x, y: pen.line([(x, y), (x + lean, y - h)], fill=c, width=1)
    return one


def dot(colours, most):
    def one():
        c, r = pick(colours), int(rng.integers(1, most + 1))
        return lambda pen, x, y: pen.ellipse([x - r, y - r * 0.7, x + r, y + r * 0.7], fill=c)
    return one


def pebble(colours, most):
    def one():
        c, r = pick(colours), int(rng.integers(2, most + 1))
        dark = tuple(int(v * 0.6) for v in c)

        def draw(pen, x, y):
            pen.ellipse([x - r + 1, y - r * 0.6 + 2, x + r + 1, y + r * 0.6 + 2], fill=dark)
            pen.ellipse([x - r, y - r * 0.6, x + r, y + r * 0.6], fill=c)
        return draw
    return one


def tuft(colours):
    def one():
        cs = [pick(colours) for _ in range(7)]
        leans = rng.integers(-6, 7, 7)
        hs = rng.integers(6, 13, 7)

        def draw(pen, x, y):
            pen.ellipse([x - 6, y - 2, x + 6, y + 3], fill=(72, 94, 42))
            for k in range(7):
                pen.line([(x + k - 3, y), (x + k - 3 + int(leans[k]), y - int(hs[k]))], fill=cs[k], width=1)
        return draw
    return one


def grass(base, lush, flowers):
    img = picture(paint(base, [(4, 0.2), (13, 0.18), (48, 0.16), (128, 0.14)]))
    greens = [tuple(int(v * k) for v in base) for k in (0.72, 0.85, 1.12, 1.28, 1.4)]
    strokes(img, 9000, blade(greens, 8))
    strokes(img, lush, tuft(greens[1:]))
    strokes(img, flowers, dot([(232, 226, 196), (230, 196, 70), (196, 150, 200), (226, 232, 238)], 2))
    strokes(img, 60, pebble([(150, 148, 132), (132, 128, 112)], 4))
    return img


def earth():
    img = picture(paint((150, 120, 82), [(5, 0.24), (20, 0.2), (80, 0.22), (256, 0.16)]))
    strokes(img, 2600, dot([(176, 148, 106), (120, 94, 62), (164, 136, 96)], 2))
    strokes(img, 340, pebble([(170, 156, 130), (138, 122, 100), (190, 176, 148)], 5))
    strokes(img, 70, tuft([(112, 128, 58), (140, 148, 72)]))
    return img


def sand():
    img = picture(paint((206, 184, 134), [(6, 0.16), (24, 0.12), (96, 0.14), (256, 0.14)]))
    strokes(img, 3500, dot([(228, 210, 164), (176, 154, 110), (196, 172, 124)], 1))
    strokes(img, 220, pebble([(168, 156, 138), (214, 204, 182), (132, 120, 104)], 5))
    strokes(img, 40, dot([(236, 230, 214)], 3))
    strokes(img, 90, blade([(108, 110, 62), (84, 92, 54)], 12))
    return img


def cobbles():
    cells = 20
    step = N / cells
    pts = np.array([[(i + 0.5 + rng.uniform(-0.3, 0.3)) * step, (j + 0.5 * (i % 2) + rng.uniform(-0.3, 0.3)) * step]
                    for i in range(cells) for j in range(cells)])
    yy, xx = np.mgrid[0:N, 0:N]
    d1 = np.full((N, N), 1e9)
    d2 = np.full((N, N), 1e9)
    which = np.zeros((N, N), int)
    for k, (px, py) in enumerate(pts):
        dx = np.minimum(abs(xx - px), N - abs(xx - px))
        dy = np.minimum(abs(yy - py), N - abs(yy - py))
        d = np.hypot(dx, dy * 1.2)
        closer = d < d1
        d2 = np.where(closer, d1, np.minimum(d2, d))
        which = np.where(closer, k, which)
        d1 = np.where(closer, d, d1)
    tone = rng.uniform(0.76, 1.2, len(pts))[which]
    warm = rng.uniform(-10, 14, len(pts))[which]
    lift = np.clip(1.16 - d1 / step * 0.55, 0.72, 1.16)
    mortar = np.clip((d2 - d1) / 3.0, 0, 1)
    img = np.array([156, 146, 130.0]) * (tone * lift * (0.55 + 0.45 * mortar))[..., None]
    img[..., 0] += warm
    img = picture(img * (1 + (noise(160) - 0.5) * 0.22 + (noise(9) - 0.5) * 0.18)[..., None])
    strokes(img, 90, blade([(96, 112, 56), (120, 130, 66)], 7))
    return img


def water():
    yy, xx = np.mgrid[0:N, 0:N] / N * 2 * np.pi
    warp = (noise(5) - 0.5) * 5 + (noise(11) - 0.5) * 2
    # Swells of several lengths crossing, each a whole number of times across.
    height = sum(a * np.sin(fx * xx + fy * yy + warp * w + p)
                 for fx, fy, a, w, p in [(3, 7, 1.0, 1.0, 0.0), (-5, 11, 0.7, 1.4, 1.7), (13, 17, 0.35, 0.8, 3.1), (-23, 29, 0.2, 0.6, 0.5)])
    height = height / 2.25 + (noise(48) - 0.5) * 0.5
    deep, light = np.array([30, 78, 104.0]), np.array([62, 128, 148.0])
    t = np.clip(height * 0.75 + 0.45, 0, 1)[..., None]
    img = deep * (1 - t) + light * t
    crest = np.clip(height - 0.52, 0, 1) * np.clip(noise(32) * 2 - 0.8, 0, 1)
    img += (crest * 3.2)[..., None] * np.array([110, 130, 130.0])
    return picture(img * (1 + (noise(4) - 0.5) * 0.2)[..., None])


def field():
    yy, xx = np.mgrid[0:N, 0:N] / N
    img = paint((128, 92, 58), [(8, 0.2), (64, 0.24), (256, 0.2)])
    ridge = np.sin((yy * 24 + (noise(6) - 0.5) * 0.5) * 2 * np.pi)
    img *= (1 + 0.28 * ridge)[..., None]
    img = picture(img)
    strokes(img, 900, pebble([(150, 116, 78), (100, 72, 46), (166, 136, 96)], 3))
    return img


def snow():
    img = picture(paint((226, 232, 240), [(5, 0.08), (20, 0.07), (96, 0.06), (256, 0.05)]))
    strokes(img, 1400, dot([(246, 250, 255), (206, 216, 232)], 2))
    strokes(img, 220, blade([(150, 136, 110), (168, 156, 128)], 7))
    return img


def write(art):
    pictures = (("grass", grass((108, 136, 58), 260, 130)), ("meadow", grass((134, 142, 64), 520, 520)),
                ("cobble", cobbles()), ("earth", earth()), ("sand", sand()), ("water", water()), ("field", field()), ("snow", snow()))
    for name, img in pictures:
        img.quantize(192, method=Image.Quantize.MEDIANCUT).save(os.path.join(art, f"ground_{name}.png"), optimize=True)
