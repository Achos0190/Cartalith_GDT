import re,sys; sys.path.insert(0,"C:/cw/gtv"); import lits
sys.stdout.reconfigure(encoding="utf-8")
b=lits.table(lits.HEAD); a=lits.table(lits.BASE)
for title,P in (("BAKE",r"\b[Bb]ak(e|ed|ing)\b|[Aa]tlas|[Ff]inaliz"),("ENGINE",r"\bthe engine\b|engine's|raster|Dijkstra|deterministic|Catmull|cascade|heightfield|normalis|\bengine\b"),("OLDDATE",r"older file|older save|legacy")):
    print("=====",title)
    for f,L in b.items():
        if not (f.endswith(".gd") and "/shell/" in f) or f.endswith(("diagnostic_report.gd","credits.gd","dcc_icons.gd","loading_messages.gd")): continue
        A={t for _,t in a.get(f,[])}
        for l,t in L:
            if t.count(" ")>1 and re.search(P,t) and "uniform" not in t: print(f.split("/")[-1],l,"NEW" if t not in A else "old","|",re.sub(r"\s+"," ",t)[:210])
