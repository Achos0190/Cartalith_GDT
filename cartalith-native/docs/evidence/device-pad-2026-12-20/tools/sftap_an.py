# usage: sftap_an.py FILE -> present times after the TAP line, in ms after the tap, and the gaps between them.
import sys
tap=None; ts=set()
for l in open(sys.argv[1]):
    x=l.split()
    if x and x[0]=='TAP': tap=float(x[1])*1e9
    elif len(x)==3 and x[1].isdigit() and 0<int(x[1])<9e18: ts.add(int(x[1]))
p=sorted(t for t in ts if tap and t>=tap-200e6)
r=[round((t-tap)/1e6) for t in p]
print('frames presented from 200 ms before the tap (ms after tap):', r[:40], '... n=%d'%len(r))
