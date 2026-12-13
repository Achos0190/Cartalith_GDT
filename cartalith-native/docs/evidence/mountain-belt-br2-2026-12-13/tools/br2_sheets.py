"""BR-2's owner sheets: real | before (w1, BR-2 off) | after (k1, BR-2 on), from the `mrb_belts` harness's frames
(MRB_OUT; `<world>_s<seed>_<arm>_{x1,x4,x16}.png`) and the mountain-belt study's real windows (its `make_windows.py`
output, `real_<name>.png` and `real_planet.png`, from Terrain Tiles; not committed).

Usage: python -I br2_sheets.py <real_dir> <frames_800> <frames_world_and_3200> <out_dir>"""
import os, sys
from PIL import Image, ImageDraw

real, f800, fbig, out = sys.argv[1:5]
W = 640


def tile(path, label):
    im = Image.open(path).convert("RGB")
    im = im.resize((W, int(W * im.height / im.width)))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 8 + 7 * len(label), 18], fill=(255, 255, 255))
    d.text((4, 3), label, fill=(0, 0, 0))
    return im


def sheet(rows, name):
    ims = [[tile(p, l) for p, l in row] for row in rows]
    w = max(sum(i.width + 8 for i in r) for r in ims)
    h = sum(max(i.height for i in r) + 8 for r in ims)
    s = Image.new("RGB", (w, h), (255, 255, 255))
    y = 0
    for r in ims:
        x = 0
        for i in r:
            s.paste(i, (x, y))
            x += i.width + 8
        y += max(i.height for i in r) + 8
    s.save(os.path.join(out, name), quality=88)
    print(name, s.size)


fr = lambda d, w, s, a, z: os.path.join(d, f"{w}_s{s}_{a}_{z}.png")
sheet([[(os.path.join(real, "real_zagros.png"), "real: Zagros, 800 km"),
        (fr(f800, "region800", 12345, "w1", "x1"), "before: 12345, 800 km"),
        (fr(f800, "region800", 12345, "k1", "x1"), "after (BR-2): 12345, 800 km")],
       [(os.path.join(real, "real_himalaya.png"), "real: Himalaya, 800 km"),
        (fr(f800, "region800", 4242, "w1", "x1"), "before: 4242, 800 km"),
        (fr(f800, "region800", 4242, "k1", "x1"), "after (BR-2): 4242, 800 km")]], "sheet_800km_real_before_after.jpg")
sheet([[(fr(f800, "region800", s, a, z), f"{'before' if a == 'w1' else 'after'}: {s}, 800 km {z}") for a in ("w1", "k1")]
       for s in (12345, 4242) for z in ("x4", "x16")], "sheet_800km_zoom_before_after.jpg")
sheet([[(os.path.join(real, "real_planet.png"), "real: Earth"),
        (fr(fbig, "world40k", 12345, "w1", "x1"), "before: 12345, planet"),
        (fr(fbig, "world40k", 12345, "k1", "x1"), "after (BR-2): 12345, planet")],
       [(fr(fbig, "world40k", s, a, z), f"{'before' if a == 'w1' else 'after'}: {s}, planet {z}") for s, z in ((12345, "x4"),) for a in ("w1", "k1")]
       + [(fr(fbig, "world40k", 12345, "k1", "x16"), "after (BR-2): 12345, planet x16")],
       [(fr(fbig, "world40k", 4242, a, z), f"{'before' if a == 'w1' else 'after'}: 4242, planet {z}") for z in ("x1", "x4") for a in ("w1", "k1")][:3]],
      "sheet_planet_real_before_after.jpg")
sheet([[(fr(fbig, "region3200", s, a, "x1"), f"{'before' if a == 'w1' else 'after'}: {s}, 3 200 km") for a in ("w1", "k1")]
       for s in (12345, 4242)], "sheet_3200km_before_after.jpg")
