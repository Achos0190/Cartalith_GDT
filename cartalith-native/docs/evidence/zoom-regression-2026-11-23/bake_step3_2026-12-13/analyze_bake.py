# usage: python analyze_bake.py ; per form and arm (bkoff = base, bkon = bake): frames over 16.7 ms, notch-7 worst,
# idle median, pan-at-x16 median and worst frame, for every clean run (LOADED = cargo/rustc seen at a run's start or end).
import json, re, statistics as st
clean = {}
for line in open('bake_rounds.txt'):
    m = re.match(r'(\w+) (\w+_r\d+) .*cargo/rustc before (\d+) after (\d+)', line)
    if m: clean[(m.group(1), m.group(2))] = m.group(3) == '0' and m.group(4) == '0'
rows = {}
for (arm, rl), ok in sorted(clean.items()):
    try: d = json.load(open(f's_{arm}/out/zoomcost_{rl}_2048x1311_ov.json'))
    except Exception: continue
    rows.setdefault((rl.split('_')[0], arm), []).append(
        (rl, len(d['breaches']), d['notches'][6]['worst_frame_ms'], d['idle']['median'], d['pan']['median'], d['pan']['max'], ok))
def mm(v, f='%.2f'): return (f + ' (' + f + '-' + f + ')') % (st.median(v), min(v), max(v))
for (form, arm), rs in sorted(rows.items()):
    g = [r for r in rs if r[6]]
    print(f'{form:4} {arm:5} over ' + ' '.join(str(r[1]) + ('' if r[6] else '(LOADED)') for r in rs))
    if g:
        print('     clean n=%d: over %s | notch7 worst %s | idle %s | pan median %s | pan worst %s' % (len(g),
            mm([r[1] for r in g], '%g'), mm([r[2] for r in g], '%.1f'), mm([r[3] for r in g]), mm([r[4] for r in g]), mm([r[5] for r in g], '%.1f')))
