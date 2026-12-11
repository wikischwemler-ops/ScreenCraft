"""Draws the installer wizard images (own artwork in the style of the program icon).

Usage: python tools/make_wizard_images.py
Writes packaging/wizard-large-100.bmp, -200.bmp and wizard-small-100.bmp, -200.bmp.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent.parent / "packaging"
RED = (239, 48, 56)
FONT_DIR = Path("C:/Windows/Fonts")


def font(name, size):
    try:
        return ImageFont.truetype(str(FONT_DIR / name), size)
    except OSError:
        return ImageFont.load_default()


def icon(size):
    """Same motif as the program icon: orange rounded square, white viewfinder."""
    k = 4  # supersampling
    s = size * k
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    grad = Image.new("RGBA", (s, s))
    gd = ImageDraw.Draw(grad)
    for y in range(s):
        t = y / s
        gd.line([(0, y), (s, y)], fill=(int(247 - 21 * t), int(146 - 64 * t), int(62 - 46 * t), 255))
    mask = Image.new("L", (s, s), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, s - 1, s - 1], radius=int(s * 0.22), fill=255)
    img.paste(grad, (0, 0), mask)
    d = ImageDraw.Draw(img)
    a, b, t = 0.22 * s, 0.42 * s, 0.075 * s
    for (x0, y0, dx, dy) in [(a, a, 1, 1), (s - a, a, -1, 1), (a, s - a, 1, -1), (s - a, s - a, -1, -1)]:
        xs = sorted([x0, x0 + dx * (b - a)])
        ys = sorted([y0, y0 + dy * t])
        d.rectangle([xs[0], ys[0], xs[1], ys[1]], fill="white")
        xs = sorted([x0, x0 + dx * t])
        ys = sorted([y0, y0 + dy * (b - a)])
        d.rectangle([xs[0], ys[0], xs[1], ys[1]], fill="white")
    r = 0.09 * s
    d.ellipse([s / 2 - r, s / 2 - r, s / 2 + r, s / 2 + r], fill="white")
    return img.resize((size, size), Image.LANCZOS)


def dashed_rect(d, box, color, width, dash, gap):
    x0, y0, x1, y1 = box
    for (ax, ay, bx, by) in [(x0, y0, x1, y0), (x1, y0, x1, y1), (x1, y1, x0, y1), (x0, y1, x0, y0)]:
        length = max(abs(bx - ax), abs(by - ay))
        pos = 0
        while pos < length:
            e = min(pos + dash, length)
            fx = lambda p: ax + (bx - ax) * p / length
            fy = lambda p: ay + (by - ay) * p / length
            d.line([(fx(pos), fy(pos)), (fx(e), fy(e))], fill=color, width=width)
            pos += dash + gap


def large(scale):
    w, h = 164 * scale, 314 * scale
    img = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(img)
    for y in range(h):
        t = y / h
        d.line([(0, y), (w, y)], fill=(int(28 + 14 * t), int(28 + 12 * t), int(31 + 12 * t)))
    # stylised "screens" in the background
    for i, (x, y, cw, ch) in enumerate([(18, 150, 70, 46), (76, 172, 72, 48), (30, 206, 60, 40)]):
        box = [x * scale, y * scale, (x + cw) * scale, (y + ch) * scale]
        d.rounded_rectangle(box, radius=4 * scale, fill=(62 + 10 * i, 62 + 10 * i, 68 + 10 * i),
                            outline=(120, 120, 130), width=max(1, scale))
    # red capture frame across the screens
    dashed_rect(d, [56 * scale, 162 * scale, 128 * scale, 232 * scale], RED, 2 * scale, 7 * scale, 4 * scale)
    for cx, cy in [(56, 162), (128, 162), (56, 232), (128, 232)]:
        r = 3 * scale
        d.rectangle([cx * scale - r, cy * scale - r, cx * scale + r, cy * scale + r], fill=RED)
    ic = icon(72 * scale)
    img.paste(ic, ((w - ic.width) // 2, 34 * scale), ic)
    title = font("segoeuib.ttf", 19 * scale)
    sub = font("segoeui.ttf", 10 * scale)
    for text, f, y, col in [("ScreenCraft", title, 254, (255, 255, 255)),
                            ("PrintScreen · frame · done", sub, 282, (210, 210, 216))]:
        tw = d.textlength(text, font=f)
        d.text(((w - tw) / 2, y * scale), text, font=f, fill=col)
    img.save(OUT / f"wizard-large-{scale * 100}.bmp")


def small(scale):
    s = 55 * scale
    img = Image.new("RGB", (s, s), (255, 255, 255))
    ic = icon(47 * scale)
    img.paste(ic, ((s - ic.width) // 2, (s - ic.height) // 2), ic)
    img.save(OUT / f"wizard-small-{scale * 100}.bmp")


if __name__ == "__main__":
    for sc in (1, 2):
        large(sc)
        small(sc)
    print("wizard images written to", OUT)
