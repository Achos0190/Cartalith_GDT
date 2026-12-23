"""FX-08c's mutants: each replaces one literal in the PROJECT COPY and puts it back; KILLED = a check of the flow probe failed.
usage: python -I mutants.py <out file> [name ...]   Headless: every check here is logic; the windowed runs are the gate's."""
import re, subprocess, sys
R = "C:/cw/f8c_mut/cartalith-native/godot-project/"; D, A, S, C, B, V, W, G = "shell/right_dock.gd", "shell/app.gd", "shell/dcc_shell.gd", "shell/regenerate_cards.gd", "shell/engine_bridge.gd", "shell/viewport_host.gd", "shell/view3d.gd", "shell/workspaces/world_workspace.gd"
M = {   # name: file, literal, replacement, form (w: in a window), and the legs when not waiting,beside
    "list_over_the_map_again": (A, "	right_dock_ctrl.open_waiting_list()\n", "	right_dock_ctrl.open_waiting_list()\n	RegenerateCards._show(RegenerateCards._card(self, \"Waiting list\", DccWidgets.MODAL_CONFIRM), self)\n", "desktop"),
    "phone_sheet_over_the_map": (S, "	if DccTheme.is_phone():\n		_right_sheet_peek_dp = peek_dp\n", "	if DccTheme.is_phone():\n		peek = false\n", "phone393"),
    "selection_takes_the_phone_sheet": (D, "	if _waiting_on:   # FX-08c: the list keeps", "	if false:   # FX-08c: the list keeps", "phone393"),
    "chips_close_the_phone_list": (A, "element_chips.visible and not right_dock_ctrl.waiting_list_open()", "element_chips.visible", "phone393"),
    "row_raised_stays_raised": (S, "	if _phone and not _landscape and _right_sheet_open and not _right_sheet_peek:\n", "	if false:\n", "phone393"),
    "place_under_the_sheet": (D, "		free.end.y = minf(free.end.y, dock.position.y)\n", "		pass\n", "phone393"),
    "no_ring": (D, "		app.viewport.tool_overlay.set_place_ring(at)\n", "		pass\n", "desktop"),
    "ring_stays": (D, "	_waiting_on = false\n	_forget_waiting_marks()\n", "	_waiting_on = false\n", "desktop"),
    "collapsed_dock_shows_two": (S, "		get(\"right_dock_ctrl\").on_dock_toggled()\n", "		pass\n", "desktop"),
    "tab_lost_to_a_reading": (D, "	if _tab == TAB_WAITING:\n		return TAB_WAITING if _waiting_on else TAB_INSPECT\n", "	if _tab != TAB_WAITING:\n		_waiting_on = false\n	if _tab == TAB_WAITING:\n		return TAB_WAITING if _waiting_on else TAB_INSPECT\n", "desktop"),
    "list_stays_with_nothing": (A, "	if rows.is_empty():\n		right_dock_ctrl.close_waiting_list()\n", "	if rows.is_empty():\n", "desktop"),
    "refusal_unsaid": (D, "		_waiting_refused[id] = why\n", "		pass\n", "desktop"),
    "list_not_read_again": (D, "	bridge.waiting_changed.connect(_refresh_waiting)\n", "", "desktop"),
    "turned_phone_forgets": (D, "		if _waiting_on and app.phone_is_landscape() != _waiting_landscape:\n", "		if false:\n", "phone393"),
    "on_its_side_over_the_map": (S, "	right_dock.offset_left = -_phone_land_sheet_width()\n", "	right_dock.offset_left = -get_viewport_rect().size.x\n", "land"),
    "place_of_the_corner": (C, "return Vector2(float(d[\"x\"]), float(d[\"y\"])) if", "return Vector2.ZERO if", "desktop"),
    # after the check of 2026-12-23: its five survivors, and one or more for each fault
    "pin_not_let_go": (D, "		app._right_pin.button_pressed = false\n", "		pass\n", "tablet", "rest"),
    "refusals_of_the_old_world": (D, "	_waiting_refused.clear()\n", "	pass\n", "desktop", "rest"),
    "list_stays_in_another_world": (A, "			_waiting_seen.clear()\n			right_dock_ctrl.close_waiting_list()\n", "			_waiting_seen.clear()\n", "desktop", "rest"),
    "list_stays_after_a_failed_run": (D, "		if RegenerateCards.shown_rows(bridge.regenerate_unfitted()).is_empty():\n			close_waiting_list()\n", "", "desktop", "rest"),
    "phone_header_not_given_back": (D, "		_size_sheet_head(false)\n", "		pass\n", "phone393", "rest"),
    "icon_by_its_number": (B, "		own[\"at\"] = -1 if own[\"at\"] == index else own[\"at\"] - int(own[\"at\"] > index)\n", "		pass\n", "desktop", "marks"),
    "edits_not_heard": (D, "		if _waiting_on and _places_now() != _waiting_places:\n", "		if false:\n", "desktop", "marks"),
    "deleted_icon_not_found_again": (B, "		if shifted:\n			_find_unfitted_icons()\n", "		if shifted:\n			pass\n", "desktop", "marks"),
    "cell_makes_new": (C, "	said.erase(\"x\")\n", "", "desktop", "turned"),
    "ring_not_followed": (D, "		_choose_waiting(_waiting_chosen, _waiting_places[_waiting_chosen])\n", "		pass\n", "desktop", "marks"),
    "list_not_taken_along": (A, "		_app_memory[\"waiting\"] = right_dock_ctrl.export_waiting()\n", "", "tablet", "form"),
    "closed_list_named_as_tab": (D, "\"tab\": _waiting_prev_tab if _tab == TAB_WAITING else _tab}", "\"tab\": _tab}", "desktop", "form"),
    "turning_ends_the_list": (D, " and not _waiting_moving:\n", ":\n", "phone393"),
    "scroll_not_put_back": (D, "			_waiting_scroll.scroll_vertical = roundi(", "			var _none := roundi(", "phone393", "form"),
    "map_covers_the_sheet_too": (V, "		within if within.has_area() else Rect2", "		Rect2", "phone393", "small"),
    "left_dock_not_covered": (D, "		if app.left_dock.is_visible_in_tree():\n", "		if false:\n", "tablet", "small"),
    "pressable_behind_the_planner": (D, "_show_waiting_place if app.viewport.visible else Callable()", "_show_waiting_place", "tablet", "planner"),
    # after the check of the merged shell, 2026-12-23
    "move_taken_back_unheard": (B, "		else:\n			_follow_unfitted_icons()\n", "		else:\n			for own in _unfitted_icons.values(): own[\"at\"] = -1\n", "desktop", "marks"),
    "list_drifts": (D, "		return _waiting_held[0]\n", "		pass\n", "tablet", "form"),
    "camera_held_to_the_map": (W, "	_vcam.pivot_z += to.y - hit.z\n", "	_vcam.pivot_z += to.y - hit.z\n	_vcam._clamp_pivot()\n", "w:tablet", "threed"),
    "ring_in_the_picture": (A, "	viewport.show_place_ring(false)\n", "", "w:desktop", "picture"),
    "asked_during_the_run": (G, "	if bridge.generating:   # the run has the engine", "	if false:   # the run has the engine", "tablet", "making"),
    "camera_anchored": (V, "	_camera.size = size\n	resized.connect(_fit_camera)", "	_camera.set_anchors_preset(Control.PRESET_FULL_RECT)\n	#", "tablet", "form,small"),
}
names = [None if n == "control" else n for n in sys.argv[2:]] or [None, *M]
for n in names:
    f, a, b, form, *legs = M.get(n, (A, "", "", "desktop", "waiting,beside,marks,turned,form,small,planner,rest")); src = open(R + f, "rb").read()
    if n:
        s = src.decode().replace("\r\n", "\n"); assert s.count(a) == 1, (n, s.count(a)); open(R + f, "wb").write(s.replace(a, b).encode())
    try:
        o = subprocess.run(["C:/Program Files/Git/bin/bash.exe", "C:/cw/f8c_scr/flow.sh", form[2:] if form.startswith("w:") else "none:" + form, "mut", legs[0] if legs else "waiting,beside"], capture_output=True, text=True, encoding="utf-8", errors="replace").stdout
    finally:
        open(R + f, "wb").write(src)
    red = [l[:170] for l in o.splitlines() if re.search("FLOW FAIL|SCRIPT ERROR", l)]
    word = "BUILD_ERROR" if "Parse Error" in o or "FLOW form" not in o else ("KILLED" if red or "FLOW RESULT" not in o else "SURVIVED")
    line = f"{n or 'CONTROL'} ({form}): {('GREEN' if word == 'SURVIVED' else 'RED') if not n else word}  {len(red)} red; {red[0] if red else ''}"
    print(line, flush=True); open(sys.argv[1], "a", encoding="utf-8").write(line + "\n")
