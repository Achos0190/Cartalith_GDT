import re
T={}
for arm in ('today','c2','new'):
    tag=None
    for l in open(f'C:/cw/lc31/tiles_{arm}.txt',encoding='utf-8',errors='replace'):
        m=re.match(r'V\|(\w+)\|',l)
        if m: tag=m[1]
        m=re.match(r'order (\d) sections (\d+) \| line to the lowest ground, cells: median ([\d.]+) p95 ([\d.]+), within one cell ([\d.]+) % \| drawn width ([\d.]+) cells, level bed ([\d.]+) \| ground under the water above the lowest, m: median (\d+) p95 (\d+)',l)
        if m: T.setdefault((tag,int(m[1])),{})[arm]=[float(x) for x in m.groups()[1:]]
print('map | order | sections | within one cell of the lowest ground % (today/C-2/new) | drawn width, cells | level bed, cells (t/c/n) | ground under the water over the lowest m median (t/c/n) | p95')
for (t,o),d in T.items():
    if len(d)<3: continue
    g=lambda i,f='%.0f':' / '.join(f%d[a][i] for a in ('today','c2','new'))
    print(f"| {t} | {o} | {d['new'][0]:.0f} | {g(3)} | {d['new'][4]:.2f} | {g(5,'%.2f')} | {g(6)} | {g(7)} |")
