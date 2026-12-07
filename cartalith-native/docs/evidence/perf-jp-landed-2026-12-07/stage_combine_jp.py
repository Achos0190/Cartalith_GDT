# Ruling JP: pools device_stage_bench logs (base vs new), per frame and stage: median (min..max) s, % change of
# the median, and the same-round pairs (2 samples a build a round): how many rounds the new build's round-median
# is below base's, and how many are fully apart (new max < base min). Also digests and each run's LOAD lines.
import re, sys, statistics, glob, os
d = sys.argv[1]
pat = re.compile(r'^STAGE rep=(\d+)\s+(?:\d+ )?(.+?)\s+([\d.]+) ms')
tot = re.compile(r'^TOTAL rep=(\d+) ([\d.]+) ms')
res = {}; dig = {}; load = {}
for path in sorted(glob.glob(os.path.join(d, 'stage_*_r*.log'))):
    v, frame, r = os.path.basename(path)[:-4].split('_')[1:4]
    st = res.setdefault((v, frame, r), {})
    ls = []
    for line in open(path, encoding='utf-8', errors='replace'):
        m = pat.match(line)
        if m: st.setdefault(m.group(2).strip(), []).append(float(m.group(3)) / 1000)
        m = tot.match(line)
        if m: st.setdefault('TOTAL', []).append(float(m.group(2)) / 1000)
        if line.startswith('DIGEST'): dig.setdefault((v, frame), []).append(line.split('gpu_stages')[0].strip())
        if line.startswith('LOAD'): ls.append(line.strip())
    load[(v, frame, r)] = ls
names = ['Tectonics', 'Volcanism & impacts', 'Erosion', 'Hydrology', 'Climate', '-- terrain total', '-- civilisation', 'TOTAL']
rounds = sorted({k[2] for k in res}, key=lambda s: int(s[1:]))
for frame in ['region', 'world']:
    print('== %s' % frame)
    for v in ['base', 'new']:
        ds = dig.get((v, frame), [])
        print('  digests %s: %d runs-reps, distinct: %s' % (v, len(ds), sorted(set(ds))))
    print('  %-22s %-30s %-30s %9s  %s' % ('stage', 'base med (min..max)', 'new med (min..max)', 'change', 'same-round: below / apart / rounds'))
    for k in names:
        pool = {v: sorted(x for r in rounds for x in res[(v, frame, r)][k]) for v in ['base', 'new']}
        bm, nm = statistics.median(pool['base']), statistics.median(pool['new'])
        below = apart = 0
        for r in rounds:
            b, n = res[('base', frame, r)][k], res[('new', frame, r)][k]
            if statistics.median(n) < statistics.median(b): below += 1
            if max(n) < min(b): apart += 1
        print('  %-22s %7.3f (%.3f..%.3f)        %7.3f (%.3f..%.3f)       %+6.1f %%   %d / %d / %d' % (
            k, bm, pool['base'][0], pool['base'][-1], nm, pool['new'][0], pool['new'][-1], 100 * (nm / bm - 1), below, apart, len(rounds)))
    print('  load (procs, cpu %) per run, before/after:')
    for r in rounds:
        print('   ', r, ' | '.join('%s: %s' % (v, ' -> '.join(x.replace('LOAD ', '') for x in load[(v, frame, r)])) for v in ['base', 'new']))
