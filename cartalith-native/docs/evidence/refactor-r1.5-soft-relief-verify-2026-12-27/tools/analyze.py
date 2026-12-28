# Reads only the verifier's own frames. analyze.py <logs...>
import sys, re, json, os
import numpy as np
from PIL import Image
Image.MAX_IMAGE_PIXELS = None
def lab_l(a):
    v = a / 255.0; v = np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4); Y = v @ [.2126, .7152, .0722]
    return np.where(Y > .008856, 116 * np.cbrt(Y) - 16, 903.3 * Y)
def load(p): return np.asarray(Image.open(p).convert('RGB')).astype(np.float64)
rows = {}
for lg in sys.argv[1:]:
    out = None; worlds = {}; meta = {}
    cfg = {'zoom_head.log': 'cfg_zoom.json', 'zoom_base.log': 'cfg_zoom_base.json', 'zoom_extra.log': 'cfg_extra.json'}[lg]
    c = json.load(open(cfg)); out = c['out']
    for w in c['worlds']: worlds[w['tag']] = w
    hg = {}
    gwh = {}
    exports = {}
    for l in open(lg, encoding='utf-8', errors='replace'):
        if l.startswith('W|'):
            p = l.split('|'); tag = p[1]; gw, gh = map(int, p[3].split('x')); gwh[tag] = (gw, gh)
            sw = (gw + 3) // 4; hg[tag] = np.fromfile(f'{out}/{tag}_h4.f32', 'f4').reshape(-1, sw)
        elif l.startswith('P|'):
            m = re.match(r'P\|(.+?)\.png\|z (-?\d+)\|ppc ([\d.]+)\|mid ([\d.]+) ([\d.]+)\|xs \[(.*?)\]\|ys \[(.*?)\]', l.strip())
            name = m.group(1); tag, look, arm, view = name.split('_')
            meta[(tag, look, arm, view)] = dict(ppc=float(m.group(3)), mx=float(m.group(4)), my=float(m.group(5)),
                xs=[int(x) for x in m.group(6).split(',') if x.strip()], ys=[int(x) for x in m.group(7).split(',') if x.strip()])
        elif l.startswith('E|'):
            p = l.strip().split('|'); exports[p[1]] = p[2]
    def land_mask(tag, k, H, W):
        gw, gh = gwh[tag]; ppc = k['ppc']
        X = np.clip(((k['mx'] - W / ppc / 2) + (np.arange(W) + .5) / ppc) / 4, 0, hg[tag].shape[1] - 1).astype(int)
        Y = np.clip(((k['my'] - H / ppc / 2) + (np.arange(H) + .5) / ppc) / 4, 0, hg[tag].shape[0] - 1).astype(int)
        return hg[tag][np.ix_(Y, X)] > 0.425
    def lc8(q, m):
        H, W = q.shape
        b = q[:H//8*8, :W//8*8].reshape(H//8, 8, W//8, 8).std((1, 3)); mb = m[:H//8*8, :W//8*8].reshape(H//8, 8, W//8, 8).all((1, 3))
        return float(np.median(b[mb])) if mb.sum() > 20 else float('nan')
    for (tag, look, arm, view), k in meta.items():
        a = load(f'{out}/{tag}_{look}_{arm}_{view}.png'); q = lab_l(a); H, W = q.shape; m = land_mask(tag, k, H, W)
        place = re.match(r'[a-z]+', view).group(0); zm = int(view[len(place):])
        g = np.concatenate([np.abs(np.diff(q, axis=1))[m[:, 1:] & m[:, :-1]], np.abs(np.diff(q, axis=0))[m[1:] & m[:-1]]])
        r = dict(lc8=lc8(q, m), edge=float(np.percentile(g, 95)) if len(g) else float('nan'), dark=float(100 * (q[m] < 30).mean()), land=float(m.mean()))
        # tile edges: the step across the boundary column against the steps beside it
        rat = []
        for axis, key in ((1, 'xs'), (0, 'ys')):
            d = np.abs(q[:, 3:] - q[:, :-3]) if axis == 1 else np.abs(q[3:] - q[:-3]); mm = (m[:, 3:] & m[:, :-3]) if axis == 1 else (m[3:] & m[:-3])
            if axis == 0: d, mm = d.T, mm.T
            for x in k[key]:
                i = x - 2
                if i < 13 or i > d.shape[1] - 14 or mm[:, i].sum() < 60: continue
                near = [j for j in range(i - 12, i + 13) if abs(j - i) >= 4]
                ref = np.mean([d[mm[:, j], j].mean() for j in near if mm[:, j].sum() > 30])
                if ref > 0.3: rat.append(float(d[mm[:, i], i].mean() / ref))
        r['seam'] = rat
        # new detail against the previous step magnified
        prev = {64: 16, 16: 4, 4: 1}[zm]
        pk = None; pim = None
        if prev > 1 and (tag, look, arm, f'{place}{prev}') in meta:
            pk = meta[(tag, look, arm, f'{place}{prev}')]; pim = Image.open(f'{out}/{tag}_{look}_{arm}_{place}{prev}.png').convert('RGB')
            x0 = (k['mx'] - W / k['ppc'] / 2 - (pk['mx'] - pim.width / pk['ppc'] / 2)) * pk['ppc']
            y0 = (k['my'] - H / k['ppc'] / 2 - (pk['my'] - pim.height / pk['ppc'] / 2)) * pk['ppc']
            box = (x0, y0, x0 + W / k['ppc'] * pk['ppc'], y0 + H / k['ppc'] * pk['ppc'])
        elif prev == 1 and os.path.exists(f'{out}/{tag}_{look}_{arm}_raster.png'):
            pim = Image.open(f'{out}/{tag}_{look}_{arm}_raster.png').convert('RGB'); sx = pim.width / gwh[tag][0]
            x0, y0 = k['mx'] - W / k['ppc'] / 2, k['my'] - H / k['ppc'] / 2
            box = (x0 * sx, y0 * sx, (x0 + W / k['ppc']) * sx, (y0 + H / k['ppc']) * sx)
        if pim is not None:
            up = lab_l(np.asarray(pim.resize((W, H), Image.BICUBIC, box=(max(box[0], 0), max(box[1], 0), min(box[2], pim.width), min(box[3], pim.height)))).astype(np.float64))
            r['up_lc8'] = lc8(up, m); r['gain'] = r['lc8'] / r['up_lc8'] if r['up_lc8'] > 0 else float('nan')
        # screen against export, same ground, at x4
        ename = f'{tag}_{look}_{arm}_export4096'
        if zm == 4 and os.path.exists(f'{out}/{ename}.png'):
            e = Image.open(f'{out}/{ename}.png').convert('RGB'); mm_ = re.search(r'"margin_px": (\d+)', exports.get(ename + '.png', ''))
            mg = int(mm_.group(1)) if mm_ else 0; sx = (e.width - 2 * mg) / gwh[tag][0]
            x0, y0 = k['mx'] - W / k['ppc'] / 2, k['my'] - H / k['ppc'] / 2
            box = (mg + x0 * sx, mg + y0 * sx, mg + (x0 + W / k['ppc']) * sx, mg + (y0 + H / k['ppc']) * sx)
            eq = lab_l(np.asarray(e.resize((W, H), Image.LANCZOS, box=(max(box[0], 0), max(box[1], 0), min(box[2], e.width), min(box[3], e.height)))).astype(np.float64))
            r['exp_dl'] = float(np.abs(eq - q)[m].mean()); r['exp_lc8'] = lc8(eq, m)
            from scipy import ndimage as nd
            r['exp_low'] = float(np.abs(nd.uniform_filter(eq, 9) - nd.uniform_filter(q, 9))[m].mean())
        rows['|'.join((tag, look, arm, view))] = r
json.dump(rows, open('rows_%s.json' % sys.argv[1].split('.')[0], 'w'))
print(len(rows))
