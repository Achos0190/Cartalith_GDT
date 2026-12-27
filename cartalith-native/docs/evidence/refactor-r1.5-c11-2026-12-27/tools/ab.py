# off against on: per world, what the volcanoes and the land did. python ab.py <off dir> <on dir>
import sys,glob,re,os
def rd(d):
    R={}
    for f in glob.glob(d+'/*.txt'):
        w={'E':[],'T':[],'C':None}
        for l in open(f,encoding='utf-8',errors='replace'):
            l=l.strip(); i=l.find('W|')
            if i>=0 and l[i:].count('|')>6: w['W']=l[i:].split('|')
            elif l[:2]=='E|':
                g=lambda k:float(re.search(r'\|'+k+r' (-?[\d.]+|NaN)',l).group(1))
                p=l.split('|'); w['E'].append(dict(k=int(p[2]),kind=p[3],set=p[4],yr=g('') if 0 else float(p[5].split()[0]),act=p[6],r=float(re.search(r'r ([\d.]+) km',l).group(1)),h=g('h'),top=g('top'),foot=g('foot'),stands=g('stands'),st='stamped true' in l,vb=g('ground before')))
            elif l[:2]=='T|': w['T'].append(l)
            elif l[:2]=='C|': w['C']=l
        if 'W' in w: R[w['W'][1]]=w
    return R
def num(s): return float(re.search(r'-?[\d.]+',s).group())
A,B=rd(sys.argv[1]),rd(sys.argv[2])
LIM={'Cinder':424/((1-.38)**1.15),'Strato':4900,'Shield':10200}
tot={k:[[],[]] for k in LIM}; isl=[0,0]; 
print('world | sea off>on | top | islands | volcanoes whose top is above the sea off>on | highest by kind off>on (km)')
for s in sorted(B,key=int):
    if s not in A: continue
    a,b=A[s],B[s]; wa,wb=a['W'],b['W']
    up=lambda w:sum(e['top']>0 for e in w['E'] if e['kind'] in LIM and e['st'])
    hi=lambda w,k:max([e['h'] for e in w['E'] if e['kind']==k and e['st']] or [0])/1000
    for k in LIM:
        for j,w in enumerate((a,b)): tot[k][j]+=[e['h'] for e in w['E'] if e['kind']==k and e['st']]
    isl[0]+=up(a); isl[1]+=up(b)
    ia,ib=[int(re.search(r'\|islands (\d+)','|'.join(x)).group(1)) for x in (wa,wb)]
    print(f"{s:7}{wa[2]:14}{wa[3]:>9} | {num(wa[6]):.4f}>{num(wb[6]):.4f} | {num(wa[10]):6.0f}>{num(wb[10]):6.0f} | {ia:3}>{ib:3} | {up(a):3}>{up(b):3} of {sum(e['kind'] in LIM and e['st'] for e in a['E']):3} | "+' '.join(f"{k[:2]} {hi(a,k):.1f}>{hi(b,k):.1f}" for k in LIM)+f" | land {num(wa[9]):.3f}>{num(wb[9]):.3f}")
print('volcanoes above the sea',isl)
def q(v,f): v=sorted(v); return v[min(len(v)-1,int(f*len(v)))]
for k,(x,y) in tot.items():
    if x: print(f"{k}: n {len(x)}>{len(y)} p10 {q(x,.1):.0f}>{q(y,.1):.0f} p50 {q(x,.5):.0f}>{q(y,.5):.0f} p90 {q(x,.9):.0f}>{q(y,.9):.0f} max {max(x):.0f}>{max(y):.0f}; over the limit {sum(v>LIM[k]*1.005 for v in x)}>{sum(v>LIM[k]*1.005 for v in y)}; lowered {sum(1 for p in B if p in A for e,f in zip(A[p]['E'],B[p]['E']) if e['kind']==k and e['st'] and f['h']<e['h']*0.995)}")
