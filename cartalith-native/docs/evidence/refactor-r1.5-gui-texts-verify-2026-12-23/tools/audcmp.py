import re,sys
sys.stdout.reconfigure(encoding="utf-8")
def rd(w,f): return {l[4:].strip() for l in open(f"C:/cw/gtv/logs/{w}__gtv_probe_{f}wins.log",encoding="utf-8",errors="replace") if l.startswith("AUD ")}
def key(s): return re.sub(r"\d+ of \d+|\d[\d ,.]*","#",s)
for f in("desktop","tablet","phone393"):
    n,o=rd("new",f),rd("old",f); ok={key(x) for x in o}
    x=sorted(l for l in n if key(l) not in ok); print("=====",f,"new",len(n),"old",len(o),"only in new",len(x))
    for l in x: print(l[:330])
