extends "res://tools/sixt_fix_drive.gd"
## **Counts the work a phone bottom-nav switch does** (6T 2026-12-15: every tab and sheet switch stalled about 2 s with no file
## access in it, `OUTSTANDING_WORK.md` "Found on the 6T 2026-12-15" item 1). A PC cannot reproduce a phone's seconds, so this
## counts the WORK instead of timing it: controls added to and removed from the tree by class (`SceneTree.node_added` /
## `node_removed`), the named steps `lag_log.gd` records (their order and how often each ran), and the object and node totals
## before and after, for each real tap, first and second time. Taps are the sequence Android sends (a `ScreenTouch` press, the
## emulated mouse press, a short hold, then the releases), through the real shell, never `pressed.emit()`.
##
## Run, per form (TP-2 launcher, or `vp_drive.py` for 1080 x 2340 at density 2.8125):
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell phone|phone_393|tablet|desktop res://tools/tabswitch_drive.gd \
##       --dll DLL --out DIR --root C:/cw/<own scratch> --fresh --timeout 900
## Env: SIX_PHASE is not used. TAB_BUDGET_ADDS (default -1: report only) fails a switch that adds more nodes than that, so the
## check that turns red under a mutant is a literal: a switch that changes nothing adds none. Every line is `ok`, `FAIL` or
## `METRIC` (a measurement, never a pass).

const LagLogS := preload("res://shell/lag_log.gd")

var _adds := {}
var _adds_by_step := {}
var _removes := {}
var _steps := {}   ## path -> [times, microseconds]
var _frames_seen := 0


func _on_added(n: Node) -> void:
	var c := n.get_class()
	_adds[c] = int(_adds.get(c, 0)) + 1
	## which named step was open when it arrived ("" = outside every step: a deferred call or the frame itself)
	var path := "/".join(LagLogS._stack)
	_adds_by_step[path] = int(_adds_by_step.get(path, 0)) + 1


func _on_removed(n: Node) -> void:
	var c := n.get_class()
	_removes[c] = int(_removes.get(c, 0)) + 1


## Runs before every node's `_process`, which is where `lag_log.gd` clears the step list: copy it out first.
func _on_frame() -> void:
	_frames_seen += 1
	for i in LagLogS._done_path.size():
		var p: String = LagLogS._done_path[i]
		var e: Array = _steps.get(p, [0, 0])
		e[0] += 1
		e[1] += int(LagLogS._done_usec[i])
		_steps[p] = e


func _total(d: Dictionary) -> int:
	var s := 0
	for k in d:
		s += int(d[k])
	return s


func _top(d: Dictionary, n: int) -> String:
	var keys := d.keys()
	keys.sort_custom(func(a, b): return int(d[a]) > int(d[b]))
	var parts := PackedStringArray()
	for k in keys.slice(0, n):
		parts.append("%s %d" % [k, int(d[k])])
	return ", ".join(parts)


## One real tap at `at`, with the counters armed around it. Returns {adds, removes, steps}.
func _measured_tap(ctx, at: Vector2) -> Dictionary:
	return await _measured(ctx, func(): await _touch(ctx, at, at, 0, 0.05))


## `action` (a coroutine) run with the counters armed around it.
func _measured(ctx, action: Callable) -> Dictionary:
	_adds.clear()
	_adds_by_step.clear()
	_removes.clear()
	_steps.clear()
	_frames_seen = 0
	var tree := app.get_tree()
	tree.node_added.connect(_on_added)
	tree.node_removed.connect(_on_removed)
	tree.process_frame.connect(_on_frame)
	var objs0 := int(Performance.get_monitor(Performance.OBJECT_COUNT))
	var nodes0 := int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT))
	await action.call()
	tree.node_added.disconnect(_on_added)
	tree.node_removed.disconnect(_on_removed)
	tree.process_frame.disconnect(_on_frame)
	return {"adds": _total(_adds), "removes": _total(_removes), "by_add": _top(_adds, 6), "by_remove": _top(_removes, 6),
		"steps": _steps.duplicate(true), "by_step": _top(_adds_by_step, 8), "frames": _frames_seen,
		"objs": int(Performance.get_monitor(Performance.OBJECT_COUNT)) - objs0,
		"nodes": int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT)) - nodes0}


func _report(ctx, what: String, r: Dictionary) -> void:
	ctx.log("METRIC %s: nodes added %d, removed %d, net nodes %+d, net objects %+d, frames %d" % [what, r["adds"], r["removes"], r["nodes"], r["objs"], r["frames"]])
	if int(r["adds"]) > 0:
		ctx.log("METRIC %s: added by class: %s" % [what, r["by_add"]])
	if int(r["removes"]) > 0:
		ctx.log("METRIC %s: removed by class: %s" % [what, r["by_remove"]])
	if int(r["adds"]) > 0:
		ctx.log("METRIC %s: nodes added inside the step: %s" % [what, r["by_step"]])
	var st: Dictionary = r["steps"]
	var names := st.keys()
	names.sort()
	var parts := PackedStringArray()
	for k in names:
		parts.append("%s x%d" % [k, int(st[k][0])])
	if OS.get_environment("TAB_STEPS") != "":
		ctx.log("METRIC %s: steps run: %s" % [what, ", ".join(parts)])


func _tap(ctx, at: Vector2) -> void:
	await _touch(ctx, at, at, 0, 0.05)


