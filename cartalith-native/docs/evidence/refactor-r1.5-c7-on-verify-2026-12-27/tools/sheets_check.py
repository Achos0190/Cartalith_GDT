"""Sheet check by numbers: panel geometry as sheets_x.py states it; locates each close-up inside the whole-map panel by masked
normalised correlation, independently of specs.txt's centre, then says whether the named cell is inside the located window."""
import sys
import numpy as np
from PIL import Image
D = sys.argv[1]; W, VW, VH = 860, 950, 610; gw, gh = 1024, 655
views = [(gw / 2, gh / 2, min(VW / gw, VH / gh)), (560, 633, VW / gw * 10), (8, 133, VW / gw * 20)]
for look in ('sat', 'nat'):
    img = Image.open(f'{D}/9701_{look}.jpg').convert('RGB'); im = np.asarray(img).astype(float); y = 76; P = []
    for k, (mx, my, ppc) in enumerate(views):
        pw, ph = min(VW, gw * ppc), min(VH, gh * ppc); h = round(round(ph) * W / round(pw)); y0 = y + 30
        P.append((im[y0:y0 + h, :W], im[y0:y0 + h, W + 10:2 * W + 10])); y += h + 32
    print(look, 'sheet', img.size, 'rows end at', y)
    for k, (l, r) in enumerate(P):
        d = np.abs(l - r).max(2)
        print(f'  panel {k}: size {l.shape[1]}x{l.shape[0]}; std off/on {l.std():.1f}/{r.std():.1f}; black {100*(l.max(2)<8).mean():.1f}/{100*(r.max(2)<8).mean():.1f} %; distinct colours {len(np.unique(l.reshape(-1,3),axis=0))}/{len(np.unique(r.reshape(-1,3),axis=0))}; differ >30: {100*(d>30).mean():.2f} %, >8: {100*(d>8).mean():.2f} %, max {d.max():.0f}')
    whole = P[0][0].mean(2); cp = whole.shape[1] / gw  # whole-map panel pixels per cell
    for k in (1, 2):
        _, _, ppc = views[k]; cell = VW / ppc / P[k][0].shape[1]
        best = None
        for scale in (0.9, 0.95, 1.0, 1.05, 1.1):
            tw, th = max(8, round(VW / ppc * cp * scale)), max(8, round(VH / ppc * cp * scale))
            t = np.asarray(Image.fromarray(P[k][0].astype(np.uint8)).convert('L').resize((tw, th), Image.BOX)).astype(float); t -= t.mean(); tn = np.sqrt((t * t).sum())
            v = np.lib.stride_tricks.sliding_window_view(whole, (th, tw))
            for j in range(0, v.shape[0], 40):
                b = v[j:j + 40]; b = b - b.mean(axis=(2, 3), keepdims=True)
                s = np.einsum('abij,ij->ab', b, t) / (np.sqrt(np.einsum('abij,abij->ab', b, b)) * tn + 1e-9)
                a, c = np.unravel_index(np.argmax(s), s.shape)
                if best is None or s[a, c] > best[0]: best = (s[a, c], c, a + j, tw, th, scale)
        s, x, yy, tw, th, sc = best; x0, x1, y0, y1 = x / cp, (x + tw) / cp, yy / cp, (yy + th) / cp
        tx, ty = views[k][0], views[k][1]
        print(f'  close-up {k}: found in the whole map at cells x {x0:.0f}..{x1:.0f}, y {y0:.0f}..{y1:.0f} (ncc {s:.2f}, scale {sc}); covers ({tx},{ty}): {x0 <= tx <= x1 and y0 <= ty <= y1}')
