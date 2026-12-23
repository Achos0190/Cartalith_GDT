import re
def read(f,key):
    out=[]
    for l in open(f,encoding='utf-8',errors='replace'):
        if key not in l: continue
        p=l[l.index('FXV|'):].strip().split('|'); g=lambda k:next(x for x in p if x.startswith(k))
        n=lambda k:[int(v) for v in re.findall(r'(\d+) of (\d+)',g(k))[0]]
        h=[int(v) for v in re.findall(r'(?:unlike|over [\d.]+ m) (\d+)',g('heights'))]; most=float(re.search(r'most ([\d.]+)',g('heights'))[1])
        out.append((p[1],h[0],h[2],most,n('river cells'),n('places'),n('roads'),n('lanes'),n('town plans')))
    return out
for f,k in (('base.txt','this platform against the one beside it'),('new.txt','before FX-10d against after')):
    r=read('C:/cw/fxv/'+f,k); print('==',k,len(r),'worlds')
    for nm,ix in (('planets',[x for x in r if not x[0].startswith('r')]),('regions',[x for x in r if x[0].startswith('r')])):
        c=lambda i:sum(x[i][0]>0 for x in ix); t=lambda i:(sum(x[i][0] for x in ix),sum(x[i][1] for x in ix))
        print(nm,len(ix),'| any height over 1 m',sum(x[2]>0 for x in ix),'| river moved on',c(4),'| place',c(5),t(5),'| road',c(6),t(6),'| lane',c(7),t(7),'| plan',c(8),t(8))
    for x in r:
        if x[2] or x[4][0] or x[5][0] or x[6][0]: print('  ',x)
a=open('C:/cw/fxv/new.txt').read(); print('no call:',a.count('no call'),'of',a.count('calls of the platform'))
