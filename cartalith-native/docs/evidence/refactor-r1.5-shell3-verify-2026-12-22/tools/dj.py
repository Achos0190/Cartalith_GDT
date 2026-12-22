import sys,json;sys.path.insert(0,'C:/cw/s3v_scr')
from z import rd
a,b=rd(sys.argv[1]),rd(sys.argv[2])
n=0
def d(x,y,p):
    global n
    if x==y: return
    if isinstance(x,dict) and isinstance(y,dict):
        for k in list(dict.fromkeys(list(x)+list(y))): d(x.get(k,'<absent>'),y.get(k,'<absent>'),p+'/'+str(k))
    elif isinstance(x,list) and isinstance(y,list) and len(x)==len(y):
        for i,(u,v) in enumerate(zip(x,y)): d(u,v,p+f'[{i}]')
    else:
        n+=1
        if n<=int(sys.argv[4]) if len(sys.argv)>4 else 40:
            if isinstance(x,list) and isinstance(y,list): print(p,'len',len(x),len(y))
            else: print(p,str(x)[:120],'->',str(y)[:120])
for m in sys.argv[3].split(','):
    n=0; print('==',m,len(a.get(m,b'')),len(b.get(m,b'')))
    if m in a and m in b: d(json.loads(a[m]),json.loads(b[m]),'')
    print('   differences',n)
