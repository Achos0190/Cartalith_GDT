import re,sys,collections
def rd(p): return {(m[1],m[2],m[3]):(m[4],m[5]) for m in re.finditer(r'COAST (\w+) s(\d+) (\w+): land ([\d.]+), height digest (0x[0-9a-f]+)',open(p,encoding='utf8',errors='replace').read())}
a,b=rd(sys.argv[1]),rd(sys.argv[2]); assert a.keys()==b.keys(),(len(a),len(b))
mv=[k for k in a if a[k][1]!=b[k][1]]; ls=[k for k in a if a[k][0]!=b[k][0]]
print(len(a),'tuples; height digest moved',len(mv),'; land share moved',len(ls),ls)
c=collections.defaultdict(list)
for k in mv: c[(k[0],k[1])].append(k[2])
for k,v in sorted(c.items()): print('  ',*k,' '.join(v))
print('by world size',collections.Counter(k[0] for k in mv),'of',collections.Counter(k[0] for k in a))
