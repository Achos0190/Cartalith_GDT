"""cfg.py <out json> <draw dir> <tags> <arms: name=look[:key=v+key=v],...> <view set: whole|ladder|coast, joined by +>"""
import json,sys
o,d,tags,arms,vs=sys.argv[1:6]; V=json.load(open('C:/cw/look_run/views.json')); W=[w for w in json.load(open('C:/cw/look_run/dump.json'))['worlds'] if w['tag'] in tags.split(',')]
views={}
for w in W:
    v=V[w['tag']]; L=[]
    for s in vs.split('+'):
        if s=='whole': L.append(['x1',1024,v['gh']/2,1])
        if s.startswith('ladder'):
            for z in ([int(x) for x in s[6:].split('.')] if s[6:] else [2,4,8,16,32,64]):
                for k in 'pr': L.append([f'{k}{z}',*v[k],z])
        if s.startswith('clim'):
            X=json.load(open('C:/cw/look_run/views2.json')).get(w['tag'],{})
            for z in [int(x) for x in s[4:].split('.')]: L+=[[f'{k}{z}',*X[k],z] for k in X]
        if s.startswith('coast'):
            for z in ([int(x) for x in s[5:].split('.')] if s[5:] else [4,16]):
                for k in ('cs','ct'): L.append([f'{k}{z}',*v[k],z])
    views[w['tag']]=L
A=[]
for a in arms.split(','):
    n,l=a.split('=',1); l,_,st=l.partition(':'); A.append(dict(name=n,look=l,set={kv.split('~')[0]:float(kv.split('~')[1]) for kv in st.split('+') if kv}))
json.dump(dict(worlds=W,dump='',draw=d,views=views,arms=A),open(o,'w'))
