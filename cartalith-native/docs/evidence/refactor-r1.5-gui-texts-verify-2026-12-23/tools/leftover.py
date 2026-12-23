"""Developer language the lane's own word list does not know, in the head shell's visible texts."""
import re,sys; sys.path.insert(0,"C:/cw/gtv"); import lits
sys.stdout.reconfigure(encoding="utf-8")
P=r"Dijkstra|raster\b|rasters|heuristic|bit-identical|the engine|\bengine\b|binding|\bAPI\b|bridge|_[a-z]+\(|[a-z]+_[a-z]+_?[a-z]*\b|\b[A-Z]{2,3}-\d|§|\bthe port\b|polyline|scalar|idiom|re-?render|determinis|Ruling|prototype|\breference\b|\bint\b|\bfloat\b|boolean|null|callback|thread|\bcommit [0-9a-f]{6}|worker|cascade|compile|\bstub|hardcod|pipeline|heightfield|topolog|quantis|normalis|\bO\(|session-scoped|serialis|round-trip|\.zip|\.py|\.js|\bLOD\b|chunk|--"
b=lits.table(lits.HEAD); n=0; c={}
for f,L in b.items():
    if not f.endswith(".gd") or "/shell/" not in f or f.endswith(("diagnostic_report.gd","credits.gd","dcc_icons.gd")): continue
    for l,t in L:
        if t.strip().count(" ")<2 or "<svg" in t or "res://" in t or "uniform" in t or "\nvoid" in t: continue
        m=set(re.findall(P,t))
        if m:
            n+=1
            for x in m: c.setdefault(x,[]).append((f.split("/")[-1],l,re.sub(r"\s+"," ",t)[:170]))
print(n)
for x in sorted(c,key=lambda x:-len(c[x])): print(len(c[x]),repr(x),c[x][0],c[x][-1])
