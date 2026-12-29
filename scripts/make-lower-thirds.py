"""Draws the lower-third bands that come with Baruch, see-through around them.

Run: python3 scripts/make-lower-thirds.py  (needs cairocffi)
Each band fills the box its look gives the words, so the picture's size
matches the look's layout.
"""
import math
import cairocffi as cairo

OUT = "src/assets/lower-thirds"


def rgba(hex_, a=1.0):
    h = hex_.lstrip("#")
    return tuple(int(h[i : i + 2], 16) / 255 for i in (0, 2, 4)) + (a,)


def surface(w, h):
    s = cairo.ImageSurface(cairo.FORMAT_ARGB32, w, h)
    return s, cairo.Context(s)


def rounded(c, x, y, w, h, r):
    c.new_sub_path()
    c.arc(x + w - r, y + r, r, -math.pi / 2, 0)
    c.arc(x + w - r, y + h - r, r, 0, math.pi / 2)
    c.arc(x + r, y + h - r, r, math.pi / 2, math.pi)
    c.arc(x + r, y + r, r, math.pi, 3 * math.pi / 2)
    c.close_path()


def gold(c, x0, x1, fade=True):
    g = cairo.LinearGradient(x0, 0, x1, 0)
    g.add_color_stop_rgba(0, *rgba("#f6d28b"))
    g.add_color_stop_rgba(0.5, *rgba("#d9a441"))
    g.add_color_stop_rgba(1, *rgba("#b8862b", 0 if fade else 1))
    return g


def gold_line():
    w, h = 1920, 346
    s, c = surface(w, h)
    g = cairo.LinearGradient(0, 0, w, 0)
    g.add_color_stop_rgba(0, *rgba("#0b1530", 0.94))
    g.add_color_stop_rgba(0.65, *rgba("#0b1530", 0.82))
    g.add_color_stop_rgba(1, *rgba("#0b1530", 0.35))
    c.rectangle(0, 56, w, h - 56)
    c.set_source(g)
    c.fill()
    c.rectangle(0, 52, w * 0.8, 4)
    c.set_source(gold(c, 0, w * 0.8))
    c.fill()
    rounded(c, 56, 96, 8, 206, 4)
    c.set_source(gold(c, 0, 400, fade=False))
    c.fill()
    s.write_to_png(f"{OUT}/gold-line.png")


def glass():
    w, h = 1766, 324
    s, c = surface(w, h)
    rounded(c, 1, 1, w - 2, h - 2, 30)
    c.set_source_rgba(*rgba("#0f172a", 0.62))
    c.fill_preserve()
    g = cairo.LinearGradient(0, 0, 0, h)
    g.add_color_stop_rgba(0, 1, 1, 1, 0.12)
    g.add_color_stop_rgba(0.45, 1, 1, 1, 0.02)
    g.add_color_stop_rgba(1, 1, 1, 1, 0)
    c.set_source(g)
    c.fill_preserve()
    c.set_line_width(2)
    c.set_source_rgba(1, 1, 1, 0.28)
    c.stroke()
    s.write_to_png(f"{OUT}/glass.png")


def ribbon():
    w, h = 1920, 346
    s, c = surface(w, h)
    # The band, cut on a slant at the right.
    c.move_to(0, 0)
    c.line_to(w - 40, 0)
    c.line_to(w - 160, h)
    c.line_to(0, h)
    c.close_path()
    g = cairo.LinearGradient(0, 0, 0, h)
    g.add_color_stop_rgba(0, *rgba("#1f2937", 0.96))
    g.add_color_stop_rgba(1, *rgba("#0b0f19", 0.96))
    c.set_source(g)
    c.fill()
    c.rectangle(0, 0, w - 40, 4)
    c.set_source(gold(c, 0, w, fade=True))
    c.fill()
    # The gold tab the reference sits on, inside the band.
    c.move_to(0, 22)
    c.line_to(620, 22)
    c.line_to(590, 88)
    c.line_to(0, 88)
    c.close_path()
    c.set_source(gold(c, 0, 620, fade=False))
    c.fill()
    s.write_to_png(f"{OUT}/ribbon.png")


def light():
    w, h = 1766, 324
    s, c = surface(w, h)
    rounded(c, 1, 1, w - 2, h - 2, 20)
    c.set_source_rgba(*rgba("#fbf7ef", 0.97))
    c.fill_preserve()
    c.save()
    c.clip()
    c.rectangle(0, 0, 14, h)
    c.set_source(gold(c, 0, 14, fade=False))
    c.fill()
    g = cairo.LinearGradient(0, 0, 0, h)
    g.add_color_stop_rgba(0, 1, 1, 1, 0.6)
    g.add_color_stop_rgba(0.3, 1, 1, 1, 0)
    c.rectangle(0, 0, w, h)
    c.set_source(g)
    c.fill()
    c.restore()
    s.write_to_png(f"{OUT}/light.png")


def royal():
    w, h = 1920, 346
    s, c = surface(w, h)
    g = cairo.LinearGradient(0, 0, w, 0)
    g.add_color_stop_rgba(0, *rgba("#2e1065", 0.95))
    g.add_color_stop_rgba(1, *rgba("#4c1d95", 0.9))
    c.rectangle(0, 50, w, h - 50)
    c.set_source(g)
    c.fill()
    c.rectangle(0, 50, w, 4)
    c.set_source(gold(c, 0, w, fade=False))
    c.fill()
    # A faint cross at the right end.
    c.set_source_rgba(1, 1, 1, 0.07)
    cx = w - 190
    c.rectangle(cx - 16, 80, 32, 250)
    c.rectangle(cx - 80, 140, 160, 32)
    c.fill()
    s.write_to_png(f"{OUT}/royal.png")


def soft_fade():
    w, h = 1920, 346
    s, c = surface(w, h)
    g = cairo.LinearGradient(0, 0, 0, h)
    g.add_color_stop_rgba(0, 0, 0, 0, 0.0)
    g.add_color_stop_rgba(0.35, 0, 0, 0, 0.45)
    g.add_color_stop_rgba(1, 0, 0, 0, 0.88)
    c.rectangle(0, 0, w, h)
    c.set_source(g)
    c.fill()
    s.write_to_png(f"{OUT}/soft-fade.png")


for draw in (gold_line, glass, ribbon, light, royal, soft_fade):
    draw()
