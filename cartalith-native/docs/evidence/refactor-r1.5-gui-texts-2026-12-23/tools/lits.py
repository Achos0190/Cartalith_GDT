"""String literals of the shell's sources at two commits, joined over `+`, and their multiset difference. Used by listcheck2.py (from the checker's tools/lits.py). WORK is the tree on disk."""
import subprocess, re, collections, sys, io, zipfile, pathlib
_ZIP={}  # one archive for each commit: much faster than a `git show` for each file
W=str(pathlib.Path(__file__).resolve().parents[5]).replace("\\","/"); BASE="cdfd4f7ad351"; HEAD="WORK"
def git(*a):
    """Runs git in the worktree; the commit name WORK reads the files on disk, so the list can be checked before the commit."""
    if a[0]=="show" and not a[1].startswith("WORK:"):
        c,f=a[1].split(":",1)
        if c not in _ZIP:
            z=subprocess.run(["git","-C",W,"archive","--format=zip",c,"cartalith-native/godot-project/shell","cartalith-native/godot-project/map_overlay.gd","cartalith-native/crates"],capture_output=True).stdout
            _ZIP[c]=zipfile.ZipFile(io.BytesIO(z))
        if f in _ZIP[c].NameToInfo: return _ZIP[c].read(f).decode("utf-8")
    if a[0]=="show" and a[1].startswith("WORK:"): return open(W+"/"+a[1][5:],encoding="utf-8",newline="").read()
    if a[0]=="ls-tree" and "WORK" in a: return git("ls-files",*a[a.index("--"):])
    return subprocess.run(["git","-C",W,*a],capture_output=True).stdout.decode("utf-8")
def files(c):
    out=[]
    for f in git("ls-tree","-r","--name-only",c,"--","cartalith-native").splitlines():
        if "/docs/" in f or "/tests/" in f: continue
        n=f.split("/")[-1]
        if f.endswith(".gd") and not n.startswith("_") and "/tools/" not in f and "/addons/" not in f: out.append(f)
        elif f.endswith(".rs") and "/src/" in f: out.append(f)
        elif f.endswith(".tscn") and not n.startswith("_"): out.append(f)
    return out
TOK=re.compile(r'''(?P<c>\#[^\n]*)|(?P<t>"""(?:\\.|[^\\])*?""")|(?P<d>[&^$]?"(?:\\.|[^"\\])*")|(?P<s>'(?:\\.|[^'\\])*')|(?P<n>\n)|(?P<w>[ \t\r\\]+)|(?P<x>[A-Za-z_0-9.]+|.)''',re.S)
RTOK=re.compile(r'''(?P<c>//[^\n]*|/\*.*?\*/)|(?P<r>b?r(?P<h>\#*)".*?"(?P=h))|(?P<d>b?"(?:\\.|[^"\\])*")|(?P<s>'(?:\\.[^']*|[^'\\])')|(?P<w>\s+)|(?P<x>[A-Za-z_0-9]+|.)''',re.S)
def esc(s,rust=False):
    if rust: s=re.sub(r'\\\r?\n\s*','',s)
    s=re.sub(r'\\u\{?([0-9a-fA-F]{4,6})\}?',lambda m:chr(int(m.group(1),16)),s)
    return s.replace('\\n','\n').replace('\\t','\t').replace('\\"','"').replace("\\'","'").replace('\\\\','\\').replace('\\\n','')
def lits(src,rust):
    """list of (line, text)"""
    out=[]; line=1; join=False; last=None
    if rust:
        i=src.find("#[cfg(test)]\nmod "); 
        if i>0: src=src[:i]
    for m in (RTOK if rust else TOK).finditer(src):
        k=m.lastgroup if m.lastgroup!='h' else 'r'
        t=m.group(0)
        if rust: k = 'r' if m.group('r') else 'd' if m.group('d') else 'c' if m.group('c') else 's' if m.group('s') else 'w' if m.group('w') else 'x'
        if k in('t','d','s','r') and not (rust and k=='s'):
            if k=='t': b=t[3:-3]
            elif k=='r': b=t[t.index('"')+1:t.rindex('"')]
            else: b=t[t.index(t[-1])+1:-1]
            b=b if k=='r' else esc(b,rust)
            if join and out: out[-1]=(out[-1][0],out[-1][1]+b)
            else: out.append((line,b))
            join=False; last='str'
        elif k in('c','w','n'): pass
        else:
            join = (t=='+' and last=='str'); last='x' if t!='+' else last if join else 'x'
        line+=t.count('\n')
    return out
def table(c):
    d={}
    for f in files(c):
        d[f]=lits(git("show",f"{c}:{f}").replace("\r\n","\n"),f.endswith(".rs"))
    return d
def diff():
    a,b=table(BASE),table(HEAD); rem,add=[],[]
    for f in sorted(set(a)|set(b)):
        A=collections.Counter(t for _,t in a.get(f,[])); B=collections.Counter(t for _,t in b.get(f,[]))
        for l,t in a.get(f,[]):
            if A[t]>B[t]: rem.append((f,l,t)); A[t]-=1
        A2=collections.Counter(x for _,x in a.get(f,[]))
        for l,t in b.get(f,[]):
            if B[t]>A2[t]: add.append((f,l,t)); B[t]-=1
    return a,b,rem,add
