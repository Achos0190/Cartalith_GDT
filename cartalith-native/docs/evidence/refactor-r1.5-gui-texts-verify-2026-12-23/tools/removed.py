"""Names (functions, constants, variables, command keys, node names) the branch removed from the shell, and where head still says them."""
import re,sys,subprocess; sys.path.insert(0,"C:/cw/gtv"); import lits
sys.stdout.reconfigure(encoding="utf-8")
D=lits.git("diff","-U0",lits.BASE,lits.HEAD,"--","cartalith-native/godot-project/shell","cartalith-native/godot-project/map_overlay.gd","cartalith-native/crates")
pat=re.compile(r"^-\s*(?:static\s+)?(?:func|const|var|pub(?:\([a-z]+\))? (?:const|fn)|@onready var|signal)\s+([A-Za-z_]\w*)")
names={m.group(1) for l in D.splitlines() if (m:=pat.match(l)) and not l.startswith("-\t\t")}
keys={m for l in D.splitlines() if l.startswith("-") for m in re.findall(r'as_command\([^,]+,\s*"([^"]+)"',l)}|{m for l in D.splitlines() if l.startswith("-") for m in re.findall(r'\.name = "([^"]+)"',l)}
head={}
for f in lits.git("ls-tree","-r","--name-only",lits.HEAD).splitlines():
    if re.search(r"\.(gd|tscn|rs|sh|py|json|txt|toml)$",f) and "/docs/" not in f and not f.startswith(("reference/","archive/","html/","design/",".claude/")): head[f]=lits.git("show",f"{lits.HEAD}:{f}")
for kind,S in(("name",names),("key",keys)):
    for n in sorted(S):
        hits=[(f.split("/")[-1],i+1,l.strip()[:110]) for f,t in head.items() if n in t for i,l in enumerate(t.splitlines()) if re.search(r"\b"+re.escape(n)+r"\b",l)]
        d=[h for h in hits if re.search(r"(func|const|var|fn|signal)\s+"+re.escape(n)+r"\b",h[2])]
        if kind=="name" and d: continue
        if kind=="key" and any('as_command' in h[2] or '.name =' in h[2] for h in hits): continue
        print(kind,n,len(hits),hits[:4])
