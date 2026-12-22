#!/usr/bin/env python3
"""Generate INKFRONT launcher icons: paper square, ink doodle warrior, crayon scribbles."""
from PIL import Image, ImageDraw
import os

ROOT = os.path.join(os.path.dirname(__file__), "..")
SIZES = {"mdpi": 48, "hdpi": 72, "xhdpi": 96, "xxhdpi": 144, "xxxhdpi": 192}
PAPER = (247, 242, 228, 255)
INK = (26, 26, 32, 255)
RED = (214, 84, 64, 255)
TEAL = (54, 158, 168, 255)

def make(n):
    S = 4
    W = n * S
    img = Image.new("RGBA", (W, W), PAPER)
    d = ImageDraw.Draw(img)
    def w(px):
        return max(2, int(W * px))
    d.rounded_rectangle([w(0.045), w(0.045), W - w(0.045), W - w(0.045)], radius=int(W*0.13), outline=INK, width=w(0.05))

    # crayon scribbles for the Color Tribe (right side)
    for i in range(3):
        y = W * (0.20 + 0.09 * i)
        d.line([(W*0.66, y), (W*0.90, y + W*0.05)], fill=RED, width=w(0.045))
    for i in range(3):
        y = W * (0.68 + 0.085 * i)
        d.line([(W*0.70, y), (W*0.92, y + W*0.04)], fill=TEAL, width=w(0.045))

    # doodle warrior
    hx, hy, hr = W * 0.34, W * 0.34, W * 0.155
    d.line([(W*0.34, W*0.50), (W*0.34, W*0.73)], fill=INK, width=w(0.065))
    d.line([(W*0.34, W*0.73), (W*0.23, W*0.86)], fill=INK, width=w(0.055))
    d.line([(W*0.34, W*0.73), (W*0.45, W*0.86)], fill=INK, width=w(0.055))
    d.line([(W*0.34, W*0.57), (W*0.47, W*0.62)], fill=INK, width=w(0.045))
    d.line([(W*0.34, W*0.56), (W*0.19, W*0.50)], fill=INK, width=w(0.045))
    d.line([(W*0.19, W*0.50), (W*0.10, W*0.30)], fill=INK, width=w(0.05))
    d.ellipse([hx - hr, hy - hr, hx + hr, hy + hr], fill=PAPER, outline=INK, width=w(0.055))
    r = hr
    for ex in (-0.42, 0.14):
        d.ellipse([hx + r*ex, hy - r*0.28, hx + r*(ex + 0.28), hy - r*0.28 + r*0.34], fill=INK)
    d.arc([hx - r*0.45, hy - r*0.05, hx + r*0.45, hy + r*0.60], 25, 155, fill=INK, width=w(0.035))
    img.resize((n, n), Image.LANCZOS).save(os.path.join(ROOT, "android", "res", "mipmap-" + {
        "mdpi": "mdpi", "hdpi": "hdpi", "xhdpi": "xhdpi", "xxhdpi": "xxhdpi", "xxxhdpi": "xxxhdpi"}[
        [k for k, v in SIZES.items() if v == n][0]], "ic_launcher.png"))

for dpi, n in SIZES.items():
    out = os.path.join(ROOT, "android", "res", "mipmap-" + dpi)
    os.makedirs(out, exist_ok=True)
    SIZES_TMP = None
    # inline save for clarity
    import copy
    W = n * 4
    img = None
    # reuse make() but write explicitly
    class _Fake: pass
    # make() saves via lookup; call it
    make(n)
    Image.open(os.path.join(out, "ic_launcher.png")).save(os.path.join(out, "ic_launcher.png"))
print("icons written")
