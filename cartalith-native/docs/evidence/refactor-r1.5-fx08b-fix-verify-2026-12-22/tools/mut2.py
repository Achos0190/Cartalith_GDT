"""The checker's own mutants: each literal is replaced in MY project copy (`C:/cw/s3v_run`), the probe named runs, the file is put
back. KILLED: a check of the BUILDER's probe went red. MINE: only the checker's legs saw it. usage: python mut.py <out> [names]"""
import io, subprocess, sys, pathlib, re
R = "C:/cw/s3v_run/cartalith-native/godot-project/"; S = "C:/cw/s3v_scr/"
A, B, C, I, M, V = "shell/app.gd", "shell/engine_bridge.gd", "shell/workspaces/civilization_workspace.gd", "shell/workspaces/infrastructure_workspace.gd", "map_overlay.gd", "shell/city_viewer_window.gd"
hl = lambda scene, *a: ("hl", scene, a); w = lambda scene, form, *a: ("win", scene, form, a)
F = ["--vp", "1600x900", "--out", "@S/out", "--fixtures", "C:/cw/fx08/cartalith-native/crates", "--damaged", S + "no_height.ctl", "--legs"]
flow = lambda legs: hl("_regenflow_probe.tscn", *F, legs); mine = lambda legs: hl("_s3v_probe.tscn", *F, legs)
J, N = "shell/journey_planner_view.gd", "shell/new_world_dialog.gd"
ur = ("win", "_llmundoregen_probe", "none", ())
KEEP = "		ok = world_gen.regenerate_sized(seed_value, width_km, grid_w, grid_h) == true\n"
ALL = {
 "a_picked_stop_keeps_its_old_row": (J, '			d["index"] = towns.find_custom(', '			d["was"] = towns.find_custom(', [flow("begun")]),
 "conflict_world_not_noted": (C, "	_conflict_epoch = bridge.world_epoch\n", "", [flow("begun")]),
 "lock_not_told_after_an_open": (N, "	_adopted_shown = width_input.value\n	bridge.generate_lock_changed.emit()\n", "	_adopted_shown = width_input.value\n", [flow("shape,other,old")]),
 "UR_a_road_goes": (B, KEEP, KEEP + '		world_gen.way_delete("generated", 0)\n', [ur]),
 # On the main thread, after the run: on the worker the engine answers no settlements, and the same edit there did nothing.
 "UR_a_town_grows_by_one": (B, "	## Asked of the engine too: after a run that died", '	if last_run_kept:\n		world_gen.civ_edit_settlement(0, {"population": int(world_gen.get_settlements()[0]["population"]) + 1})\n	## Asked of the engine too: after a run that died', [ur]),
}
def run(j):
    if j[0] == "hl":
        subprocess.run(["C:/Program Files/Git/bin/bash.exe", S + "hl.sh", "mut", j[1], *j[2]]); log = S + "hl_mut/run.log"
    else:
        subprocess.run([sys.executable, S + "win.py", "mut", j[1], j[2], "900", *j[3]], capture_output=True); log = S + "w_mut/run.log"
    t = io.open(log, encoding="utf-8", errors="replace").read()
    t = "\n".join(l for l in t.splitlines() if 'floor lets go' not in l)
    bad = [l[:200] for l in t.splitlines() if re.search(r"FAIL\b(?!S)|SCRIPT ERROR|Parse Error", l) and not re.search(r"RESULT|0 FAIL|fails=0", l)]
    return bad, bool(re.search(r"RESULT|----", t))
out, names = sys.argv[1], sys.argv[2:] or list(ALL)
f = io.open(out, "a", encoding="utf-8", newline="\n")
for n in names:
    file, a, b, jobs = ALL[n]; p = pathlib.Path(R + file); raw = p.read_bytes(); t = raw.decode("utf-8").replace("\r\n", "\n")
    if t.count(a) != 1: f.write(f"{n} NOT APPLIED {t.count(a)}\n"); f.flush(); continue
    try:
        p.write_bytes(t.replace(a, b).encode("utf-8"))
        for j in jobs:
            bad, done = run(j)
            f.write(f"{n} | {j[1]} {j[2][-1] if j[0]=='hl' and j[2] else ''} | {'RED ' + str(len(bad)) if bad else ('green (SURVIVES)' if done else 'DID NOT FINISH')} | {bad[0] if bad else ''}\n"); f.flush()
    finally: p.write_bytes(raw)
