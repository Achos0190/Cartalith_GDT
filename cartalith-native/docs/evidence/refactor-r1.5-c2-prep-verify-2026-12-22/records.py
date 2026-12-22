import sys
def L(c):
    o={};w=None
    for l in open(f'{sys.argv[1]}/rec_{c}.txt',encoding='utf8').read().split('\n'):
        if l.startswith('== '): w=l;o[w]=[]
        elif l: o[w].append(l)
    return o
a,b,c=L('0cdc6bbf3'),L('e804693d2'),L('184f00443')
print('C-1:',len(a),'worlds',sum(map(len,a.values())),'lines; equal sorted:',all(sorted(a[w])==sorted(b[w]) for w in a),'; order differs only by S7:',all([l for l in a[w] if '|S7 ' not in l]==[l for l in b[w] if '|S7 ' not in l] for w in a))
def sub(x,y):
    i=iter(y);return all(any(q==l for q in i) for l in x)
bad=[]
for w in b:
    old=[l.replace('|S23 late volcano rows|','|S23e lava benches|') for l in b[w]]
    if not sub(old,c[w]): bad.append(w)
print('prep: every old line kept, in order, in',len(b)-len(bad),'of',len(b),bad,'; new worlds',sorted(set(c)-set(b)),'; new rows',sum(len(c[w])-len(b[w]) for w in b))
