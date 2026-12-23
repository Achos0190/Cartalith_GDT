"""F rows whose old text carries a number, a unit, a condition or a warning that the new one does not. For reading."""
import re,sys; sys.path.insert(0,"C:/cw/gtv"); import lits
sys.stdout.reconfigure(encoding="utf-8")
W=r"undo|cannot be undone|not undoable|lost|discard|delete|remov|replac|overwrit|only|until|unless|asks first|km|metre|\bm\b|%|px|minutes|seconds|°|before|must|needs?|clears|not saved|saved"
R=[r for r in lits.rows() if r[2]=="F" or r[2].startswith("F")]
W2=[r"undo|undoable",r"discard|lost|delete|gone",r"replac|overwrit",r"asks first",r"\bkm\b|metres?|\bm\b",r"\bpx\b|pixels",r"saved?\b|save file|\.zip",r"clears?\b",r"\bneeds?\b|requires?",r"slow|seconds|minutes"]
k=0
for r in R:
    o,nw=r[3],r[4]
    l=[w for w in W2 if re.search(w,o,re.I) and not re.search(w,nw,re.I)]
    nums=[x for x in re.findall(r"(?<![\w.#-])\d[\d ,.]*\d|(?<![\w.#-])\d(?![\w-])",o) if x not in nw and not re.match(r"20\d\d",x)]
    if l or nums: k+=1; print(f"[{r[0]}] {r[1]} | {','.join(l+nums)}\n   O {o}\n   N {nw}")
print(len(R),k)
