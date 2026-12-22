"""pairs.py <out-root> <tagA> <tagB>: per cell, how far two runs' frames differ, with the clock and timing text set aside.

Set aside, because they print the time or a duration: rows under y 50 on a phone (the status-bar clock) and the last 27 rows on desktop and
tablet (the status bar: generation time, frame time, autosave).  Everything else that differs is printed with its bounding box.
Reads PNGs only; judges nothing."""
import sys, pathlib, numpy as np
from PIL import Image
root, a, b = pathlib.Path(sys.argv[1]) / "frames", sys.argv[2], sys.argv[3]
for d in sorted(root.glob(f"*/*_{a}")):
    form = d.name[: -len(a) - 1]; e = d.with_name(f"{form}_{b}")
    fs = sorted(d.glob("*.png"))
    if not fs or not e.exists(): continue
    worst = []; clock = 0
    for f in fs:
        g = e / f.name
        if not g.exists(): worst.append((10**9, f.name, "missing")); continue
        x, y = (np.asarray(Image.open(p).convert("RGB")).astype(np.int16) for p in (f, g))
        if x.shape != y.shape: worst.append((10**9, f.name, f"{x.shape} {y.shape}")); continue
        m = np.abs(x - y).sum(2) > 0; h = m.shape[0]
        band = np.zeros_like(m)
        if form == "phone": band[:50] = True
        else: band[h - 27:] = True
        clock += int((m & band).sum()); r = m & ~band; n = int(r.sum())
        if n:
            ys, xs = np.where(r); worst.append((n, f.name, f"x {xs.min()}..{xs.max()} y {ys.min()}..{ys.max()}"))
    print(f"{d.parent.name} {form}: {len(fs)} frames, {len(worst)} differ outside the clock/status text (clock/status px {clock})")
    for n, name, box in sorted(worst, reverse=True)[:8]: print(f"    {n} px  {name}  {box}")
