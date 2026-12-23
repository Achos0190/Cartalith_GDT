"""The owner's picture of the Pop out button: before and after, docked and popped out, at its own size and 4 times larger. Reads the frames of `_popicon_probe --shots`."""
import sys
from PIL import Image, ImageDraw, ImageFont
S = "C:/cw/ssm_run/shots"; out = sys.argv[1]; F = lambda n: ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", n)
rows = [("Before", "old_popicon"), ("After", "icn_popicon")]; cols = [("In the main window: \"Pop out\"", "docked"), ("In its own window: \"Dock\"", "native")]
W, STRIP, CROP = 880, 110, (170, 40); H = 40 + STRIP + 14 + CROP[1] * 4 + 26
im = Image.new("RGB", (2 * W + 60, 50 + 2 * (H + 30) + 250), "#ffffff"); d = ImageDraw.Draw(im); y = 10
def cell(x, y, src):
    """The window's lower edge at its own size, and its lower left corner at 4 times."""
    w = Image.open(src).convert("RGB"); im.paste(w.crop((0, w.height - STRIP, w.width, w.height)), (x, y)); c = w.crop((0, w.height - CROP[1], CROP[0], w.height))
    im.paste(c.resize((CROP[0] * 4, CROP[1] * 4), Image.NEAREST), (x, y + STRIP + 14)); d.text((x + CROP[0] * 4 + 12, y + STRIP + 60), "4 times larger", font=F(16), fill="#555")
for name, folder in rows:
    d.text((20, y), name, font=F(26), fill="#000")
    for i, (t, f) in enumerate(cols):
        d.text((20 + i * (W + 20) + (110 if i == 0 else 0), y + 8), t, font=F(17), fill="#333"); cell(20 + i * (W + 20), y + 40, f"{S}/{folder}/{f}.png")
    y += H + 30
d.text((20, y), "After, light colours", font=F(26), fill="#000"); w = Image.open(f"{S}/icn_popicon/light.png").convert("RGB"); im.paste(w.crop((0, w.height - STRIP, w.width, w.height)), (20, y + 40))
c = w.crop((0, w.height - CROP[1], CROP[0], w.height)).resize((CROP[0] * 4, CROP[1] * 4), Image.NEAREST); im.paste(c, (W + 40, y + 40)); im.save(out)
