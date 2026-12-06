"""count_water.py: Ruling JH item 2. Per frame directory, the City Viewer x1 frame's dark-water pixels (the map look's
SEA, about RGB (16, 42, 92); within 30 of it on every channel), with each arm's count, so a mutant is graded by whether
its frame returns to `base` or stays at `on`."""
import sys
from PIL import Image
for d in sys.argv[1:]:
    im = Image.open(f"C:/cw/jh/runs/frames_{d}/desktop_t5_on_city_x1.png").convert("RGB")
    n = sum(1 for (r, g, b) in im.getdata() if abs(r - 16) < 30 and abs(g - 42) < 30 and abs(b - 92) < 30)
    print(f"{d}: dark water px {n} of {im.width * im.height}")
