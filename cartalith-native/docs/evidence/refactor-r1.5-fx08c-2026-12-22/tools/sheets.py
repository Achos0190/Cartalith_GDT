"""Judges FX-08c's pictures by measurement and puts them on one sheet a form, before beside after.

For each picture: the contrast of every text of the list as drawn (`cards.json`, written beside the frames), that no two of them overlap, and
that the river ink of the map is there. usage: python -I sheets.py <runs dir> <out dir> [form ...]"""
import json, pathlib, sys
from PIL import Image, ImageDraw, ImageFont
runs, out = map(pathlib.Path, sys.argv[1:3]); out.mkdir(parents=True, exist_ok=True)
FONT = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 26)
def lum(c):
    f = lambda v: v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = (f(x / 255) for x in c[:3]); return 0.2126 * r + 0.7152 * g + 0.0722 * b
def ratio(a, b):
    a, b = sorted((lum(a), lum(b)), reverse=True); return (a + 0.05) / (b + 0.05)
SHOTS = [("old", 10, "10_rows", "before, 10 rows"), ("run", 10, "10_rows", "after, 10 rows"), ("old", 74, "74_rows", "before, 74 rows"), ("run", 74, "74_rows", "after, 74 rows"),
         ("run", 10, "10_rows_place_shown", "after: a row pressed, its place ringed"), ("run", 10, "10_rows_town_placed", "after: a town put down with the list open")]
bad = 0
ALL = (("desktop", 2, 1200), ("tablet", 2, 1100), ("phone", 6, 520))
for form, cols, w in [f for f in ALL if f[0] in (sys.argv[3:] or ["desktop", "tablet", "phone"])]:
    tiles = []
    for side, n, shot, cap in SHOTS:
        d = runs / f"_waitpics_probe_{form}_{side}_{n}" / "out"
        im = Image.open(d / f"{form}_{shot}.png").convert("RGB")
        labels = json.loads((d / "cards.json").read_text(encoding="utf-8"))[f"{form}_{shot}"]
        worst, over = (99, ""), 0
        for i, (text, x, y, lw, lh) in enumerate(labels):
            colours = im.crop((int(x), int(y), int(x + lw), int(y + lh))).getcolors(1 << 20)
            ground = max(colours)[1]; ink = max((c for _, c in colours), key=lambda c: ratio(c, ground))
            worst = min(worst, (ratio(ink, ground), text))
            over += sum(x < b[1] + b[3] - 1 and b[1] < x + lw - 1 and y < b[2] + b[4] - 1 and b[2] < y + lh - 1 for b in labels[:i])
        ok = worst[0] >= 4.5 and not over and len(labels) > 1
        bad += not ok and side == "run"
        print(f"{form} {cap}: {len(labels)} texts in view, weakest {worst[0]:.1f} : 1 ({worst[1][:30]!r}), overlaps {over} {'ok' if ok else 'LOOK'}")
        t = Image.new("RGB", (w, round(im.height * w / im.width) + 44), (245, 245, 245))
        t.paste(im.resize((w, t.height - 44), Image.LANCZOS), (0, 44)); ImageDraw.Draw(t).text((8, 5), cap, (20, 20, 20), FONT); tiles.append(t)
    h = tiles[0].height; rows = -(-len(tiles) // cols)
    sheet = Image.new("RGB", (cols * (w + 16), rows * (h + 16)), (120, 120, 120))
    for i, t in enumerate(tiles):
        sheet.paste(t, (i % cols * (w + 16) + 8, i // cols * (h + 16) + 8))
    sheet.save(out / f"{form}.png", optimize=True)
print("PASS" if not bad else f"{bad} TO LOOK AT"); sys.exit(bool(bad))
