"""Summary table from `LV|` lines: one row per world and arm. Analysis only."""
import re, sys, collections
D = collections.OrderedDict()
for f in sys.argv[1:]:
    for l in open(f, encoding='utf8'):
        p = l.rstrip('\n').split('|')
        if p[0] != 'LV' or len(p) < 5 or p[2] not in ('today', 'c2', 'new'): continue
        d = D.setdefault((p[1], p[2]), {}); k = p[3]; body = '|'.join(p[4:])
        g = lambda pat, conv=str: (conv(re.search(pat, body)[1]) if re.search(pat, body) else None)
        if k == 'base': d.update(land=g(r'land=(\d+)', int), chan=g(r'chan=(\d+)', int), towns=g(r'towns=(\d+)', int), lakes=g(r'lakes=(\d+)', int), lakecells=g(r'lake_cells=(\d+)', int), cellkm=g(r'cell_km=([\d.]+)'))
        if k == 'rivers': d.update(dry=g(r'dry_ends=(\d+)', int), shut=g(r'shut_mouths=(\d+)', int), insea=g(r'cells_in_sea=(\d+)', int), notland=g(r'bed_not_land=(\d+)', int), up05=g(r'steps_up_0.5m=(\d+)', int), up5=g(r'steps_up_5m=(\d+)', int), lvl=g(r'level_steps=\d+\|fall_m_per_km_level p10/50/90=([-\d./]+)'))
        if k == 'carve':
            m = re.search(r'on_river=\[(\d+), (\d+), (\d+), (\d+), (\d+)\]\|beside=\[(\d+), (\d+), (\d+), (\d+), (\d+)\]', body); d.update(c500=int(m[4]), c1000=int(m[5]), b500=int(m[9]), b1000=int(m[10]))
        if k == 'breach':
            m = re.search(r'lowered=(\d+) over 50,100,300,1000 m: \[(\d+), (\d+), (\d+), (\d+)\]', body); d.update(lowered=int(m[1]), br100=int(m[3]), br300=int(m[4]), br1000=int(m[5]))
            m = re.search(r'between_two_sinks=(\d+) same_sink=(\d+) no_corner_pair=(\d+)', body); d.update(cross=int(m[1]))
        if k == 'hollows':
            m = re.search(r'dry=(\d+) lake=(\d+) dry_over_100=(\d+)', body); d.update(hdry=int(m[1]), hlake=int(m[2]), h100=int(m[3]))
            d.update(flat=g(r'flat_shelf=(\d+)', int), seam=g(r'cells_within_3_of_seam=(\d+)', int), hc=g(r'cells=(\d+) cells', int))
        if k == 'lacey': d.update(lacey=g(r'p10/50/90=([-\d./]+)\|Q'), q=g(r'Q m3/s p10/50/90/max=([\d./]+)'), fr=g(r'final flow / trace flow p10/50/90=([\d./]+)'))
cols = ['land', 'chan', 'towns', 'lakes', 'lakecells', 'dry', 'shut', 'insea', 'notland', 'up05', 'up5', 'c500', 'c1000', 'b500', 'b1000', 'lowered', 'br100', 'br300', 'br1000', 'cross', 'hdry', 'hlake', 'h100', 'flat']
want = [c for c in cols if c in sys.argv[0] or True]
print('world arm ' + ' '.join(cols))
for (w, a), d in D.items():
    print(f'{w:9} {a:6}', ' '.join(str(d.get(c, '-')) for c in cols), '| lvl', d.get('lvl', '-'), '| lacey', d.get('lacey', '-'), d.get('q', ''), d.get('fr', ''))
