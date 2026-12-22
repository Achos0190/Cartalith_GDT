"""Mutants of the fixes to FX-08b's six faults, and the ten that the check of 2026-12-22 found no builder's probe held.

Shell mutants replace a literal in the PROJECT COPY (`C:/cw/fx08_run`) and put it back; engine mutants sit in one library behind the
environment variable FX08_MUT, the sources are put back in a `finally`, and the library is built again at the end. KILLED: a check
failed. usage: python -I mutants.py shell|engine|win <out file> [name ...]"""
import io, os, re, shutil, subprocess, sys
R = "C:/cw/fx08_run/cartalith-native/godot-project/"; S = "C:/cw/fx08/cartalith-native/crates/"; BASH = "C:/Program Files/Git/bin/bash.exe"
A, B, W, C, N, J = "shell/app.gd", "shell/engine_bridge.gd", "shell/workspaces/world_workspace.gd", "shell/regenerate_cards.gd", "shell/new_world_dialog.gd", "shell/journey_planner_view.gd"
V, I, L, Y = "shell/workspaces/civilization_workspace.gd", "shell/workspaces/infrastructure_workspace.gd", "shell/llm_assistant_window.gd", "shell/city_viewer_window.gd"
SHELL = {
    # the check's own, that no builder's probe held
    "recents_unasked": (A, "	if bridge.regenerate_held() and not await _may_lose_waiting_work(path):\n		return false\n	return await _load_project(path)", "	return await _load_project(path)", "fail"),
    "open_draft_forgotten": (I, "	if bridge.last_run_kept:\n		if bridge.has_world:", "	if false:\n		if bridge.has_world:", "begun"),
    "list_opens_each_time": (A, "		_waiting_seen[str(r)] = true\n", "		pass\n", "waiting"),
    "drafts_do_not_turn": (A, "			ws.turn_drafts(turn)\n", "			pass\n", "begun"),
    "river_and_sea_added": (Y, "if maxf(river, sea) < DRAWN_FIT_SHOWN", "if river + sea < DRAWN_FIT_SHOWN", "@river"),
    "judged_without_the_edge": (Y, "_water_shows(_padded(grown), layout)", "_water_shows(grown, layout)", "@river"),
    "three_sides_only": (Y, "	for i in 4:\n		var got := Geometry2D", "	for i in 3:\n		var got := Geometry2D", "@river"),
    # the six faults
    "f2_sync_last": (N, "	_sync_from_engine()\n	_set_spin(seed_input, float(world_seed))\n", "	_sync_from_engine.call_deferred()\n	_set_spin(seed_input, float(world_seed))\n", "shape"),
    "f3_shell_work_not_added": (W, '		plan["kept"] += app.own_work()   ## what only the shell holds goes with the world too\n', "		pass\n", "unsaid"),
    "f3_begun_conflict_uncounted": (V, "	return not _conflict_points.is_empty()\n", "	return false\n", "unsaid"),
    "f4_hand_edits_asked": (L, "Your own work is kept; you are asked first if something cannot be.", "If you have hand edits, you are asked first.", "words"),
    "f6_nested_not_told": (V, "	_infra.turn_drafts(turn)\n", "", "begun"),
    "f6_conflict_not_turned": (V, "	_conflict_points = turn.call(_conflict_points)\n", "", "begun"),
    "f6_line_not_drawn_again": (V, "	_draw_begun.call_deferred()\n", "", "begun"),
    "stops_dropped": (J, "_clear_stops(bridge.last_run_kept)", "_clear_stops()", "begun"),
    "conflict_goes_to_another_world": (V, "	if bridge.world_epoch != _conflict_epoch and not bridge.last_run_kept:\n", "	if false:\n", "begun"),
}
G = S + "cartalith-godot/src/"
env = lambda n: f'std::env::var("FX08_MUT").is_ok_and(|m| m == "{n}")'
RB = G + "regen_bridge.rs"
ENGINE = {   # name: file, literal, replacement (MUT is the switch), what runs: a case, or >leg of the flow, or %unit test filter
    "map_pictures_not_refiled": (S + "cartalith-vault/src/links.rs", "Some(snapshot_key(&entity_key(kind, *moves.get(&id)?), radius))", "if MUT { return None; }\n            Some(snapshot_key(&entity_key(kind, *moves.get(&id)?), radius))", "%what_is_filed_under"),
    "live_tiles_stay": (G + "lib.rs", "            self.lod_worker.invalidate();\n            self.lod_worker.clear_seed();\n            self.atlas_clear();\n", "            if !MUT {\n                self.lod_worker.invalidate();\n                self.lod_worker.clear_seed();\n            }\n            self.atlas_clear();\n", "turndrawn"),
    "style_of_a_held_faction_not_copied": (G + "name_style_bridge.rs", "        self.held_civ().map(|c| c.faction_roster", "        self.held_civ().filter(|_| !MUT || self.civ.is_some()).map(|c| c.faction_roster", "turnstyles"),
    "f3_paint_draft_uncounted": (RB, 'out.push(("paint_draft", e.pending_stamps()));', 'out.push(("paint_draft", if MUT { 0 } else { e.pending_stamps() }));', ">unsaid"),
    "f3_border_draft_uncounted": (RB, "map_or(0, |t| t.territory_draft.len())", "map_or(0, |t| if MUT { 0 } else { t.territory_draft.len() })", ">unsaid"),
    "f3_begun_lines_uncounted": (RB, "usize::from(points.is_some_and(|p| !p.is_empty()))", "usize::from(!MUT && points.is_some_and(|p| !p.is_empty()))", ">unsaid"),
    "f3_label_locks_uncounted": (RB, '("label_locks", l.style.locks.len())', '("label_locks", if MUT { 0 } else { l.style.locks.len() })', ">unsaid"),
    "colour_marks_named": (RB, 'kept.retain(|r| r.0 != "colour_marks");', 'kept.retain(|r| MUT || r.0 != "colour_marks");', ">unsaid"),
    "f5_no_such_landmass": (RB, "        Some(EntityKind::Continent) => ", "        Some(EntityKind::Continent) if !MUT => ", "movednote"),
    "f5_no_such_province": (RB, "        Some(EntityKind::Province) => ", "        Some(EntityKind::Province) if !MUT => ", "movednote"),
}
WIN = {"cancel_in_a_rebuild_untold": ("shell/faction_roster_window.gd", "		roster_changed.emit.call_deferred()\n", "		pass\n", "_factioncolour_probe")}

