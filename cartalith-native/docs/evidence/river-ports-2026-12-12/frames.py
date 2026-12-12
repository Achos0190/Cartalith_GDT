"""Data frames for owner Ruling JZ (river towns near a coast take a sea route by
way of the mouth), from `river_port_census`'s dumps (`SEA_CENSUS_DUMP`, see
`sea_site_census.rs`). Drawn from the engine's real CivData: ocean/lake/land
classes, the navigable rivers (order >= 3) of the map's network, sea lanes,
coastal ports (yellow rings), river ports (orange town, cyan ring at its mouth).
Not a render of the app's map. Left: `civ.river_ports` off; right: on.
x1 = the whole map; x4 = four times that scale around the first river port; x16 = sixteen times, at its mouth.
Prints, per frame, the pixels that differ between off and on and how many of them lie outside the changed lanes
(lanes in one list and not the other, widened by 3 px): the owner's "image quality isn't any worse" check.
Usage: python frames.py <dump_dir> <out_dir>"""
import json, sys, os, glob
import numpy as np
from PIL import Image, ImageDraw


def base(d, s, box):
    gw, gh = d["gw"], d["gh"]
    wb = np.array(d["wb"], dtype=np.uint8).reshape(gh, gw)
    x0, y0, x1, y1 = (int(v) for v in box)
    wb = wb[y0:y1, x0:x1]
    img = np.zeros(wb.shape + (3,), np.uint8)
    img[:] = (214, 205, 176)
    img[wb == 1] = (126, 164, 196)
    img[wb == 2] = (160, 190, 210)
    return Image.fromarray(img).resize((int(wb.shape[1] * s), int(wb.shape[0] * s)), Image.NEAREST)


def strokes(d, s, box, lanes):
    """Draws onto a fresh base of `box` (grid cells, (x0, y0, x1, y1), whole cells); every coordinate is shifted
    by the box origin, so a deep zoom never builds the whole map at that scale."""
    x0, y0 = int(box[0]), int(box[1])
    im = base(d, s, box)
    dr = ImageDraw.Draw(im)
    P = lambda x, y: ((x - x0) * s, (y - y0) * s)
    for pl in d["rivers"]:
        dr.line([P(x, y) for x, y in pl], fill=(40, 90, 200), width=max(1, int(s * 0.6)))
    for pts in lanes:
        for a, b in zip(pts, pts[1:]):
            if abs(a[0] - b[0]) > d["gw"] / 2:
                continue
            dr.line([P(*a), P(*b)], fill=(200, 30, 30), width=max(2, int(s * 1.2)))
    r = max(2, int(s * 1.2))
    for x, y in d["towns"]:
        (px, py) = P(x, y)
        dr.ellipse([px - r, py - r, px + r, py + r], fill=(60, 60, 60))
    R = max(4, int(s * 2.4))
    for x, y in d["ports"]:
        (px, py) = P(x, y)
        dr.ellipse([px - R, py - R, px + R, py + R], outline=(250, 220, 40), width=3)
    for rp in d["river_ports"]:
        (tx, ty), (mx, my) = P(*rp["town"]), P(*rp["mouth"])
        dr.ellipse([tx - R, ty - R, tx + R, ty + R], fill=(240, 130, 20))
        dr.ellipse([mx - R, my - R, mx + R, my + R], outline=(0, 220, 220), width=3)
    return im


def draw(d, s, lanes, box, label):
    im = strokes(d, s, box, lanes)
    dr = ImageDraw.Draw(im)
    dr.rectangle([0, 0, im.width, 22], fill=(255, 255, 255))
    dr.text((6, 5), label, fill=(0, 0, 0))
    return im


def changed_mask(d, s, box):
    """Pixels a changed lane (in one list and not the other) covers, widened by 3 px a side, plus the
    river-port marks: the only places the two frames may differ."""
    off = [tuple(map(tuple, l)) for l in d["lanes_off"]]
    on = [tuple(map(tuple, l)) for l in d["lanes_on"]]
    diff = [l for l in off if l not in on] + [l for l in on if l not in off]
    x0, y0 = int(box[0]), int(box[1])
    m = Image.new("L", base(d, s, box).size, 0)
    dr = ImageDraw.Draw(m)
    w = max(2, int(s * 1.2)) + 6
    for pts in diff:
        for a, b in zip(pts, pts[1:]):
            if abs(a[0] - b[0]) > d["gw"] / 2:
                continue
            dr.line([((a[0] - x0) * s, (a[1] - y0) * s), ((b[0] - x0) * s, (b[1] - y0) * s)], fill=255, width=w)
    return np.array(m)[22:] > 0, len(diff)


def pair(d, tag, s, box, out, zoom):
    a = draw(d, s, d["lanes_off"], box, f"{tag} {zoom} civ.river_ports OFF lanes={len(d['lanes_off'])}")
    b = draw(d, s, d["lanes_on"], box, f"{tag} {zoom} civ.river_ports ON lanes={len(d['lanes_on'])} river ports={len(d['river_ports'])}")
    # The river-port marks are drawn in both frames (they are census marks, not map content); the off frame shows
    # them too, so only lanes differ. Pixel diff below the title bar, outside the changed lanes.
    pa, pb = np.array(a)[22:], np.array(b)[22:]
    moved = (pa != pb).any(axis=2)
    mask, nchanged = changed_mask(d, s, box)
    print(f"DIFF {tag} {zoom}: pixels differing {int(moved.sum())}, outside the changed lanes {int((moved & ~mask).sum())}, changed lanes {nchanged}")
    w = Image.new("RGB", (a.width + b.width + 8, a.height), (255, 255, 255))
    w.paste(a, (0, 0)); w.paste(b, (a.width + 8, 0))
    w.save(f"{out}/{tag.replace('@', '_')}_{zoom}.png")


if __name__ == "__main__":
    dump, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    for f in sorted(glob.glob(f"{dump}/*_river_ports.json")):
        d = json.load(open(f))
        tag = os.path.basename(f)[: -len("_river_ports.json")]
        s1 = min(1.0, 900 / d["gw"])
        pair(d, tag, s1, (0, 0, d["gw"], d["gh"]), out, "x1")
        if d["river_ports"]:
            rp = d["river_ports"][0]
            cx = (rp["town"][0] + rp["mouth"][0]) / 2
            cy = (rp["town"][1] + rp["mouth"][1]) / 2
            half_w, half_h = 450 / (4 * s1), 300 / (4 * s1)
            box = tuple(int(v) for v in (max(0, cx - half_w), max(0, cy - half_h), min(d["gw"], cx + half_w), min(d["gh"], cy + half_h)))
            pair(d, tag, 4 * s1, box, out, "x4")
            h16w, h16h = 450 / (16 * s1), 300 / (16 * s1)
            mx, my = rp["mouth"]
            box16 = tuple(int(v) for v in (max(0, mx - h16w), max(0, my - h16h), min(d["gw"], mx + h16w + 1), min(d["gh"], my + h16h + 1)))
            pair(d, tag, 16 * s1, box16, out, "x16")
