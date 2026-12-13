# usage: python analyze.py ; summarises every s_<arm>/out/zoomcost_r*_*.json
import json, glob, statistics as st, re
rows = {}
for p in sorted(glob.glob('s_*/out/zoomcost_r*_2048x1311_ov.json')):
    arm = p.replace('\\', '/').split('/')[0][2:]; run = re.search(r'zoomcost_(r\d+)_', p).group(1)
    d = json.load(open(p))
    n = d['notches']
    over = len(d['breaches'])
    by = lambda a, b: sum(1 for x in d['breaches'] if x['leg'] == 'notch' and a <= x['notch'] <= b)
    n7 = n[6]['worst_frame_ms']
    tiles = sum(r['lod_ms'] for r in n)
    sharp = sum(r['ms_to_sharp'] for r in n)
    t4_11 = [r['lod_ms'] for r in n[3:11]]
    rows.setdefault(arm, []).append((run, over, by(1,3), by(4,11), by(12,24), n7, max(r['worst_frame_ms'] for r in n[3:11]), tiles, sharp, max(t4_11), d['idle']['median']))
for arm, rs in rows.items():
    print(f'== {arm}')
    for r in rs:
        print('  %s over %3d [%d/%d/%d] notch7 worst %5.1f  worst4-11 %5.1f  tiles-fill sum %6.0f ms  sharp sum %6.0f ms  max notch fill %5.0f  idle %.1f' % r)
    med = lambda i: st.median(x[i] for x in rs)
    print('  median over %s (range %d-%d)  notch7 %.1f  tiles-fill sum %.0f  sharp sum %.0f  max notch fill %.0f' % (med(1), min(x[1] for x in rs), max(x[1] for x in rs), med(5), med(7), med(8), med(9)))
