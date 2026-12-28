"""Reads dry.rs's log: per switch arm, the sums over the worlds, and every world that is not plain. dry_read.py <log>"""
import re, sys
t = open(sys.argv[1], encoding='utf-8', errors='replace').read()
W = [l.split('|')[1:] for l in t.splitlines() if l.startswith('W|')]; P = [l.split('|')[1:] for l in t.splitlines() if l.startswith('P|')]
for arm in ('off', 'on'):
    ws = [w for w in W if w[0].endswith(' ' + arm)]; print(f'== {arm}: {len(ws)} worlds, living volcanoes {sum(int(w[1].split()[1]) for w in ws if w[1].startswith("living"))}, none on {sum(w[1] == "no living volcano" for w in ws)}')
    for k in range(2, 6):
        rows = [(w[0], [int(x) for x in re.findall(r'(?<![\w.])\d+(?![\w.]*\d)', re.sub(r'x 1\.25|1 cell:|\+ 1 cell', '', w[k]))]) for w in ws if len(w) > 2]
        if not rows: continue
        name = [w[k] for w in ws if len(w) > 2][0].split(':')[0]; s = [sum(r[1][j] for r in rows) for j in range(len(rows[0][1]))]
        print(f'  {name}: raised {s[0]} (beyond rim x 1.25 {s[1]}), terraces {s[3]}, lake cells in the rim {s[4]}, rim x 1.25 {s[5]}, summit zone {s[6]}; cells other than as built {s[7]} on {[r[0] for r in rows if r[1][7]]}; lakes in rim x 1.25 on {[r[0] for r in rows if r[1][5]]}; terraces on {[r[0] for r in rows if r[1][3]]}')
print('== pools that reach past the crater, or hold ground under the sea')
for p in P:
    a, b, c, d = (int(x) for x in re.search(r'in the rim (\d+), to rim x 1.25 (\d+), to the summit zone (\d+), outside (\d+)', p[3]).groups()); u = int(re.search(r'(\d+) under the sea', p[2])[1])
    if c or d or u or b: print('  ' + ' | '.join(p))
