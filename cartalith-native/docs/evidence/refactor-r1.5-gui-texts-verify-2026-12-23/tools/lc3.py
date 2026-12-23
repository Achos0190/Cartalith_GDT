import re,sys; sys.path.insert(0,"C:/cw/gtv"); import lits
sys.stdout.reconfigure(encoding="utf-8")
a,b,rem,add=lits.diff(); R=lits.rows()
main=[r for r in R if len(r)==5]; two=[r for r in R if len(r)==3]
txt=open(lits.W+"/cartalith-native/docs/evidence/refactor-r1.5-gui-texts-2026-12-23/README.md",encoding="utf-8").read().replace("\r\n","\n")
g=txt.split("## Every removed text")[1].split("## Texts that are new")
c2=lambda s:[re.split(r"(?<!\\)\|",l)[2].strip().replace("\\|","|") for l in s.splitlines() if l.startswith("| ") and not l.startswith("| Where")]
def n(s):
    s=s.replace("&lt;","<").replace("&gt;",">").replace("&amp;","&").replace(" / "," ").replace("\\n"," ").replace("\n"," ")
    return re.sub(r"\s+"," ",re.sub(r"\*\*|`|\[/?[a-z]+(=[^\]]*)?\]","",s)).strip()
O=[n(r[3]) for r in main]+[n(x) for x in c2(g[0])]; N=[n(r[4]) for r in main]+[n(x) for x in c2(g[1])]
print(len(main),len(R),len(c2(g[0])),len(c2(g[1])),"other shapes",{len(r) for r in R})
def full(t,cells,big): 
    x=n(t); return x in cells or (len(x)>25 and x in big)
for side,lst,C in(("OLD",rem,O),("NEW",add,N)):
    S=set(C); big=" ¦ ".join(C); parts=set(p.strip() for c in C for p in re.split(r"\*[^*]*\*| \(|\) ",c)); k=0
    for f,l,t in lst:
        if not re.search(r"[A-Za-z]{3}",t) or re.fullmatch(r"\s*[a-z0-9_./:+%\-]+\s*",t): continue
        if not full(t,S|parts,big): k+=1; print(side,f.split("/")[-1],l,"|",n(t)[:170])
    print("==",side,k)
A={n(t) for v in a.values() for _,t in v}; B={n(t) for v in b.values() for _,t in v}; bA=" ¦ ".join(A); bB=" ¦ ".join(B)
for side,cs,T,S in(("OLDCELL",O,bA,A),("NEWCELL",N,bB,B)):
    k=0
    for c in cs:
        for q in re.split(r"\*[^*]+\*",c):
            for p in re.split(r"%[-+0-9.]*[sdf]|…",q):
                if len(p.strip())>3 and p.strip() not in T: k+=1; print(side,"|",p.strip()[:170])
    print("==",side,k)
