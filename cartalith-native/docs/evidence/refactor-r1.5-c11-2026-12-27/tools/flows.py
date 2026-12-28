import sys,glob,re,collections
d=sys.argv[1]
def q(v,f): v=sorted(v); return v[min(len(v)-1,int(f*len(v)))] if v else float('nan')
F=[];W={};G=[0]*4;B=[0,0,0]
for f in sorted(glob.glob(d+'/*.txt')):
    for l in open(f,encoding='utf-8',errors='replace'):
        l=l.strip(); i=l.find('W|')
        if i>=0 and l[i:].count('|')>6: p=l[i:].split('|'); W[p[1]]=p
        if l.startswith('G|'):
            n=[int(x) for x in re.findall(r'(?:drawn|land|cones|climbing) (\d+)',l)]
            m=re.search(r'drawn (\d+), climbing over 50 m on the finished land (\d+); traced on the ground before the cones (\d+), climbing (\d+)',l)
            G=[a+int(b) for a,b in zip(G,m.groups())]
        if l.startswith('B|'):
            m=re.search(r'cells (\d+) .*young flow (\d+)\|still land (\d+)',l); B=[a+int(b) for a,b in zip(B,m.groups())]
        if l.startswith('F|'):
            p=l.split('|'); g=lambda k:float(re.search(r'\|'+k+r' ?(-?[\d.]+|NaN)',l).group(1))
            F.append(dict(s=p[1],e=p[2],kind=p[3],set=p[4],ey=g('edifice'),fy=g('flow'),act='active true' in l,bas='basalt true' in l,src=p[9],r=g('r'),len=g('len'),w=g('width'),area=g('area'),t=g('vent t'),vent=g('vent'),top=g('top'),foot=g('foot'),end=g('end'),rise=g('rise'),up=g('up'),down=g('down'),before=g('rise on the ground before'),out=g('leaves the cone at'),endk=re.search(r'\|(Sea|Budget|Pond|Edge|\w+) (line|edge|-)\|alpha',l).groups(),alpha=g('alpha'),glow=g('glow'),lum=g('lum'),vb=g('vent before'),km=float(W[p[1]][3].split()[0]),line=l))
print(len(W),'worlds',len(F),'flows; G',G,'benches',B)
Y=[f for f in F if f['ey']<10000 and f['src']!='Fissure']
print('flows of cones under 10,000 y:',len(Y))
print(' vent height over the ground before the cones: median',q([f['vent']-f['vb'] for f in Y if f['vb']==f['vb']],.5))
print(' vent below its cone foot:',sum(f['vent']<f['foot'] for f in Y),' vent t range',min(f['t'] for f in Y),max(f['t'] for f in Y))
for thr in (0,10,25,50,100,500): print(f"  rise>{thr}: finished {sum(f['rise']>thr for f in Y)}, ground before {sum(f['before']>thr for f in Y)}; all flows {sum(f['rise']>thr for f in F)}/{len(F)}",end='')
print()
C=collections.defaultdict(list)
for f in F: C[(f['kind'],'basalt' if f['bas'] else 'andesite',f['src'])].append(f)
for k,v in sorted(C.items()):
    print(f"{str(k):44} n {len(v):4} len p10 {q([f['len'] for f in v],.1):6.2f} p50 {q([f['len'] for f in v],.5):6.2f} p90 {q([f['len'] for f in v],.9):6.2f} max {max(f['len'] for f in v):6.2f} | width p50 {q([f['w'] for f in v],.5):.2f} p90 {q([f['w'] for f in v],.9):.2f} max {max(f['w'] for f in v):.2f} | area p50 {q([f['area'] for f in v],.5):6.2f} max {max(f['area'] for f in v):7.1f}| end",dict(collections.Counter(f['endk'] for f in v)))
print('unstopped (Budget) lengths by map width class')
for lo,hi in ((0,700),(700,1500),(1500,5000),(5000,1e9)):
    for kind in ('Shield','Strato','Cinder'):
        v=[f for f in F if lo<=f['km']<hi and f['kind']==kind and f['endk'][0]=='Budget']
        if v: print(f"  {lo}-{hi} km {kind}: n {len(v)} len p50 {q([f['len'] for f in v],.5):.2f} max {max(f['len'] for f in v):.2f} width p50 {q([f['w'] for f in v],.5):.2f}")
print('colour by flow age')
for lo,hi in ((0,50),(50,1000),(1000,10000),(10000,100000),(100000,500000),(500000,1e12)):
    v=[f for f in F if lo<=f['fy']<hi]
    if v: print(f"  {lo}-{hi} y: n {len(v)} bare share p10 {q([f['alpha'] for f in v],.1):.2f} p50 {q([f['alpha'] for f in v],.5):.2f} p90 {q([f['alpha'] for f in v],.9):.2f} | glowing {sum(f['glow']>0 for f in v)} active {sum(f['act'] for f in v)} | light p50 {q([f['lum'] for f in v],.5):.0f}")
print('flows on extinct cones',sum(f['ey']>=500000 for f in F))
print('worst climbs'); 
for f in sorted(Y,key=lambda f:-f['rise'])[:8]: print('  ',f['line'][:420])
