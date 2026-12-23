"""Does each row's new text stand where its old text stood? By aligning the literal sequences of each file; also dumps all pairs for reading."""
import re,sys,difflib; sys.path.insert(0,"C:/cw/gtv"); import lits
sys.stdout.reconfigure(encoding="utf-8")
def n(s): return re.sub(r"\s+"," ",re.sub(r"\*\*|`","",s.replace("&lt;","<").replace(" / "," ").replace("\\n"," ").replace("\n"," "))).strip()
a,b=lits.table(lits.BASE),lits.table(lits.HEAD); blocks=[]
for f in a:
    A=[n(t) for _,t in a[f]]; B=[n(t) for _,t in b.get(f,[])]
    if A==B: continue
    for tag,i,j,k,l in difflib.SequenceMatcher(None,A,B,autojunk=False).get_opcodes():
        if tag!="equal": blocks.append((f.split("/")[-1],a[f][min(i,len(A)-1)][0],A[i:j],B[k:l]))
R=lits.rows(); bad=0; multi=0
for r in R:
    o,nw=n(r[3]),n(r[4])
    if not o or not nw: continue
    ob=[x for x in blocks if any(o==t for t in x[2])]; nb=[x for x in blocks if any(nw==t for t in x[3])]
    if ob and nb and not any(x is y for x in ob for y in nb): bad+=1; print("PAIR?",r[1],"|",o[:150],"=>",nw[:150],"|",[(x[0],x[1]) for x in ob][:2],[(x[0],x[1]) for x in nb][:2])
    if ob and any(o==t for x in ob for t in x[2]) and not nb: print("NONEW",r[1],"|",o[:100],"=>",nw[:100])
print("bad",bad,"blocks",len(blocks))
