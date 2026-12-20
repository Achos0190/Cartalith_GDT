import re,math,sys,collections
import numpy as np
rows=[]
for f in sys.argv[1:]:
    for l in open(f):
        m=re.search(r'ROW grid (\d+) seed (\d+) (\w+) (\d+) margin (\d+) est (\d+) file (\d+)',l)
        if m:
            g,s,fmt,w,mg,est,fl=m.groups(); g=int(g);w=int(w);mg=int(mg)
            gh=288 if g==384 else round(g*1311/2048)
            h=round(w*gh/g)
            rows.append(dict(g=g,s=int(s),f=fmt,w=w,fw=w+2*mg,px=(w+2*mg)*(h+2*mg),fl=int(fl),fr=mg>0))
def fit(R):
    X=np.array([[1,math.log(r['fw']/2048),math.log(r['g']/2048)] for r in R]); y=np.array([math.log(r['fl']/r['px']) for r in R])
    c=np.linalg.lstsq(X,y,rcond=None)[0]; return c
def err(R,A,B,C):
    return [A*(r['fw']/2048)**-B*(r['g']/2048)**C*r['px']/r['fl']-1 for r in R]
for fmt in ('png','jpeg'):
    R=[r for r in rows if r['f']==fmt]
    c=fit(R); A,B,C=math.exp(c[0]),-c[1],c[2]
    print(fmt,'exact A=%.4f B=%.4f C=%.4f'%(A,B,C))
    return_=None
    for (a,b,cc) in [(round(A,3),round(B,3),round(C,2))]:
        e=err(R,a,b,cc); print(fmt,'rounded',a,b,cc,'min %.1f max %.1f'%(100*min(e),100*max(e)))
        for fr in (True,False):
            ee=err([r for r in R if r['fr']==fr],a,b,cc); print('  framed' if fr else '  unframed','min %.1f max %.1f'%(100*min(ee),100*max(ee)),len(ee))
