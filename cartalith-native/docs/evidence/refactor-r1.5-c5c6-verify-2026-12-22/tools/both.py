import re,sys,math,collections
L=[l.rstrip('\r\n') for l in open(''+(__import__('sys').argv[1] if len(__import__('sys').argv)>1 else 'C:/cw/c5c6v/both.txt')+'',encoding='utf-8',errors='replace')]
def rows(k): return [l[l.find(k+'|'):].split('|') for l in L if (k+'|') in l and l.split('|')[0].endswith(k)]
arms=collections.defaultdict(dict)
for r in rows('ARM'):
    f={}
    for x in r[3:]:
        m=re.match(r'(ocean on river) (\d+) of (\d+)',x)
        if m: f['ocean']=int(m[2]); f['path']=int(m[3]); continue
        k,v=x.rsplit(' ',1); f[k]=float(v)
    arms[r[1]][r[2]]=f
print('world | land off,c5,c6,both | lakes | lake cells | small | nan/ocean/no basin sums | top')
S=collections.Counter()
for w,a in arms.items():
    g=lambda k:'/'.join(f"{a[x][k]:g}" for x in('off','c5','c6','both'))
    print(w,'|',g('land'),'|',g('lakes'),'|',g('lake cells'),'|',g('small lakes'),'|',sum(a[x]['nan']+a[x]['ocean']+a[x]['no basin'] for x in a),'|',g('top'),'| sea',g('sea'))
    for x in a:
        for k in('lakes','lake cells','small lakes'): S[x,k]+=a[x][k]
print({k:{x:S[x,k] for x in('off','c5','c6','both')} for k in('lakes','lake cells','small lakes')})
for r in rows('SAME')+rows('ROWS'): print('|'.join(r))
# volcano rows: height ratio on/off against the law
TAU={'Cinder':1.35e6,'Strato':8e6,'Shield':8e6}
n=0;worst=0;young=[]
for r in rows('ROW'):
    k,c,y,age,h0,h1=r[2],r[3]=='true',*map(float,r[4:8]); n+=1
    want=math.exp(-max(0,y-1e4)/TAU[k])/(1-age*.5); got=h1/h0; worst=max(worst,abs(got/want-1))
    if y<1e4: young.append(got)
print('rows',n,'worst relative miss of height on/off against exp(-(y-1e4)/tau)/(1-age/2):',worst,'| under 10 000 y:',len(young),'raised by',round(min(young),3),'to',round(max(young),3))
C=rows('CR'); t=[]
for r in C: t.append(dict(w=r[1],d=float(r[2]),age=float(r[3]),b=float(r[4]),alone=r[5]=='true',g=float(r[6]),deep=float(r[7]),want=float(r[8]),new=float(r[9]),v=r[10],k=float(r[11])))
land=[c for c in t if c['g']>0]
print('craters',len(t),'land',len(land),'on a volcano',sum(c['v']!='-' for c in t),'on land and a volcano',sum(c['v']!='-' for c in land))
for name,s in(('all alone',[c for c in t if c['alone']]),('land, alone',[c for c in land if c['alone']]),('on volcano',[c for c in t if c['v']!='-']),('on volcano, alone, land',[c for c in land if c['v']!='-' and c['alone']])):
    d=[c for c in s if c['deep']>c['new']+1]
    e=sorted(c['deep']-c['want'] for c in s)
    print(name,len(s),'deeper than new:',len(d),'| finished minus rule, m: median %.1f, 5%% %.1f, 95%% %.1f'%(e[len(e)//2],e[len(e)//20],e[-1-len(e)//20]) if e else '')
    for c in d: print('    DEEPER',c)
print('craters whose centre lies in a volcano:')
for c in t:
    if c['v']!='-': print('  ',c['w'],'%.1f km, %.1f Myr, belt %.2f, ground %.0f m, alone %s: %.0f m deep, rule %.0f, new %.0f; %s'%(c['d'],c['age'],c['b'],c['g'],c['alone'],c['deep'],c['want'],c['new'],c['v']))
print('quiet land craters with over a quarter / over a half; belt .9+ over a quarter')
for w in arms:
    q=[c['k'] for c in land if c['w']==w and c['b']<.1]; m=[c['k'] for c in land if c['w']==w and c['b']>=.9]
    print('  ',w,sum(k>.25 for k in q),sum(k>.5 for k in q),'of',len(q),'|',sum(k>.25 for k in m),'of',len(m))
for r in rows('VC'): print('|'.join(r))
