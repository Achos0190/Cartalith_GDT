"""picture.py <shots old> <shots new> <out>: the owner's picture, the Factions window before and after, dark and light, and its lower left corner 4 times larger. Reads the frames that `_window_frame_probe --shots` keeps."""
import sys
from PIL import Image, ImageDraw, ImageFont
old, new, out = sys.argv[1:]; F = lambda n: ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", n); W, H, C = 880, 620, (200, 44)
im = Image.new("RGB", (2 * W + 60, 2 * (H + C[1] * 4 + 90) + 10), "#8a8f94"); d = ImageDraw.Draw(im)
for r, pal in enumerate(("dark", "light")):
    for c, (name, src) in enumerate((("Before", old), ("After", new))):
        w = Image.open(f"{src}/{pal}_docked_faction_roster_window.png").convert("RGB"); assert w.size == (W, H), w.size
        x, y = 20 + c * (W + 20), 10 + r * (H + C[1] * 4 + 90); d.text((x, y), f"{name}, {pal} colours", font=F(26), fill="#000"); im.paste(w, (x, y + 40))
        im.paste(w.crop((0, H - C[1], C[0], H)).resize((C[0] * 4, C[1] * 4), Image.NEAREST), (x, y + 40 + H + 14))
        d.text((x + C[0] * 4 + 6, y + 40 + H + 80), "4 times", font=F(18), fill="#000")
im.save(out)
