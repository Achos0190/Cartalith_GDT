extends RefCounted
## Rulings HS and IX (`COASTAL_SETBACK_RESEARCH.md` 3.2 to 3.4): Inspect's rows saying where a town's market stands for
## its water (`right_dock.gd::_build_setback_rows`). Driven through the REAL shell on one form; run once per form:
##   python -I cartalith-native/tools/fennara_drive.py GODOT <project copy> res://tools/setback_inspect_drive.gd \
##       --scene res://shell/app.tscn -- <the form's window and user args>
## (take `C:/cw/.win_lock` yourself, with an owner file, for the run; `run_frames.py` in
## `docs/evidence/coastal-setback-ix-2026-12-06/` does both with `CS_SCRIPT` set to this file).
## Inputs are environment variables, since the shell reads its own user arguments:
##   SI_OUT    the directory the frames are saved to (required);
##   SI_SEED, SI_GW, SI_GH (default 483920, 384, 288): the world, made by the engine call (`MISTAKES.md`: an owner's
##             or a census world is not made through `EngineBridge.generate`);
##   SI_PARAMS a `key: value` file applied before generating (optional);
##   SI_MAX    how many settlements to lay out looking for the cases (default 120).
## It lays towns out one by one (`EngineBridge.urban_layouts`, the dictionary Inspect itself reads) until it has one
## of each case the world offers, selects each through the shell's one selection path (`app.select`), and reads the
## rows back from the live tree (`DriveCtx.dump_ui`), never from the dictionary it chose them by:
##   1. A RECORD: a town whose dictionary has `setback` ("<outcome> (<reasons>)") shows a "Setback" row reading the
##      outcome and a "Reason" row reading the reasons;
##   2. NO READING: a town with `coast_unread` shows a "Coast" row reading "no reading" (a coarse map only);
##   3. A LANDING: a town with `landing_m` shows a "Landing" row reading "<m> m, <min> min on foot";
##   4. NOTHING TO SAY: a town with none of the three shows none of the three rows (never a dash);
##   5. POSITIVE CONTROL: at least one of cases 1 to 3 was found and shown, or the run proves nothing and FAILs.
## Each prints `ok` or `FAIL`; the launcher exits 1 on any FAIL. A frame of the dock is saved per case:
##   <SI_OUT>/<form>_inspect_<case>_t<index>.png
## Mutant (must turn it red): `_build_setback_rows(sec, l)` in `right_dock.gd` replaced by `pass`.

var _fails := 0
var app: Node
var bridge
var _form := "desktop"
var _out := ""
## Where the wheel is turned: over the settlement page's own rows, never over the map (which would zoom it).
var _wheel_at := Vector2.ZERO


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _env(k: String, d: String) -> String:
	var v := OS.get_environment(k)
	return v if v != "" else d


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


## Past the boot surface with real clicks, as `town_bank_drive.gd` does.
func _past_welcome(ctx) -> void:
	if app.get_viewport().get_visible_rect().size.x < 700.0:
		var nw := await _wait_for(ctx, "+ NEW WORLD")
		if not nw.is_empty():
			await _click_entry(ctx, nw)
			var cancel := await _wait_for(ctx, "CANCEL")
			if not cancel.is_empty():
				await _click_entry(ctx, cancel)
		await ctx.wait(1.0)
		return
	var cont := await _wait_for(ctx, "Continue without a world")
	if not cont.is_empty():
		await _click_entry(ctx, cont)
		await ctx.wait(0.6)


## The value shown beside the row labelled exactly `label`, read from the live tree: the text of the other Label
## with the same parent (the row `right_dock.gd::_field` builds: a label and a value). "" when there is no such row.
## By parent, not by position: on the phone the tab bar's labels stand behind the sheet at the same height.
func _row_value(ctx, label: String) -> String:
	var all: Array = DriveCtx.dump_ui(ctx, "")
	for e in all:
		if e["class"] != "Label" or String(e["text"]) != label:
			continue
		var row := String(e["path"]).get_base_dir()
		for o in all:
			if o["class"] == "Label" and o["path"] != e["path"] and String(o["path"]).get_base_dir() == row:
				return String(o["text"])
		return ""
	return ""


## Whether a Label reading exactly `label` is wholly on screen.
func _label_on_screen(ctx, label: String) -> bool:
	var h: float = app.get_viewport().get_visible_rect().size.y
	for e in DriveCtx.dump_ui(ctx, label):
		var r: Array = e["rect"]
		if String(e["text"]) == label and r[1] >= 0.0 and r[1] + r[3] <= h:
			return true
	return false


## Scrolls the dock (or the phone's sheet) down with real wheel events at `at` until a Label reading `label` is
## wholly on screen, at most `max_notches`; then `extra` more, so rows just under it are on screen too. Returns
## whether the label came into view. The City layout section stands below the fold of a settlement's page.
func _scroll_to(ctx, at: Vector2, label: String, extra: int = 0, max_notches: int = 80) -> bool:
	var seen := _label_on_screen(ctx, label)
	var n := 0
	while not seen and n < max_notches:
		DriveCtx._button(ctx, at, true, MOUSE_BUTTON_WHEEL_DOWN)
		DriveCtx._button(ctx, at, false, MOUSE_BUTTON_WHEEL_DOWN)
		await ctx.wait(0.05)
		n += 1
		seen = _label_on_screen(ctx, label)
	for i in extra:
		DriveCtx._button(ctx, at, true, MOUSE_BUTTON_WHEEL_DOWN)
		DriveCtx._button(ctx, at, false, MOUSE_BUTTON_WHEEL_DOWN)
	await ctx.wait(0.3)
	return seen


