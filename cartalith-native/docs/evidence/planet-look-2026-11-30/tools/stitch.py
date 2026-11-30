"""Side-by-side sheet of map-area crops (planet-look findings, 2026-11-30).
Usage: python -I stitch.py <out.png> <cols> <label=path>...  Each crop is the desktop shell's map area
(x 372..1318, y 118..848 of a 1600x900 frame), scaled to 50 %, with its label above it."""
import sys
from PIL import Image, ImageDraw

X0, X1, Y0, Y1 = 372, 1318, 118, 848
out, cols = sys.argv[1], int(sys.argv[2])
items = [a.split("=", 1) for a in sys.argv[3:]]
w, h = (X1 - X0) // 2, (Y1 - Y0) // 2
lab = 18
rows = (len(items) + cols - 1) // cols
sheet = Image.new("RGB", (cols * (w + 4), rows * (h + lab + 4)), (20, 20, 20))
d = ImageDraw.Draw(sheet)
for k, (label, path) in enumerate(items):
    im = Image.open(path).convert("RGB").crop((X0, Y0, X1, Y1)).resize((w, h), Image.LANCZOS)
    x, y = (k % cols) * (w + 4), (k // cols) * (h + lab + 4)
    sheet.paste(im, (x, y + lab))
    d.text((x + 4, y + 3), label, fill=(240, 220, 160))
sheet.save(out)
print(out, sheet.size)
