# Verifier: compares base and branch dumps and checks date-line rules independently of the code under test.
import json, sys, array, math, collections
B, N = 'C:/cw/dlv/out/base/', 'C:/cw/dlv/out/new/'

def comps(mask, gw, gh, wrap):
    lab = [-1] * (gw * gh); n = 0
    for s in range(gw * gh):
        if not mask[s] or lab[s] >= 0: continue
        lab[s] = n; st = [s]
        while st:
            c = st.pop(); x, y = c % gw, c // gw
            for dy in (-1, 0, 1):
                ny = y + dy
                if not 0 <= ny < gh: continue
                for dx in (-1, 0, 1):
                    nx = x + dx
                    if wrap: nx %= gw
                    elif not 0 <= nx < gw: continue
                    j = ny * gw + nx
                    if mask[j] and lab[j] < 0: lab[j] = n; st.append(j)
        n += 1
    return lab

def cls(k): return k.split('|')[0]

def one(spec):
    b = json.load(open(B + spec + '.json', encoding='utf-8')); n = json.load(open(N + spec + '.json', encoding='utf-8'))
    kind, seed, gw, gh, km = spec.split('_'); gw, gh = int(gw), int(gh)
    bad = []; note = {}
    if kind == 'r':
        for k in b:
            if k != 'spec' and b[k] != n[k]:
                sub = [s for s in b[k] if b[k][s] != n[k][s]] if isinstance(b[k], dict) else ''
                bad.append('region differs: %s %s' % (k, sub))
        note = {'rivers': len(n['rivers']), 'labels': len(n['labels']['rows']), 'lines': len(n['labels']['lines']),
                'ranges': sum(f['kind'] == 'range' for f in n['labels']['follow']), 'towns': len(n['towns'])}
        return bad, note
    for k in ('field', 'towns'):
        if b[k] != n[k]: bad.append('planet differs: ' + k)
    h = array.array('f'); h.frombytes(open(N + spec + '.f32', 'rb').read())
    # rivers
    br, nr = b['rivers'], n['rivers']
    if [r[1:] for r in br] != [r[1:] for r in nr]: bad.append('river geometry differs')
    # Pieces of one river stand one after another in the list. A step over the line shows as the next head across it, or
    # (one point on the far side is dropped as undrawable) on the same side within two rows.
    def adjacent(p, q):
        mx, my, hx, hy = p[3], p[4], q[1], q[2]
        if {mx, hx} == {0, gw - 1}: return abs(my - hy) <= 1
        return mx == hx and mx in (0, gw - 1) and abs(my - hy) <= 2
    renamed = [i for i in range(len(nr)) if nr[i][0] != br[i][0]]
    for i in renamed:
        j = i
        while j + 1 < len(nr) and adjacent(nr[j], nr[j + 1]) and nr[j + 1][0] == nr[i][0]: j += 1
        if j == i or br[j][0] != nr[i][0]:
            bad.append('river %d renamed %r -> %r, not the name of a piece downstream over the line' % (i, br[i][0], nr[i][0]))
    ambiguous = sum(1 for i in range(len(nr) - 1) if adjacent(nr[i], nr[i + 1]) and nr[i][0] != nr[i + 1][0])
    runs = [[0]] if nr else []
    for i in range(1, len(nr)):
        if nr[i][0] == nr[i - 1][0] and adjacent(nr[i - 1], nr[i]): runs[-1].append(i)
        else: runs.append([i])
    cut = [g for g in runs if len(g) > 1]
    d = [k for k, v in collections.Counter(nr[g[0]][0] for g in runs).items() if v > 1]
    if d: bad.append('two rivers share a name: %s' % d[:5])
    note['rivers'] = len(nr); note['cut'] = len(cut); note['renamed'] = len(renamed); note['seam_neighbours_named_apart'] = ambiguous
    # land / continents
    land = [v >= 0 for v in h]
    lw = comps(land, gw, gh, True)
    info = collections.defaultdict(list)
    for i, c in enumerate(lw):
        if c >= 0: info[c].append(i)
    moved = {}
    bc = {c['name'] + str(c['id']): c for c in b['continents']}
    for c in n['continents']:
        was = bc[c['name'] + str(c['id'])]
        same = {k for k in c if c[k] != was[k]}
        if same - {'cx', 'cy', 'x', 'y'}: bad.append('continent %s changed %s' % (c['name'], same))
        cx, cy = c.get('cx', c.get('x')), c.get('cy', c.get('y'))
        wx, wy = was.get('cx', was.get('x')), was.get('cy', was.get('y'))
        both = c['min_x'] == 0 and c['max_x'] == gw - 1
        match = [m for m, cells in info.items() if len(cells) == c['cells'] and min(i // gw for i in cells) == c['min_y'] and max(i // gw for i in cells) == c['max_y']]
        cell = int(round(cy)) * gw + int(round(cx))
        on_own = any(lw[cell] == m for m in match)
        if both:
            if not on_own: bad.append('landmass %s label off its own land (%.2f,%.2f) match %d' % (c['name'], cx, cy, len(match)))
            if not 0 <= cx <= gw - 1: bad.append('landmass %s x out of map %s' % (c['name'], cx))
        elif (cx, cy) != (wx, wy): bad.append('landmass %s moved without reaching both edges' % c['name'])
        if (cx, cy) != (wx, wy): moved[c['name']] = (wx, wy, cx, cy)
    note['moved'] = len(moved)
    # ranges
    high = [v >= 1500.0 and v > 0 for v in h]
    hp, hw = comps(high, gw, gh, False), comps(high, gw, gh, True)
    def piece_of(f):
        votes = collections.Counter()
        for x, y in f['points']:
            x, y = min(max(int(x), 0), gw - 1), min(max(int(y), 0), gh - 1)
            for r in range(0, 6):
                hit = [(y + dy) * gw + (x + dx) for dy in range(-r, r + 1) for dx in range(-r, r + 1)
                       if 0 <= x + dx < gw and 0 <= y + dy < gh and high[(y + dy) * gw + x + dx]]
                if hit: votes[hp[hit[0]]] += 1; break
        return votes.most_common(1)[0][0]
    wrapped_of_piece = {hp[i]: hw[i] for i in range(gw * gh) if high[i]}
    def ranges(d):
        name = {r[0]: r[1] for r in d['labels']['rows']}
        return [(f, name[f['key']], piece_of(f)) for f in d['labels']['follow'] if f['kind'] == 'range']
    rb, rn = ranges(b), ranges(n)
    by_whole = collections.defaultdict(set); by_name = collections.defaultdict(set)
    for f, nm, p in rn:
        by_whole[wrapped_of_piece[p]].add(nm); by_name[nm].add(wrapped_of_piece[p])
    for w, s in by_whole.items():
        if len(s) > 1: bad.append('one massif, several range names %s' % s)
    for nm, s in by_name.items():
        if len(s) > 1: bad.append('range name %r on %d separate massifs' % (nm, len(s)))
    edgeW = {wrapped_of_piece[p] for p in wrapped_of_piece if len([q for q, w in wrapped_of_piece.items() if w == wrapped_of_piece[p]]) > 1}
    bb = {(f['ax'], f['ay']): (nm, p, f) for f, nm, p in rb}
    nn = {(f['ax'], f['ay']): (nm, p, f) for f, nm, p in rn}
    if set(bb) - set(nn): bad.append('range labels lost %s' % (set(bb) - set(nn)))
    for at, (nm, p, f) in nn.items():
        over = wrapped_of_piece[p] in edgeW
        if at not in bb:
            if not over: bad.append('new range not over the line at %s' % (at,))
        elif bb[at][0] != nm and not over: bad.append('range away from line renamed at %s' % (at,))
        elif bb[at][2]['points'] != f['points']: bad.append('range line changed at %s' % (at,))
    note['ranges'] = len(rn); note['range_over_line_wholes'] = sum(1 for w in by_whole if w in edgeW)
    note['range_shared'] = sum(1 for w in by_whole if sum(1 for f, nm, p in rn if wrapped_of_piece[p] == w) > 1)
    note['range_new'] = len(set(nn) - set(bb))
    # label rows: every difference must be a crossing river, a range over the line or a landmass
    rangekeys_n = {f['key'] for f, nm, p in rn if wrapped_of_piece[p] in edgeW}
    riverpos = set()
    for g in cut:
        for i in g: riverpos.add((nr[i][3] + 0.5, nr[i][4] + 0.5))
    bpos = {(r[2], r[3], r[4]): r for r in b['labels']['rows']}
    npos = {(r[2], r[3], r[4]): r for r in n['labels']['rows']}
    other = []
    for k, r in npos.items():
        o = bpos.get(k)
        if o == r: continue
        if r[2] == 'continental' and r[1] in moved: continue
        if o is not None and r[2] == 'water' and (r[3], r[4]) in riverpos and o[5:] == r[5:]: continue
        if r[0] in rangekeys_n and (o is None or o[5:] == r[5:]): continue
        other.append((o, r))
    for k, r in bpos.items():
        if k not in npos and not (r[2] == 'continental' and r[1] in moved): other.append((r, None))
    if other: bad.append('other label differences: %s' % other[:6])
    # order of the rows that stood
    common = [k for k in bpos if k in npos]
    if common != [k for k in npos if k in bpos]: bad.append('label order changed')
    note['rows'] = len(npos); note['rows_changed'] = sum(1 for k, r in npos.items() if bpos.get(k) != r)
    lb = {x['key'].split('|', 1)[0] + str(x['points'][:2]): x for x in b['labels']['lines']}
    if [(l['points'], l['pieces'], l['discharge']) for l in b['labels']['lines']] != [(l['points'], l['pieces'], l['discharge']) for l in n['labels']['lines']]:
        bad.append('river line geometry or order changed')
    for x, y in zip(b['labels']['follow'], n['labels']['follow']):
        pass
    nonrange = lambda d: [(f['kind'], f['points']) for f in d['labels']['follow'] if f['kind'] != 'range']
    if nonrange(b) != nonrange(n): bad.append('lake/ridge lines differ')
    note['culled_only_base'] = len(set(b['culled']) - set(n['culled'])); note['culled_only_new'] = len(set(n['culled']) - set(b['culled']))
    cn = lambda s: {k for k in s if cls(k) not in ('continental',)}
    note['culled_diff_positions'] = len({(cls(k), k.split('|')[2:4] and tuple(k.split('|')[2:4])) for k in b['culled']} ^ {(cls(k), tuple(k.split('|')[2:4])) for k in n['culled']})
    note['locks_dropped'] = (b['labels']['locks_dropped'], n['labels']['locks_dropped'])
    note['settle_same'] = b['labels']['settle_rows'] == n['labels']['settle_rows']
    return bad, note

for spec in sys.argv[1:]:
    bad, note = one(spec.replace(':', '_'))
    d = json.load(open(N + spec.replace(':', '_') + '.json', encoding='utf-8'))['draw']
    print(spec, 'OK' if not bad else 'FAIL', note, 'draw', {k: (round(v, 4) if isinstance(v, float) else v) for k, v in d.items()})
    for m in bad[:8]: print('   ', m[:400])
