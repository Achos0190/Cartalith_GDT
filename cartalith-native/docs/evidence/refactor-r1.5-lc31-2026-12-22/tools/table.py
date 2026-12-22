"""Prints LC-31's tables from an `lc31_measure` log: one row a world, today / C-2 / new, and the sums over the maps of 800 km and wider.
  table.py <log> [<log whose lines take the place of the first one's>]"""
import re, sys
from collections import defaultdict
KM = {'v400c': 400, 'near150_4242': 150, 'near60_4242': 60}
D = defaultdict(dict)  # (world, arm) -> measures
for l in (l for f in sys.argv[1:] for l in open(f, encoding='utf-8', errors='replace')):
    i = l.find('V|')
    if i < 0: continue
    p = l[i:].rstrip().split('|')
    if len(p) < 4 or p[2] not in ('today', 'c2', 'new'): continue
    d = D[(p[1], p[2])]
    for q in p[4:]:
        for k, v in re.findall(r'([A-Za-z_0-9,]+)=(\[[^\]]*\]|-?[0-9.]+|NaN)', q):
            d[p[3] + '.' + k] = [float(x) for x in v.strip('[]').split(',')] if v[0] == '[' else float(v)
G = lambda k, j=None: (lambda d: d.get(k, float('nan')) if j is None else d.get(k, [float('nan')] * 8)[j])
ROWS = [('river cells cut over 200 m', G('carve_depth.over_200m')), ('over 500 m', G('carve_depth.over_500m')), ('over 1000 m', G('carve_depth.over_1000m')), ('over 2000 m', G('carve_depth.over_2000m')),
        ('breach and carve over 500 m', G('more.breach_and_carve_over_200,500,1000,2000', 1)), ('over 1000 m ', G('more.breach_and_carve_over_200,500,1000,2000', 2)),
        ('cells the breach raised over 50 m', G('carve_depth.breach_raised_over_50m')), ('of those cut over 200 m', G('carve_depth.of_those_then_cut_over_200m')),
        ('channels ending dry', G('rivers.END_DRY')), ('lifted mouths', G('rivers.lifted_mouth_cells')), ('bed not the land', G('rivers.bed_not_land')), ('bed rises over 0.5 m', G('rivers.uphill_steps')), ('mouths into the sea', G('more.sea_mouths')), ('of them shut', G('more.shut')),
        ('closed hollows over 20 m', G('hollows_over_20m.all')), ('dry ones', G('more.dry_hollows_over_5,20,50,100', 1)), ('dry over 100 m', G('more.dry_hollows_over_5,20,50,100', 3)), ('on a carved bed', G('hollows_over_20m.on_a_carved_bed_and_new_with_the_carve')), ('of them over 100 m', G('hollows_over_20m.deeper_100m')),
        ('lakes', G('totals.lakes')), ('lake cells', G('totals.lake_cells')), ('land cells', G('totals.land')), ('dead-flat shelf cells', G('flats.cells_in_them')), ('channel cells', G('rivers.channel_cells')), ('towns', G('totals.towns')), ('carved cells', G('carve_depth.cells'))]
worlds = [w for w in dict.fromkeys(w for w, _ in D) if all((w, a) in D for a in ('today', 'c2', 'new'))]
def show(name, ws):
    print(f'\n## {name}\n\n| | today | C-2 | new |\n|---|---|---|---|')
    for lab, f in ROWS:
        print(f'| {lab} |', ' | '.join(f'{sum(f(D[(w, a)]) for w in ws):.0f}' for a in ('today', 'c2', 'new')), '|')
wide = [w for w in worlds if w not in KM]
show(f'{len(wide)} maps of 800 km and wider: ' + ' '.join(wide), wide)
for w in KM:
    if w in worlds: show(f'{w}, {KM[w]} km', [w])
print('\n## By world: river cells cut over 500 m, over 1000 m, closed hollows over 20 m, lakes, towns (today / C-2 / new)\n')
for w in worlds:
    print('| ' + w + ' | ' + ' | '.join(' / '.join(f'{f(D[(w, a)]):.0f}' for a in ('today', 'c2', 'new')) for f in (ROWS[1][1], ROWS[2][1], ROWS[14][1], ROWS[19][1], ROWS[24][1])) + ' |')
