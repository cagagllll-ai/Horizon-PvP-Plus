#!/usr/bin/env python3
"""Render the Horizon PvP+ design mockups in docs/design/.

Everything is drawn with two primitives, a filled rectangle with alpha and a
single line of text, on a 600 x 270 GUI-pixel canvas (a 2400 x 1080 phone at
GUI scale 4). Those are the primitives Horizon gives a mod (`Host::fill` and
`Host::text`), so no picture relies on blur, images or custom fonts in game.

The PNGs are design mockups. They are not screenshots of Horizon.

Text is rendered with Tiny5 (SIL Open Font License) as a stand-in for the
game's own font. Fetch it with `npm pack @fontsource/tiny5`, then run:

    python3 scripts/render_design_mockups.py --font tiny5-latin-400-normal.woff
"""
import argparse
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

W, H, SCALE = 600, 270, 4

# 0xAARRGGBB
INK = 0xE60C1124
RAIL = 0x8C070B19
RAISED = 0xCC1C2450
FIELD = 0xB3050814
STROKE = 0x66566AC0
CYAN = (0x5C, 0xE1, 0xFF)
VIOLET = (0x8B, 0x7C, 0xFF)
TEXT = 0xFFEEF2FF
MUTED = 0xFF9AA6CC
FAINT = 0xFF646E96
DARK = 0xFF071025


def argb(rgb, alpha=255):
    return (alpha << 24) | (rgb[0] << 16) | (rgb[1] << 8) | rgb[2]


def mix(a, b, t):
    t = min(1.0, max(0.0, t))
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


