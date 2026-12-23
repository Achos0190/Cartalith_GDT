import re,sys
sys.stdout.reconfigure(encoding="utf-8")
P=r"[Rr]aster|\brig\b|[Dd]ijkstra|determinis|[Nn]ormalis|quantis|[Bb]inding|\bAPI\b|\w+\(\)|[a-z]+_[a-z_]+|§\d|\bSS\d|Ruling|milestone|the reference|this port|prototype|polyline|vector|scalar|boolean|\bnull\b|thread|worker|cascade|pipeline|heightfield|height field|topolog|serialis|round-trip|chunk|polity|polities|vocabulary|marquee|\bnode\b|idempoten|session-|synthes|recompute[ds]? on|flow accumulat|gradient|\bmask\b|provenance|canonical|allocat|baseline|threshold|\bcells?\b|\bLOD\b|\bGPU\b|Strahler|TWI|curvature|frontmatter|\bpass(es)?\b|the engine|\bengine\b|persist|in-memory|stale|deprecated|hard-?coded|disclosed|honest|shell|canvas|stub|adapter|backend|epsilon|\bUI\b|\bv\d|octave|heuristic|\btid\b|derived|re-?derive|surface texture|domain"
D={}
for f in("desktop","tablet","phone393"):
    for l in open(f"texts_{f}.tsv",encoding="utf-8"):
        w,_,t=l.rstrip("\n").partition("\t")
        if t.count(" ")>1: D.setdefault(t,(f,w))
c={}
for t,(f,w) in D.items():
    for m in set(x.group(0) for x in re.finditer(P,t)): c.setdefault(m,[]).append((w,t))
print(len(D))
for m in sorted(c,key=lambda m:len(c[m])): print(len(c[m]),repr(m),"|",c[m][0][0][:46],"|",re.sub(r".*?(.{0,70}"+re.escape(m)+".{0,90}).*",r"\1",c[m][0][1])[:230])
