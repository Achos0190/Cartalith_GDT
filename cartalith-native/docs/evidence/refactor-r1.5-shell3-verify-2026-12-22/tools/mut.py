"""The checker's own mutants: each literal is replaced in MY project copy (`C:/cw/s3v_run`), the probe named runs, the file is put
back. KILLED: a check of the BUILDER's probe went red. MINE: only the checker's legs saw it. usage: python mut.py <out> [names]"""
import io, subprocess, sys, pathlib, re
R = "C:/cw/s3v_run/cartalith-native/godot-project/"; S = "C:/cw/s3v_scr/"
A, B, C, I, M, V = "shell/app.gd", "shell/engine_bridge.gd", "shell/workspaces/civilization_workspace.gd", "shell/workspaces/infrastructure_workspace.gd", "map_overlay.gd", "shell/city_viewer_window.gd"
hl = lambda scene, *a: ("hl", scene, a); w = lambda scene, form, *a: ("win", scene, form, a)
F = ["--vp", "1600x900", "--out", "@S/out", "--fixtures", "C:/cw/fx08/cartalith-native/crates", "--damaged", S + "no_height.ctl", "--legs"]
flow = lambda legs: hl("_regenflow_probe.tscn", *F, legs); mine = lambda legs: hl("_s3v_probe.tscn", *F, legs)
ALL = {
 "recents_unasked": (A, "	if bridge.regenerate_held() and not await _may_lose_waiting_work(path):\n		return false\n	return await _load_project(path)", "	return await _load_project(path)", [flow("same,fail"), mine("leave")]),
 "import_unasked": (A, "	if bridge.regenerate_held():\n		var import := go", "	if false:\n		var import := go", [flow("same,fail")]),
 "create_keeps_too": (B, "last_run_kept = not new_world and bool(", "last_run_kept = bool(", [flow("same,ask,waiting,fail,center,other,old"), mine("existwait,leave")]),
 "open_draft_forgotten": (I, "	if bridge.last_run_kept:\n		if bridge.has_world:", "	if false:\n		if bridge.has_world:", [flow("same,ask,waiting,fail,center,other,old")]),
 "waiting_not_said_on_open": (A, "			notes.append(waiting)\n", "			pass\n", [flow("waiting")]),
 "list_opens_each_time": (A, "		_waiting_seen[str(r)] = true\n", "		pass\n", [flow("same,ask,waiting,fail,center,other,old")]),
 "drafts_do_not_turn": (A, "			ws.turn_drafts(turn)\n", "			pass\n", [flow("center")]),
 "roads_ignore_the_filter": (M, "		if _tl_absent(way):   ##", "		if false:   ##", [w("_existonly_probe", "desktop"), w("_tlpins_probe", "desktop")]),
 "drag_leaves_the_pins": (C, "	app.viewport.territory_view.texture = bridge.territory_texture()\n	app.viewport.refresh_faction_colors()\n", "	app.viewport.territory_view.texture = bridge.territory_texture()\n", [w("_factioncolour_probe", "desktop")]),
 "cancel_in_a_rebuild_untold": ("shell/faction_roster_window.gd", "		roster_changed.emit.call_deferred()\n", "		pass\n", [w("_factioncolour_probe", "desktop")]),
 "river_and_sea_added": (V, "if maxf(river, sea) < DRAWN_FIT_SHOWN", "if river + sea < DRAWN_FIT_SHOWN", [hl("_drawnriver_probe.tscn")]),
 "judged_without_the_edge": (V, "_water_shows(_padded(grown), layout)", "_water_shows(grown, layout)", [hl("_drawnriver_probe.tscn")]),
 "three_sides_only": (V, "	for i in 4:\n		var got := Geometry2D", "	for i in 3:\n		var got := Geometry2D", [hl("_drawnriver_probe.tscn")]),
}
def run(j):
    if j[0] == "hl":
        subprocess.run(["C:/Program Files/Git/bin/bash.exe", S + "hl.sh", "mut", j[1], *j[2]]); log = S + "hl_mut/run.log"
    else:
        subprocess.run([sys.executable, S + "win.py", "mut", j[1], j[2], "900", *j[3]], capture_output=True); log = S + "w_mut/run.log"
    t = io.open(log, encoding="utf-8", errors="replace").read()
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
