"""Pilgrimage-site pin icon OPTIONS for the owner to choose from (Ruling IW Q9,
2026-12-05: "pilgrimage-site icon options drawn in code for the owner to
choose, the plain pin until then").

What it does
    Draws four candidate pictograms for the engine kind `pilgrimage_site`, each
    in BOTH teardrop icon sets, and writes into THIS folder only:
        glyph_<opt>.png    110 x 128, the flat glyph set (Sacred & historic violet)
        painted_<opt>.png  107 x 128, the painted set (dark disc, bronze frame)
        sheet_128.png      every option at source size beside the sacred neighbours
        sheet_1x2x.png     the contact sheet at the map's pin heights, 1x and 2x
        terrain.png        each option at 28 / 36 / 48 px on light, mid and dark ground
        measures.txt       pictogram ink coverage and pictogram-on-disc contrast

Why it reuses the sets' own generators
    `design/pin-icons-2026-11-15/glyph-drawn/fable_glyphs.py` and
    `painted-drawn/painted_A.py` are the code every coded pin in both sets came
    from (the notice pin was added the same way, `notice.py`). Importing them
    gives each option the set's own body, outline, rim, tip, disc, oversampling,
    corner rounding, top-light and painted materials, so only the picture is new.
    The glyph body is the per-pixel median of the installed Sacred-category glyph
    pins (they share one violet rim since the recolour, `glyph-recolour/`), and the
    pictogram colour and disc tint are that recolour's (`PALETTE["sacred"]`,
    `disc_tint`), copied here because `recolour.py` cannot be imported from its
    current folder layout.

The size law
    A map pin's icon is (STEM_RATIO + 1) x head radius tall (`PinMarker.shape`),
    the head radius floored at PIN_HEAD_MIN_PX = 9 px per UI unit
    (`map_overlay.gd`), so the smallest pin is 3.1 x 9 = 27.9 px, about 28 px;
    larger tiers and zooms reach 36 to 48 px, and the phone multiplies by its UI
    scale. The 1x sheet uses 28 / 36 / 48, the 2x sheet doubles them.

Subjects (none is a real religion's emblem: no scallop shell, cross, crescent,
wheel, star of David, torii or lotus; the light is a plain four-point sparkle,
the sets' existing "sacred" mark)
    A path_shrine  a path winding up a hill to a small shrine with a light over it
    B staff_gourd  a pilgrim's staff with a water gourd and a ribbon tied on
    C walker       a hooded traveller with a staff walking toward a light
    D converging   three paths meeting at a lit waystone

What it must never do
    Write outside this folder, or touch `icons/pins/` (the shipped sets) or the
    generators it imports. Nothing here is installed; the owner picks first.
"""
import math, os, sys, colorsys
import numpy as np
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
DESIGN = os.path.join(ROOT, "design", "pin-icons-2026-11-15")
PINS = os.path.join(ROOT, "cartalith-native", "godot-project", "icons", "pins")
sys.path.insert(0, os.path.join(DESIGN, "glyph-drawn"))
sys.path.insert(0, os.path.join(DESIGN, "painted-drawn"))
import fable_glyphs as F
import painted_temple as T
import painted_A as A

# Read this checkout's installed pins, not whatever the generators hard-code.
T.PINS = os.path.join(PINS, "painted") + "/"
F.OWNER = os.path.join(PINS, "glyph") + "/"

# glyph-recolour/recolour.py PALETTE["sacred"] and its disc_tint (copied; see the docstring).
VIOLET = (0x84, 0x4D, 0xD5)
def disc_tint(col):
    h, s, v = colorsys.rgb_to_hsv(*(np.asarray(col, float) / 255))
    return tuple(int(round(x * 255)) for x in colorsys.hsv_to_rgb(h, min(0.42, s * 0.55), 0.092))
F.PIC["sacred"] = VIOLET
F.DISC["sacred"] = disc_tint(VIOLET)
# The installed Sacred & historic glyph pins (shell/pin_palette.gd CATEGORIES): their median is the violet body.
SACRED = "temple shrine monument ruin tomb sacred_grove sacred_mountain ceremonial_site ancient_road historic_crossing".split()

