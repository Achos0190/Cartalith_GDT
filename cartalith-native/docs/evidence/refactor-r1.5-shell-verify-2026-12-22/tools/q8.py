import sys, shutil, pathlib; sys.path.insert(0, "C:/cw/shv/tools"); sys.stdout.reconfigure(encoding="utf-8")
import shv
M = shv.T / "mut/godot-project"; F = shv.T / "fol/godot-project"
for f in ("shell/city_viewer_window.gd", "shell/workspaces/civilization_workspace.gd"): shutil.copy2(F / f, M / f)
shv.go("fol", "desktop", "viewer", head=True, extra=["--seed", "483920", "--ids", "0,5,104,139,214,235"])
shv.go("fol", "phone", "viewer", head=True, extra=["--seed", "483920", "--ids", "104,235"])
def mut(name, f, a, b, leg, **k):
    p = M / f; raw = p.read_bytes(); s = raw.decode("utf-8"); assert s.count(a) == 1, (name, s.count(a))
    try: p.write_bytes(s.replace(a, b).encode("utf-8")); rc, t = shv.go("mut", "desktop", leg, head=True, tag=name, quiet=True, **k)
    finally: p.write_bytes(raw)
    print("MUTANT", name, rc, [l[:260] for l in t.splitlines() if "SHV FAIL" in l][:2], flush=True)
mut("names_by_place", "shell/workspaces/civilization_workspace.gd", 'names.get(f, "Faction %d" % f)', '(bridge.get_factions()[f] as Dictionary).get("name", "") if f < bridge.get_factions().size() else "Faction %d" % f', "factions")
mut("limit_40", "shell/city_viewer_window.gd", "const WATER_FIT_MIN_TOWN := 0.6", "const WATER_FIT_MIN_TOWN := 0.4", "frame", extra=["--seed", "483920", "--ids", "104,139,235,5"])
shv.go("fol", "desktop", "frame", head=True, tag="arch", extra=["--seed", "77021", "--arch", "archipelago"])
print("Q8 DONE")