func _shot(what: String, town: int) -> void:
	var img: Image = app.get_viewport().get_texture().get_image()
	img.save_png(_out.path_join("%s_inspect_%s_t%d.png" % [_form, what, town]))


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	_out = _env("SI_OUT", "")
	if _out == "":
		ctx.error("SI_OUT is required")
		return
	DirAccess.make_dir_recursive_absolute(_out)
	var size: Vector2 = app.get_viewport().get_visible_rect().size
	_form = "phone" if size.x < 700.0 else ("tablet" if bool(DccTheme.is_tablet()) else "desktop")
	ctx.log("form %s, window %s" % [_form, str(size)])
	await _past_welcome(ctx)

	var pfile := _env("SI_PARAMS", "")
	if pfile != "":
		var f := FileAccess.open(pfile, FileAccess.READ)
		var known: Dictionary = bridge.world_gen.get_params()
		var set := {}
		while f != null and not f.eof_reached():
			var line := f.get_line()
			var key := line.get_slice(": ", 0)
			if not known.has(key) or line.find(": ") < 0:
				continue
			var v := line.get_slice(": ", 1).strip_edges()
			match typeof(known[key]):
				TYPE_BOOL: set[key] = v == "true"
				TYPE_INT: set[key] = int(v)
				TYPE_FLOAT: set[key] = float(v)
				_: set[key] = v
		bridge.world_gen.set_params(set)
	bridge.world_gen.set_villages_enabled(true)
	bridge.world_gen.generate_sized(int(_env("SI_SEED", "483920")), 800.0, int(_env("SI_GW", "384")), int(_env("SI_GH", "288")))
	bridge.last_width_km = bridge.world_gen.get_map_width_km()
	bridge.last_height_km = bridge.world_gen.get_map_height_km()
	bridge.has_world = true
	bridge.params_dirty = false
	bridge.generation_finished.emit(true)
	bridge.params_applied.emit()
	await ctx.wait(2.0)
	if app.get("open_project_dialog") != null and app.open_project_dialog:
		app.open_project_dialog.hide()
	_check(ctx, "a world exists", bool(bridge.has_world))
	var places: Array = bridge.settlements()

	## One town of each case, chosen from the dictionary Inspect reads.
	var want := {"record": -1, "walked": -1, "unread": -1, "landing": -1, "none": -1}
	var facts := {}
	var limit: int = mini(places.size(), int(_env("SI_MAX", "120")))
	for k in limit:
		var got: Array = bridge.urban_layouts(PackedInt32Array([k]))
		if got.is_empty():
			continue
		var l: Dictionary = got[0]
		var has_sb := l.has("setback")
		var unread := bool(l.get("coast_unread", false))
		var has_ld := l.has("landing_m")
		var kind := "none"
		if has_sb and String(l["setback"]).begins_with("set back") and want["walked"] < 0:
			kind = "walked"
		elif has_sb and want["record"] < 0:
			kind = "record"
		elif unread and want["unread"] < 0:
			kind = "unread"
		elif has_ld and want["landing"] < 0:
			kind = "landing"
		elif has_sb or unread or has_ld:
			continue
		if want[kind] < 0:
			want[kind] = k
			facts[k] = {"setback": String(l.get("setback", "")), "unread": unread,
				"landing": ("%d m, %d min on foot" % [roundi(float(l["landing_m"])), maxi(1, roundi(float(l["landing_min"])))]) if has_ld else ""}
		if want["record"] >= 0 and want["walked"] >= 0 and want["unread"] >= 0 and want["landing"] >= 0 and want["none"] >= 0:
			break
	ctx.log("cases: %s" % str(want))

	var shown := 0
	for kind in ["record", "walked", "unread", "landing", "none"]:
		var k: int = want[kind]
		if k < 0:
			ctx.log("skip  no town of case '%s' among the first %d" % [kind, limit])
			continue
		app.select("settlement", k)
		await ctx.wait(1.5)
		var f: Dictionary = facts[k]
		## The rows stand under the plan, below the fold: wheel the page down to them over the name row's own
		## column (the dock on desktop and tablet, the sheet on the phone). "Wards" is the plan's first row.
		var name_row := _find(ctx, "Population")
		if not name_row.is_empty():
			var nr: Array = name_row["rect"]
			_wheel_at = Vector2(nr[0] + nr[2] * 0.5, nr[1] + nr[3] * 0.5)
		## (A later town's page opens where the last one was scrolled to, so the row is found for the first only.)
		_check(ctx, "#%d (%s): a row of the settlement page was found to turn the wheel over" % [k, kind], _wheel_at != Vector2.ZERO)
		var at := _wheel_at
		var reached := await _scroll_to(ctx, at, "Wards", 6)
		_check(ctx, "#%d (%s): the City layout section was reached by scrolling" % [k, kind], reached)
		var sb := _row_value(ctx, "Setback")
		var why := _row_value(ctx, "Reason")
		if why != "":
			sb = "%s (%s)" % [sb, why]
		var coast := _row_value(ctx, "Coast")
		var landing := _row_value(ctx, "Landing")
		_shot(kind, k)
		_check(ctx, "#%d (%s): the Setback row reads the engine's phrase" % [k, kind], sb == f["setback"], "row '%s', engine '%s'" % [sb, f["setback"]])
		_check(ctx, "#%d (%s): the Coast row is 'no reading' exactly where the coast was not read" % [k, kind], coast == ("no reading" if f["unread"] else ""), "row '%s'" % coast)
		_check(ctx, "#%d (%s): the Landing row reads the engine's walk" % [k, kind], landing == f["landing"], "row '%s', engine '%s'" % [landing, f["landing"]])
		if kind != "none" and (sb != "" or coast != "" or landing != ""):
			shown += 1
	_check(ctx, "at least one town showed a setback, no-reading or landing row (the positive control)", shown > 0, str(shown))
	ctx.log("done, %d failed" % _fails)
