"""Added texts whose match in the table is only a part of a cell, and rows whose old and new do not stand in the same diff hunk."""
import re,sys,subprocess; sys.path.insert(0,"C:/cw/gtv"); import lits
sys.stdout.reconfigure(encoding="utf-8")
a,b,rem,add=lits.diff(); R=lits.rows()
def n(s): return re.sub(r"\s+"," ",re.sub(r"\*\*|`","",s.replace("&lt;","<").replace(" / "," ").replace("\n"," "))).strip()
cells=set()
for r in R:
    for part in [r[4]]+r[4].split(" / "): cells.add(n(part))
big=" ¦ ".join(cells)
for f,l,t in add:
    x=n(t)
    if len(re.sub("[^A-Za-z]","",x))<3 or x in cells: continue
    if x in big and len(x)<60: print("SHORT",f.split("/")[-1],l,"|",x)
    elif x not in big and re.sub(r"%[-+0-9.]*[sdf]","",x)!="" and not re.fullmatch(r"[a-z0-9_./:+-]+",x): print("PART",f.split("/")[-1],l,"|",x[:260])