def sh(*a, **k):
    return subprocess.run([BASH, *a], capture_output=True, text=True, encoding="utf-8", errors="replace", env=dict(os.environ, RAYON_NUM_THREADS="3", **k)).stdout
def bad_of(o, done):
    b = [l.strip()[:170] for l in o.splitlines() if re.search(r"FAIL\b|FAILED|SCRIPT ERROR|Parse Error", l) and "RESULT" not in l and "FAILURE(S)" not in l]
    return b if b or re.search(done, o) else ["did not finish"]
def run(what, **k):
    if what == "@river":
        return bad_of(sh("-c", "APPDATA=C:/cw/fx08_scr/pc C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path " + R + " _drawnriver_probe.tscn 2>&1"), "DRAWNRIVER RESULT")
    if what.startswith("%"):
        return bad_of(sh("-c", f"cd C:/cw/fx08/cartalith-native; CARGO_TARGET_DIR=C:/cw/fx08-target cargo test -p cartalith-vault -j 3 --lib -- {what[1:]} 2>&1", **k), "1 passed")
    if what.startswith("_"):
        out = subprocess.run([sys.executable, "C:/cw/fx08_scr/win1.py", what, "desktop"], capture_output=True, text=True, encoding="utf-8", errors="replace").stdout
        return bad_of(out, "RESULT")
    if what.startswith(">"):
        return bad_of(sh("C:/cw/fx08_hl.sh", "mut", what[1:], **k), "FLOW RESULT")
    if what in ("turndrawn", "turnstyles", "movednote"):
        return bad_of(sh("C:/cw/fx08_cases.sh", "m", what, **k), "regenkeep cases:")
    return bad_of(sh("C:/cw/fx08_hl.sh", "mut", what, **k), "FLOW RESULT")

mode, out, names = sys.argv[1], sys.argv[2], sys.argv[3:]
f = io.open(out, "a", encoding="utf-8", newline="\n")
def say(t): print(t, flush=True); f.write(t + "\n"); f.flush()
def verdict(n, what, bad): say(f"{n} {'KILLED' if bad else 'SURVIVED'} | {what.strip('>@%')} | {(bad or ['-'])[0]}")
T = {"shell": SHELL, "win": WIN, "engine": ENGINE}[mode]
if not names:
    for w in sorted({v[3] for v in T.values()}):
        if w.startswith("%"): continue
        b = run(w); say(f"control {w.strip('>@')} {'green' if not b else 'RED ' + str(b[:3])}")
if mode != "engine":
    for n, (file, a, b, what) in T.items():
        if names and n not in names: continue
        p = R + file; raw = io.open(p, encoding="utf-8", newline="").read(); nl = "\r\n" if "\r\n" in raw else "\n"
        a, b = a.replace("\n", nl), b.replace("\n", nl)
        if raw.count(a) != 1: say(f"{n} LITERAL_NOT_ONCE {raw.count(a)}"); continue
        try:
            io.open(p, "w", encoding="utf-8", newline="").write(raw.replace(a, b)); verdict(n, what, run(what))
        finally: io.open(p, "w", encoding="utf-8", newline="").write(raw)
else:
    kept = {v[0]: io.open(v[0], encoding="utf-8", newline="").read() for v in T.values()}
    try:
        new = dict(kept)
        for n, (file, a, b, _) in T.items():
            nl = "\r\n" if "\r\n" in kept[file] else "\n"; a, b = a.replace("\n", nl), b.replace("MUT", env(n)).replace("\n", nl)
            assert new[file].count(a) == 1, (n, new[file].count(a)); new[file] = new[file].replace(a, b)
        for file, t in new.items(): io.open(file, "w", encoding="utf-8", newline="").write(t)
        built = sh("C:/cw/fx08_b.sh")
        if "BUILD_ERROR" in built: say(built); sys.exit(1)
        for n, (*_, what) in T.items():
            if not names or n in names: verdict(n, what, run(what, FX08_MUT=n))
    finally:
        for file, t in kept.items(): io.open(file, "w", encoding="utf-8", newline="").write(t)
        print("library built again:", sh("C:/cw/fx08_b.sh") or "ok")
