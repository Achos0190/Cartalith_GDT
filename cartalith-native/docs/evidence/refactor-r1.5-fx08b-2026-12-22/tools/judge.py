"""Judges the owner's frames of the regenerate cards by measurement, and puts desktop and phone side by side.

For each frame: the card is found as the bordered panel the probe reports (`cards.json`, written beside the frames), and its
text ink is measured against the card's ground. usage: python -I judge.py <desktop dir> <phone dir> <out dir>"""
import json, pathlib, sys
from PIL import Image
desk, phone, out = map(pathlib.Path, sys.argv[1:4])
out.mkdir(parents=True, exist_ok=True)
def lum(c):
    f = lambda v: v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = (f(x / 255) for x in c[:3])
    return 0.2126 * r + 0.7152 * g + 0.0722 * b
def ratio(a, b):
    a, b = sorted((lum(a), lum(b)), reverse=True)
    return (a + 0.05) / (b + 0.05)
bad = 0
for d, form in ((desk, "desktop"), (phone, "phone")):
    rects = json.loads((d / "cards.json").read_text(encoding="utf-8"))
    for name, labels in rects.items():
        im = Image.open(d / f"{name}.png").convert("RGB")
        worst = (99, "")
        for text, x, y, w, h in labels:
            box = im.crop((int(x), int(y), int(x + w), int(y + h)))
            cols = box.getcolors(1 << 20)
            ground = max(cols)[1]
            ink = max((c for _, c in cols), key=lambda c: ratio(c, ground))
            worst = min(worst, (ratio(ink, ground), text))
        ok = worst[0] >= 3.0 and len(labels) > 1
        bad += not ok
        print(f"{name}: {len(labels)} texts, weakest ink {worst[0]:.1f} : 1 ({worst[1][:40]!r}) {'ok' if ok else 'WEAK'}")
for n in ("1_before_a_regenerate", "2_waiting_list", "3_after_a_failed_run", "4_center_landmasses", "5_another_seed"):
    a, b = Image.open(desk / f"desktop_{n}.png").convert("RGB"), Image.open(phone / f"phone_{n}.png").convert("RGB")
    b = b.resize((round(b.width * a.height / b.height), a.height), Image.LANCZOS)
    sheet = Image.new("RGB", (a.width + b.width + 24, a.height), (128, 128, 128))
    sheet.paste(a, (0, 0)); sheet.paste(b, (a.width + 24, 0))
    sheet.save(out / f"{n}.png", optimize=True)
print("PASS" if not bad else f"{bad} WEAK")
sys.exit(bool(bad))
