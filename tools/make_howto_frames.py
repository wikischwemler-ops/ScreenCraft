"""Draws the animated "how it works" frames shown in the installer (own artwork).

Usage: python tools/make_howto_frames.py
Writes packaging/howto/frame-00.bmp ... and prints the frame count.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent.parent / "packaging" / "howto"
W, H = 480, 250
SCREEN_H = 205  # the rest is the caption bar
RED = (239, 48, 56)
FONTS = Path("C:/Windows/Fonts")


def font(name, size):
    try:
        return ImageFont.truetype(str(FONTS / name), size)
    except OSError:
        return ImageFont.load_default()


F_CAP = font("segoeuib.ttf", 15)
F_SMALL = font("segoeui.ttf", 10)
F_KEY = font("segoeuib.ttf", 13)
F_TINY = font("segoeui.ttf", 9)

WIN_A = (40, 30, 220, 150)
WIN_B = (250, 55, 440, 170)
TRAY = (440, 186)


def lerp(a, b, t):
    return a + (b - a) * t


def ease(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


def desktop(d):
    for y in range(SCREEN_H):
        t = y / SCREEN_H
        d.line([(0, y), (W, y)], fill=(int(24 + 20 * t), int(40 + 30 * t), int(70 + 50 * t)))
    for box, title, accent in [(WIN_A, "Report.docx", (70, 110, 200)), (WIN_B, "Browser", (60, 150, 120))]:
        x0, y0, x1, y1 = box
        d.rounded_rectangle(box, radius=5, fill=(245, 246, 248), outline=(180, 185, 195))
        d.rounded_rectangle([x0, y0, x1, y0 + 16], radius=5, fill=accent)
        d.rectangle([x0, y0 + 10, x1, y0 + 16], fill=accent)
        d.text((x0 + 6, y0 + 2), title, font=F_TINY, fill="white")
        for i in range(5):
            yy = y0 + 26 + i * 14
            if yy + 6 < y1:
                d.rounded_rectangle([x0 + 10, yy, x1 - 10 - (i % 3) * 25, yy + 6], radius=3, fill=(205, 210, 220))
    # taskbar with tray icon
    d.rectangle([0, SCREEN_H - 24, W, SCREEN_H], fill=(20, 24, 34))
    for i in range(4):
        d.rounded_rectangle([190 + i * 26, SCREEN_H - 20, 208 + i * 26, SCREEN_H - 4], radius=3, fill=(70, 80, 100))
    tray_icon(d, TRAY[0], TRAY[1] + 7, 14)


def tray_icon(d, cx, cy, s):
    d.rounded_rectangle([cx - s / 2, cy - s / 2, cx + s / 2, cy + s / 2], radius=s * 0.22, fill=(45, 90, 220))
    k = s * 0.18
    for sx, sy in [(-1, -1), (1, -1), (-1, 1), (1, 1)]:
        px, py = cx + sx * s * 0.28, cy + sy * s * 0.28
        d.line([(px, py), (px - sx * k, py)], fill="white", width=1)
        d.line([(px, py), (px, py - sy * k)], fill="white", width=1)
    d.ellipse([cx - 1.5, cy - 1.5, cx + 1.5, cy + 1.5], fill="white")


def cursor(d, x, y, down=False):
    pts = [(x, y), (x, y + 15), (x + 4, y + 11), (x + 7, y + 17), (x + 9, y + 16), (x + 6, y + 10), (x + 11, y + 10)]
    d.polygon(pts, fill=(255, 255, 255) if not down else (255, 220, 220), outline=(0, 0, 0))


def frame_box(d, box, dashed=False):
    x0, y0, x1, y1 = [int(v) for v in box]
    if not dashed:
        d.rectangle([x0 - 2, y0 - 2, x1 + 2, y1 + 2], outline=RED, width=3)
        return
    dash, gap = 6, 4
    for (ax, ay, bx, by) in [(x0, y0, x1, y0), (x1, y0, x1, y1), (x1, y1, x0, y1), (x0, y1, x0, y0)]:
        n = max(abs(bx - ax), abs(by - ay))
        p = 0
        while p < n:
            e = min(p + dash, n)
            d.line([(lerp(ax, bx, p / n), lerp(ay, by, p / n)), (lerp(ax, bx, e / n), lerp(ay, by, e / n))], fill=RED, width=2)
            p += dash + gap
    tw = d.textlength(f"{x1 - x0} x {y1 - y0}", font=F_TINY)
    d.rounded_rectangle([x0, y0 - 15, x0 + tw + 8, y0 - 2], radius=3, fill=RED)
    d.text((x0 + 4, y0 - 15), f"{x1 - x0} x {y1 - y0}", font=F_TINY, fill="white")


def dim(img, keep=None):
    over = Image.new("RGBA", img.size, (0, 0, 0, 90))
    if keep:
        ImageDraw.Draw(over).rectangle(keep, fill=(0, 0, 0, 0))
    base = img.convert("RGBA")
    base.alpha_composite(over)
    return base.convert("RGB")


def caption(d, step, text):
    d.rectangle([0, SCREEN_H, W, H], fill=(255, 255, 255))
    d.ellipse([12, SCREEN_H + 11, 36, SCREEN_H + 35], fill=RED)
    tw = d.textlength(str(step), font=F_KEY)
    d.text((24 - tw / 2, SCREEN_H + 13), str(step), font=F_KEY, fill="white")
    d.text((46, SCREEN_H + 12), text, font=F_CAP, fill=(30, 35, 45))


def key(d, pressed):
    x, y = 200, 70
    off = 4 if pressed else 0
    d.rounded_rectangle([x, y + 6, x + 80, y + 56], radius=8, fill=(120, 125, 135))
    d.rounded_rectangle([x, y + off, x + 80, y + 50 + off], radius=8, fill=(250, 250, 252), outline=(150, 155, 165))
    tw = d.textlength("PrtSc", font=F_KEY)
    d.text((x + 40 - tw / 2, y + 16 + off), "PrtSc", font=F_KEY, fill=(30, 35, 45))


def new():
    img = Image.new("RGB", (W, H))
    d = ImageDraw.Draw(img)
    desktop(d)
    return img, d


SLOW = 2  # frames per original step: smoother, calmer motion


def scenes():
    frames = []
    ends = []
    # 1: press PrintScreen
    for i in range(10 * SLOW):
        i = i / SLOW
        img, d = new()
        img = dim(img)
        d = ImageDraw.Draw(img)
        key(d, pressed=3 <= i <= 6)
        caption(d, 1, "Press the PrintScreen key - anywhere, any time")
        frames.append(img)
    ends.append(len(frames) - 1)
    # 2: red frame follows the window under the mouse
    path = [(120, 100), (130, 95), (300, 110), (340, 120)]
    for i in range(14 * SLOW):
        i = i / SLOW
        t = ease(i / 13)
        x = lerp(path[0][0], path[-1][0], t)
        y = lerp(path[0][1], path[-1][1], t)
        target = WIN_A if x < 235 else WIN_B
        img, d = new()
        img = dim(img, keep=target)
        d = ImageDraw.Draw(img)
        frame_box(d, target)
        cursor(d, x, y)
        caption(d, 2, "The red frame shows the window under the mouse")
        frames.append(img)
    ends.append(len(frames) - 1)
    # 3: drag a region
    start, end = (70, 45), (300, 160)
    for i in range(14 * SLOW):
        i = i / SLOW
        t = ease(i / 11)
        x, y = lerp(start[0], end[0], t), lerp(start[1], end[1], t)
        img, d = new()
        box = (start[0], start[1], x, y)
        img = dim(img, keep=box if i else None)
        d = ImageDraw.Draw(img)
        if i > 0:
            frame_box(d, box, dashed=True)
        cursor(d, x, y, down=0 < i < 13)
        caption(d, 3, "Click to take it - or drag to select a region")
        frames.append(img)
    ends.append(len(frames) - 1)
    # 4: saved and copied
    for i in range(12 * SLOW):
        i = i / SLOW
        img, d = new()
        if i < 2:
            d.rectangle([start[0], start[1], end[0], end[1]], fill=(255, 255, 255))
        else:
            # the capture lands in the library: a small thumbnail flies to the tray icon
            t = ease((i - 2) / 8)
            w = lerp(end[0] - start[0], 14, t)
            h = lerp(end[1] - start[1], 10, t)
            x = lerp(start[0], TRAY[0] - 7, t)
            y = lerp(start[1], TRAY[1] + 2, t)
            if i < 11:
                d.rectangle([x, y, x + w, y + h], fill=(245, 246, 248), outline=RED, width=2)
        caption(d, 4, "Saved as SC_<timestamp>.png, copied to clipboard")
        frames.append(img)
    ends.append(len(frames) - 1)
    # 5: open the library from the tray
    for i in range(16 * SLOW):
        i = i / SLOW
        img, d = new()
        t = ease(i / 6)
        cx, cy = lerp(300, TRAY[0] - 3, t), lerp(110, TRAY[1] + 2, t)
        if i >= 7:
            grow = ease((i - 7) / 4)
            ph = int(150 * grow)
            x0, y1 = W - 175, SCREEN_H - 28
            d.rounded_rectangle([x0, y1 - ph, W - 8, y1], radius=6, fill=(248, 249, 251), outline=(170, 175, 185))
            if ph > 40:
                d.text((x0 + 8, y1 - ph + 5), "Library  -  newest first", font=F_TINY, fill=(40, 45, 60))
                for r in range(3):
                    ty = y1 - ph + 24 + r * 40
                    if ty + 34 < y1:
                        shade = 200 - r * 25
                        d.rounded_rectangle([x0 + 8, ty, x0 + 58, ty + 32], radius=3, fill=(shade - 60, shade - 30, shade + 40))
                        d.text((x0 + 64, ty + 4), f"SC_...10-1{5 - r}-00", font=F_TINY, fill=(40, 45, 60))
                        d.text((x0 + 64, ty + 17), ["just now", "2 min ago", "5 min ago"][r], font=F_TINY, fill=(120, 125, 140))
        cursor(d, cx, cy, down=6 <= i < 8)
        caption(d, 5, "Click the tray icon to open your captures")
        frames.append(img)
    ends.append(len(frames) - 1)
    return frames, ends


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for old in OUT.glob("frame-*"):
        old.unlink()
    fr, ends = scenes()
    for n, img in enumerate(fr):
        img.save(OUT / f"frame-{n:03d}.bmp")
    # read by packaging/screencraft.iss: frame count and the last frame of every step
    (OUT / "frames.iss").write_text(
        f'#define FrameCount {len(fr)}\n#define StepEnds "{",".join(map(str, ends))}"\n',
        encoding="ascii",
    )
    print(len(fr), ends)
