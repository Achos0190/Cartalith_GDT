"""Pixel diff of the real-shell frames `tools/river_port_frames_drive.gd` saved (owner, 2026-12-12: "make sure image
quality isn't any worse"). For each view (x1, x4, x16): pixels that differ between `_on` and `_off`, and how many of
them lie outside the changed lanes (each changed lane's window polyline from `views.json`, stroked 8 px wide, scaled to
the framebuffer); and the control, `_on` against `_on2` (the same lanes set twice), which must be 0.
Usage: python -I diff_frames.py <frames_dir>"""
import json, sys
import numpy as np
from PIL import Image, ImageDraw

d = sys.argv[1]
views = json.load(open(f"{d}/views.json"))
for name, v in views.items():
    on = np.array(Image.open(f"{d}/{name}_on.png").convert("RGB")).astype(int)
    off = np.array(Image.open(f"{d}/{name}_off.png").convert("RGB")).astype(int)
    on2 = np.array(Image.open(f"{d}/{name}_on2.png").convert("RGB")).astype(int)
    moved = (np.abs(on - off).max(axis=2) > 0)
    ctrl = int((np.abs(on - on2).max(axis=2) > 0).sum())
    m = Image.new("L", (on.shape[1], on.shape[0]), 0)
    dr = ImageDraw.Draw(m)
    k = v["scale"]
    for pl in v["changed"]:
        dr.line([(x * k, y * k) for x, y in pl], fill=255, width=int(8 * k))
    mask = np.array(m) > 0
    out = moved & ~mask
    ys, xs = np.nonzero(out)
    where = f" (bbox x {xs.min()}..{xs.max()} y {ys.min()}..{ys.max()})" if len(xs) else ""
    print(f"{name}: pixels differing on vs off {int(moved.sum())}, outside the changed lanes {int(out.sum())}{where}; control on vs on2 {ctrl}")
    Image.fromarray((out * 255).astype(np.uint8)).save(f"{d}/{name}_diff_outside_lanes.png")
