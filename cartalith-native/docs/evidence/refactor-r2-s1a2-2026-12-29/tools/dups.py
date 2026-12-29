"""Every pair of shell functions with the same body, token by token.

python -I dups.py <godot-project> [name...]
Prints two lists: SAME (tokens equal, comments and blank lines dropped) and RENAMED (equal after the function's own
name, its parameters and its local variables are numbered in order of appearance). With names, prints for each name every
definition and whether it equals the first. Strings, numbers, operators and indentation are tokens, so a value, an order or a guard shows.
"""
import re, sys, glob, os, hashlib, collections
TOK = re.compile(r'''(?P<c>\#[^\n]*)|(?P<s>[&^r]?"""(?:\\.|[^\\])*?"""|[&^r]?"(?:\\.|[^"\\\n])*"|[&^r]?'(?:\\.|[^'\\\n])*')|(?P<n>[0-9][\w.]*)|(?P<i>[A-Za-z_]\w*)|(?P<o>->|:=|==|!=|<=|>=|&&|\|\||\*\*|<<|>>|[-+*/%&|^]=|\S)|(?P<nl>\n[ \t]*)|(?P<w>[ \t\r\\]+)''', re.S)
KW = set("if elif else for in while return var and or not func static await match pass break continue true false null self as is".split())
def funcs(path):
    src = open(path, encoding="utf-8", newline="").read().replace("\r\n", "\n")
    lines = src.split("\n")
    cls = ""
    for i, l in enumerate(lines):
        m = re.match(r"(\t*)class (\w+)", l)
        if m: cls = m.group(2) + "."
        elif l and l[0] not in "\t#": cls = ""
        m = re.match(r"(\t*)(static\s+)?func\s+(\w+)\s*\(", l)
        if not m: continue
        ind = len(m.group(1)); out = [l]; j = i + 1
        while j < len(lines):
            x = lines[j]
            if x.strip() and not x.lstrip().startswith("#") and len(x) - len(x.lstrip("\t")) <= ind and not re.match(r"\s*[)\]}]", x): break
            out.append(x); j += 1
        while out and (not out[-1].strip() or out[-1].lstrip().startswith("#")): out.pop()
        yield cls + m.group(3), i + 1, len(out), toks("\n".join(out), ind)
def toks(t, ind):
    out = []; depth = 0
    for m in TOK.finditer(t):
        k = m.lastgroup; v = m.group()
        if k in "cw" : continue
        if k == "nl":
            if depth == 0:
                if out and out[-1].startswith("\n"): out.pop()
                out.append("\n" + str(v.count("\t") - ind))
            continue
        if k == "o": depth += v in "([{"; depth -= v in ")]}"
        out.append(v)
    return out
def renamed(t):
    # own name, params, locals (var x / for x / lambda params) numbered
    i = t.index("func"); names = {t[i + 1]: "F"}; d = 0; j = i + 2; prev = None
    for q in range(i + 2, len(t)):
        if t[q] in "([{" : d += 1
        if d == 1 and t[q - 1] in ("(", ",") and re.match(r"[A-Za-z_]", t[q]): names.setdefault(t[q], "P%d" % len(names))
        if t[q] in ")]}":
            d -= 1
            if d == 0: j = q; break
    for q in range(j, len(t) - 1):
        if t[q] in ("var", "for") : names.setdefault(t[q + 1], "V%d" % len(names))
    return [names[x] if x in names and (k == 0 or t[k - 1] != ".") else x for k, x in enumerate(t)]
if __name__ == "__main__":
    root = sys.argv[1]; want = sys.argv[2:]
    all_ = []
    for p in sorted(glob.glob(root + "/shell/**/*.gd", recursive=True) + glob.glob(root + "/*.gd")):
        b = os.path.relpath(p, root).replace("\\", "/")
        if b.startswith("_"): continue
        for f in funcs(p): all_.append((b,) + f)
    print(len(all_), "functions")
    if want:
        for w in want:
            d = [a for a in all_ if a[1].split(".")[-1] == w]
            for a in d: print(w, a[0], a[2], a[3], "lines", "ref" if a is d[0] else "SAME" if a[4] == d[0][4] else "RENAMED" if renamed(a[4]) == renamed(d[0][4]) else "DIFFERS")
        sys.exit()
    seen = set()
    for title, fn in (("SAME", lambda t: t), ("RENAMED", renamed)):
        g = collections.defaultdict(list)
        for a in all_: g["\x00".join(fn(a[4]))].append(a)
        print("==", title)
        for k, v in sorted(g.items(), key=lambda kv: -kv[1][0][3]):
            ids = tuple((a[0], a[2]) for a in v)
            if len(v) > 1 and ids not in seen:
                seen.add(ids); print(v[0][3], "lines:", "; ".join("%s:%d %s" % (a[0], a[2], a[1]) for a in v))
