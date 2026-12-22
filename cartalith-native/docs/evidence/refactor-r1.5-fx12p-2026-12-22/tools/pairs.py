"""Before/after pairs for the owner, cut from the probe's own frames.  python -I pairs.py BEFORE_OUT AFTER_OUT IMAGES_DIR"""
import pathlib, sys
from PIL import Image

b, a, out = (pathlib.Path(p) for p in sys.argv[1:4])
W = Image.new
def pair(name, shots, stack=False):
    ims = [Image.open(p).convert("RGB").crop(box) for p, box in shots]
    gap = 12
    if stack:
        c = W("RGB", (max(i.width for i in ims), sum(i.height + gap for i in ims) - gap), (255, 0, 255))
        y = 0
        for i in ims: c.paste(i, (0, y)); y += i.height + gap
    else:
        c = W("RGB", (sum(i.width + gap for i in ims) - gap, max(i.height for i in ims)), (255, 0, 255))
        x = 0
        for i in ims: c.paste(i, (x, 0)); x += i.width + gap
    c.save(out / name, optimize=True)
    print(name, c.size)
def win(form, w, h, vw, vh):  # an embedded window popped up centred, with its title bar
    x, y = (vw - w) // 2, (vh - h) // 2
    return (max(x - 10, 0), max(y - 50, 0), min(x + w + 10, vw), min(y + h + 40, vh))
F = lambda root, form, n: root / "frames" / "fx12p" / form / (n + ".png")
for form, vw, vh in (("desktop", 1600, 900), ("tablet", 1280, 800)):
    e1 = win(form, 560, 600, vw, vh)
    pair(f"e1_{form}_text150_before_after-open_after-scrolled.png", [(F(b, form, "e1_open_150"), e1), (F(a, form, "e1_open_150"), e1), (F(a, form, "e1_scrolled_150"), e1)])
    pair(f"e1_{form}_default_before_after.png", [(F(b, form, "e1_open_100"), e1), (F(a, form, "e1_open_100"), e1)])
    e2 = win(form, 980, 660, vw, vh)
    for t in ("100", "150"):
        pair(f"e2_{form}_text{t}_before_after.png", [(F(b, form, f"e2_open_{t}"), e2), (F(a, form, f"e2_open_{t}"), e2)])
    strip = (0, vh - 100, 900, vh)
    pair(f"g1_{form}_before-clean_before-stale_after-clean_after-stale.png",
         [(F(r, form, n), strip) for r in (b, a) for n in ("g1_clean", "g1_stale")], stack=True)
