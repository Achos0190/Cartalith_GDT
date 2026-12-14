import sys
r=[l.split() for l in open(sys.argv[1]).read().split('\n')[1:] if l.strip()]
p=[int(x[1]) for x in r if 0<int(x[1])<9e18]
d=[(b-a)/1e6 for a,b in zip(p,p[1:])]
if not p: print('no frames'); sys.exit()
s=sorted(d)
print(len(p),'frames presented; span %.0f ms'%((p[-1]-p[0])/1e6))
if d: print('interval ms: median %.1f, p90 %.1f, max %.1f; >16.7: %d, >33.3: %d'%(s[len(s)//2], s[int(len(s)*0.9)], s[-1], sum(x>17.5 for x in d), sum(x>34 for x in d)))
print([round(x,1) for x in d])
