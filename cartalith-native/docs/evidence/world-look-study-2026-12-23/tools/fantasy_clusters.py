"""World-look study: the owner's eight fantasy maps (not in the repository, never committed) sorted into colour clusters.
  fantasy_clusters.py <upload dir> <scratch out dir>
Each map is median-filtered (7 px at about 480 px wide: drops labels, icons and thin ink), clustered in CIELAB (k = 14, fixed seed),
and written as a scratch sheet: the filtered map, the cluster map, and numbered swatches, for the hand assignment of clusters to
classes in `fantasy_classes.json`. Also writes clusters.json (L, C, h, share and RGB per cluster)."""
import sys, glob, json, os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy.cluster.vq import kmeans2
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wl_lib as W
src, out = sys.argv[1:3]; res = {}
for p in sorted(glob.glob(src + '/*-image.jpg')):
    tag = os.path.basename(p)[:8]
    im = Image.open(p).convert('RGB'); im = im.resize((480, round(im.size[1] * 480 / im.size[0])), Image.LANCZOS).filter(ImageFilter.MedianFilter(7))
    rgb = np.asarray(im, float) / 255; q = W.lab(rgb).reshape(-1, 3)
    np.random.seed(7); cen, lab = kmeans2(q, 14, minit='++', iter=40, seed=7)
    order = np.argsort(-np.bincount(lab, minlength=14)); rank = np.empty(14, int); rank[order] = np.arange(14)
    lab = rank[lab]; cen = cen[order]; share = np.bincount(lab, minlength=14) / lab.size
    sw = (W.unlab(cen) * 255).round().astype(int)
    h, w = rgb.shape[:2]; sheet = Image.new('RGB', (w * 2 + 150, h), (40, 40, 40)); sheet.paste(im, (0, 0))
    sheet.paste(Image.fromarray(sw[lab].reshape(h, w, 3).astype(np.uint8)), (w, 0)); d = ImageDraw.Draw(sheet)
    lm = lab.reshape(h, w)
    for k in range(14):
        y = 4 + k * (h - 8) // 14; d.rectangle([w * 2 + 6, y, w * 2 + 50, y + (h - 8) // 14 - 3], fill=tuple(sw[k]))
        d.text((w * 2 + 56, y + 2), f'{k} {share[k]*100:.0f}%', fill=(255, 255, 255))
        ys, xs = np.nonzero(lm == k)
        if len(ys):
            # the number is put on the pixel of the cluster that lies deepest inside it
            from scipy import ndimage as ndi
            dist = ndi.distance_transform_edt(lm == k); j = np.argmax(dist); cy, cx = divmod(j, w)
            d.text((w + cx - 3, cy - 5), str(k), fill=(255, 255, 255) if cen[k][0] < 60 else (0, 0, 0))
    sheet.save(f'{out}/fm_{tag}.png')
    L, C, H = cen[:, 0], np.hypot(cen[:, 1], cen[:, 2]), np.degrees(np.arctan2(cen[:, 2], cen[:, 1])) % 360
    res[tag] = [dict(k=k, L=round(float(L[k]), 1), C=round(float(C[k]), 1), h=round(float(H[k])), share=round(float(share[k]), 3), rgb=[int(v) for v in sw[k]]) for k in range(14)]
json.dump(res, open(out + '/clusters.json', 'w'), indent=0)
for t, r in res.items(): print(t, ' '.join(f"{c['k']}:{c['L']:.0f}/{c['C']:.0f}/{c['h']}" for c in r))
