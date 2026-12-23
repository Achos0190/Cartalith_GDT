"""World-look study: per class the lightness, chroma and hue of each of the eight fantasy maps, their middle and their spread.
  fantasy_table.py <clusters.json> <fantasy_classes.json> <out json>
A map's class colour is the share-weighted mean of its clusters in CIELAB. The middle of the maps is the median of L, of a and of b
(an outlier counts less than in a mean); the spread is the range and the median distance to the middle (delta E 1976)."""
import sys, json, numpy as np, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wl_lib as W
cl, cs = json.load(open(sys.argv[1])), json.load(open(sys.argv[2])); out = {}
order = ['grass', 'dry_grass', 'forest', 'desert', 'rock', 'snow', 'shallow', 'coast_glow', 'middle', 'deep', 'river']
def lab_of(c): return W.lab(np.array(c['rgb']) / 255.0)
per = {k: {} for k in order}; land_share = {}
for tag, m in cs.items():
    if tag[0] == '_': continue
    for k in order:
        if k in m:
            cc = [cl[tag][i] for i in m[k]]; w = np.array([c['share'] for c in cc])
            per[k][m['n']] = ((np.array([lab_of(c) for c in cc]) * w[:, None]).sum(0) / w.sum(), float(w.sum()))
print('class      ' + ' '.join(f'   map{n}    ' for n in range(1, 9)) + '  | middle L/C/h   spread dE  L range')
for k in order:
    row = []; labs = []
    for n in range(1, 9):
        if n in per[k]:
            q = per[k][n][0]; labs.append(q); row.append(f'{q[0]:3.0f}/{np.hypot(q[1], q[2]):2.0f}/{np.degrees(np.arctan2(q[2], q[1])) % 360:3.0f}')
        else: row.append('    -      ')
    labs = np.array(labs); mid = np.median(labs, 0); de = np.sqrt(((labs - mid) ** 2).sum(1))
    C, H = np.hypot(mid[1], mid[2]), np.degrees(np.arctan2(mid[2], mid[1])) % 360
    out[k] = dict(L=round(float(mid[0]), 1), C=round(float(C), 1), h=round(float(H)), rgb=[int(round(v * 255)) for v in W.unlab(mid)], maps=len(labs), spread_dE=round(float(np.median(de)), 1), L_min=round(float(labs[:, 0].min())), L_max=round(float(labs[:, 0].max())), per_map={n: [round(float(v), 1) for v in per[k][n][0]] for n in per[k]})
    print(f'{k:10s} ' + ' '.join(row) + f'  | {mid[0]:3.0f}/{C:2.0f}/{H:3.0f} {out[k]["rgb"]}  {np.median(de):4.1f}   {labs[:,0].min():.0f}-{labs[:,0].max():.0f}')
print('\nrelations per map (L differences; hue in degrees):')
def L(k, n): return per[k][n][0][0] if n in per[k] else np.nan
def hue(k, n): q = per[k][n][0] if n in per[k] else [np.nan] * 3; return np.degrees(np.arctan2(q[2], q[1])) % 360
rel = {'grass L - forest L': lambda n: L('grass', n) - L('forest', n), 'dry grass L - grass L': lambda n: L('dry_grass', n) - L('grass', n), 'desert L - grass L': lambda n: L('desert', n) - L('grass', n),
       'grass hue - desert hue': lambda n: hue('grass', n) - hue('desert', n), 'grass hue - forest hue': lambda n: hue('grass', n) - hue('forest', n),
       'land (grass, dry) L - deep sea L': lambda n: np.nanmean([L('grass', n), L('dry_grass', n)]) - L('deep', n), 'shallow L - deep L': lambda n: L('shallow', n) - L('deep', n),
       'coast glow L - shallow L': lambda n: L('coast_glow', n) - L('shallow', n), 'snow L - rock L': lambda n: L('snow', n) - L('rock', n)}
out['_relations'] = {}
for name, f in rel.items():
    v = np.array([f(n) for n in range(1, 9)]); out['_relations'][name] = dict(median=round(float(np.nanmedian(v)), 1), per_map=[None if np.isnan(x) else round(float(x), 1) for x in v])
    print(f'{name:34s} ' + ' '.join('   - ' if np.isnan(x) else f'{x:5.0f}' for x in v) + f'  | median {np.nanmedian(v):5.1f}')
json.dump(out, open(sys.argv[3], 'w'), indent=1)
