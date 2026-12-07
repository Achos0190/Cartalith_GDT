import re, sys, statistics
# usage: stagestats.py log [log...]; prints per-stage median (min..max) in seconds per log
pat = re.compile(r'^STAGE rep=(\S+)\s+(?:\d+ )?(.+?)\s+([\d.]+) ms')
tot = re.compile(r'^TOTAL rep=(\S+) ([\d.]+) ms')
for path in sys.argv[1:]:
    st = {}
    order = []
    for line in open(path, encoding='utf-8', errors='replace'):
        m = pat.match(line)
        if m and not m.group(1).startswith('-'):
            name = m.group(2).strip()
            if name not in st:
                st[name] = []; order.append(name)
            st[name].append(float(m.group(3)) / 1000)
        m = tot.match(line)
        if m and not m.group(1).startswith('-'):
            st.setdefault('TOTAL', []).append(float(m.group(2)) / 1000)
            if 'TOTAL' not in order: order.append('TOTAL')
    dig = [l.strip() for l in open(path, encoding='utf-8', errors='replace') if 'DIGEST' in l]
    print('==', path, 'n=%d' % len(st.get('TOTAL', [])), dig[0].split('DIGEST')[1].strip() if dig else '')
    for k in order:
        v = sorted(st[k])
        print('  %-28s %7.3f (%.3f..%.3f)' % (k, statistics.median(v), v[0], v[-1]))
