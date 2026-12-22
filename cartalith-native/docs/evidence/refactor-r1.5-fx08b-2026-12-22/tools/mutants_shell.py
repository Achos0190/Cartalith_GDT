"""Mutants of the shell side of FX-08b: each literal is replaced in the PROJECT COPY (never in the worktree), the flow probe
runs headless over the legs named, and the file is put back. KILLED: a check failed. Control first, and it must be green.

usage: python -I mutants_shell.py <out file> [name ...]     needs C:/cw/fx08_hl.sh (`headless.sh` here) and an idle copy"""
import io, subprocess, sys
R = "C:/cw/fx08_run/cartalith-native/godot-project/shell/"
B, A, W, C, N, J, D = "engine_bridge.gd", "app.gd", "workspaces/world_workspace.gd", "regenerate_cards.gd", "new_world_dialog.gd", "journey_planner_view.gd", "right_dock.gd"
M = {
    "plain_generate": (B, "	if keep:\n		ok = world_gen.regenerate_sized", "	if keep and false:\n		ok = world_gen.regenerate_sized", "same"),
    "locked_at_its_own_seed": (B, '	return not bool(regenerate_plan().get("ok", false))\n', "	return true\n", "same"),
    "never_locked": (B, '	return not bool(regenerate_plan().get("ok", false))\n', "	return false\n", "other"),
    "planner_forgets": (J, "			if bridge.last_run_kept:\n				_restore_from_engine()", "			if false:\n				_restore_from_engine()", "same"),
    "measurements_dropped": (D, "		if ok and not bridge.last_run_kept:\n", "		if ok:\n", "same"),
    "measurements_dropped_on_failure": (D, "		if not bridge.has_world and not bridge.regenerate_held():\n", "		if not bridge.has_world:\n", "fail"),
    "bookmarks_dropped": (A, "		if ok and not bridge.last_run_kept and not context_bookmarks", "		if ok and not context_bookmarks", "same"),
    "bookmarks_not_mapped_back": (A, "			b[\"id\"] = at.get(int(b[\"id\"]), b[\"id\"])\n", "			pass\n", "same"),
    "a_kind_without_words": (C, '	"recorded_years": ["recorded year", "recorded years"],\n', "", "same"),
    "nothing_asked": (C, "	if not (plan[\"lost\"] as Array).is_empty():\n		return true\n", "", "ask"),
    "count_not_said": (C, '"once" if n == 1 else "%d times" % n', '"once"', "ask"),
    "list_stays_shut": (A, "	if rows.any(func(r): return not _waiting_seen.has(str(r))):\n", "	if false:\n", "waiting"),
    "refusal_not_said": (C, "				refused[id] = why\n", "				pass\n", "waiting"),
    "button_not_kept_up": (C, "	bridge.waiting_changed.connect(watch.refresh)\n", "", "waiting"),
    "failure_not_seen": (B, '	_held = last_run_kept and bool(regenerate_plan(last_request).get("held", false))\n', "	_held = false\n", "fail"),
    "opens_without_asking": (A, "	if bridge.regenerate_held() and not await _may_lose_waiting_work(path):\n		return false\n	var ok: Variant", "	var ok: Variant", "fail"),
    "closes_without_asking": (A, "	return _quit_asked or not (bridge.has_world or bridge.regenerate_held())\n", "	return _quit_asked or not bridge.has_world\n", "fail"),
    "new_world_without_asking": (B, "	return regenerate_held() or (has_world and world_dirty)\n", "	return has_world and world_dirty\n", "fail"),
    "shell_points_stay": (B, '		world_turned.emit(int(r["offset"]))\n', "", "center"),
    "shared_points_turn_twice": (A, "		points = points.duplicate()\n", "", "center"),
    "turn_does_not_say": (C, '		"Settlements, roads and borders leave the map. They come back as you left them when you regenerate the world.",\n', "", "center"),
    "width_not_adopted": (N, "	_set_spin(width_input, km)\n	_adopted_km = km\n", "	_adopted_km = width_input.value\n", "old"),
    "reason_not_shown": (B, "		last_open_error = open_err\n", "", "old"),
    "older_project_not_told": (C, '			out.append(sentence(String(r["reason"])))\n', "			pass\n", "old"),
}
PHONE = {"card_too_wide": (C, "DccWidgets.MODAL_W if DccTheme.is_phone() else LIST_W", "LIST_W", "ask")}


def flow(legs, phone=False):
    form = ["--vp", "393x852", "--force-touch"] if phone else []
    o = subprocess.run(["C:/Program Files/Git/bin/bash.exe", "C:/cw/fx08_hl.sh", "mut", legs, *form], capture_output=True, text=True, encoding="utf-8").stdout
    bad = [l.split("  --")[0][10:] for l in o.splitlines() if l.startswith("FLOW FAIL")] + [l for l in o.splitlines() if "SCRIPT ERROR" in l]
    done = "FLOW RESULT" in o
    return bad if done or bad else ["did not finish"], done


out, names = sys.argv[1], sys.argv[2:]
rows = []
def say(t):
    print(t, flush=True); rows.append(t); io.open(out, "w", encoding="utf-8", newline="\n").write("\n".join(rows) + "\n")
if not names:
    bad, done = flow("same,ask,waiting,fail,center,other,old")
    say(f"control {'green' if done and not bad else 'RED ' + str(bad)}")
    bad, done = flow("ask", True)
    say(f"control, phone {'green' if done and not bad else 'RED ' + str(bad)}")
for name, (f, a, b, legs) in {**M, **PHONE}.items():
    if names and name not in names:
        continue
    src = io.open(R + f, encoding="utf-8", newline="").read()
    if "\r\n" in src:
        a, b = a.replace("\n", "\r\n"), b.replace("\n", "\r\n")
    if src.count(a) != 1:
        say(f"{name} LITERAL_NOT_ONCE {src.count(a)}"); continue
    try:
        io.open(R + f, "w", encoding="utf-8", newline="").write(src.replace(a, b))
        bad, done = flow(legs, name in PHONE)
    finally:
        io.open(R + f, "w", encoding="utf-8", newline="").write(src)
    parse = [x for x in bad if "Parse Error" in x or "Compile Error" in x]
    say(f"{name} {'BUILD_ERROR' if parse else 'KILLED' if bad else 'SURVIVED'} | {legs} | {(bad or ['-'])[0][:150]}")