func _tab_button(key: String) -> Button:
	return app._phone_tab_cells[key]["button"]


func run(ctx) -> void:
	_ctx_ref = ctx
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var phone: bool = app.is_phone()
	_k = app.phone_scale() if phone else 1.0
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	tag = "tabs_%s" % (OS.get_environment("SIX_TAG") if OS.get_environment("SIX_TAG") != "" else "run")
	ctx.log("form: %s, canvas %s, unit %.3f" % [form, str(ctx_root_size()), _k])
	await _past_welcome(ctx)
	if not phone:
		ctx.log("METRIC this drive counts the phone's bottom-nav switches; no tab bar on this form (nothing to count)")
		return
	await _generate(ctx)
	var lag := LagLogS.new()
	lag.name = "LagLog"
	app.add_child(lag)
	await ctx.wait(1.0)
	var budget := int(OS.get_environment("TAB_BUDGET_ADDS")) if OS.get_environment("TAB_BUDGET_ADDS") != "" else -1
	## story, story again (closes it), map, world, story, map, world: each pair is a first and a second switch to the same place
	var plan := [["story", "story #1"], ["story", "story #2 (closes it)"], ["map", "map #1"], ["domain", "domain #1"],
		["story", "story #3"], ["story", "story #4 (closes it)"], ["map", "map #2"], ["domain", "domain #2"], ["map", "map #3"]]
	var seq := 0
	for step in plan:
		seq += 1
		var btn := _tab_button(String(step[0]))
		var at := DriveCtx.rect_of(btn).get_center()
		var dock_parent_before: Node = app._left_dock_scroll.get_parent()
		var r: Dictionary = await _measured_tap(ctx, at)
		var what: String = "%02d %s" % [seq, step[1]]
		_report(ctx, what, r)
		await _cap(ctx, "tab_%02d" % seq)
		## The ceilings are the largest count a switch may add, set from the counts after the fix (STORY 5-29, MAP and the domain
		## tab 191-281) with headroom; before it a switch added 8 448 to 9 245 (the dock's controls re-entering the tree).
		var ceiling := 150 if String(step[0]) == "story" else 450
		if budget >= 0:
			ceiling = budget
		_check(ctx, "%s adds at most %d nodes" % [what, ceiling], int(r["adds"]) <= ceiling, str(r["adds"]))
		if String(step[0]) == "story":
			## an independent read of the same fact: the dock's own scroller was not moved to another parent
			_check(ctx, "%s: the dock's scroller keeps its parent" % what, app._left_dock_scroll.get_parent() == dock_parent_before)
		## behaviour that must not change: the dock is shown on the domain tab (above peek) and on no other tab
		var shown: bool = app._left_dock_scroll.is_visible_in_tree()
		## (a second STORY tap closes it and the tab under it, the domain tab, comes back: the dock shows again)
		var domain_back: bool = String(step[0]) == "domain" or String(step[1]).contains("closes")
		if domain_back and app.phone_detent() != "peek":
			_check(ctx, "%s: the domain tab is up, so the dock is shown" % what, shown)
		elif not domain_back:
			_check(ctx, "%s: the %s tab is up, so the dock is not shown" % [what, step[0]], not shown)
	## the 2D / 3D row of the MAP sheet, in and out (the 3D view itself is another lane's: only its count is reported here)
	## The plan's last step left the MAP tab up (a second tap on it would close the sheet), so its body is on screen already.
	var b3: Button = null
	for n in app.get_tree().root.find_children("*", "Button", true, false):
		if (n as Button).is_visible_in_tree() and (n as Button).text == "2D / 3D":
			b3 = n
	_check(ctx, "the MAP sheet carries a '2D / 3D' row", b3 != null)
	if b3 != null:
		for i in 2:
			seq += 1
			var rr: Dictionary = await _measured_tap(ctx, DriveCtx.rect_of(b3).get_center())
			_report(ctx, "%02d 2D / 3D #%d (%s)" % [seq, i + 1, "into 3D" if i == 0 else "back to 2D"], rr)
			await ctx.wait(2.0)
	## the journey planner: opened, then closed by the tool strip's disarm button (a real tap)
	seq += 1
	var ro: Dictionary = await _measured(ctx, func(): app.open_journey_planner(); await ctx.wait(3.0))
	_report(ctx, "%02d open the journey planner" % seq, ro)
	## Leaving the planner by the bottom nav's MAP tab, a real tap (the disarm button does not close it on the phone: the
	## planner stays up under the CIVIL mode). A close that did not run would report 0 nodes and look cheap, so the check
	## below says whether the planner is still up; the step list names `planner_hide` when it ran.
	seq += 1
	var mb2 := _tab_button("map")
	var rc: Dictionary = await _measured_tap(ctx, DriveCtx.rect_of(mb2).get_center())
	_report(ctx, "%02d leave the journey planner by the MAP tab" % seq, rc)
	await ctx.wait(1.0)
	var still: bool = app.journey_planner_view._active   # `JourneyPlannerView._active`: the swap form is showing (its own flag; the node itself is always in the tree)
	ctx.log("METRIC after the MAP tab tap the planner view is %s" % ("STILL SHOWING" if still else "closed"))
	_check(ctx, "the MAP tab tap left the planner", not still)
	lag.queue_free()
	ctx.log("checks %d, fails %d" % [_checks, _fails])
	if _fails > 0:
		ctx.error("FAIL %d of %d checks" % [_fails, _checks])
