# usage: python analyze.py ; per form and arm: frames over 16.7 ms, notch-7 worst, idle median, for every clean run
# (a run is LOADED, and left out, when rounds.txt shows cargo/rustc processes at its start or end).
import json, glob, re, statistics as st
clean = {}
for line in open('rounds.txt'):
    m = re.match(r'(\w+) (\w+_r\d+) .*cargo/rustc before (\d+) after (\d+)', line)
    if m: clean[(m.group(1), m.group(2))] = m.group(3) == '0' and m.group(4) == '0'
rows = {}
for (arm, rl), ok in sorted(clean.items()):
    p = f's_{arm}/out/zoomcost_{rl}_2048x1311_ov.json'
    try: d = json.load(open(p))
    except Exception: continue
    form = rl.split('_')[0]
    rec = (rl, len(d['breaches']), d['notches'][6]['worst_frame_ms'], d['idle']['median'], ok)
    rows.setdefault((form, arm), []).append(rec)
for (form, arm), rs in sorted(rows.items()):
    good = [r for r in rs if r[4]]
    print(f'{form:4} {arm:5}  over ' + ' '.join(f'{r[1]}' + ('' if r[4] else '(LOADED)') for r in rs), end='')
    if good:
        print('  | clean: over median %s (%d-%d), notch7 worst median %.1f (%.1f-%.1f), idle median %.2f' % (
            st.median(r[1] for r in good), min(r[1] for r in good), max(r[1] for r in good),
            st.median(r[2] for r in good), min(r[2] for r in good), max(r[2] for r in good), st.median(r[3] for r in good)))
    else: print()
