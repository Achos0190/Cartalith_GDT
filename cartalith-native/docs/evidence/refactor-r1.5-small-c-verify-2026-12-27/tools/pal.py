import re,sys
src=open(sys.argv[1],encoding='utf-8').read()
def pal(name):
    i=src.index('const %s := {'%name); j=src.index('\n}',i); body=src[i:j]; out={}
    for line in body.splitlines():
        line=line.split('##')[0]
        m=re.match(r'\s*"(\w+)":\s*Color\((.*)\)',line)
        if not m: continue
        a=m.group(2)
        h=re.match(r'\s*"#([0-9a-fA-F]{6,8})"(?:\s*,\s*([0-9.]+))?',a)
        if h:
            x=h.group(1); v=[int(x[k:k+2],16)/255 for k in (0,2,4)]
            al=int(x[6:8],16)/255 if len(x)==8 else 1.0
            if h.group(2): al=float(h.group(2))
        else:
            p=[float(q) for q in a.split(',')]; v=p[:3]; al=p[3] if len(p)>3 else 1.0
        out[m.group(1)]=(tuple(v),al)
    return out
P={n:pal(n) for n in ('DARK','LIGHT')}
for n in P: print(n,len(P[n]),'tokens')
eq=lambda a,b: all(abs(x-y)<=max(1e-5*abs(x),1e-5) for x,y in zip(a,b))
for n,o in (('DARK','LIGHT'),('LIGHT','DARK')):
    T=list(P[n])
    for i,a in enumerate(T):
        for b in T[i+1:]:
            (ra,aa),(rb,ab)=P[n][a],P[n][b]
            if eq(ra,rb):
                same_a=abs(aa-ab)<1e-5
                oa,ob=P[o][a],P[o][b]
                print(n,'same RGB' if not same_a else 'SAME RGBA',a,b,'alpha',round(aa,3),round(ab,3),'other-palette rgb equal' if eq(oa[0],ob[0]) else 'other-palette rgb DIFFERS')
            elif sum(abs(x-y) for x,y in zip(ra,rb))<1.5/255: print(n,'one step apart',a,b)
