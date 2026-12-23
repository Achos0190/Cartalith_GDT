import re,sys; sys.path.insert(0,"C:/cw/gtv"); import lits
sys.stdout.reconfigure(encoding="utf-8")
a,b,rem,add=lits.diff(); R=lits.rows()
print("rows",len(R),"bad cols",[r for r in R if len(r)!=5][:3],"removed",len(rem),"added",len(add))
def n(s):
    s=s.replace("&lt;","<").replace("&gt;",">").replace("&amp;","&").replace("⏎"," ").replace(" / "," ¶ ")
    return re.sub(r"\s+"," ",re.sub(r"\*\*|`|\[/?[a-z]+(=[^\]]*)?\]","",s.replace("\n"," "))).strip()
def pieces(s): return [p.strip() for p in re.split(r"%[-+0-9.]*[sdfcx%]|\{[^}]*\}|…|¶|\\n",n(s.replace("\n"," ¶ "))) if len(re.sub(r"[^A-Za-z]","",p))>=3]
O=" ¦ ".join(n(r[3]) for r in R); N=" ¦ ".join(n(r[4]) for r in R)
def un(lst,T,side):
    c=0
    for f,l,t in lst:
        ps=pieces(t)
        if not ps: continue
        miss=[p for p in ps if p not in T]
        if miss and not re.fullmatch(r"[a-z0-9_./:+-]+",t): c+=1; print(side,f.split("/")[-1],l,"|",n(t)[:900], "" if len(miss)==len(ps) else " <<PART: "+miss[0][:80])
    print("==",side,"unlisted",c)
un(rem,O,"OLD"); un(add,N,"NEW")
alla=" ¦ ".join(n(t) for v in a.values() for _,t in v); allb=" ¦ ".join(n(t) for v in b.values() for _,t in v)
c=0
for r in R:
    for side,col,T in (("OLDROW",r[3],alla),("NEWROW",r[4],allb)):
        miss=[p for p in pieces(col) if p not in T]
        if miss: c+=1; print(side,r[1],r[2],"|",n(col)[:700],"|| MISS",miss[0][:110])
print("== rows with a piece not in the source",c)
