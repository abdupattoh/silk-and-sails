"""Seamless ground textures: grass, cobbles, earth, water and ploughed field."""
import os

import numpy as np
from PIL import Image

N = 256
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


def cobbles():
    cells = 14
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
        d = np.hypot(dx, dy)
        closer = d < d1
        d2 = np.where(closer, d1, np.minimum(d2, d))
        which = np.where(closer, k, which)
        d1 = np.where(closer, d, d1)
    tone = rng.uniform(0.82, 1.14, len(pts))[which]
    lift = np.clip(1.12 - d1 / step * 0.5, 0.75, 1.12)
    mortar = np.clip((d2 - d1) / 3.0, 0, 1)
    img = np.array([160, 148, 128.0]) * (tone * lift * (0.62 + 0.38 * mortar))[..., None]
    return img * (1 + (noise(40) - 0.5) * 0.18)[..., None]


def speckle(img, count, colour, size=1):
    for _ in range(count):
        x, y = rng.integers(0, N, 2)
        for dy in range(size + 1):
            img[(y - dy) % N, x % N] = colour
    return img


def write(art):
    grass = paint((112, 140, 62), [(4, 0.22), (13, 0.2), (48, 0.2), (128, 0.22)])
    for c, n in (((150, 176, 78), 900), ((80, 108, 46), 900), ((188, 186, 96), 120)):
        grass = speckle(grass, n, c, 2)
    earth = paint((158, 128, 88), [(5, 0.25), (20, 0.2), (80, 0.25)])
    earth = speckle(earth, 260, (188, 170, 134))
    water = paint((40, 92, 112), [(6, 0.35), (16, 0.2)])
    yy, xx = np.mgrid[0:N, 0:N]
    ripple = np.sin((yy / N * 16 + noise(6) * 3) * np.pi * 2) * np.sin((xx / N * 3 + noise(4) * 2) * np.pi * 2)
    water += np.clip(ripple - 0.45, 0, 1)[..., None] * np.array([90, 120, 120.0])
    field = paint((134, 98, 62), [(8, 0.2), (64, 0.3)])
    field *= (1 + 0.22 * np.sin(yy / N * 20 * np.pi * 2))[..., None]
    for name, img in (("grass", grass), ("cobble", cobbles()), ("earth", earth), ("water", water), ("field", field)):
        Image.fromarray(np.clip(img, 0, 255).astype(np.uint8), "RGB").quantize(128).save(
            os.path.join(art, f"ground_{name}.png"), optimize=True)
