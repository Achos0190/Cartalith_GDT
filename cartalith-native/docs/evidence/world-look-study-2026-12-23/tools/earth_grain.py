"""World-look study: how evenly fine contrast is spread over land on a real generalised relief, at our planet's own ground scales.
  earth_grain.py <SR_50M.tif> <blue marble jpg> <scratch out dir>
Natural Earth's 1:50m grey shaded relief (10800 x 5400, plate carree; not in the repository) is cut at the scales of our planet views:
a planet 2 048 cells wide has 19.6 km cells, so `x4` (1.5 px a cell) is 13 km a pixel and `x16` (6 px a cell) 3.3 km a pixel; the
relief is resampled to those (Lanczos). Land is where NASA's Blue Marble (same projection) is not sea-blue (b > r + 0.08 and b >= g),
a labelled rough mask. Windows (lon, lat of the centre) are named places chosen by hand. Prints the same numbers `grain_table.py`
prints for ours: fine (RMS of L* minus its 3 px mean), even (10th percentile over median of the 32 px block values) and the share of
blocks that are calm (under a quarter of the window's 90th percentile). Writes small grey crops for the sheets."""
import sys, os, numpy as np
from PIL import Image
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wl_lib as W
Image.MAX_IMAGE_PIXELS = None
sr = Image.open(sys.argv[1]).convert('L'); bm = Image.open(sys.argv[2]).convert('RGB'); out = sys.argv[3]
WIN = {'x4': [('Europe to Central Asia', 45, 45), ('North America', -100, 42), ('Africa north of the equator', 15, 15)],
       'x16': [('Sahara, a plain', 12, 23), ('West Siberian plain', 72, 60), ('Great Plains', -100, 40), ('Amazon basin', -62, -5), ('Alps and Po plain', 10, 46), ('Himalaya and Ganges plain', 83, 28)]}
def crop(im, lon, lat, ppc, resample):
    # our cell is 360/2048 degrees; the picture is 768 x 384 pixels
    deg = 360 / 2048 / ppc; w, h = 768, 384; sx = im.size[0] / 360
    box = ((lon - w / 2 * deg + 180) * sx, (90 - lat - h / 2 * deg) * sx, (lon + w / 2 * deg + 180) * sx, (90 - lat + h / 2 * deg) * sx)
    return im.resize((w, h), resample, box=box)
print(f'{"view":5s} {"window":30s} {"fine":>6s} {"even":>5s} {"calm share":>10s} {"land":>5s}')
for v, ppc in (('x4', 1.5), ('x16', 6.0)):
    for name, lon, lat in WIN[v]:
        g = crop(sr, lon, lat, ppc, Image.LANCZOS); c = np.asarray(crop(bm, lon, lat, ppc, Image.BILINEAR), float) / 255
        land = ndi.binary_erosion(~((c[..., 2] > c[..., 0] + 0.08) & (c[..., 2] >= c[..., 1])), iterations=3)
        a = np.asarray(g, float) / 255; L = W.lab(np.stack([a, a, a], -1))[..., 0]
        f = L - W.smooth(L, land, 3.0); bf = W.blocks(f, 32, land, lambda q: np.sqrt(np.mean(q ** 2))); k = np.isfinite(bf)
        print(f'{v:5s} {name:30s} {np.sqrt(np.mean(f[land] ** 2)):6.2f} {np.percentile(bf[k], 10) / np.median(bf[k]):5.2f} {np.mean(bf[k] < 0.25 * np.percentile(bf[k], 90)):10.2f} {land.mean():5.2f}')
        g.save(f'{out}/earth_{v}_{name.split(",")[0].split(" ")[0].lower()}.png')
