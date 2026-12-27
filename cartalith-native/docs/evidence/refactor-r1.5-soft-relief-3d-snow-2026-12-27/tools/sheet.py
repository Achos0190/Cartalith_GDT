"""The snowy summit in the 3D view: before the softer relief, with it, and mended. Usage: python -I sheet.py FRAMES_DIR OUT.jpg
FRAMES_DIR holds the frames of the scratch leg N (n_<look>_top<zoom>_<arm>_<shoulder>.png); see the README."""
import sys
from PIL import Image, ImageDraw, ImageFont
d, out = sys.argv[1:3]
rows = [("nat", 64, "Natural Vibrant, 64 times"), ("nat", 16, "Natural Vibrant, 16 times"), ("sat", 64, "Satellite relief, 64 times")]
cols = [("earlier_0", "Before the softer relief"), ("now_0", "Softer relief"), ("now_1", "Softer relief, snow mended")]
W = 640
font = ImageFont.truetype("arial.ttf", 20)
ims = [[Image.open(f"{d}/n_{l}_top{z}_{a}.png").convert("RGB") for a, _ in cols] for l, z, _ in rows]
H = round(ims[0][0].height * W / ims[0][0].width)
sheet = Image.new("RGB", (3 * W + 40, 3 * (H + 34) + 44), "white")
p = ImageDraw.Draw(sheet)
for c, (_, t) in enumerate(cols):
    p.text((10 + c * (W + 10), 10), t, fill="black", font=font)
for r, (_, _, t) in enumerate(rows):
    y = 40 + r * (H + 34)
    p.text((10, y), t, fill="black", font=font)
    for c in range(3):
        sheet.paste(ims[r][c].resize((W, H), Image.LANCZOS), (10 + c * (W + 10), y + 26))
sheet.save(out, quality=92)
