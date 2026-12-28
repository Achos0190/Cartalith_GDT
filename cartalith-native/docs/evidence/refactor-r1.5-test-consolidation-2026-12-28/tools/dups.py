import sys,collections
d=collections.defaultdict(list)
for l in open(sys.argv[1]+'/tests.tsv'):
    p,t,o,s=l.rstrip('\n').split('\t'); d[p.split('__')[0],t].append((p,o,float(s or 0)))
D={k:v for k,v in d.items() if len(v)>1}
print('names in more than one program',len(D),'extra copies',sum(len(v)-1 for v in D.values()),'extra run seconds %.1f'%sum(sum(x[2] for x in sorted(v,key=lambda x:-x[2])[1:]) for v in D.values()))
c=collections.Counter()
for (cr,t),v in D.items(): c[t.split('::')[0],tuple(sorted(x[0].split('__')[1] for x in v))]+=1
for k,n in sorted(c.items()): print(n,k)
sec=collections.Counter(); 
allr=[(float(l.rstrip('\n').split('\t')[3] or 0),*l.split('\t')[:2]) for l in open(sys.argv[1]+'/tests.tsv')]
print('sum of test seconds %.0f'%sum(a[0] for a in allr))
for a in sorted(allr,reverse=True)[:int(sys.argv[2])]: print(*a)
