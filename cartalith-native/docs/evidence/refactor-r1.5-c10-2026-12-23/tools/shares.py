"""The rock shares out of `c10.rs`'s lines, by area: sediments, crystalline, the eight rocks, then each part of the land.  shares.py <file> [arm]"""
import sys
d = {}; arm = sys.argv[2] if len(sys.argv) > 2 else 'cover'
for l in open(sys.argv[1], encoding='utf-8', errors='replace'):
    i = l.find('T|')
    if i >= 0:
        _, w, a, k, v = l[i:].rstrip('\n').split('|', 4)
        d.setdefault((w, a), {})[k] = v
ws = [w for w, a in d if a == arm]
def s(w, k):
    v = d[w, arm].get(k)
    if not v: return None
    x = [float(t) for t in v.split()]; return (x[0], sum(x[6:9]), sum(x[1:4])) + tuple(x[1:])
print(f"{'':6}{'sedim':>7}{'cryst':>6} |{'granit':>7}{'gneiss':>7}{'schist':>7}{'basalt':>7}{'andes':>6}{'lime':>6}{'sand':>6}{'shale':>6} | under 200 m sed | speckle | third bed | thickness | same ground | date line")
for g in ('P', 'R', 'S'):
    m = [w for w in ws if w[0] == g]
    if not m: continue
    for w in m:
        a = s(w, 'all'); q = d[w, arm]
        print(f"{w:6}{a[1]:7.1f}{a[2]:6.1f} |" + ''.join(f'{v:{n}.1f}' for v, n in zip(a[3:], (7, 7, 7, 7, 6, 6, 6, 6))) + f" | {s(w, 'under200')[1]:5.1f} | {q.get('speckle')} | {q.get('third_bed', '')[:6]} | {q.get('thick_m', '')} | {q.get('same_ground', '')[:6]} | {q.get('seam', '')}")
    t = [sum(s(w, 'all')[i] for w in m) / len(m) for i in range(1, 11)]
    print(f"{'mean':6}{t[0]:7.1f}{t[1]:6.1f} |" + ''.join(f'{v:{n}.1f}' for v, n in zip(t[2:], (7, 7, 7, 7, 6, 6, 6, 6))) + f" | {sum(s(w, 'under200')[1] for w in m) / len(m):5.1f}")
    # Parts of the land, weighted by their area over the group.
    for k in ('core', 'fold', 'plateau', 'old_all', 'old_under500', 'old_over1500', 'young_all', 'young_under500', 'young_over1500', 'under500', 'over1500'):
        v = [s(w, k) for w in m if s(w, k)]; A = sum(x[0] for x in v)
        if A: print(f"   {k:15} {100 * A / sum(s(w, 'all')[0] for w in m):5.1f} % of the land: sediments {sum(x[0] * x[1] for x in v) / A:5.1f}, crystalline {sum(x[0] * x[2] for x in v) / A:5.1f}, volcanic {sum(x[0] * (x[6] + x[7]) for x in v) / A:4.1f}")
