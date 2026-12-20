import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert("RGB")
if len(sys.argv) > 3:      # full resolution
    im.save(sys.argv[2], quality=90)
else:
    im.resize((1600, round(im.height * 1600 / im.width)), Image.LANCZOS).save(sys.argv[2], quality=82)
