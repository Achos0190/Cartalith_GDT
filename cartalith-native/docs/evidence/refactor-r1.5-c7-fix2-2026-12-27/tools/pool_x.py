"""One line a world and the sums of c7x's output, beside the second check's numbers for the valley fill on the same worlds.
pool_x.py <dir of outputs> [<the check's pooled.txt>]"""
import glob, os, re, sys
T = {}
def add(k, v): T[k] = T.get(k, 0) + v
def top(k, v): T[k] = max(T.get(k, 0), v)
fill = dict((l.split(' ', 1)[0], l) for l in open(sys.argv[2], encoding='utf-8') if re.match(r'\d{4} ', l)) if len(sys.argv) > 2 else {}
R = []
for f in sorted(glob.glob(sys.argv[1] + '/*.txt')):
    s = open(f, encoding='utf-8', errors='replace').read(); seed = os.path.basename(f)[:-4]
    if '|world|' not in s: print(seed, 'NO OUTPUT'); continue
    w = re.search(r'\|world\|(.*?), sea.*?stamped (\d+), late (\d+) \(rule by the table (\w+)\).*equal (\w+), marks equal (\w+); all finite (\w+), in 0..top (\w+)', s)
    add('worlds', 1); add('stamped', int(w[2])); add('late', int(w[3])); assert set(w.groups()[3:]) == {'true'}, seed
    if '|summit|' not in s: print(seed, w[1], 'no late cone'); continue
    F = lambda p: re.search(p, s)
    sm = [tuple(map(float, x)) for x in re.findall(r'planned (-?\d+) today (-?\d+) laid (-?\d+) finished (-?\d+)', s)]
    hi = [x for x in sm if x[0] > 100]; r = [x[3] / x[0] for x in hi]; R += r
    add('summits over 100 m', len(hi)); add('within 5 %', sum(abs(x - 1) <= .05 for x in r)); add('over a tenth lower', sum(x < .9 for x in r)); add('over a fifth higher', sum(x > 1.2 for x in r)); add('today over a tenth lower', sum(x[1] / x[0] < .9 for x in hi))
    drowned = sum(x[0] > 100 and x[3] < 5 for x in sm); add('drowned', drowned)
    pl = {n: (int(a), float(d), float(h)) for n, a, d, h in re.findall(r'\|plate\|(\w+): at 1 m on cones (\d+) cells .*?largest \d+ cells \(([\d.]+) km2\); level patch elsewhere on cones: largest \d+ cells \(([\d.]+) km2\)', s)}
    for n in pl: add('at 1 m ' + n, pl[n][0])
    k7 = max(float(m) for m in re.findall(r'\|ground\|k7 ground, .*?most ([\d.]+) m', s)); top('k7 off by at most, m', k7)
    lo = F(r'cells lowered (\d+), touched off the discs (\d+)'); add('lowered', int(lo[1])); add('touched off discs', int(lo[2]))
    ru = F(r'\|rule\|.*off by ([\d.]+) m at most.*over 1 m (\d+)'); top('laid off the thickness by at most, m', float(ru[1])); add('cells laid over 1 m off the thickness', int(ru[2]))
    cl = F(r'\|cliff\|a step grew by at most (-?[\d.]+) m.*over 1 m (\d+)'); top('a step grew more than the thickness by at most, m', float(cl[1])); add('pairs over 1 m', int(cl[2]))
    fr = F(r'\|front\|on land: (\d+) cells'); add('front cells on land (the check\'s measure)', int(fr[1]))
    nw = [int(x) for x in F(r'\|newwalls\|on: .*?: (\d+) of (\d+); in the ground before the cone (\d+), else the cone\'s own flank (\d+), else (\d+)').groups()]
    for k, v in zip(('new land steps over 500 m', 'land cells of cones', 'of them in the ground', 'of them the cone\'s flank', 'of them neither'), nw): add(k, v)
    st = [int(x) for x in F(r'steps over 1000 m on cones: today (\d+), on (\d+)').groups()]; add('steps over 1000 m today', st[0]); add('steps over 1000 m on', st[1])
    no = [int(x) for x in F(r'\|notch\|.*?200 m deep: today (\d+), on (\d+); over 500 m: today (\d+), on (\d+); over 1000 m: today (\d+), on (\d+)').groups()]
    for k, v in zip(('valleys over 200 m today', 'valleys over 200 m on', 'over 500 today', 'over 500 on', 'over 1000 today', 'over 1000 on'), no): add(k, v)
    te = [int(x) for x in F(r'land over 50 m on cones: today (\d+), on (\d+); of it all but level: today (\d+), on (\d+)').groups()]; add('all but level today', te[2]); add('all but level on', te[3])
    by = F(r'only the filling makes land (\d+) cells'); add('sea to land by more than the thickness', int(by[1]))
    co = [int(x) for x in F(r'finished land (\d+) > (\d+); land to sea (\d+) \(off cones (\d+)\), sea to land (\d+) \(off cones (\d+)\)').groups()]; add('land to sea', co[2]); add('sea to land', co[4]); add('sea to land off cones', co[5])
    rv = {n: tuple(map(int, v)) for n, *v in re.findall(r'\|rivers\|(\w+): cells (\d+), dry (\d+), climbing over 50 m (\d+): in a lake (\d+), on cones (\d+), on cones and no lake (\d+)', s)}
    for n in rv: add('rivers ' + n, rv[n][0]); add('dry ' + n, rv[n][1]); add('climb ' + n, rv[n][2]); add('climb on cones ' + n, rv[n][4])
    lk = {n: int(v) for n, v in re.findall(r'\|rivers\|(\w+): .*lake cells (\d+)', s)}; [add('lake cells ' + n, v) for n, v in lk.items()]
    tw = {n: tuple(map(int, v)) for n, *v in re.findall(r'\|towns\|(\w+): (\d+), people (\d+), in water (\d+), on late cones (\d+), within 9 km of a late vent (\d+)', s)}
    for n in tw:
        for k, v in zip(('towns', 'people', 'wet', 'on cones', 'by a vent'), tw[n]): add(f'{k} {n}', v)
    a, b = rv.get('off', (0,) * 6), rv.get('on', (0,) * 6); line = re.search(r'\|line\|(.*)', s)
    x = fill.get(seed, ''); c = lambda p: (re.search(p, x) or [0, '-'])[1]
    print(f"{seed} {w[1]} | late {w[3]} of {w[2]} | " + (f"summits {len(hi)}: {min(r):.2f}..{max(r):.2f}, drowned {drowned}" if r else 'summits 0') +
      f" | 1 m cells {pl['off'][0]} > {pl['on'][0]} (fill {c(r'1 m cells [0-9]+ > ([0-9]+)')}), largest {pl['off'][1]} > {pl['on'][1]} km2, level patch {pl['off'][2]} > {pl['on'][2]} km2 | k7 off {k7} m | laid off the thickness {ru[1]} m, step grew {cl[1]} m, fronts {fr[1]} (fill {c(r'fronts on land ([0-9]+)')}) | new steps over 500 m {nw[0]} of {nw[1]}: ground {nw[2]}, flank {nw[3]}, else {nw[4]} | steps over 1 km {st[0]} > {st[1]} | valleys over 500 m {no[2]} > {no[3]} | sea to land {co[4]}, land to sea {co[2]}, past the thickness {by[1]} (fill {c(r'filled bays ([0-9]+)')}) | dry {a[1]} > {b[1]}, climb {a[2]} > {b[2]} (fill {c(r'climb [0-9]+ > ([0-9]+)')}) | lakes {lk.get('off')} > {lk.get('on')} (fill {c(r'lakes [0-9]+ > ([0-9]+)')}) | towns {tw['off'][0]} > {tw['on'][0]}, wet {tw['off'][2]} > {tw['on'][2]}, on cones {tw['off'][3]} > {tw['on'][3]}, by a vent {tw['off'][4]} > {tw['on'][4]}" + (f" | line: {line[1]}" if line else ''))
R.sort(); print('median summit ratio', round(R[len(R) // 2], 3))
for k, v in T.items(): print(f'{k}: {v}')
