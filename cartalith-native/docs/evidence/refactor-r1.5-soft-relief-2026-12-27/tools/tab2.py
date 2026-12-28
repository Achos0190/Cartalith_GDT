"""tab2.py <json> <metrics> : per metric and look, a row an arm, a column a view, mean over the worlds; the sheets' own places pooled as 'sheet'."""
import json, sys
R = json.load(open(sys.argv[1])); views, arms = [], []
for k in R:
    v, a = k.split('|')[2:]; v = 'sheet' if v.startswith('sheet') else v
    if v not in views: views.append(v)
    if a not in arms: arms.append(a)
for m in sys.argv[2].split(','):
    for l in ('nat', 'sat'):
        print('==', m, l, ' ' * 5, ' '.join(f'{v:>8}' for v in views))
        for a in arms:
            r = []
            for v in views:
                x = [R[k][m] for k in R if k.split('|')[1] == l and k.split('|')[2].startswith(v) and k.split('|')[3] == a]; r.append(f'{sum(x)/len(x):8.2f}' if x else '       -')
            if any(c.strip() != '-' for c in r): print(f'{a:14}', ' '.join(r))
