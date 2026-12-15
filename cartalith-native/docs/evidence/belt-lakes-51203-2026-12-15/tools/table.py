"""Ruling KQ (d)'s table from `measure_frozen_ki` logs: one line per world whose rows move between the `ki` (before) and
`kq` (after) arms, with the count of worlds compared. Usage: python -I table.py <log>... (`--all` prints every world)"""
import re, sys
W = {}
for fn in [a for a in sys.argv[1:] if a != "--all"]:
    for l in open(fn, encoding="utf-8", errors="replace"):
        m = re.search(r"KI seed (\S+) km (\S+) arm (\S+): (.*)", l)
        if m:
            W.setdefault((fn.replace("\\", "/").split("/")[-1], int(m[1]), int(m[2])), {})[m[3]] = m[4]
def f(r):
    g = lambda p: re.search(p, r)[1]
    return dict(peak=g(r"peak (\S+)"), land=g(r"land (\S+)%"), med=g(r"median_m (\S+)"), fr=g(r"frozen_land (\S+)"), f3=g(r"F3000 (\S+)"), lc=g(r"lake_cells (\S+)"), ln=g(r"lakes (\d+)"), pl=g(r"plain_m (\S+)"))
print("log seed km arm | lake cells off/before/after (lakes before/after) | median land m | land outside belt m off/before/after | frozen % ii/before/after | frozen at 3 km+ | land % | peak")
n = moved = 0
for (fn, s, km), a in sorted(W.items()):
    for suf in ("", "/earth", "/earth/nobelt"):
        if "ki" + suf not in a or "kq" + suf not in a:
            continue
        n += 1
        same = a["ki" + suf] == a["kq" + suf]
        moved += not same
        if same and "--all" not in sys.argv:
            continue
        o, i = (f(a[b + suf]) if b + suf in a else None for b in ("off", "ii"))
        b, k = f(a["ki" + suf]), f(a["kq" + suf])
        d = lambda r, c: r[c] if r else "-"
        print(f"{fn} {s} {km} {suf or '/classic'} | {d(o,'lc')} / {b['lc']} / {k['lc']} ({b['ln']} / {k['ln']}) | {b['med']} -> {k['med']} | {d(o,'pl')} / {b['pl']} / {k['pl']} | {d(i,'fr')} / {b['fr']} / {k['fr']} | {b['f3']} -> {k['f3']} | {b['land']} -> {k['land']} | {b['peak']}{'' if b['peak'] == k['peak'] else ' -> ' + k['peak']}")
print(f"{moved} of {n} worlds move")
