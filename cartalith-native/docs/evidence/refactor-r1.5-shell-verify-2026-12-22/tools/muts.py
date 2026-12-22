"""The verifier's own mutants, one or more per item, on C:/cw/shv/mut only: exact literal, occurs once, restored in `finally`, control green first."""
import sys, pathlib, os, time; sys.path.insert(0, "C:/cw/shv/tools"); sys.stdout.reconfigure(encoding="utf-8")
import shv
P = pathlib.Path("C:/cw/shv/mut/godot-project")
B = ["--ref", "C:/cw/shv/mine/before_boxes_desktop_483920/boxes.tsv", "--seed", "483920", "--ids", "0,5,104,128,139,198,207,214,235,1"]
R = dict(
 sort=dict(form="desktop", head=True), save=dict(form="desktop", head=True), menus=dict(form="desktop", head=True),
 thumbs=dict(form="desktop", head=False, extra=B), tester=dict(form="desktop", head=False), rules=dict(form="tablet", head=False), bar=dict(form="tablet", head=False))
PR = {p: dict(script=s, scene=c, extra=e, head=h) for p, s, c, e, h in [
 ("foodshed", None, "_foodshed_probe.tscn", [], True), ("peptraj", None, "_peptraj_probe.tscn", [], True), ("jpunits", None, "_jpunits_probe.tscn", [], True),
 ("statusbar4", None, "_statusbar4_probe.tscn", [], True), ("cp47", None, "_cp47_probe.tscn", ["--tag", "desktop", "--out", "C:/cw/shv/chk"], False),
 ("ms1unit", None, "_ms1unit_probe.tscn", ["--force-touch", "--vp", "3392x2400", "--density", "2", "--leg", "tablet"], False)]}
M = [  # item, leg or probe, file, old, new
 ("1 FX-03 tie key dropped", "sort", "shell/dcc_widgets.gd", "if a[0] != b[0] else a[1] < b[1])", "if a[0] != b[0] else false)"),
 ("2 FX-13 route name grouped", "save", "shell/right_dock.gd", "DccUnits.plain(DccUnits.format_thousands(measured_km))", "DccUnits.format_thousands(measured_km)"),
 ("3 S-03 submenu rows listed as commands", "menus", "shell/command_index.gd", ' or popup.get_item_submenu(i) != "":', ":"),
 ("4 S-04 dock box without the river", "thumbs", "shell/right_dock.gd", "CityViewerWindow.fit_box(layout)\n", "CityViewerWindow.fit_box(layout.merged({\"river\": PackedVector2Array(), \"water_poly\": PackedVector2Array(), \"water_mask_runs\": []}, true))\n"),
 ("6 e1 text column under the bar", "tester", "shell/stylus_tester.gd", "const BAR_STRIP := 64", "const BAR_STRIP := 16"),
 ("7 e2 column straight in the dialog", "rules", "shell/generation_rules_window.gd", "		add_child(frame)\n		frame.add_child(outer)\n", "		add_child(outer)\n"),
 ("7b e2 left pane without its scroller", "rules", "shell/generation_rules_window.gd", "	if _phone:\n		col.add_child(pad)   ## the phone", "	if true:\n		col.add_child(pad)   ## the phone"),
 ("8 g1 height not reserved", "bar", "shell/app.gd", "		_fit_status_height(_stale_recompute)\n", "		pass\n"),
 ("10a separator back to a space", "foodshed", "shell/dcc_units.gd", 'const THOUSANDS_SEP := "\\u202f"', 'const THOUSANDS_SEP := " "'),
 ("10b separator back to a space", "peptraj", "shell/dcc_units.gd", 'const THOUSANDS_SEP := "\\u202f"', 'const THOUSANDS_SEP := " "'),
 ("10c separator back to a space", "jpunits", "shell/dcc_units.gd", 'const THOUSANDS_SEP := "\\u202f"', 'const THOUSANDS_SEP := " "'),
 ("10d separator back to a comma", "cp47", "shell/dcc_units.gd", 'const THOUSANDS_SEP := "\\u202f"', 'const THOUSANDS_SEP := ","'),
 ("10e bar height not reserved", "statusbar4", "shell/app.gd", "		_fit_status_height(_stale_recompute)\n", "		pass\n"),
 ("10f bar height not reserved", "ms1unit", "shell/app.gd", "		_fit_status_height(_stale_recompute)\n", "		pass\n"),
]
def lines(t): return [l.strip() for l in t.splitlines() if ("FAIL" in l or "MISMATCH" in l) and "0 FAIL" not in l and "fail=0" not in l and "fails=0" not in l]
def run(k, tag):
    if k in R:
        d = R[k]; rc, t = shv.go("mut", d["form"], k, head=d["head"], tag=tag, extra=d.get("extra", ()), quiet=True)
        if k == "menus": return rc, t, (shv.T / f"mine/mut_menus_{d['form']}_{tag}/index_built.txt").read_text("utf-8").count("\n") + 1
        return rc, t, lines(t)
    d = PR[k]; rc, t = shv.go("mut", "desktop", "p" + k, head=d["head"], tag=tag, scene=d["scene"], script=d["script"], bare=not d["extra"], user=[] , extra=d["extra"], quiet=True) if not d["extra"] else gorun(k, d, tag)
    return rc, t, lines(t)
def gorun(k, d, tag):
    keep = shv.FORMS["desktop"]; shv.FORMS["desktop"] = []
    try: return shv.go("mut", "desktop", "p" + k, head=d["head"], tag=tag, scene=d["scene"], user=[], extra=d["extra"], quiet=True)
    finally: shv.FORMS["desktop"] = keep
only = sys.argv[1].split(",") if len(sys.argv) > 1 else None
ctl = {}
for name, k, f, a, b in M:
    if only and name.split()[0] not in only: continue
    if k not in ctl:
        rc, t, x = run(k, "ctl"); ctl[k] = (rc, x); print(f"CONTROL {k}: rc={rc} {x if not isinstance(x, list) else [l[:160] for l in x[:4]]}", flush=True)
    p = P / f; raw = p.read_bytes(); s = raw.decode("utf-8"); nl = "\r\n" if "\r\n" in s else "\n"; s = s.replace("\r\n", "\n")
    assert s.count(a) == 1, (name, s.count(a))
    try:
        p.write_bytes(s.replace(a, b).replace("\n", nl).encode("utf-8"))
        rc, t, x = run(k, "m" + name.split()[0])
    finally: p.write_bytes(raw)
    base = ctl[k][1]; new = x if not isinstance(x, list) else [l for l in x if l not in base]
    killed = (x != base) if not isinstance(x, list) else bool(new)
    err = "Parse Error" in t
    print(f"MUTANT {name} [{k}]: {'BUILD_ERROR' if err else 'KILLED' if killed else 'SURVIVED'} rc={rc} {new if not isinstance(new, list) else [l[:200] for l in new[:2]]}", flush=True)
print("MUTANTS DONE")
