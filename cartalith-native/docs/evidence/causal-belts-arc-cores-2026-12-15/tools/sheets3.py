"""CB-4b follow-up sheets (Ruling KR (c)): the numpy shaded relief of `rend.py`, four panels per world, f1 (the old stamps) |
CB-4 | the first arc cores | the follow-up, as the whole map and an arc-centred crop; and the renderer's own x1 frames
(f1 | CB-4 | here) side by side. Dumps are the harness's `MRB_FIELDS` / `MRB_OUT` folders.
Usage: python -I sheets3.py <out dir> <cb4 fields> <first-cores fields> <here fields> <cb4 frames> <here frames> <world:seed>...
(`cb4 fields` holds f1 and c0 arms; `cb4 frames` the renderer's f1 and c0 x1 frames.)"""
import sys, json, numpy as np
from PIL import Image
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import rend
out, cb4, first, here, fr_cb4, fr_here, *worlds = sys.argv[1:]

def panels(w, s, box, sc, arms):
    ims = [rend.render(rend.load(d, s, a, w)[0], box, sc) for d, a in arms]
    W = ims[0].width
    o = Image.new("RGB", (len(ims) * (W + 6) - 6, ims[0].height), (255, 255, 255))
    for k, i in enumerate(ims):
        o.paste(i, (k * (W + 6), 0))
    return o

for ws in worlds:
    w, s = ws.split(":")
    arms = [(cb4, "f1"), (cb4, "c0"), (first, "c0"), (here, "c0")]
    st = f"{here}/{w}_s{s}_c0"; m = json.load(open(st + ".json")); gw, gh = m["gw"], m["gh"]
    rd = lambda x, t="<f4": np.fromfile(f"{st}.{x}", t).reshape(gh, gw)
    raw0 = rd("raw0.f32"); z = rd("zone.u8", "u1"); coast = np.sort(raw0.ravel())[int(.7 * raw0.size)]
    panels(w, s, None, 0.3, arms).save(f"{out}/np_{w}_s{s}_full.jpg", quality=85)
    ys, xs = np.nonzero((raw0 < coast) & (z == 4))
    if len(xs):
        pad = int(60 / (m["km"] / gw))
        x0, x1 = max(int(np.percentile(xs, 1)) - pad, 0), min(int(np.percentile(xs, 99)) + pad, gw)
        y0, y1 = max(int(np.percentile(ys, 1)) - pad, 0), min(int(np.percentile(ys, 99)) + pad, gh)
        panels(w, s, (x0, y0, x1, y1), min(0.9, 520 / max(x1 - x0, 1)), arms).save(f"{out}/np_{w}_s{s}_arc_crop.jpg", quality=88)
    try:
        fs = [Image.open(p).convert("RGB") for p in (f"{fr_cb4}/{w}_s{s}_f1_x1.png", f"{fr_cb4}/{w}_s{s}_c0_x1.png", f"{fr_here}/{w}_s{s}_c0_x1.png")]
        W = fs[0].width
        o = Image.new("RGB", (3 * W + 12, fs[0].height), (255, 255, 255))
        for k, i in enumerate(fs):
            o.paste(i, (k * (W + 6), 0))
        o.save(f"{out}/{w}_s{s}_f1_cb4_arc_x1.jpg", quality=85)
    except FileNotFoundError as e:
        print("no frame", e)
