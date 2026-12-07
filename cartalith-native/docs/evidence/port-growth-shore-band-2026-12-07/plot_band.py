"""plot_band.py DUMP.json [out.png]: a _shoreband_probe --dump town: mask runs (pale blue cells), smooth pieces (navy
outline), the layout's `river` polyline (red, the shoreline the look strokes at `river_w`), band lines (cyan). 0.5 m/px
scaled to fit 1200 px."""
import json, sys
from PIL import Image, ImageDraw
d = json.load(open(sys.argv[1])); out = sys.argv[2] if len(sys.argv) > 2 else sys.argv[1][:-5] + ".png"
k = 1200.0 / max(d["wm"], d["hm"])
im = Image.new("RGB", (int(d["wm"] * k) + 1, int(d["hm"] * k) + 1), (226, 220, 196)); dr = ImageDraw.Draw(im)
P = lambda p: (p[0] * k, p[1] * k)
for r in d["runs"]:
    dr.rectangle([P(r[0]), P(r[2])], fill=(190, 215, 240))
for pc in d["pieces"]:
    dr.line([P(p) for p in pc] + [P(pc[0])], fill=(40, 60, 120), width=2)
if len(d["river"]) >= 2:
    dr.line([P(p) for p in d["river"]], fill=(200, 40, 40), width=max(1, int(d["river_w"] * k)))
    dr.line([P(p) for p in d["river"]], fill=(255, 255, 255), width=1)
for l in d["lines"]:
    dr.line([P(p) for p in l], fill=(0, 200, 220), width=2)
dr.text((4, 4), f"{sys.argv[1].split('/')[-1]} {d['site_kind']} river_w {d['river_w']:.0f} m box {d['wm']:.0f}x{d['hm']:.0f}", fill=(0, 0, 0))
im.save(out); print(out, im.size)