class Canvas:
    def __init__(self, font_path):
        self.image = Image.new("RGBA", (W, H), (0, 0, 0, 255))
        self.small = ImageFont.truetype(font_path, 8)
        self.large = ImageFont.truetype(font_path, 16)

    # --- the two primitives -------------------------------------------------
    def fill(self, x, y, w, h, color):
        x, y, w, h = int(x), int(y), int(w), int(h)
        x0, y0 = max(x, 0), max(y, 0)
        x1, y1 = min(x + w, W), min(y + h, H)
        if x1 <= x0 or y1 <= y0:
            return
        a, r, g, b = (color >> 24) & 255, (color >> 16) & 255, (color >> 8) & 255, color & 255
        self.image.alpha_composite(Image.new("RGBA", (x1 - x0, y1 - y0), (r, g, b, a)), (x0, y0))

    def text(self, x, y, value, color=TEXT, large=False, shadow=False):
        draw = ImageDraw.Draw(self.image)
        draw.fontmode = "1"
        font = self.large if large else self.small
        rgb = ((color >> 16) & 255, (color >> 8) & 255, color & 255, 255)
        if shadow:
            offset = 2 if large else 1
            draw.text((x + offset, y + offset), value, font=font, fill=(0, 0, 0, 255))
        draw.text((x, y), value, font=font, fill=rgb)

    def width(self, value, large=False):
        return int((self.large if large else self.small).getlength(value))

    def centered(self, x, y, w, value, color=TEXT, large=False, shadow=False):
        self.text(x + (w - self.width(value, large)) // 2, y, value, color, large, shadow)

    # --- shapes built only from fill ---------------------------------------
    @staticmethod
    def inset(row, h, r):
        edge = min(row, h - 1 - row)
        if edge >= r:
            return 0
        dy = r - edge - 0.5
        return r - int(round(math.sqrt(max(r * r - dy * dy, 0))))

    def rounded(self, x, y, w, h, r, color):
        for row in range(h):
            i = self.inset(row, h, r)
            self.fill(x + i, y + row, w - 2 * i, 1, color)

    def gradient(self, x, y, w, h, r, left, right, alpha=255):
        for row in range(h):
            i = self.inset(row, h, r)
            for col in range(i, w - i):
                t = (col / max(w - 1, 1) + row / max(h - 1, 1)) / 2
                self.fill(x + col, y + row, 1, 1, argb(mix(left, right, t), alpha))

    def outline(self, x, y, w, h, r, left, right=None, alpha=255):
        right = right or left
        for row in range(h):
            i = self.inset(row, h, r)
            if row in (0, h - 1):
                cols = range(i, w - i)
            else:
                near = self.inset(row - 1 if row < h / 2 else row + 1, h, r)
                run = max(near - i, 1)
                cols = list(range(i, i + run)) + list(range(w - i - run, w - i))
            for col in cols:
                t = (col / max(w - 1, 1) + row / max(h - 1, 1)) / 2
                self.fill(x + col, y + row, 1, 1, argb(mix(left, right, t), alpha))

    def glow(self, x, y, w, h, r, strength=1.0):
        for step, alpha in ((3, 12), (2, 26), (1, 54)):
            self.outline(x - step, y - step, w + 2 * step, h + 2 * step, r + step,
                         CYAN, VIOLET, int(alpha * strength))

    def save(self, path):
        self.image.resize((W * SCALE, H * SCALE), Image.NEAREST).convert("RGB").save(path, optimize=True)


def world(c):
    """An invented blocky dusk scene, bright enough to test legibility."""
    for y in range(H):
        t = y / H
        c.fill(0, y, W, 1, argb(mix((0x5E, 0x86, 0xC9), (0xF2, 0xB9, 0x8C), t * 1.35)))
    rng = random.Random(7)
    for base, step, color in ((150, 24, (0x6E, 0x7F, 0xA8)), (182, 16, (0x45, 0x6B, 0x57)),
                              (214, 20, (0x37, 0x52, 0x36))):
        level = base
        for x in range(0, W, step):
            level = min(base + 30, max(base - 30, level + rng.choice((-step // 2, 0, step // 2))))
            c.fill(x, level, step, H - level, argb(color))
            c.fill(x, level, step, 3, argb(mix(color, (255, 255, 255), 0.22)))
    for x, y, w in ((60, 40, 70), (250, 22, 96), (455, 58, 80)):
        c.fill(x, y, w, 10, 0x8CFFFFFF)
        c.fill(x + 14, y - 6, w - 34, 6, 0x8CFFFFFF)


def tag(c):
    label = "Design mockup"
    w = c.width(label) + 8
    c.fill(W - w - 2, H - 12, w, 10, 0xB3000000)
    c.text(W - w + 2, H - 12, label, 0xFFFFFFFF)


def switch(c, x, y, on, w=24, h=12):
    if on:
        c.gradient(x, y, w, h, h // 2, CYAN, VIOLET)
    else:
        c.rounded(x, y, w, h, h // 2, 0xFF2A3156)
    knob = h - 4
    c.rounded(x + (w - knob - 2 if on else 2), y + 2, knob, knob, knob // 2,
              0xFFFFFFFF if on else 0xFFAEB6D6)


def logo(c, x, y):
    """A half sun on a horizon line."""
    for row, width in enumerate((4, 8, 10, 12, 12)):
        c.fill(x + 7 - width // 2, y + 2 + row, width, 1, argb(mix(CYAN, VIOLET, row / 5)))
    c.fill(x, y + 9, 14, 1, 0xFFFFFFFF)
    c.fill(x + 2, y + 11, 10, 1, argb(VIOLET, 150))


def horizon_line(c, x, y, w):
    """The signature: a lit line fading out at both ends."""
    for col in range(w):
        t = col / (w - 1)
        fade = min(1.0, min(t, 1 - t) * 7)
        color = mix(CYAN, VIOLET, t)
        c.fill(x + col, y - 1, 1, 1, argb(color, int(45 * fade)))
        c.fill(x + col, y, 1, 1, argb(color, int(235 * fade)))
        c.fill(x + col, y + 1, 1, 1, argb(color, int(45 * fade)))


PX, PY, PW, PH = 16, 12, 568, 246
CATEGORIES = ("HUD", "Combat", "Visuals", "Performance", "Profiles", "Settings")
MODULES = (("Keystrokes", "on"), ("Mouse buttons", "on"), ("CPS counter", "on"),
           ("FPS counter", "off"), ("Coordinates", "planned"), ("Direction compass", "planned"))


def frame(c):
    world(c)
    c.fill(0, 0, W, H, 0x73040714)
    c.glow(PX, PY, PW, PH, 9)
    c.rounded(PX, PY, PW, PH, 9, INK)
    c.outline(PX, PY, PW, PH, 9, CYAN, VIOLET, 150)
    c.fill(PX + 10, PY + 1, PW - 20, 1, 0x24FFFFFF)


def header(c):
    logo(c, PX + 12, PY + 9)
    c.text(PX + 34, PY + 6, "Horizon PvP+", TEXT, large=True)
    c.text(PX + 40 + c.width("Horizon PvP+", True), PY + 13, "v0.1.4 rev 8", MUTED)
    close_x = PX + PW - 30
    c.rounded(close_x, PY + 6, 22, 20, 5, RAISED)
    for i in range(8):
        c.fill(close_x + 7 + i, PY + 12 + i, 1, 1, TEXT)
        c.fill(close_x + 14 - i, PY + 12 + i, 1, 1, TEXT)
    label = "Right Ctrl"
    chip_w = c.width(label) + 12
    chip_x = close_x - chip_w - 6
    c.rounded(chip_x, PY + 9, chip_w, 14, 4, FIELD)
    c.outline(chip_x, PY + 9, chip_w, 14, 4, (0x56, 0x6A, 0xC0), alpha=140)
    c.text(chip_x + 6, PY + 11, label, MUTED)
    horizon_line(c, PX + 8, PY + 32, PW - 16)


def rail(c, active):
    x, y, w = PX + 6, PY + 38, 86
    c.rounded(x, y, w, PH - 44, 7, RAIL)
    for index, name in enumerate(CATEGORIES):
        row = y + 4 + index * 32
        if index == active:
            c.rounded(x + 4, row, w - 8, 28, 6, RAISED)
            c.gradient(x + 4, row + 6, 3, 16, 1, CYAN, VIOLET)
        c.text(x + 14, row + 10, name, TEXT if index == active else MUTED)


def search_field(c, x, y, w, query):
    c.rounded(x, y, w, 24, 6, FIELD)
    c.outline(x, y, w, 24, 6, CYAN if query is not None else (0x56, 0x6A, 0xC0), alpha=190)
    c.outline(x + 8, y + 7, 8, 8, 4, (0x9A, 0xA6, 0xCC))
    for i in range(4):
        c.fill(x + 14 + i, y + 13 + i, 1, 1, MUTED)
    if query is None:
        c.text(x + 24, y + 8, "Search modules", MUTED)
    else:
        c.text(x + 24, y + 8, query, TEXT)
        c.fill(x + 25 + c.width(query), y + 7, 1, 10, argb(CYAN))


def module_list(c, rows, selected, query=None):
    x, y, w = PX + 98, PY + 38, 184
    search_field(c, x, y, w, query)
    for index, (name, state) in enumerate(rows):
        row = y + 28 + index * 29
        chosen = index == selected
        c.rounded(x, row, w - 6, 27, 6, RAISED if chosen else 0x59131A38)
        if chosen:
            c.outline(x, row, w - 6, 27, 6, CYAN, VIOLET, 220)
        c.text(x + 9, row + 5, name, MUTED if state == "planned" else TEXT)
        c.text(x + 9, row + 15, state.capitalize(), argb(CYAN) if state == "on" else FAINT)
        if state != "planned":
            switch(c, x + w - 39, row + 8, state == "on")
    if query is None:
        c.rounded(x + w - 3, y + 28, 2, 172, 1, 0x33566AC0)
        c.rounded(x + w - 3, y + 28, 2, 118, 1, argb(VIOLET, 220))


def option_row(c, x, y, w, name, on):
    c.rounded(x, y, w, 24, 6, 0x59131A38)
    c.text(x + 9, y + 8, name, TEXT)
    switch(c, x + w - 33, y + 6, on)


def mini_keys(c, x, y):
    for dx, dy, on in ((9, 0, True), (0, 9, False), (9, 9, False), (18, 9, True)):
        c.rounded(x + dx, y + dy, 8, 8, 2, argb(CYAN) if on else 0xCC323C6E)
    c.rounded(x, y + 18, 26, 4, 1, 0xCC323C6E)


def detail(c):
    x, y, w = PX + 288, PY + 38, PW - 294
    c.rounded(x, y, w, PH - 44, 7, RAIL)
    c.text(x + 10, y + 2, "Keystrokes", TEXT, large=True)
    switch(c, x + w - 48, y + 7, True, 38, 18)
    c.text(x + 10, y + 21, "Lights up each movement key while you hold it.", MUTED)
    option_row(c, x + 8, y + 36, w - 16, "Space, Shift and Ctrl", True)
    option_row(c, x + 8, y + 63, w - 16, "Soft glow on pressed keys", True)
    c.text(x + 10, y + 94, "Position on screen", MUTED)
    seg_x, seg_y, seg_w = x + 8, y + 106, w - 16
    c.rounded(seg_x, seg_y, seg_w, 24, 6, FIELD)
    each = (seg_w - 4) // 3
    for index, name in enumerate(("Top left", "Top center", "Top right")):
        left = seg_x + 2 + index * each
        if index == 0:
            c.gradient(left, seg_y + 2, each, 20, 5, CYAN, VIOLET)
        c.centered(left, seg_y + 8, each, name, DARK if index == 0 else MUTED)
    view_x, view_y, view_w, view_h = x + 50, y + 135, w - 100, 61
    c.rounded(view_x, view_y, view_w, view_h, 4, 0xFF26365C)
    c.fill(view_x + 1, view_y + 40, view_w - 2, view_h - 41, 0xFF2C4A3A)
    c.outline(view_x, view_y, view_w, view_h, 4, (0x56, 0x6A, 0xC0))
    mini_keys(c, view_x + 6, view_y + 6)
    c.fill(view_x + view_w // 2 - 3, view_y + view_h // 2, 7, 1, 0xCCFFFFFF)
    c.fill(view_x + view_w // 2, view_y + view_h // 2 - 3, 1, 7, 0xCCFFFFFF)


def menu(c):
    frame(c)
    header(c)
    rail(c, 0)
    module_list(c, MODULES, 0)
    detail(c)
    tag(c)


def menu_search(c):
    """Search focused: the keyboard covers the lower half, never the field."""
    frame(c)
    header(c)
    rail(c, 0)
    module_list(c, (("FPS counter", "off"),), 0, query="fps")
    dx, dy, dw = PX + 288, PY + 38, PW - 294
    c.rounded(dx, dy, dw, 56, 7, RAIL)
    c.text(dx + 10, dy + 6, "FPS counter", TEXT, large=True)
    switch(c, dx + dw - 48, dy + 11, False, 38, 18)
    c.text(dx + 10, dy + 32, "Shows how many frames the game draws each second.", MUTED)
    x, y, w = PX + 98, PY + 110, PW - 104
    c.rounded(x, y, w, PH - 116, 7, 0xF2090E20)
    c.outline(x, y, w, PH - 116, 7, CYAN, VIOLET, 110)
    for row, keys in enumerate(("qwertyuiop", "asdfghjkl", "zxcvbnm")):
        left = x + 8 + row * 20
        for index, letter in enumerate(keys):
            kx, ky = left + index * 45, y + 7 + row * 30
            c.rounded(kx, ky, 42, 26, 5, RAISED)
            c.centered(kx, ky + 9, 42, letter)
    for kx, kw, name in ((x + 8, 120, "Clear"), (x + 134, 190, "Space"), (x + 330, 126, "Done")):
        c.rounded(kx, y + 97, kw, 22, 5, RAISED)
        c.centered(kx, y + 104, kw, name)
    c.rounded(x + 8 + 40 + 7 * 45, y + 67, 78, 26, 5, RAISED)
    c.centered(x + 8 + 40 + 7 * 45, y + 76, 78, "Delete")
    tag(c)


# --- in-game HUD -----------------------------------------------------------
HUD_W, HUD_H = 76, 108
HUD_WIDE, HUD_WIDE_H = 156, 80


def keycap(c, x, y, w, h, label, pressed, sub=None):
    if pressed:
        c.glow(x, y + 1, w, h - 1, 4, 0.9)
        c.gradient(x, y + 1, w, h - 1, 4, CYAN, VIOLET, 242)
        color, top = DARK, y + 1
    else:
        c.rounded(x, y, w, h, 4, 0x99080D20)
        c.fill(x + 3, y + 1, w - 6, 1, 0x40FFFFFF)
        c.fill(x + 3, y + h - 1, w - 6, 1, 0x80000000)
        color, top = TEXT, y
    if sub is None:
        c.centered(x, top + (h - 9) // 2, w, label, color, shadow=not pressed)
    else:
        c.centered(x, top + 4, w, label, color, shadow=not pressed)
        c.centered(x, top + 14, w, sub, DARK if pressed else MUTED)


def keystrokes(c, x, y, mouse_beside=False):
    keycap(c, x + 26, y, 24, 22, "W", True)
    keycap(c, x, y + 24, 24, 22, "A", False)
    keycap(c, x + 26, y + 24, 24, 22, "S", False)
    keycap(c, x + 52, y + 24, 24, 22, "D", True)
    keycap(c, x, y + 48, 76, 14, "Space", True)
    keycap(c, x, y + 64, 37, 16, "Shift", False)
    keycap(c, x + 39, y + 64, 37, 16, "Ctrl", False)
    if mouse_beside:
        keycap(c, x + 80, y, 37, 80, "LMB", True, "7 cps")
        keycap(c, x + 119, y, 37, 80, "RMB", True, "4 cps")
    else:
        keycap(c, x, y + 82, 37, 26, "LMB", True, "7 cps")
        keycap(c, x + 39, y + 82, 37, 26, "RMB", True, "4 cps")


def chip(c, x, y, value):
    w = c.width(value) + 12
    c.rounded(x, y, w, 15, 4, 0x99080D20)
    c.fill(x + 3, y + 1, w - 6, 1, 0x40FFFFFF)
    c.text(x + 6, y + 3, value, TEXT, shadow=True)
    return w


def hud_layout(anchor):
    """(x, width, height) of the key block. Top center is short and wide so
    the whole overlay stays above the crosshair."""
    wide = anchor == "center"
    width, height = (HUD_WIDE, HUD_WIDE_H) if wide else (HUD_W, HUD_H)
    x = {"left": 6, "center": (W - width) // 2, "right": W - width - 6}[anchor]
    return x, width, height


def hud(c, anchor):
    world(c)
    left, width, height = hud_layout(anchor)
    keystrokes(c, left, 6, mouse_beside=anchor == "center")
    readouts = ("72 fps",)
    widths = [c.width(value) + 12 for value in readouts]
    top = 6 + height + 4
    if anchor == "center":
        x = (W - sum(widths) - 4 * (len(widths) - 1)) // 2
        for value, w in zip(readouts, widths):
            chip(c, x, top, value)
            x += w + 4
        bottom = top + 15
    else:
        for index, (value, w) in enumerate(zip(readouts, widths)):
            chip(c, left if anchor == "left" else W - w - 6, top + index * 17, value)
        bottom = top + 17 * len(readouts) - 2
    if anchor == "center":
        assert bottom < H // 2 - 12, "the top center HUD must clear the crosshair"
    c.fill(W // 2 - 5, H // 2, 11, 1, 0xE6FFFFFF)
    c.fill(W // 2, H // 2 - 5, 1, 11, 0xE6FFFFFF)
    slot_x = W // 2 - 90
    for index in range(9):
        c.fill(slot_x + index * 20, H - 24, 19, 19, 0x8C000000)
    c.outline(slot_x, H - 24, 19, 19, 1, (255, 255, 255))
    tag(c)


def hud_sheet(font, path):
    """Main frame at top left, with all three anchors underneath."""
    main = Canvas(font)
    hud(main, "left")
    sheet = Image.new("RGB", (W * SCALE, H * SCALE + 440), (7, 11, 25))
    sheet.paste(main.image.resize((W * SCALE, H * SCALE), Image.NEAREST).convert("RGB"), (0, 0))
    label_font = ImageFont.truetype(font, 40)
    draw = ImageDraw.Draw(sheet)
    draw.fontmode = "1"
    for index, (anchor, name) in enumerate((("left", "Top left"), ("center", "Top center"),
                                            ("right", "Top right"))):
        c = Canvas(font)
        hud(c, anchor)
        big = c.image.resize((W * SCALE, H * SCALE), Image.NEAREST)
        sheet.paste(big.resize((792, 356), Image.LANCZOS).convert("RGB"),
                    (index * 804, H * SCALE + 12))
        draw.text((index * 804 + 12, H * SCALE + 380), name, font=label_font, fill=(238, 242, 255))
    sheet.save(path, optimize=True)


def sandbox_menu(c):
    """What a sandboxed mod screen can show: a title and the game's own widgets."""
    world(c)
    c.fill(0, 0, W, H, 0xB3101010)
    c.centered(0, 14, W, "Horizon PvP+", 0xFFFFFFFF, shadow=True)
    labels = ("Keystrokes: On", "Mouse buttons: On", "CPS counter: On", "FPS counter: Off",
              "Coordinates: Off", "HUD position: Top left", "Done")
    for index, label in enumerate(labels):
        y = 32 + index * 24 + (8 if label == "Done" else 0)
        c.fill(200, y, 200, 20, 0xFF000000)
        c.fill(201, y + 1, 198, 18, 0xFF6B6B6B)
        c.fill(201, y + 1, 198, 1, 0xFF9C9C9C)
        c.fill(201, y + 17, 198, 2, 0xFF474747)
        c.centered(200, y + 5, 200, label, 0xFFFFFFFF, shadow=True)
    tag(c)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--font", required=True, help="path to the Tiny5 font file")
    parser.add_argument("--out", default=str(Path(__file__).resolve().parents[1] / "docs/design"))
    args = parser.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    for name, draw in (("menu-landscape", menu), ("menu-search-landscape", menu_search),
                       ("menu-sandbox-landscape", sandbox_menu)):
        canvas = Canvas(args.font)
        draw(canvas)
        canvas.save(out / f"{name}.png")
    hud_sheet(args.font, out / "hud-overlay.png")
    for path in sorted(out.glob("*.png")):
        print(path.name, Image.open(path).size, path.stat().st_size, "bytes")


if __name__ == "__main__":
    main()
