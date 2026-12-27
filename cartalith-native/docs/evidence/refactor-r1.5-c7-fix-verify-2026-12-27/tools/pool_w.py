"""One line a world and the sums of c7w's output.   pool_w.py <dir of outputs>"""
import glob, re, sys, os
T = {}
def add(k, v): T[k] = T.get(k, 0) + v
R = []
for f in sorted(glob.glob(sys.argv[1] + '/*.txt')):
    s = open(f, encoding='utf-8', errors='replace').read(); seed = os.path.basename(f)[:-4]
    if '|world|' not in s: print(seed, 'NO OUTPUT'); continue
    g = lambda p, d='0': (re.search(p, s) or [None] * 9)
    w = re.search(r'\|world\|(.*?), sea.*?stamped (\d+), late (\d+) \(rule by the table (\w+)\).*equal (\w+), marks equal (\w+); all finite (\w+), in 0..top (\w+)', s)
    add('stamped', int(w[2])); add('late', int(w[3])); assert set(w.groups()[3:]) == {'true'}, seed
    if '|summit|' not in s: print(seed, w[1], 'no late cone'); continue
    sm = [(float(p), float(t), float(l), float(h)) for p, t, l, h in re.findall(r'planned (-?\d+) today (-?\d+) laid (-?\d+) finished (-?\d+)', s)]
    hi = [x for x in sm if x[0] > 100]; r = [x[3] / x[0] for x in hi]; R += r
    add('summits over 100 m', len(hi)); add('within 5 %', sum(abs(x - 1) <= .05 for x in r)); add('over a tenth lower', sum(x < .9 for x in r)); add('over a fifth higher', sum(x > 1.2 for x in r)); add('today over a tenth lower', sum(x[1] / x[0] < .9 for x in hi))
    drowned = sum(x[0] > 100 and x[3] < 5 for x in sm); add('drowned', drowned)
    pl = {n: (int(a), float(b), int(c), float(d), int(e), float(h)) for n, a, b, c, d, e, h in re.findall(r'\|plate\|(\w+): at 1 m on cones (\d+) cells \(([\d.]+) km2\), largest (\d+) cells \(([\d.]+) km2\); level patch elsewhere on cones: largest (\d+) cells \(([\d.]+) km2\)', s)}
    for n in pl: add('at 1 m ' + n, pl[n][0])
    gr = [(z, float(m)) for z, m in re.findall(r'\|ground\|k7 ground, ([\w ]+): .*?most ([\d.]+) m', s)]
    k7 = max(m for _, m in gr); T['k7 off by at most'] = max(T.get('k7 off by at most', 0), k7)
    low = int(re.search(r'cells lowered (\d+), touched off the discs (\d+)', s)[1]); out = int(re.search(r'touched off the discs (\d+)', s)[1]); add('lowered', low); add('touched off discs', out)
    fr = re.search(r'\|front\|on land: (\d+) cells, over 500 m (\d+), over 1000 m (\d+); longest (\d+) cells = (\d+) km', s); add('front cells on land', int(fr[1])); add('of them over 500 m', int(fr[2])); add('of them over 1000 m', int(fr[3]))
    nw = {n: (int(a), int(b)) for n, a, b in re.findall(r'\|newwalls\|(\w+): .*?: (\d+) of (\d+)', s)}
    for n in nw: add('new walls ' + n, nw[n][0]); add('land cells of cones ' + n, nw[n][1])
    st = re.search(r'steps over 1000 m on cones: today (\d+), bare (\d+), on (\d+)', s)
    for n, v in zip(('today', 'bare', 'on'), st.groups()): add('steps over 1000 m ' + n, int(v))
    by = re.search(r'only the filling makes land (\d+) cells \((\d+) km2\)', s); add('sea to land by filling', int(by[1]))
    rv = {n: tuple(map(int, v)) for n, *v in re.findall(r'\|rivers\|(\w+): cells (\d+), dry (\d+), climbing over 50 m (\d+): in a lake (\d+), on cones (\d+), on cones and no lake (\d+)', s)}
    for n in rv: add('rivers ' + n, rv[n][0]); add('dry ' + n, rv[n][1]); add('climb ' + n, rv[n][2]); add('climb on cones ' + n, rv[n][4])
    lk = {n: int(v) for n, v in re.findall(r'\|rivers\|(\w+): .*lake cells (\d+)', s)}; [add('lake cells ' + n, v) for n, v in lk.items()]
    tw = {n: tuple(map(int, v)) for n, *v in re.findall(r'\|towns\|(\w+): (\d+), people (\d+), in water (\d+), on late cones (\d+), within 9 km of a late vent (\d+)', s)}
    for n in tw:
        for k, v in zip(('towns', 'people', 'wet', 'on cones', 'by a vent'), tw[n]): add(f'{k} {n}', v)
    a, b = rv.get('off', (0,) * 6), rv.get('on', (0,) * 6)
    line = re.search(r'\|line\|(.*)', s)
    print(f"{seed} {w[1]} | late {w[3]} of {w[2]} | summits {len(hi)}: {min(r):.2f}..{max(r):.2f}, drowned {drowned} | " if r else f"{seed} {w[1]} | late {w[3]} of {w[2]} | summits 0 | ", end='')
    print(f"1 m cells {pl['off'][0]} > {pl['on'][0]} (largest {pl['off'][3]} > {pl['on'][3]} km2), level patch {pl['off'][5]} > {pl['on'][5]} km2 | k7 off {k7} m | lowered {low} | fronts on land {fr[1]}, over 1000 m {fr[3]}, longest {fr[4]} cells {fr[5]} km | new walls bare {nw['bare'][0]} on {nw['on'][0]} of {nw['on'][1]} | steps over 1 km {st[1]} > {st[3]} | filled bays {by[1]} | dry {a[1]} > {b[1]}, climb {a[2]} > {b[2]} | lakes {lk.get('off')} > {lk.get('on')} | towns {tw['off'][0]} > {tw['on'][0]}, wet {tw['off'][2]} > {tw['on'][2]}, on cones {tw['off'][3]} > {tw['on'][3]}, by a vent {tw['off'][4]} > {tw['on'][4]}" + (f" | line: {line[1]}" if line else ''))
R.sort(); print('median summit ratio', round(R[len(R) // 2], 3)); print(T)
