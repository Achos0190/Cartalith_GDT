import re,collections,statistics as st
d=collections.defaultdict(lambda:collections.defaultdict(dict))
for l in open('C:/cw/lcv/combos.log',encoding='utf8',errors='replace'):
    m=re.search(r'COMBO\|(\w+)\|(\d+)\|(\w+)\|step ([\d.]+) m, others ([\d.]+) m, share stepping more ([\d.]+)\|coast rows (\d+)\|not finite (\d+)\|river cells (\d+), in the sea (\d+), uphill (\d+), in the edge columns (\d+), over the line (\d+)\|lake cells (\d+)\|land (\d+)\|gpu (.*)',l)
    if m: d[m[1]][m[3]][int(m[2])]=[float(x) for x in m.groups()[3:15]]+[m[16].strip()]
for a,v in d.items():
    for f in ('off','on'):
        r=list(v[f].values()); g=lambda k:st.mean(x[k] for x in r)
        print(f'{a:7}{f:4} planets {len(r)}: line {g(0):.0f} m, others {g(1):.0f} m ({g(0)/g(1):.2f} x), mean share {g(2):.3f}, coast rows {g(3):.1f}; not finite {sum(x[4] for x in r):.0f}; river cells in the sea {sum(x[6] for x in r):.0f}, uphill {sum(x[7] for x in r):.0f} of {sum(x[5] for x in r):.0f}, in the edge columns {sum(x[8] for x in r):.0f}, over the line {sum(x[9] for x in r):.0f}; lake cells {sum(x[10] for x in r):.0f}; land {sum(x[11] for x in r):.0f}; gpu {r[0][12]}')
