"""plot_arms.py: a town of a cs0_probe dump drawn from its data, one panel per arm (the map's drawn lattice: land,
sea, lake, river stroke; streets; buildings; market red; the harbour works (quay line, piers) red lines, a sea quay (Ruling JA) green; the map marker's pin blue; landing magenta).
python plot_arms.py RUNS SEED GW OUT.png TOWN[,TOWN...] ARM [ARM...]"""
import json, sys
from PIL import Image, ImageDraw
runs, seed, gw, out = sys.argv[1:5]
towns = [int(t) for t in sys.argv[5].split(",")]
arms = sys.argv[6:]
def town(arm, i):
    for l in open(f"{runs}/{arm}/w{seed}_{gw}.jsonl", encoding="utf-8"):
        if l.startswith('{"i":%d,' % i) or f'"i":{i},' in l[:400]:
            r = json.loads(l)
            if r.get("i") == i:
                return r
S = float(__import__("os").environ.get("PLOT_S", "0.42"))  # px per metre
COL = {"0": (236, 229, 206), "1": (150, 190, 220), "2": (170, 205, 225), "3": (120, 165, 205), "4": (190, 225, 235)}
panels = []
for i in towns:
    row = []
    for a in arms:
        r = town(a, i); d = r["d"]
        lw, lh, st = int(d["gw"]), int(d["gh"]), d["step"]
        W, H = int(lw * st * S), int(lh * st * S)
        im = Image.new("RGB", (W, H), (255, 255, 255)); dr = ImageDraw.Draw(im)
        g = d["grid"]
        ox = (lw * st - d["wm"]) / 2; oy = (lh * st - d["hm"]) / 2  # lattice is centred on the box
        for k, ch in enumerate(g):
            x, y = (k % lw) * st * S, (k // lw) * st * S
            dr.rectangle([x, y, x + st * S, y + st * S], fill=COL.get(ch, (200, 200, 200)))
        P = lambda p: ((p[0] + ox) * S, (p[1] + oy) * S)
        dr.rectangle([*P((0, 0)), *P((d["wm"], d["hm"]))], outline=(120, 120, 120))
        for e in d["edges"]:
            dr.line([*P(e[0:2]), *P(e[2:4])], fill=(90, 70, 50) if e[4] != "quay" else (200, 0, 200), width=2 if e[4] == "primary" else 1)
        for b in d["buildings"]:
            dr.polygon([P(v) for v in b], fill=(60, 50, 40))
        for det in d.get("details", []):
            if det.get("pts"):
                dr.line([c for p in det["pts"] for c in P(p)], fill=(220, 0, 220), width=3)
        for hb, col in ((d.get("harbour"), (230, 0, 0)), (d.get("sea_harbour"), (0, 160, 0))):
          if hb:  # the harbour works the City Viewer draws: the quay line and the piers, red
            if len(hb["quay"]) > 1: dr.line([c for p in hb["quay"] for c in P(p)], fill=col, width=3)
            for pr in hb["piers"]: dr.line([*P(pr[0:2]), *P(pr[2:4])], fill=col, width=2)
        m = P(d["market"]); dr.ellipse([m[0] - 5, m[1] - 5, m[0] + 5, m[1] + 5], fill=(230, 30, 30))
        p = P(d["pin"]); dr.ellipse([p[0] - 4, p[1] - 4, p[0] + 4, p[1] + 4], outline=(20, 60, 230), width=2)
        sb = d.get("setback"); dr.text((6, 4), f"#{i} {a}: {r['kind']} housed {d['pop']:.0f} b {len(d['buildings'])} {sb['text'] if sb else ''}", fill=(0, 0, 0))
        R = float(__import__('os').environ.get('PLOT_R', '0'))
        if R:
            mx, my = P(d['market']); im = im.crop((int(mx - R * S), int(my - R * S), int(mx + R * S), int(my + R * S)))
        row.append(im)
    panels.append(row)
W = sum(im.width for im in panels[0]) + 8 * len(arms); H = sum(max(im.height for im in r) for r in panels) + 8 * len(panels)
sheet = Image.new("RGB", (W, H), (255, 255, 255)); y = 0
for r in panels:
    x = 0
    for im in r:
        sheet.paste(im, (x, y)); x += im.width + 8
    y += max(im.height for im in r) + 8
sheet.save(out); print(out, sheet.size)
