"""The land and the towns the height limit moves, one line a world (arm h of worlds.txt).  moves.py <worlds.txt>"""
import re, sys
L = [l.rstrip('\n').split('|') for l in open(sys.argv[1], encoding='utf-8', errors='replace')]
sea = {(l[1], l[2]): float(l[6].split()[1]) for l in L if l[0] == 'W'}; cur = {(l[1], l[2]): re.findall(r'gamma: ([\d.]+), top: ([\d.]+)', l[14]) for l in L if l[0] == 'W'}
arm = sys.argv[2] if len(sys.argv) > 2 else 'h'; T = {}
for l in L:
    if l[0] != 'M' or l[1] != arm: continue
    s = l[2]; far = l[8]; t = re.findall(r'-?\d+', l[11]); c = 'curve' if cur['-', s] != cur[arm, s] else ('sea level' if abs(sea['-', s] - sea[arm, s]) > 1e-4 else 'neither')
    print(f"{s} {l[4]:15} sea {sea['-', s]:.4f} > {sea[arm, s]:.4f} moved by: {c:9} land over 50 km from a cone {far[9:]:42} {l[9]:62} {l[10]} towns {t[0]} moved {t[2]} (over 10 km {t[4]})")
    T.setdefault((c, l[4] == 'classic'), []).append((int(t[0]), int(t[2]), int(t[4])))
for k, v in sorted(T.items()): print(k, 'worlds', len(v), 'towns', sum(x[0] for x in v), 'moved', sum(x[1] for x in v), 'over 10 km', sum(x[2] for x in v))
