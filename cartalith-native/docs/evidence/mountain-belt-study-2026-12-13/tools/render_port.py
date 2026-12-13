"""Draw the port's dumped heightmaps (MRB_FIELDS stems) with dem.render, the same renderer as the real windows,
and save port_<stem>.npy and .png. Usage: python -I render_port.py <out_dir> <stem>..."""
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dem
from PIL import Image
out = sys.argv[1]
for stem in sys.argv[2:]:
    h, meta = dem.port(stem)
    res = meta["km"] / meta["gw"]
    Image.fromarray(dem.render(h, res, wrap=meta["wrap"])).save(os.path.join(out, f"port_{stem}.png"))
    o = dem.port_field(stem, "oro")
    np.save(os.path.join(out, f"port_{stem}.npy"), h)
    print(stem, res, float(h.max()), float(np.percentile(h[h > 0], 99)))
