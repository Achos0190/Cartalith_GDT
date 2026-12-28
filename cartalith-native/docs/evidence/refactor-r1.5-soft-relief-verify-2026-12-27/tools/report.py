import json, numpy as np
R = {}
R.update(json.load(open('rows_zoom_head.json'))); R.update(json.load(open('rows_zoom_extra.json')))
def g(k, f): return R.get(k, {}).get(f, float('nan'))
tags = sorted({k.split('|')[0] for k in R})
for look in ('Nat', 'Sat'):
    print('== lc8 (roughness) at x4 / x16 / x64, and gain over previous step magnified (x4 x16 x64); new | old', look)
    for t in tags:
        for pl in ('steep', 'mid'):
            out = []
            for arm in ('new', 'old'):
                v = [g(f'{t}|{look}|{arm}|{pl}{z}', 'lc8') for z in (4, 16, 64)]
                gn = [g(f'{t}|{look}|{arm}|{pl}{z}', 'gain') for z in (4, 16, 64)]
                out.append(' '.join(f'{x:5.2f}' for x in v) + ' g ' + ' '.join(f'{x:4.2f}' for x in gn))
            print(f'{t:6} {pl:5}', ' | '.join(out))
    for arm in ('new', 'old'):
        ks = [(t, pl) for t in tags for pl in ('steep', 'mid')]
        def c(a, b): 
            n = [g(f'{t}|{look}|{arm}|{pl}{b}', 'lc8') < g(f'{t}|{look}|{arm}|{pl}{a}', 'lc8') for t, pl in ks]
            return f'{sum(n)}/{len(n)}'
        def st(a, b):
            n = [g(f'{t}|{look}|{arm}|steep{b}', 'lc8') < g(f'{t}|{look}|{arm}|steep{a}', 'lc8') for t in tags]
            return f'{sum(n)}/{len(n)}'
        worlds = sum(g(f'{t}|{look}|{arm}|steep16', 'lc8') < g(f'{t}|{look}|{arm}|steep4', 'lc8') for t in tags)
        gl = {z: sum(g(f'{t}|{look}|{arm}|{pl}{z}', 'gain') < 1.0 for t, pl in ks) for z in (4, 16, 64)}
        print(arm, 'x16<x4 all places', c(4, 16), 'steep', st(4, 16), '| x64<x16 all', c(16, 64), '| gain<1 count per step', gl)
for arm in ('new', 'old'):
    s = [x for k, r in R.items() if k.split('|')[2] == arm for x in r['seam']]
    d = [r['dark'] for k, r in R.items() if k.split('|')[2] == arm]
    e = [r['edge'] for k, r in R.items() if k.split('|')[2] == arm]
    print(arm, 'seam step ratio: n', len(s), 'median', round(float(np.median(s)), 3), 'p95', round(float(np.percentile(s, 95)), 3), 'max', round(max(s), 3), '| dark% mean', round(float(np.mean(d)), 2), 'max', round(max(d), 1), '| edge p95 mean', round(float(np.nanmean(e)), 2))
print('== screen vs export at x4 (mean |dL|, 9px-blurred |dL|, export lc8, screen lc8)')
for k, r in R.items():
    if 'exp_dl' in r:
        print(k, round(r['exp_dl'], 2), round(r['exp_low'], 2), round(r['exp_lc8'], 2), round(r['lc8'], 2))
