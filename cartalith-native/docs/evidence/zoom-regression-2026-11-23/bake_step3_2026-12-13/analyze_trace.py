# usage: python analyze_trace.py ; classifies every notch frame over 16.7 ms in the trace arm's clean runs:
# "swap" = a cached overlay layer swapped in on that frame or the one before (the layer names follow),
# "first" = the notch's first frame (holds the zoom_step call), else "other". Pan legs are listed apart.
import json, glob, re, collections
clean = {}
for line in open('trace_rounds.txt'):
    m = re.match(r'trace (\w+_t\d+) .*cargo/rustc before (\d+) after (\d+)', line)
    if m: clean[m.group(1)] = m.group(2) == '0' and m.group(3) == '0'
for rl, ok in sorted(clean.items()):
    d = json.load(open(f's_trace/out/zoomcost_{rl}_2048x1311_ov.json'))
    c = collections.Counter(); det = []
    for b in d['breaches']:
        if b['leg'] != 'notch': c[b['leg']] += 1; continue
        sw = b['swaps'] + b['swaps_prev']
        k = 'swap' if sw else ('first' if b['frame'] == 0 else 'other')
        c[k] += 1; det.append('n%d f%d %.1f %s%s' % (b['notch'], b['frame'], b['ms'], k, ('[' + ','.join(sorted(set(sw))) + ']') if sw else ''))
    print(rl, '' if ok else 'LOADED', len(d['breaches']), dict(c), '; '.join(det))
