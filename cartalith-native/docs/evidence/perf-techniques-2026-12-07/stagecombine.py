# Pools the per-rep stage times of every round per (variant, frame): median (min..max) in s, n samples,
# the change of each median against base, and every distinct digest line seen. Usage: stagecombine.py <dir>
import re, sys, statistics, glob, os
d = sys.argv[1]
pat = re.compile(r'^STAGE rep=(\d+)\s+(?:\d+ )?(.+?)\s+([\d.]+) ms')
tot = re.compile(r'^TOTAL rep=(\d+) ([\d.]+) ms')
res = {}
for path in sorted(glob.glob(os.path.join(d, 'stage_*_r*.log'))):
    v, frame = os.path.basename(path).split('_')[1:3]
    st, dg = res.setdefault((v, frame), ({}, set()))
    for line in open(path, encoding='utf-8', errors='replace'):
        m = pat.match(line)
        if m: st.setdefault(m.group(2).strip(), []).append(float(m.group(3)) / 1000)
        m = tot.match(line)
        if m: st.setdefault('TOTAL', []).append(float(m.group(2)) / 1000)
        if line.startswith('DIGEST'): dg.add(line.split('gpu_stages')[0].strip())
names = ['Tectonics', 'Volcanism & impacts', 'Erosion', 'Hydrology', 'Climate', '-- terrain total', '-- civilisation', 'TOTAL']
for frame in ['region', 'world']:
    base = res[('base', frame)][0]
    for v in ['base', 'v1', 'v4', 'x86v3', 'mi']:
        st, dg = res[(v, frame)]
        print('== %s %s n=%d  %s' % (frame, v, len(st['TOTAL']), ' | '.join(sorted(dg))))
        for k in names:
            s = sorted(st[k]); b = sorted(base[k])
            med = statistics.median(s); bm = statistics.median(b)
            sep = 'apart' if (s[-1] < b[0] or s[0] > b[-1]) else 'overlap'
            print('  %-22s %7.3f (%.3f..%.3f)  %+6.1f %% vs base  %s' % (k, med, s[0], s[-1], 100 * (med / bm - 1), sep if v != 'base' else ''))
