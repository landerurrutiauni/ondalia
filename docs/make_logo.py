"""Logo de Nova IPTV: un eclipse con «anillo de diamante».

Azulejo oscuro, un anillo violeta (la corona) alrededor de un disco negro y
un destello blanco en la parte superior derecha del anillo.
Se dibuja a 4x y se reduce para que los bordes queden suaves.
"""
import math
import sys

import numpy as np
from PIL import Image, ImageFilter

OUT = sys.argv[1]
S = 1024 * 4  # supermuestreo
yy, xx = np.mgrid[0:S, 0:S].astype(np.float32) / S  # 0..1


def rounded_square_mask(radius=0.225, inset=0.0):
    # Superelipse suave como los iconos de las apps.
    n = 5.0
    cx = cy = 0.5
    half = 0.5 - inset
    dx = np.abs(xx - cx) / half
    dy = np.abs(yy - cy) / half
    v = dx**n + dy**n
    return np.clip((1.0 - v) * 60, 0, 1)


def lerp(a, b, t):
    return a + (b - a) * t


def hexrgb(h):
    h = h.lstrip("#")
    return np.array([int(h[i : i + 2], 16) for i in (0, 2, 4)], np.float32) / 255


# --- fondo: casi negro con un halo violeta muy tenue detrás del anillo
cx, cy = 0.5, 0.52
r = np.hypot(xx - cx, yy - cy)
bg_in = hexrgb("#1a1024")
bg_out = hexrgb("#09070d")
t = np.clip(r / 0.75, 0, 1)[..., None]
img = lerp(bg_in, bg_out, t**0.8)

# --- corona: anillo con brillo
R = 0.285  # radio del anillo
# Color y grosor según el ángulo: más claro y grueso arriba a la derecha.
ang = np.arctan2(yy - cy, xx - cx)  # -pi..pi, 0 = derecha, -pi/2 = arriba
flare_ang = -math.pi / 4  # arriba a la derecha
da = np.abs(np.angle(np.exp(1j * (ang - flare_ang))))  # distancia angular 0..pi
near = np.clip(1 - da / math.pi, 0, 1)[..., None]
W = 0.026 + 0.030 * near[..., 0] ** 1.5  # grosor
d = np.abs(r - R)
ring = np.clip(1 - d / (W / 2), 0, 1)
ring = ring**0.6
violet = hexrgb("#7b2ff0")
lilac = hexrgb("#c99bff")
ring_col = lerp(violet, lilac, near**2.2)

# resplandor exterior (glow) del anillo
glow = np.exp(-(((r - R) / 0.075) ** 2))[..., None] * (0.25 + 0.45 * near)
glow_in = np.exp(-(((r - R) / 0.03) ** 2))[..., None] * 0.35
img = img + glow * hexrgb("#6a22d8") + glow_in * hexrgb("#9f45f5")
img = lerp(img, ring_col, ring[..., None])

# disco de la luna: negro, tapa el halo interior
moon = np.clip((R - 0.012 - r) / 0.004, 0, 1)[..., None]
moon_col = lerp(hexrgb("#0b0810"), hexrgb("#120c1a"), np.clip(1 - r / R, 0, 1)[..., None])
img = lerp(img, moon_col, moon)

# --- destello («diamante») en el anillo, arriba a la derecha
fx = cx + R * math.cos(flare_ang)
fy = cy + R * math.sin(flare_ang)
fr = np.hypot(xx - fx, yy - fy)
core = np.exp(-((fr / 0.028) ** 2))[..., None]
halo = np.exp(-((fr / 0.085) ** 2))[..., None]
wide = np.exp(-((fr / 0.19) ** 2))[..., None]
img = img + wide * hexrgb("#7a3fe0") * 0.35 + halo * hexrgb("#e2ccff") * 0.75
img = lerp(img, np.ones(3, np.float32), np.clip(core * 1.15, 0, 1))
# destello horizontal suave (reflejo de lente), corto
streak = np.exp(-(((yy - fy) / 0.006) ** 2) - (((xx - fx) / 0.11) ** 2))[..., None]
img = img + streak * hexrgb("#f1e6ff") * 0.55

img = np.clip(img, 0, 1)

# --- recorte del azulejo
mask = rounded_square_mask(inset=0.0)
rgba = np.dstack([img, mask])
im = Image.fromarray((rgba * 255).astype(np.uint8), "RGBA")
im = im.resize((1024, 1024), Image.LANCZOS)
im.save(OUT)
print("ok", OUT)
