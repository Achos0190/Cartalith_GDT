"""RR-4: does any record that stays lean on an off side RR-5 takes out? Usage: python -I e1new.py <tree>/cartalith-native <out.json>

In the scratch tree of `both.py`: RR-5's switches on in `WorldParams::defaults` (E1 of `experiments.py`), then the old and the
new recorded tests. The new ones must stay green but for the ones marked "goes with RR-5"."""
import json, os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mutants
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "experiments.py"), encoding="utf8").read()
E = {}
exec(src[src.index("A='"):src.index("def sub")], E)
root, out = sys.argv[1:3]
lib, par = (f"{root}/crates/cartalith-engine/src/{f}.rs" for f in ("lib", "params"))
old_b, old_q = open(lib, "rb").read(), open(par, "rb").read()
nl = "\r\n" if b"\r\n" in old_b else "\n"
def sub(raw, a, b):
    a, b = (s.replace("\n", nl).encode() for s in (a, b))
    assert raw.count(a) == 1, a
    return raw.replace(a, b)
G = ["golden_parity"]
old = [("cartalith-civ", "old_civ_it", G), ("cartalith-godot", "old_render_it", G)]
new = [("cartalith-civ", "civ_it", G), ("cartalith-godot", "render_it", G)] + mutants.APP + mutants.CIV_APP + mutants.LOOK
marked = [("cartalith-engine", "engine_it", G), ("cartalith-engine", "stage_reference", ["stage_reference_worlds"])]
try:
    open(lib, "wb").write(sub(old_b, E["A"], E["E1"]))
    open(par, "wb").write(sub(old_q, "let mut p = WorldParams::defaults(0, 0, 0);", "let mut p = WorldParams::defaults_raw(0, 0, 0);"))
    res = {k: mutants.run(root, v) for k, v in (("old", old), ("new", new), ("marked", marked))}
finally:
    open(lib, "wb").write(old_b)
    open(par, "wb").write(old_q)
json.dump(res, open(out, "w"), indent=1)
for k, (red, n) in res.items():
    print(k, "BUILD_ERROR" if red is None else f"{len(red)} red of {n}", (red or [])[:8])
