"""Proves by script that the list in README.md equals the difference between the two trees, both ways.
 1. Every text that is only in the old tree stands in an Old cell or among the removed texts; every text only in the new one in a New cell
    or among the new texts. 2. Every cell stands word for word in its own tree. A cell or part in *italics* is a summary and is not a text;
    `%s`, `%d` and `...` split a text into pieces, and " / " is a line break. usage: listcheck2.py [README], exit 1 on a difference."""
import re,sys; sys.path.insert(0,__file__.replace("\\","/").rsplit("/",1)[0]); import lits
E1=[]
def n(s):
    s=s.replace("&lt;","<").replace("&gt;",">").replace("&amp;","&").replace(" / "," ")
    return re.sub(r"\s+"," ",re.sub(r"\*\*|`|\[/?[a-z]+(=[^\]]*)?\]","",s.replace("\\n"," ").replace("\n"," "))).strip()
def pieces(s): return [p.strip() for p in re.split(r"%[-+0-9.]*[sdfcx%]|\{[^}]*\}|…",n(s)) if len(re.sub(r"[^A-Za-z]","",p))>=3]
# Literals that no screen shows: names of nodes and keys (one word), the log, and what is told to us when the library is too old.
LOG=re.compile(r"^(Cartalith: |generate: |open: |BusyOverlay|WorldGen|GUI-|Layers: the (engine|app) refused|Save look: )|has no project_save|panicked|STAGES|index-coupled")
def shown(t):
    t=t.strip(); return bool(t) and not LOG.search(t) and not re.fullmatch(r"[A-Za-z0-9_./:+#%\-]*[a-z_][A-Z][A-Za-z0-9_]*|[a-z0-9_./:+\-%]+|#?[A-Z][A-Z_0-9]+",t) and "<svg" not in t and "\nvoid" not in t
class Listed:
    """Whether the list has a text: it is a whole cell, or a line or part of one, or (longer than 25 letters) stands whole inside a cell.
    Never by its pieces: "cleared %d baked tile%s" once passed because "cleared" and "baked tile" stood in two other rows."""
    def __init__(s,cells):
        s.whole={n(q) for c in cells for q in [c,*re.split(r" / | ¦ |¦",c)]}; s.big=" ¦ ".join(n(c) for c in cells)
    def __contains__(s,t): x=n(t); return x in s.whole or (len(x)>25 and x in s.big)
if __name__=="__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    a,b,rem,add=lits.diff(); txt=open(sys.argv[1],encoding="utf-8").read().replace("\r\n","\n").split("## Old and new, by screen")[1]
    main,rest=txt.split("## Every removed text"); gone,come=rest.split("## Texts that are new")
    cells=lambda s:[[c.strip().replace("\\|","|") for c in re.split(r"(?<!\\)\|",l)[1:-1]] for l in s.splitlines() if l.startswith("| ") and not l.startswith("| Where")]
    strip=lambda c:re.sub(r"\*[^*]+\*"," ¦ ",c)
    M=cells(main); old=[strip(r[2]) for r in M]+[r[1] for r in cells(gone)]; new=[strip(r[3]) for r in M]+[r[1] for r in cells(come)]
    bad=0
    for name,lst,cl,tree in (("old",rem,old,a),("new",add,new,b)):
        have=Listed(cl); src=" ¦ ".join(n(t) for v in tree.values() for _,t in v)
        miss=[(f.split("/")[-1],l,n(t)[:200]) for f,l,t in lst if shown(t) and pieces(t) and t not in have]
        wrong=[(c[:160],p[:60]) for c in cl for q in c.split("¦") for p in pieces(q) if p not in src]
        print(f"{name}: {len(lst)} texts only in this tree, {len(miss)} not in the list; {len(cl)} cells, {len(wrong)} not in the tree"); bad+=len(miss)+len(wrong)
        for x in (miss+wrong)[:int(sys.argv[2]) if len(sys.argv)>2 else 40]: print("  ",*x)
    print("EQUAL" if not bad else "DIFFERENT"); sys.exit(bad>0)