OPTIONS = [("A", "path_shrine", "Path to a hill shrine"), ("B", "staff_gourd", "Staff and gourd"),
           ("C", "walker", "Walking pilgrim"), ("D", "converging", "Converging paths")]
# Neighbours a pilgrimage pin must be told apart from on the map.
NEIGHBOURS = ["temple", "shrine", "tomb", "monument", "sacred_mountain"]


def taper(pts, w0, w1):
    """A polygon around the centreline `pts` whose width runs from w0 to w1:
    a road in perspective, wide near the viewer and narrow far away."""
    n = len(pts); left, right = [], []
    for i, (x, y) in enumerate(pts):
        a, b = pts[max(i - 1, 0)], pts[min(i + 1, n - 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]; L = math.hypot(dx, dy) or 1.0
        w = (w0 + (w1 - w0) * i / (n - 1)) / 2
        left.append((x - dy / L * w, y + dx / L * w)); right.append((x + dy / L * w, y - dx / L * w))
    return left + right[::-1]


def bezc(p0, p1, p2, p3, n=24):
    """Points on a cubic Bezier."""
    return [tuple((1 - t) ** 3 * np.asarray(p0) + 3 * (1 - t) ** 2 * t * np.asarray(p1) + 3 * (1 - t) * t * t * np.asarray(p2) + t ** 3 * np.asarray(p3))
            for t in np.linspace(0, 1, n)]


# Shared centrelines (pin px from the disc centre, y down), so each option's glyph and painted forms tell the same picture.
PATH_A = bezc((-6, 34), (22, 22), (-20, 8), (1, -6))            # option A: the path up the hill, near foot to the shrine door
PATHS_D = [bezc((-36, 30), (-24, 18), (-10, 6), (0, 0)), bezc((0, 40), (0, 26), (0, 12), (0, 0)), bezc((36, 30), (24, 18), (10, 6), (0, 0))]


# ---- glyph set ----------------------------------------------------------------------------------------------------
@F.icon("pilgrim_A", "sacred", 1.0)
def _(g):
    # The hill, the path cut into it as a dark road, a small gabled shrine on the crest, a light above.
    g.chord(-44, -6, 44, 70, 180, 360)
    g.poly(taper(PATH_A, 13, 3.2), g.k)
    g.rect(-9, -16, 9, -3); g.poly([(-13, -15), (0, -27), (13, -15)])
    g.arch(0, 3.2, -12, -3, F.FLAME)
    g.star(0, -35, 6.5, F.FLAME)

@F.icon("pilgrim_B", "sacred", 1.14)
def _(g):
    # A staff leaning a little right, a knob at its head; a gourd hung from it on a cord.
    g.hline([(-6, 30), (8, -26)], 4.6)
    g.circ(8.6, -28.5, 4.4)
    g.line([(6.4, -18), (13, -12)], 1.8)                             # the cord
    g.circ(15.5, -8.5, 7.6, g.k); g.circ(19, 5, 11.6, g.k)          # gap around the gourd
    g.circ(15.5, -8.5, 5.4); g.circ(19, 5, 9.6)
    g.rect(13.6, -15.5, 17.4, -12.5, F.FLAME)                        # stopper
    # No ribbon in the glyph: at flat-glyph weight a ribbon read as an arm on a stick figure (checked by eye, 2026-12-06).
    g.rect(-22, 28, 26, 31.5)

@F.icon("pilgrim_C", "sacred", 1.0)
def _(g):
    # A hooded walker in a long cloak, mid-stride, a staff ahead, a bundle on the back, a light on the horizon ahead.
    g.circ(-3, -19, 9.5)                                             # hood
    g.circ(4.0, -17, 4.6, g.k)                                       # face opening on the hood's right rim (the walker faces right)
    g.poly([(-12, -16), (6, -13), (12, 14), (-17, 14)])              # cloak
    g.circ(-14, -6, 6.6)                                             # bundle on the back
    g.line([(-6, 13), (-13, 27)], 4.4); g.line([(4, 13), (11, 27)], 4.4)   # striding legs
    g.hline([(4, -6), (16.5, -9)], 4.0)                              # forearm to the staff
    g.hline([(14, -26), (20, 28)], 3.4)                              # staff
    g.star(28, -26, 6, F.FLAME)
    g.rect(-30, 27, 34, 30)

@F.icon("pilgrim_D", "sacred", 1.0)
def _(g):
    # Three roads from the edge meet at a waystone; a light rises above it.
    for p in PATHS_D: g.poly(taper(p, 15, 4))
    g.circ(0, -3, 11, g.k); g.poly([(-7, 5), (-6, -11), (0, -17), (6, -11), (7, 5)])
    g.star(0, -29, 9.5, F.FLAME)


# ---- painted set --------------------------------------------------------------------------------------------------
@A.pin("pilgrim_A")
def _(q):
    # A green hill, a dirt path winding up it, a little stone shrine with a lit doorway on the crest, a light above.
    q.mound("grass", 23)
    hill = [(-41, 30)] + [(x, -3 + 0.026 * x * x) for x in np.linspace(-38, 38, 20)] + [(41, 30)]
    q.P("grass", hill, a=0.1, bu=0.5, bv=0.2, ink=0.4)
    q.P("dirt", taper(PATH_A, 12, 3), a=0.15, bu=0.4, ink=0.35)
    q.glow(0, -26, 12, (120, 90, 30), 0.55)
    q.R("stone", -8, -14, 8, -2, a=0.08, bu=0.5); q.joints(-8, -14, 8, -2, rh=3.4, bw=5)
    q.P("stone", [(-11, -13.5), (0, -22), (11, -13.5)], a=0.1, bu=0.5)     # a stone roof: a shrine, not a red-roofed house
    q.put(q.march(0, 2.6, -10, -2), (252, 196, 72))
    q.star(0, -30, 4.6, (255, 236, 160))
    q.tufts(10)

@A.pin("pilgrim_B")
def _(q):
    # A wooden staff with a turned knob, a gourd hung on a cord, a blue ribbon tied on, planted in grass.
    q.mound("grass", 23)
    q.L("wood", [(-5, 25), (8, -26)], 3.8, mode="cyl")
    q.E("wood", 8.6, -28.5, 3.6, 3.6)
    q.lines([((6.5, -18), (13, -13))], w=0.9, a=0.9, c=(70, 50, 30))
    q.E("thatch", 15.5, -8.5, 4.6, 4.6); q.E("thatch", 19, 5, 9, 9.6)
    q.R("woodd", 14, -14.5, 17, -12, t=0.4, ink=0.3)
    q.P("blue", [(5.5, -20), (-10, -15), (-17, -6), (-12, -8), (-6, -12), (2.5, -14)], a=0.1, bu=0.5, ink=0.35)
    q.P("blue", [(5.0, -19), (-6, -6), (-9, 3), (-4, -3), (3, -13)], a=0.3, bu=0.4, ink=0.35)
    q.tufts(14)

@A.pin("pilgrim_C")
def _(q):
    # A hooded walker in a brown cloak, mid-stride on a dirt track, staff ahead, bundle on the back, a light ahead.
    q.mound("dirt", 23)
    q.glow(26, -24, 9, (120, 90, 30), 0.5); q.star(26, -24, 4.4, (255, 236, 160))
    q.L("woodd", [(-6, 12), (-12, 24)], 3.6, mode="cyl"); q.L("woodd", [(4, 12), (10, 24)], 3.6, mode="cyl")
    q.E("thatch", -14, -6, 6.0, 6.6)                                       # the bundle: a sack, not a pale ball
    q.P("hide", [(-12, -15), (6, -12), (12, 14), (-17, 14)], a=0.1, bu=0.5)
    q.E("hide", -3, -19, 8.6, 8.6)
    q.dark(q.me(3.0, -17.5, 3.8, 4.4), (40, 28, 20))
    q.L("hide", [(6, -4), (16, -6)], 3.2, t=0.3)
    q.L("wood", [(14, -26), (19, 24)], 2.8, mode="cyl")
    q.tufts(8)

@A.pin("pilgrim_D")
def _(q):
    # Three dirt roads across grass meet at a stone waystone, a warm light above it.
    q.mound("grass", 1, hw=42, bulge=2, flat=40)
    for p in PATHS_D: q.P("dirt", taper(p, 11, 3), a=0.15, bu=0.35, ink=0.3)
    q.glow(0, -20, 13, (120, 90, 30), 0.6)
    q.P("stone", [(-7, 5), (-6, -11), (0, -17), (6, -11), (7, 5)], mode="cyl")
    q.star(0, -27, 6.4, (255, 236, 160))
    q.tufts(10, top=1)


# ---- sheets -------------------------------------------------------------------------------------------------------
def ground(w, h, base, seed):
    """A mottled terrain swatch (flat colour times low-frequency noise), so a pin is judged on uneven ground."""
    rng = np.random.default_rng(seed)
    n = np.asarray(Image.fromarray((rng.random((h // 8 + 2, w // 8 + 2)) * 255).astype(np.uint8)).resize((w, h), Image.BICUBIC), np.float32) / 255
    a = np.clip(np.asarray(base, np.float32) * (0.85 + 0.3 * n)[..., None], 0, 255)
    return Image.fromarray(np.dstack([a, np.full((h, w), 255, np.float32)]).astype(np.uint8), "RGBA")

GROUNDS = [("light ground (steppe, sand)", (206, 196, 160)), ("mid ground (lowland)", (150, 158, 122)), ("dark ground (forest, dark theme)", (44, 58, 40))]


def at(im, h):
    return im.resize((round(im.width * h / 128), h), Image.LANCZOS)


def sheet_128(rows, path):
    """Source size: per set, the four options then the sacred neighbours, on the sets' own grey."""
    f = F.font(12); cw = 124
    cols = [(f"{o} {n}", None) for o, n, _ in OPTIONS] + [(n, None) for n in NEIGHBOURS]
    sh = Image.new("RGBA", (16 + cw * len(cols), 2 * 170 + 10), (52, 54, 60, 255)); d = ImageDraw.Draw(sh)
    for r, (setname, pins) in enumerate(rows):
        y = 8 + r * 170; d.text((8, y), setname, fill=(240, 240, 240), font=f)
        for i, (label, im) in enumerate(pins):
            x = 8 + i * cw; sh.alpha_composite(im, (x + (cw - im.width) // 2, y + 18))
            d.text((x + cw / 2, y + 150), label, fill=(225, 225, 225), font=F.font(11), anchor="ma")
    sh.save(path)


def sheet_1x2x(rows, path):
    """The map's pin heights at 1x (28/36/48) and 2x (56/72/96), options then neighbours, on the mid ground, each column
    labelled under each band."""
    f = F.font(11); sizes = [(28, 36, 48), (56, 72, 96)]; n = len(rows[0][1]); lab = 70
    cws = [sum(round(110 * h / 128) + 3 for h in sz) + 16 for sz in sizes]
    W = lab + n * max(cws) + 8
    H = 6 + sum(20 + 2 * (sz[-1] + 26) + 4 for sz in sizes) + 6
    sh = Image.new("RGBA", (W, H), (52, 54, 60, 255)); d = ImageDraw.Draw(sh); y = 6
    for k, (sz, cw) in enumerate(zip(sizes, cws)):
        d.text((8, y), f"{k + 1}x: pin heights {sz[0]} / {sz[1]} / {sz[2]} px (the smallest map pin is 3.1 x the 9 px head floor = 28 px)", fill=(240, 240, 240), font=f)
        y += 20
        for setname, pins in rows:
            sh.alpha_composite(ground(W - lab, sz[-1] + 24, (150, 158, 122), 7 + k), (lab, y))
            d.text((8, y + sz[-1] // 2), setname.split(" ")[0], fill=(230, 230, 230), font=f)
            for i, (label, im) in enumerate(pins):
                xx = lab + 6 + i * cw
                for h in sz:
                    t = at(im, h); sh.alpha_composite(t, (xx, y + 2 + sz[-1] - h)); xx += t.width + 3
                d.text((lab + 6 + i * cw + (cw - 16) / 2, y + sz[-1] + 6), label, fill=(25, 25, 25), font=F.font(10), anchor="ma")
            y += sz[-1] + 26
        y += 4
    sh.save(path)


def terrain(rows, path):
    """Each option at 28/36/48 px on light, mid and dark ground, both sets, the temple beside them for reference."""
    f = F.font(11); sizes = (28, 36, 48)
    picks = [(o, n) for o, n, _ in OPTIONS] + [("ref", "temple")]
    cell = 150; W = 220 + len(picks) * cell; H = 24 + len(GROUNDS) * 2 * 66 + 10
    sh = Image.new("RGBA", (W, H), (52, 54, 60, 255)); d = ImageDraw.Draw(sh)
    for i, (o, n) in enumerate(picks):
        d.text((220 + i * cell + cell / 2, 6), f"{o} {n}", fill=(240, 240, 240), font=f, anchor="ma")
    y = 24
    for gi, (gname, col) in enumerate(GROUNDS):
        for setname, pins in rows:
            lookup = dict(pins)
            sh.alpha_composite(ground(W - 212, 60, col, 31 + gi), (212, y))
            d.text((8, y + 14), gname, fill=(230, 230, 230), font=f); d.text((8, y + 30), setname.split(":")[0], fill=(190, 190, 190), font=f)
            for i, (o, n) in enumerate(picks):
                im = lookup[f"{o} {n}" if o != "ref" else n]; xx = 220 + i * cell + 6
                for h in sizes:
                    t = at(im, h); sh.alpha_composite(t, (xx, y + 54 - h)); xx += t.width + 6
            y += 66
    sh.save(path)


def lum(c):
    c = np.asarray(c, float) / 255; c = np.where(c <= 0.03928, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]

def measure(im, cx, cy, r, disc):
    """Ink coverage inside the disc (pixels more than 40 off the disc colour) and the WCAG contrast of the mean ink against
    the disc. The size law: a new pin should carry about the ink weight of its neighbours (the glyph README: about 70 %)."""
    a = np.asarray(im.convert("RGB"), float); ys, xs = np.mgrid[0:a.shape[0], 0:a.shape[1]]
    inside = np.hypot(xs - cx, ys - cy) < r
    ink = inside & (np.abs(a - np.asarray(disc, float)).sum(-1) > 40)
    m = a[ink].mean(0); L1, L2 = sorted((lum(m), lum(disc)), reverse=True)
    return ink.sum() / inside.sum(), (L1 + 0.05) / (L2 + 0.05)


def main():
    body_g = np.median(np.stack([np.asarray(Image.open(F.OWNER + n + ".png").convert("RGBA")) for n in SACRED]), 0).astype(np.uint8)
    body_p, mask_p = A.body_and_mask()
    glyph, painted = [], []
    for o, n, _ in OPTIONS:
        g = F.render(f"pilgrim_{o}", body_g); g.save(os.path.join(HERE, f"glyph_{o}_{n}.png")); glyph.append((f"{o} {n}", g))
        p = A.render(f"pilgrim_{o}", body_p, mask_p); p.save(os.path.join(HERE, f"painted_{o}_{n}.png")); painted.append((f"{o} {n}", p))
    for nm in NEIGHBOURS:
        glyph.append((nm, Image.open(F.OWNER + nm + ".png").convert("RGBA")))
        painted.append((nm, Image.open(T.PINS + nm + ".png").convert("RGBA")))
    rows = [("glyph set (flat, Sacred & historic violet)", glyph), ("painted set (dark disc, bronze frame)", painted)]
    sheet_128(rows, os.path.join(HERE, "sheet_128.png"))
    sheet_1x2x(rows, os.path.join(HERE, "sheet_1x2x.png"))
    terrain(rows, os.path.join(HERE, "terrain.png"))
    lines = ["pin                      set      ink coverage in disc   contrast of mean ink vs disc (WCAG)"]
    for (label, im) in glyph:
        cov, cr = measure(im, F.CX, F.CY, F.CLIP_R, F.DISC["sacred"]); lines.append(f"{label:24s} glyph    {cov * 100:5.1f} %               {cr:4.1f}:1")
    for (label, im) in painted:
        disc = tuple(np.asarray(im.convert("RGB"))[int(A.OY) - 38, int(A.OX)])   # the vignetted disc near its top edge
        cov, cr = measure(im, A.OX, A.OY, 38, disc); lines.append(f"{label:24s} painted  {cov * 100:5.1f} %               {cr:4.1f}:1")
    open(os.path.join(HERE, "measures.txt"), "w").write("\n".join(lines) + "\n"); print("\n".join(lines))


if __name__ == "__main__":
    main()
