"""Every town's opening frame before and after LC-25, from `_drawnriver_probe.tscn -- --seed N --out F` (one JSON line a town).

usage: python -I drawnriver_measure.py <seed>=<file.jsonl> ...
"Before" is the same layout with the map's strokes taken away, which the old rule never read. Water is what the picture draws
under the town: the map's strokes where the layout carries them, else the model's band, and the sea and lake quads. Its share is
measured on the whole picture (letterbox included) of the dock's square and of a wide 5:3 City Viewer, WITHOUT the town drawn
over it, so a real picture shows somewhat less. "Houses" is their size against a frame that ignores the water (100 %).
Last, how close each town that a refit to the drawn river would move lies to the threshold (`DRAWN_FIT_SHOWN`): the water of the picture
that shows least in the frame of before.
Exit 1 when a frame leaves out a house, wall or quay point that the old one held.
"""
import json, math, sys
import numpy as np
from PIL import Image, ImageDraw

N = 240  # samples across the picture; one is 1/240 of its width


def picture(box, aspect):
    """The model-metre rectangle a canvas of this width/height shows when `box` is fitted into it, centred."""
    x, y, w, h = box
    s = max(w / aspect, h)
    return x + w / 2 - s * aspect / 2, y + h / 2 - s / 2, s * aspect, s


def water(t, box, aspect):
    """Share of the picture that is drawn water, in %."""
    x, y, w, h = picture(box, aspect)
    k = N / w
    im = Image.new("1", (N, round(h * k)))
    d = ImageDraw.Draw(im)
    P = lambda p: ((p[0] - x) * k, (p[1] - y) * k)
    if t["mapped"]:
        e = t["drawn_river"]
        for i, wid in enumerate(t["drawn_w"]):
            a, b, r = P(e[2 * i]), P(e[2 * i + 1]), wid * k / 2
            n = math.dist(a, b)
            if n:
                u = ((a[1] - b[1]) / n * r, (b[0] - a[0]) / n * r)
                d.polygon([(a[0] + u[0], a[1] + u[1]), (b[0] + u[0], b[1] + u[1]), (b[0] - u[0], b[1] - u[1]), (a[0] - u[0], a[1] - u[1])], fill=1)
            for c in (a, b):
                d.ellipse([c[0] - r, c[1] - r, c[0] + r, c[1] + r], fill=1)
    elif len(t["water_poly"]) >= 3:
        d.polygon([P(p) for p in t["water_poly"]], fill=1)
    elif len(t["river"]) >= 2:
        d.line([P(p) for p in t["river"]], fill=1, width=max(1, round(t["river_w"] * k)))
    for q in t["runs"]:
        d.polygon([P(p) for p in q], fill=1)
    return 100 * float(np.asarray(im).mean())


def houses(t, box, aspect):
    """The houses' size in the picture, in % of their size in a frame fitted without water."""
    return 100 * picture(t["dry"], aspect)[3] / picture(box, aspect)[3]


def outside(t, box):
    x, y, w, h = box
    pts = t["wall_ring"] + t["quay"] + [p for b in t["buildings"] for p in b]
    return sum(not (x - 1e-3 <= p[0] <= x + w + 1e-3 and y - 1e-3 <= p[1] <= y + h + 1e-3) for p in pts)


def moved(t):
    """How far the frame moved: the largest shift of any of its four sides, in % of the old frame's longer side."""
    (a, b, c, d), (e, f, g, h) = t["old"], t["new"]
    return 100 * max(abs(a - e), abs(b - f), abs(a + c - e - g), abs(b + d - f - h)) / max(c, d)


def load(f):
    out = [json.loads(l) for l in open(f, encoding="utf8") if l.strip()]
    for t in out:
        t["move"] = moved(t)
        t["out"] = (outside(t, t["old"]), outside(t, t["new"]))
        t["w"] = [water(t, t[b], a) for a in (1, 5 / 3) for b in ("old", "new")]
        t["least"] = min(t["w"][0], t["w"][2])
        t["h"] = [houses(t, t[b], a) for a in (1, 5 / 3) for b in ("old", "new")]
    return out


if __name__ == "__main__":
    bad = 0
    for arg in sys.argv[1:]:
        seed, f = arg.split("=")
        T = load(f)
        M = [t for t in T if t["mapped"]]
        ch = [t for t in T if t["old"] != t["new"]]
        assert len(T) > 200 and all(t["mapped"] for t in ch), "a town without strokes moved"
        lost = [t for t in T if t["out"][1] > t["out"][0]]
        bad += len(lost)
        print("\n## Seed %s: %d towns, %d with drawn strokes, frame changed %d; moved by over 1 %% %d, over 10 %% %d; new points outside in %d" % (
            seed, len(T), len(M), len(ch), sum(t["move"] > 1 for t in ch), sum(t["move"] > 10 for t in ch), len(lost)))
        for n, i in (("dock", 0), ("viewer", 2)):
            w, h = np.array([t["w"][i:i + 2] for t in M]), np.array([t["h"][i:i + 2] for t in M])
            print("%s: water median %.1f -> %.1f %%, towns under 3 %% %d -> %d, none at all %d -> %d; houses median %.0f -> %.0f %%, smallest %.0f -> %.0f %%, under 60 %% %d -> %d" % (
                n, *np.median(w, 0), *(w < 3).sum(0), *(w == 0).sum(0), *np.median(h, 0), *h.min(0), *(h < 59.99).sum(0)))
        print("\n| Town | Site | Model / drawn river, m | Frame before, m | Frame after, m | Moved, % | Water, dock, % | Water, viewer, % | Houses, dock, % | Houses, viewer, % |\n|" + "---|" * 10)
        for t in sorted(ch, key=lambda t: -t["move"]):
            if t["move"] > 10 or t["w"][1] < t["w"][0] - 3:
                print("| %d %s | %s, %s | %.0f / %.0f | %.0f x %.0f | %.0f x %.0f | %.0f | %.1f -> %.1f | %.1f -> %.1f | %.0f -> %.0f | %.0f -> %.0f |" % (
                    t["id"], t["name"], t["kind"], t["site"], t["river_w"], max(t["drawn_w"]), *t["old"][2:], *t["new"][2:], t["move"], *t["w"], *t["h"]))
        near = sorted((t for t in M if max(abs(a - b) for a, b in zip(t["refit"], t["old"])) > 0.01), key=lambda t: t["least"])
        print("\nLeast water of the two pictures before, %; R = refitted to the drawn river, - = left as it was:")
        print(", ".join("%.1f %s %d" % (t["least"], "R" if t["new"] != t["old"] else "-", t["id"]) for t in near))
    sys.exit(1 if bad else 0)
