extends RefCounted
## Shell batch B (2026-11-23), row "`MOUSE_FILTER_STOP` controls over scrollers: triage which ones block a touch scroll"
## (`ANDROID_UI_SPEC.md` section 1, "A fourth mechanism"). Touch forms only (phone, tablet).
## Boots a small world, then in each named state (the three domains' docks or sheets, and the Asset library, the Vault and the
## Preferences-style windows that open) it walks every visible Control, takes those with `mouse_filter == STOP` that sit inside a
## vertical scroller that can scroll, groups them by class + script, and for each group MEASURES a real drag that starts on one
## or two of its members: a drag that moves the scroller is "passes the drag"; one that moves it 0 px is "blocks".
## A control that consumes a drag on purpose (a slider, a text field, a list that scrolls itself) is reported with its reason, not
## counted as a block. The positive control is a plain `Control` in a scroller the drive adds itself (STOP, no handler): it must
## block until `DccWidgets.touch_passive()` has run on it.
## Run: `python C:/cw/shellB_run.py phone|tablet res://tools/shell_batch_b_census_drive.gd <out>`.
## Every line `CENSUS group ...` is a measurement; a line starting `FAIL` fails the run (the controls this batch fixed).

const ContextModules := preload("res://shell/context_modules.gd")

var _fails := 0
var _app: Node
var _groups := {}   ## key -> {count, tested, moved, blocked, example}
var _st_tested := {}   ## state -> controls measured in it (the 2026-12-01 states' positive control: a state that measured nothing is a FAIL)
var _census_states := []   ## every state name `_census()` was called with, in order
var _st_blocked := {}   ## state -> measured controls that blocked the drag (each of the 2026-12-01 states must hold 0)
var _win_states := {}   ## control class -> {state name -> true}: the WINDOWS (not the docks) a control of that class was measured in


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(ctx, t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
		return e
	return {}


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := _find(ctx, t)
		if not e.is_empty():
			return e
		await ctx.wait(0.25)
	return {}


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


## The nearest ScrollContainer above `c` that can scroll vertically right now, or null.
func _scroller(c: Control) -> ScrollContainer:
	var p := c.get_parent()
	while p != null:
		if p is ScrollContainer:
			var sc := p as ScrollContainer
			if sc.vertical_scroll_mode != ScrollContainer.SCROLL_MODE_DISABLED and sc.get_v_scroll_bar().max_value > sc.get_v_scroll_bar().page + 40.0:
				return sc
		p = p.get_parent()
	return null


func _walk(n: Node, out: Array) -> void:
	for ch in n.get_children(true):
		if not is_instance_valid(ch):
			continue
		if ch is Control:
			out.append(ch)
		_walk(ch, out)


## Why a STOP control is allowed to keep a vertical drag, or "" when it is not.
func _owns_drag(c: Control) -> String:
	if c is ScrollBar:
		return "scrollbar"
	if c is TextEdit:
		return "multi-line text (its own touch scroll)"
	if c is ItemList or c is Tree:
		return "list"
	if c is ScrollBar:
		return "scrollbar"
	if c is ScrollContainer:
		return "scroller"
	## Owner decision (this row): `ramp_bar.gd` owns its drag on purpose (a colour-ramp editor: a drag moves a stop).
	if c.get_script() != null and (c.get_script() as Script).resource_path.get_file() == "ramp_bar.gd":
		return "ramp_bar.gd, on purpose"
	if c is RichTextLabel and (c as RichTextLabel).scroll_active and not (c as RichTextLabel).fit_content:
		return "scrolling text"
	return ""


func _key(c: Control) -> String:
	var s: Script = c.get_script() as Script
	return "%s|%s" % [c.get_class(), s.resource_path.get_file() if s != null else "-"]


## A finger the way the engine delivers it with `emulate_mouse_from_touch` on: the touch event AND its emulated mouse event (the
## shared touch scroll reads `InputEventScreenTouch` / `InputEventScreenDrag`; a mouse-only drag would measure the wrong thing).
func _finger(ctx, at: Vector2, kind: String, rel: Vector2 = Vector2.ZERO) -> void:
	var vp := _app.get_viewport()
	if kind == "move":
		var d := InputEventScreenDrag.new()
		d.index = 0
		d.position = at
		d.relative = rel
		vp.push_input(d)
		DriveCtx._motion(ctx, at)
		return
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.position = at
	t.pressed = kind == "down"
	vp.push_input(t)
	DriveCtx._button(ctx, at, kind == "down")


## A drag of 120 px down from the centre of `c`; the scroller's movement in px.
func _drag(ctx, c: Control, sc: ScrollContainer, dir: float = 1.0) -> float:
	var at := DriveCtx.rect_of(c).get_center()
	var before := sc.scroll_vertical
	DriveCtx._motion(ctx, at)
	await DriveCtx._frames(ctx, 2)
	_finger(ctx, at, "down")
	await DriveCtx._frames(ctx, 2)
	for i in 8:
		_finger(ctx, at + Vector2(0, dir * 15.0 * float(i + 1)), "move", Vector2(0, dir * 15.0))
		await DriveCtx._frames(ctx, 1)
	_finger(ctx, at + Vector2(0, dir * 120.0), "up")
	await DriveCtx._frames(ctx, 4)
	return absf(float(sc.scroll_vertical - before))


## The Window that takes input right now: an open embedded dialog is modal over the main window (a press on a dock control
## under it is dropped, which read as "blocks" for every dock control in every window state until 2026-11-29). The focused
## visible Window if one has focus, else the last visible one, else the root.
func _active_window() -> Window:
	var wins := _visible_windows()
	if wins.is_empty():
		return _app.get_tree().root
	for w in wins:
		if (w as Window).has_focus():
			return w
	return wins[wins.size() - 1]


func _census(ctx, state: String) -> void:
	_census_states.append(state)
	await ctx.wait(0.6)
	var all := []
	_walk(_app.get_tree().root, all)
	var screen := Rect2(Vector2.ZERO, _app.get_viewport().get_visible_rect().size)
	var members := {}   ## key -> Array[Control]
	var n_stop := 0
	var active := _active_window()
	for c in all:
		if not is_instance_valid(c):
			continue
		var ctl := c as Control
		if ctl.mouse_filter != Control.MOUSE_FILTER_STOP or not ctl.is_visible_in_tree() or ctl.size.x < 4.0 or ctl.size.y < 4.0:
			continue
		var sc := _scroller(ctl)
		if sc == null or ctl.get_window() != active:
			continue
		n_stop += 1
		var k := _key(ctl)
		if not members.has(k):
			members[k] = []
		(members[k] as Array).append(ctl)
	ctx.log("CENSUS state %s: %d visible STOP controls inside a live vertical scroller, %d groups" % [state, n_stop, members.size()])
	for k in members:
		var list: Array = members[k]
		var g: Dictionary = _groups.get(k, {"count": 0, "tested": 0, "moved": 0, "blocked": 0, "example": "", "why": "", "states": ""})
		g["count"] = int(g["count"]) + list.size()
		g["states"] = (String(g["states"]) + "," + state) if String(g["states"]).find(state) < 0 else g["states"]
		var why := _owns_drag(list[0] as Control)
		g["why"] = why
		# measure up to 2 members that are fully on screen inside their scroller's own rect, once per state
		var tested := 0
		for ctl_v in list:
			if tested >= 2 or why != "":
				break
			if not is_instance_valid(ctl_v):
				continue
			var ctl := ctl_v as Control
			var sc := _scroller(ctl)
			if sc == null:
				continue
			## Bring the control into its scroller first (2026-11-29): the first census skipped every control that was below
			## the fold, which is how 434 HSliders and 36 LineEdits read "not on screen to measure". Then drag the way the
			## content has room to move: a finger down needs the scroller past 130 px, a finger up needs 130 px below it.
			sc.ensure_control_visible(ctl)
			await DriveCtx._frames(ctx, 3)
			var r := DriveCtx.rect_of(ctl)
			var vis := DriveCtx.rect_of(sc)
			if not (screen.encloses(r) and vis.encloses(r)):
				continue
			var room_up := float(sc.scroll_vertical)
			var room_down := sc.get_v_scroll_bar().max_value - sc.get_v_scroll_bar().page - float(sc.scroll_vertical)
			var dir := 1.0
			if room_up < 130.0 or r.get_center().y + 130.0 > screen.size.y:
				dir = -1.0
				if room_down < 130.0 or r.get_center().y - 130.0 < 0.0:
					continue
			var v0 := float((ctl as Range).value) if ctl is Range else 0.0
			DriveCtx._motion(ctx, r.get_center())
			await DriveCtx._frames(ctx, 2)
			var hov: Control = ctl.get_viewport().gui_get_hovered_control()
			## A control the press cannot reach (another control is on top of it at its centre: a sheet's stale row, a popup's
			## edge) is not a blocker of anything a finger can do there; it is skipped and named, never counted. The control
			## actually under the finger is measured on its own turn when it is a member of its own group (2026-12-01).
			if hov != null and not (hov == ctl or ctl.is_ancestor_of(hov)):
				ctx.log("CENSUS skip %s state %s: covered at its centre by %s" % [ctl.get_class(), state, hov.get_class()])
				continue
			var hov_s := "null" if hov == null else ("ctl" if (hov == ctl or ctl.is_ancestor_of(hov)) else hov.get_class() + ":" + str(hov.get_path()).get_slice("/", 3) + "/.../" + hov.name)
			var moved := await _drag(ctx, ctl, sc, dir)
			var edited: bool = ctl is Range and not is_equal_approx(float((ctl as Range).value), v0)
			## A text field must not keep the focus a scroll gave it (on a touch device that raises the keyboard over the
			## sheet being scrolled), and a plain tap on it must still focus it: both are measured, not assumed.
			if ctl is LineEdit:
				if ctl.has_focus():
					g["drag_focus"] = int(g.get("drag_focus", 0)) + 1
					ctl.release_focus()
				sc.ensure_control_visible(ctl)
				await DriveCtx._frames(ctx, 3)
				var tap_at := DriveCtx.rect_of(ctl).get_center()
				_finger(ctx, tap_at, "down")
				await DriveCtx._frames(ctx, 2)
				_finger(ctx, tap_at, "up")
				await DriveCtx._frames(ctx, 4)
				if ctl.has_focus():
					g["tap_focus"] = int(g.get("tap_focus", 0)) + 1
				ctl.release_focus()
			if edited:
				g["edited"] = int(g.get("edited", 0)) + 1
			tested += 1
			g["tested"] = int(g["tested"]) + 1
			_st_tested[state] = int(_st_tested.get(state, 0)) + 1
			if ctl.get_window() != _app.get_tree().root:
				var wk := ctl.get_class()
				if not _win_states.has(wk):
					_win_states[wk] = {}
				(_win_states[wk] as Dictionary)[state] = true
			ctx.log("CENSUS test %s%s state %s dir %d moved %d hov %s  %s" % [ctl.get_class(), "[" + _key(ctl) + "]", state, int(dir), int(moved), hov_s, str(ctl.get_path()).get_slice("/", 3) + "/.../" + str(ctl.get_parent().get_class()) + "/" + ctl.name])
			if moved > 4.0:
				g["moved"] = int(g["moved"]) + 1
			else:
				g["blocked"] = int(g["blocked"]) + 1
				_st_blocked[state] = int(_st_blocked.get(state, 0)) + 1
				ctx.log("CENSUS block %s state %s dir %d scroll %d room up %d down %d rect %s scroller %s script %s" % [ctl.get_class(), state, int(dir), sc.scroll_vertical, int(room_up), int(room_down), str(r), str(vis), str((ctl.get_script() as Script).get_instance_base_type() if ctl.get_script() != null else "-")])
				g["example"] = "%s (%s) in %s" % [ctl.get_path(), str(ctl.mouse_filter), state]
		_groups[k] = g


func _report(ctx) -> void:
	var keys := _groups.keys()
	keys.sort()
	for k in keys:
		var g: Dictionary = _groups[k]
		var verdict := "owns the drag (%s)" % String(g["why"]) if String(g["why"]) != "" else ("BLOCKS" if int(g["blocked"]) > 0 else ("passes" if int(g["tested"]) > 0 else "not on screen to measure"))
		ctx.log("CENSUS group %-44s x%-4d tested %d, scrolled %d, blocked %d, value edited %d, focused by the drag %d, focused by a tap %d  => %s  %s" % [k, int(g["count"]), int(g["tested"]), int(g["moved"]), int(g["blocked"]), int(g.get("edited", 0)), int(g.get("drag_focus", 0)), int(g.get("tap_focus", 0)), verdict, String(g["example"])])


## The measured guard of the fix: on the tablet a vertical drag that starts on a SpinBox in a window scrolls it and edits nothing.
func _guard_spinbox(ctx) -> void:
	var tested := 0
	var blocked := 0
	var edited := 0
	for k in _groups:
		if String(k).begins_with("SpinBox|"):
			tested += int(_groups[k]["tested"])
			blocked += int(_groups[k]["blocked"])
			edited += int(_groups[k].get("edited", 0))
	_check(ctx, "control: a SpinBox was measured (tablet)", tested >= 1, str(tested))
	_check(ctx, "T1 a drag that starts on a tablet window's SpinBox scrolls the window", tested >= 1 and blocked == 0, "tested %d blocked %d" % [tested, blocked])
	_check(ctx, "T1 ... and does not change the number", edited == 0, "edited %d" % edited)


## A stock ProgressBar is STOP, and `DccWidgets.touch_passive()` (what the shell's window walk calls on every control) turns it
## PASS so a drag that starts on it reaches the scroller. This is a state check, not a measured drag: the engine bubbles a touch
## drag past a non-STOP control (`_touchscroll_probe.gd` measures that for cards, rects and labels), and a bare-bones bed here did
## not scroll from synthetic events (the filler control scrolled 0 px too), so a measured drag from a ProgressBar was not obtainable.
func _progress_state(ctx) -> void:
	var sc := ScrollContainer.new()
	var pb := ProgressBar.new()
	sc.add_child(pb)
	_app.add_child(sc)
	var was_stop: bool = pb.mouse_filter == Control.MOUSE_FILTER_STOP
	var changed := DccWidgets.touch_passive(pb)
	_check(ctx, "control: a stock ProgressBar is STOP", was_stop)
	_check(ctx, "P1 touch_passive() turns a ProgressBar PASS", changed and pb.mouse_filter == Control.MOUSE_FILTER_PASS, "changed %s filter %d" % [str(changed), pb.mouse_filter])
	sc.queue_free()
	var left := 0
	for k in _groups:
		if String(k).begins_with("ProgressBar|"):
			left += int(_groups[k]["count"])
	_check(ctx, "P1 no STOP ProgressBar is left in any state the census visited", left == 0, str(left))


## Windows the first census (above) never opened, added 2026-11-29 for the row "Touch scroll, still blocking after shell batch B".
## Each is opened through the shell's own `open_*` entry (the call a menu row makes), censused, and every Window that became
## visible because of it is hidden again. Listed in `_EXTRA` so the report can name what was and was not reached; the planner
## (`open_journey_planner`, which swaps the main view) and the file pickers (`open_*_picker`, native dialogs) are NOT driven.
const _EXTRA := [
	["faction roster", "open_faction_roster", []],
	["world data", "open_world_data", []],
	["settlement types", "open_settlement_types", []],
	["generation info", "open_gen_info", []],
	["shortcuts", "open_shortcuts", []],
	["assistant settings", "open_assistant_settings", []],
	["quick bar window", "open_quick_bar_window", []],
	["places without notes", "open_places_without_notes", []],
	["name styles", "open_name_styles", []],
	["saved journeys", "open_saved_journeys", []],
	["conflicts list", "open_conflicts_list", []],
	["export dialog", "open_export_dialog", []],
	["storage locations", "open_storage_locations", []],
	["undo history", "open_undo_history", []],
	["credits", "open_credits", []],
	["about", "open_about", []],
	["vault browse", "open_vault_browse", []],
	["place editor", "open_place_editor", [0]],
	["city viewer", "open_city_viewer", [0]],
	["frozen towns report", "open_frozen_towns_report", [false]],
	["heightmap import", "open_heightmap_import", []],
]


func _visible_windows() -> Array:
	var out := []
	for w in _app.get_tree().root.find_children("*", "Window", true, false):
		if (w as Window).visible:
			out.append(w)
	return out


func _more_windows(ctx) -> void:
	for row in _EXTRA:
		var before := _visible_windows()
		var st := String(row[0])
		if not _app.has_method(String(row[1])):
			ctx.log("CENSUS window %s: SKIPPED, no %s on the shell" % [st, row[1]])
			continue
		_app.callv(String(row[1]), row[2])
		await ctx.wait(0.5)
		await _census(ctx, st)
		for w in _visible_windows():
			if not before.has(w):
				(w as Window).hide()
		await ctx.wait(0.3)
	# the Data manager has one page per route; the first census saw only the default page
	for rid in ["import_maps", "import_heightmap", "import_gis", "export_maps", "export_gis", "export_world", "sources_external", "val_check", "val_repair"]:
		_app.open_data_manager_route(rid)
		await _census(ctx, "data manager " + rid)
		_app.data_manager_window.hide()
		await ctx.wait(0.3)


## Two windows the drive builds itself, each holding a plain `LineEdit`, a plain `HSlider` and a plain `SpinBox` in a tall
## scroller (2026-11-29). The shell's own windows hold few of these inside a scroller that can scroll at 1700x1000, so the
## row's "measure sliders and spinboxes in at least two windows" would otherwise rest on whichever windows happen to overflow.
## A bed window goes through exactly what a shell window does: it is added to the app, so the tree's `node_added` hook queues
## the touch-scroll walk, and on the phone it takes the `phone_fit()` call every phone window makes for itself.
func _bed(ctx, label: String) -> void:
	var dlg := AcceptDialog.new()
	dlg.title = label
	var sc := ScrollContainer.new()
	sc.custom_minimum_size = Vector2(380, 260)
	sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	var vb := VBoxContainer.new()
	vb.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sc.add_child(vb)
	for i in 14:
		var gap := Control.new()
		gap.custom_minimum_size = Vector2(0, 60)
		gap.mouse_filter = Control.MOUSE_FILTER_IGNORE
		vb.add_child(gap)
		if i == 1:
			var le := LineEdit.new()
			le.text = "bed field"
			vb.add_child(le)
		elif i == 4:
			var hs := HSlider.new()
			hs.custom_minimum_size = Vector2(0, 44)
			vb.add_child(hs)
		elif i == 7:
			var sb := SpinBox.new()
			vb.add_child(sb)
	dlg.add_child(sc)
	_app.add_child(dlg)
	if DccTheme.is_phone():
		_app.phone_fit(dlg, 1.0)
	dlg.popup_centered(Vector2i(420, 340))
	await ctx.wait(0.4)
	await ctx.capture(label.replace(" ", "_"))   # the frame to open: the bed before the drags, its three controls in a tall scroller
	await _census(ctx, label)
	await ctx.capture(label.replace(" ", "_") + "_after")   # ... and after: scrolled, no field left focused over the scroll
	dlg.queue_free()
	await ctx.wait(0.3)


## The measured guards of this row's fixes. Each needs its own positive control (something was measured) so an empty census
## cannot pass.
func _guard_row(ctx) -> void:
	var le := [0, 0, 0, 0]   # tested, blocked, focused by the drag, focused by a tap
	var hs := [0, 0, 0]      # tested, blocked, edited
	var pc_blocked := 0
	for k in _groups:
		var g: Dictionary = _groups[k]
		if String(k).begins_with("LineEdit|"):
			le[0] += int(g["tested"])
			le[1] += int(g["blocked"])
			le[2] += int(g.get("drag_focus", 0))
			le[3] += int(g.get("tap_focus", 0))
		elif String(k).begins_with("HSlider|"):
			hs[0] += int(g["tested"])
			hs[1] += int(g["blocked"])
			hs[2] += int(g.get("edited", 0))
		elif String(k).begins_with("PanelContainer|"):
			pc_blocked += int(g["blocked"])
	_check(ctx, "control: LineEdits were measured", le[0] >= 2, str(le[0]))
	_check(ctx, "L1 a drag that starts on a LineEdit scrolls its scroller", le[0] >= 2 and le[1] == 0, "tested %d blocked %d" % [le[0], le[1]])
	_check(ctx, "L1 ... and does not leave the field focused (no keyboard over the scroll)", le[2] == 0, "focused %d" % le[2])
	_check(ctx, "L1 ... while a tap on it still focuses it", le[3] == le[0], "tapped-focus %d of %d" % [le[3], le[0]])
	_check(ctx, "control: HSliders were measured", hs[0] >= 2, str(hs[0]))
	_check(ctx, "S1 a drag that starts on an HSlider scrolls its scroller and edits no value", hs[0] >= 2 and hs[1] == 0 and hs[2] == 0, "tested %d blocked %d edited %d" % [hs[0], hs[1], hs[2]])
	_check(ctx, "F1 no file-list row (PanelContainer) blocks a drag", pc_blocked == 0, str(pc_blocked))
	for cls in ["LineEdit", "HSlider", "SpinBox"]:
		var n: int = (_win_states.get(cls, {}) as Dictionary).size()
		_check(ctx, "control: %s measured in at least two windows" % cls, n >= 2, "%d: %s" % [n, str((_win_states.get(cls, {}) as Dictionary).keys())])

## 2026-12-01 (row "Touch scroll census coverage"): the states the first three censuses never reached. Each state name starts with
## `X:` so `_guard_states()` can demand two things of every one of them: it measured at least one control (an empty state is a
## FAIL, never a pass), and no measured control blocked the drag.
const _X := "X: "

## The Journey planner, on the touch forms the view SWAP (the tablet's `civilization/planner` mode, the phone's STORY tab): two
## settlements committed as a real route through the planner's own `commit_waypoints()`, opened with
## `open_journey_planner_with_route()`, so the stage list, the inspector and the matrix are built over a real plan. The desktop
## window is NOT driven: `planner_in_window()` is true only on the pointer form, which has no finger to block.
func _planner_state(ctx) -> void:
	var sets: Array = _app.bridge.settlements()
	var pair := []
	for i in sets.size():
		for j in range(i + 1, sets.size()):
			var a: Dictionary = sets[i]
			var b: Dictionary = sets[j]
			var d := Vector2(float(a["x"]), float(a["y"])).distance_to(Vector2(float(b["x"]), float(b["y"])))
			if d > 12.0 and d < 120.0:
				var idx: int = _app.journey_planner_view.commit_waypoints([{"x": float(a["x"]) + 0.5, "y": float(a["y"]) + 0.5}, {"x": float(b["x"]) + 0.5, "y": float(b["y"]) + 0.5}])
				if idx >= 0:
					pair = [i, j, idx]
					break
		if not pair.is_empty():
			break
	_check(ctx, "control: a route was committed for the planner", not pair.is_empty(), "settlements %d" % sets.size())
	if pair.is_empty():
		return
	_app.open_journey_planner_with_route(int(pair[2]))
	await ctx.wait(2.0)
	await ctx.capture("planner")
	await _census(ctx, _X + "journey planner")
	## The phone raises the planner's party form as the left sheet over the centre panel (route map, stages, inspector), whose
	## controls were all "covered" until the sheet is closed: close it and measure what was underneath.
	if DccTheme.is_phone():
		_app._set_sheet_open("left", false)
		await ctx.wait(0.6)
		await ctx.capture("planner_centre")
		await _census(ctx, _X + "journey planner centre")
	_app.arm_tool("inspect")
	await ctx.wait(0.5)


## The Context panel's tabs, on the selection of a settlement: the three core tabs and every module tab the subject fits, each
## shown through `open_context_tab()` (the call the dock's tab strip and Window menu make). On the phone the panel is the right
## sheet, closed again after each so the next tab opens fresh.
func _context_states(ctx, phone: bool) -> void:
	_app.select("settlement", 0)
	await ctx.wait(0.6)
	var keys: Array = ["inspect", "note", "ask"]
	for sp in ContextModules.SPECS:
		if ContextModules.fits(String(sp["key"]), {"kind": "settlement", "id": 0}):
			keys.append(String(sp["key"]))
	for k in keys:
		if not _app.open_context_tab(String(k)):
			ctx.log("CENSUS state context tab %s: SKIPPED, open_context_tab refused" % k)
			continue
		await ctx.wait(0.6)
		await _census(ctx, _X + "context tab " + String(k))
		_close_extra_windows([])
		if phone:
			_app.phone_hide_right_sheet()
		await ctx.wait(0.3)


## Every tab of the windows that keep several pages, past the one a plain open shows (World data, the Faction roster, the Place
## editor), each opened on that tab through the window's own entry.
func _tab_states(ctx) -> void:
	_app.open_world_data()
	var titles := []
	var tc: TabContainer = _app.world_data_window._tabs
	for i in tc.get_tab_count():
		titles.append(tc.get_tab_title(i))
	_app.world_data_window.hide()
	for t in titles:
		_app.open_world_data(String(t))
		await _census(ctx, _X + "world data " + String(t))
		_app.world_data_window.hide()
		await ctx.wait(0.3)
	for t in _app.faction_roster_window.TAB_IDS:
		_app.open_faction_roster(0, String(t))
		await _census(ctx, _X + "faction roster " + String(t))
		_app.faction_roster_window.hide()
		await ctx.wait(0.3)
	for t in _app.place_editor_window.TAB_ORDER:
		_app.place_editor_window.open_for_tab(0, String(t))
		await _census(ctx, _X + "place editor " + String(t))
		_app.place_editor_window.hide()
		await ctx.wait(0.3)


## Hides every visible Window that is not in `keep` (and not the root), so the next state measures its own window.
func _close_extra_windows(keep: Array) -> void:
	for w in _visible_windows():
		if not keep.has(w):
			(w as Window).hide()


## The demanded result of the 2026-12-01 states: each measured something, none blocked.
func _guard_states(ctx) -> void:
	var n := 0
	var seen := {}
	for st in _census_states:
		seen[st] = true
	for st in seen:
		if not String(st).begins_with(_X):
			continue
		n += 1
		_check(ctx, "%s: no measured control blocks a touch drag" % st, int(_st_blocked.get(st, 0)) == 0, "measured %d blocked %d" % [int(_st_tested.get(st, 0)), int(_st_blocked.get(st, 0))])
	_check(ctx, "control: the 2026-12-01 states were visited", n >= 8, str(n))
	var total := 0
	for st in seen:
		if String(st).begins_with(_X):
			total += int(_st_tested.get(st, 0))
	_check(ctx, "control: the 2026-12-01 states measured controls", total >= 6, str(total))
	## The planner's own measurement is the fix's positive control: it is the state whose controls blocked before the hook
	## (tablet: 10 of 12), so a census that measured none of them proves nothing about it.
	_check(ctx, "control: the journey planner state measured controls", int(_st_tested.get(_X + "journey planner", 0)) >= 1, str(_st_tested.get(_X + "journey planner", 0)))


## Windows whose content only exists in a world state the first censuses never built, each made here through the engine's own
## calls and then opened through the shell's own `open_*` entry: two conflicts and a saved journey (their lists are empty without
## them), and an undo history (the right dock's History context holds nothing without an edit). Each needs its positive control: the
## state really exists (`_check`), or the census of it would be a census of an empty window.
func _world_states(ctx) -> void:
	var facs: Array = _app.bridge.get_factions()
	if facs.size() >= 2:
		var fa := int((facs[0] as Dictionary)["id"])
		var fb := int((facs[1] as Dictionary)["id"])
		var made := 0
		for k in ["battle", "siege"]:
			var r: Dictionary = _app.bridge.conflict_add({"name": "Census %s" % k, "kind": k, "start_year": 910 + made * 50,
				"sides": PackedInt32Array([fa, fb]), "points": PackedVector2Array([Vector2(60.0 + 20.0 * made, 60.0)])})
			if bool(r.get("ok", false)):
				made += 1
		_check(ctx, "control: two conflicts were authored for the conflicts list", made == 2, str(made))
		_app.open_conflicts_list()
		await _census(ctx, _X + "conflicts list with conflicts")
		_app.conflicts_window.hide()
		await ctx.wait(0.3)
	var jp = _app.journey_planner_view
	if jp._route_index >= 0:
		jp._commit_saved_journey("Census journey")
		_check(ctx, "control: a journey was saved", _app.bridge.journey_list().size() >= 1, str(_app.bridge.journey_list().size()))
		_app.open_saved_journeys()
		await _census(ctx, _X + "saved journeys with a journey")
		_app.saved_journeys_window.hide()
		await ctx.wait(0.3)
	_app.bridge.label_create(120.0, 80.0, "Census label")
	_app.open_undo_history()
	await ctx.wait(0.6)
	await _census(ctx, _X + "undo history with an edit")
	_app.select_domain("world")
	await ctx.wait(0.3)


func _png() -> PackedByteArray:
	var img := Image.create(40, 40, false, Image.FORMAT_RGBA8)
	img.fill(Color(0.5, 0.3, 0.2))
	return img.save_png_to_buffer()


func run(ctx) -> void:
	_app = ctx.get_scene_root()
	var size: Vector2 = _app.get_viewport().get_visible_rect().size
	## By the form, not the pixel width: the 1080 x 2340 host (`vp_drive.py`, density 2.8125) is a phone at 1080 px wide.
	var phone := DccTheme.is_phone()
	if phone:
		await _click_entry(ctx, await _wait_for(ctx, "+ NEW WORLD"))
		await _click_entry(ctx, await _wait_for(ctx, "CANCEL"))
	else:
		await _click_entry(ctx, await _wait_for(ctx, "Continue without a world"))
	await ctx.wait(1.0)
	_app.bridge.generate({"seed": 4242, "width_km": 400.0, "grid_w": 256, "grid_h": 160, "archetype": "", "villages": true, "sea_level": 0.45}, true)
	while _app.bridge.generating:
		await _app.get_tree().create_timer(0.25).timeout
	await ctx.wait(1.0)
	ctx.log("form: %s canvas %s" % ["phone" if phone else "tablet", str(size)])
	for dom in ["world", "civilization", "cartography"]:
		_app.select_domain(dom)
		if phone:
			_app._pick_phone_tab("domain", false)
		await _census(ctx, dom)
	_app.bridge.as_import_item("icons:mountain", "a.png", _png())
	_app.open_asset_library("icons")
	await _census(ctx, "assets")
	_app.asset_library_window.hide()
	await ctx.wait(0.4)
	_app.open_vault_overview()
	await _census(ctx, "vault")
	_app.vault_window.hide()
	await ctx.wait(0.4)
	_app.data_manager_window.open()
	await _census(ctx, "data manager")
	_app.data_manager_window.hide()
	await ctx.wait(0.4)
	_app.open_travel_library()
	await _census(ctx, "travel library")
	_app.travel_library_window.hide()
	await ctx.wait(0.4)
	await DriveCtx.menu_open(ctx, "File", "New world")
	await _census(ctx, "new world")
	_app.new_world_dialog.hide()
	await ctx.wait(0.4)
	await _more_windows(ctx)
	await _bed(ctx, "bed window A")
	await _bed(ctx, "bed window B")
	await _planner_state(ctx)
	await _world_states(ctx)
	await _context_states(ctx, phone)
	await _tab_states(ctx)
	_report(ctx)
	await _progress_state(ctx)
	_guard_row(ctx)
	_guard_states(ctx)
	if not phone:
		_guard_spinbox(ctx)
	ctx.log("shell batch B census drive: %d failure(s)" % _fails)
