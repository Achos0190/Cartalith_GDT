"""World-look study: a labelled contact sheet.  sheet.py <out.jpg> <cols> <tile width> <label=path> ..."""
import sys
from PIL import Image, ImageDraw
out, cols, tw = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]); items = [a.split('=', 1) for a in sys.argv[4:]]
ims = [(l, Image.open(p).convert('RGB')) for l, p in items]
ims = [(l, im.resize((tw, round(im.size[1] * tw / im.size[0])), Image.LANCZOS)) for l, im in ims]
th = max(im.size[1] for _, im in ims) + 16; rows = -(-len(ims) // cols)
sh = Image.new('RGB', (cols * (tw + 4), rows * th), (24, 24, 24)); d = ImageDraw.Draw(sh)
for i, (l, im) in enumerate(ims):
    x, y = (i % cols) * (tw + 4), (i // cols) * th
    sh.paste(im, (x, y + 14)); d.text((x + 3, y + 1), l, fill=(235, 235, 235))
sh.save(out, quality=88)
