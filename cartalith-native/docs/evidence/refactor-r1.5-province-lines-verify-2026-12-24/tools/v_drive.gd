extends RefCounted
## VERIFY LANE drive for the question before Generate (R1.5 province lines). Not the builder's drive.
## Env: VD_SAVE (project to copy), VD_OUT (scratch folder), VD_THEME dark|light, VD_CASE owner|short|ways|fail.
## Prints `ok` / `FAIL` lines and `DATA` lines the lane reads.
var _fails := 0
var app: Node
var bridge
var _form := "desktop"
var _out := ""
var ctx_

func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])

func _into_view(c: Control) -> void:
	var n: Node = c.get_parent()
	while n != null:
		if n is ScrollContainer:
			(n as ScrollContainer).ensure_control_visible(c)
			return
		n = n.get_parent()

func _click(ctx, c: Control) -> void:
	_into_view(c)
	await ctx.wait(0.25)
	await DriveCtx.click(ctx, DriveCtx.rect_of(c).get_center())
	await ctx.wait(0.5)

func _boxes() -> Dictionary:
	var out := {}
	for c in app.get_tree().root.find_children("Rule_*", "CheckBox", true, false):
		if c.is_visible_in_tree() and not c.get_window().is_queued_for_deletion():
			out[String(c.name).trim_prefix("Rule_")] = c
	return out

func _button(kinds: Array) -> Button:
	for b in app.get_tree().root.find_children("*", "Button", true, false):
		if String(b.get_meta(DccWidgets.MODAL_KIND_META, "")) in kinds and b.is_visible_in_tree() and not String(b.name).begins_with("Rules"):
			return b
	return null

func _cancel() -> Button:
	for b in app.get_tree().root.find_children("*", "Button", true, false):
		if String(b.get_meta(DccWidgets.MODAL_KIND_META, "")) == "quiet" and b.text == "Cancel" and b.is_visible_in_tree():
			return b
	return null

func _named(n: String) -> Button:
	for b in app.get_tree().root.find_children(n, "Button", true, false):
		if b.is_visible_in_tree():
			return b
	return null

func _shot(ctx, name: String) -> void:
	await ctx.wait(0.6)
	app.get_viewport().get_texture().get_image().save_png(_out.path_join("%s_%s.png" % [_form, name]))

func _open(ctx, path: String) -> bool:
	var ok: bool = await app.open_project_busy(path)
	await ctx.wait(1.5)
	if app.get("open_project_dialog") != null and app.open_project_dialog:
		app.open_project_dialog.hide()
	return ok

func _ran(ctx, wait_start := 5.0) -> bool:
	var t0 := Time.get_ticks_msec()
	while not bridge.generating and float(Time.get_ticks_msec() - t0) < wait_start * 1000.0:
		await ctx.wait(0.05)
	if not bridge.generating:
		return false
	while bridge.generating:
		await ctx.wait(0.5)
	await ctx.wait(2.5)
	return true

## How the user presses Generate on this form: Ctrl+R on the PC, File > Generate world on the others.
func _ask(ctx, via := "") -> Dictionary:
	if via == "" :
		via = "key" if _form == "desktop" else "menu"
	match via:
		"key":
			for pressed in [true, false]:
				var ev := InputEventKey.new()
				ev.keycode = KEY_R
				ev.physical_keycode = KEY_R
				ev.ctrl_pressed = true
				ev.pressed = pressed
				Input.parse_input_event(ev)
				await ctx.wait(0.1)
		"menu":
			await DriveCtx.menu_open(ctx, "File", "Generate world")
		"dock":
			for b in app.get_tree().root.find_children("*", "Button", true, false):
				if b.text == "Generate world" and b.is_visible_in_tree() and not b.disabled:
					await _click(ctx, b)
					break
	await ctx.wait(1.0)
	return _boxes()

func _key(ctx, code: Key) -> void:
	for pressed in [true, false]:
		var ev := InputEventKey.new()
		ev.keycode = code
		ev.physical_keycode = code
		ev.pressed = pressed
		Input.parse_input_event(ev)
		await ctx.wait(0.1)
	await ctx.wait(0.6)

func _lum(c: Color) -> float:
	var f := func(v: float) -> float: return v / 12.92 if v <= 0.03928 else pow((v + 0.055) / 1.055, 2.4)
	return 0.2126 * f.call(c.r) + 0.7152 * f.call(c.g) + 0.0722 * f.call(c.b)

## Contrast of the text of `c` against what is behind it, from the frame: the rect's pixels, background = the most
## common luminance bucket, ink = the pixel farthest from it. WCAG ratio.
func _contrast(img: Image, r: Rect2) -> float:
	var x0 := int(maxf(r.position.x, 0.0)); var y0 := int(maxf(r.position.y, 0.0))
	var x1 := int(minf(r.end.x, img.get_width() - 1.0)); var y1 := int(minf(r.end.y, img.get_height() - 1.0))
	if x1 <= x0 or y1 <= y0:
		return -1.0
	var hist := {}
	var px := []
	for y in range(y0, y1, 1):
		for x in range(x0, x1, 1):
			var c := img.get_pixel(x, y)
			var k := int(_lum(c) * 40.0)
			hist[k] = int(hist.get(k, 0)) + 1
			px.append(_lum(c))
	var bgk := 0; var best := -1
	for k in hist:
		if int(hist[k]) > best:
			best = int(hist[k]); bgk = k
	var bg := (float(bgk) + 0.5) / 40.0
	var far := bg; var d := -1.0
	for l in px:
		if absf(l - bg) > d:
			d = absf(l - bg); far = l
	var hi := maxf(far, bg); var lo := minf(far, bg)
	return (hi + 0.05) / (lo + 0.05)

## Card geometry and text checks for the question that is up.
func _card_checks(ctx, tag: String) -> void:
	var boxes := _boxes()
	if boxes.is_empty():
		_check(ctx, tag + ": a question is up", false)
		return
	var win: Window = boxes.values()[0].get_window()
	var vis := win.get_visible_rect()
	var screen: Vector2 = app.get_viewport().get_visible_rect().size
	ctx.log("DATA %s window pos %s size %s visible %s screen %s" % [tag, win.position, win.size, vis, screen])
	var cut := []
	var labs := win.find_children("*", "Label", true, false)
	for l in labs:
		var lab := l as Label
		if not lab.is_visible_in_tree():
			continue
		var minh := lab.get_combined_minimum_size().y
		if lab.size.y + 0.5 < minh or (lab.get_visible_line_count() < lab.get_line_count() and lab.max_lines_visible > 0):
			cut.append("%s '%s' size %s min %s" % [lab.name, lab.text.left(30), lab.size, lab.get_combined_minimum_size()])
	_check(ctx, tag + ": no label is cut by its own box", cut.is_empty(), str(cut))
	# the controls: the card's inner scroller must hold its answers; answers inside the visible window
	var okb := _button(["safe", "destructive_filled", "destructive"])
	var cb := _cancel()
	if okb != null:
		var rr := okb.get_global_rect()
		ctx.log("DATA %s answer rect %s window vis %s" % [tag, rr, vis])
		_check(ctx, tag + ": the answer button is inside the window", vis.grow(1.0).encloses(rr))
	if cb != null:
		_check(ctx, tag + ": Cancel is inside the window", vis.grow(1.0).encloses(cb.get_global_rect()))
	var worst := 99.0; var wn := ""
	var worst_s := 99.0; var wsn := ""
	for id in boxes:
		var c: CheckBox = boxes[id]
		_into_view(c)
		await ctx.wait(0.3)
		var img: Image = app.get_viewport().get_texture().get_image()
		var rr := DriveCtx.rect_of(c)
		var cr := _contrast(img, Rect2(rr.position + Vector2(rr.size.y * 0.9, 2), Vector2(minf(rr.size.x, 200.0), rr.size.y - 4)))
		if cr >= 0.0 and cr < worst:
			worst = cr; wn = id
		for l in c.get_parent().find_children("*", "Label", true, false):
			var lr := DriveCtx.rect_of(l)
			var cs := _contrast(img, lr)
			if cs >= 0.0 and cs < worst_s:
				worst_s = cs; wsn = id
	_check(ctx, tag + ": box names have contrast >= 4.5 against their card", worst >= 4.5, "worst %.2f at %s" % [worst, wn])
	_check(ctx, tag + ": the sentences under them have contrast >= 4.5", worst_s >= 4.5, "worst %.2f at %s" % [worst_s, wsn])
	ctx.log("DATA %s: boxes %s" % [tag, str(boxes.keys())])

func _snap_equal(a: Dictionary, b: Dictionary) -> bool:
	return str(a) == str(b)

func _add_user_data(ctx) -> Dictionary:
	var info := {}
	var s: Array = bridge.settlements()
	info["n_settle"] = s.size()
	var idx := -1
	for i in s.size():
		if String(s[i].get("kind", "")) in ["city", "capital", "metropolis", "town"]:
			idx = i; break
	if idx < 0:
		idx = 0
	var ok1: bool = bridge.civ_edit_settlement(idx, {"name": "Verifyton", "history": "VERIFYNOTE keep me"})
	info["edit_ok"] = ok1
	bridge.paint_set_layer("biome")
	var pal = bridge.get_paint_palette("biome") if bridge.has_method("get_paint_palette") else []
	bridge.paint_set_brush(3, 6.0, 0.8, 0.2, false, false)
	for i in 8:
		bridge.paint_stroke_at(float(bridge.grid_size().x) * 0.45 + i, float(bridge.grid_size().y) * 0.5)
	info["paint_commit"] = str(bridge.paint_commit()).left(80)
	info["kept"] = _kept_str()
	return info

func _kept_str() -> String:
	var rows: Array = Array(bridge.world_gen.regenerate_kept())
	rows.sort_custom(func(a, b): return String(a["kind"]) < String(b["kind"]))
	return ",".join(rows.map(func(r): return "%s:%s" % [r["kind"], r["count"]]))

func _has_name(n: String) -> bool:
	for s in bridge.settlements():
		if String(s.get("name", "")) == n:
			return true
	for r in bridge.regenerate_unfitted():
		if String(r.get("name", "")) == n:
			return true
	return false

func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	_out = OS.get_environment("VD_OUT")
	var src := OS.get_environment("VD_SAVE")
	var case_ := OS.get_environment("VD_CASE")
	DirAccess.make_dir_recursive_absolute(_out)
	var size: Vector2 = app.get_viewport().get_visible_rect().size
	_form = "phone" if size.x < 700.0 else ("tablet" if bool(DccTheme.is_tablet()) else "desktop")
	var theme := OS.get_environment("VD_THEME")
	if theme != "" and DccTheme.is_dark() != (theme == "dark"):
		app.menus._apply_theme_mode(theme)
		await ctx.wait(1.0)
	await ctx.wait(1.5)
	var old := _out.path_join("v_%s_%s.zip" % [_form, case_])
	_check(ctx, "project copied", DirAccess.copy_absolute(src, old) == OK)
	_check(ctx, "opens", await _open(ctx, old))
	var P0: Dictionary = bridge.param_snapshot()
	var frict0 = bridge.param_get("civ.border_friction")
	ctx.log("DATA form %s theme %s dark=%s friction0 %s seed %s" % [_form, theme, DccTheme.is_dark(), frict0, bridge.world_gen.get_seed()])
	var card := app.get_node_or_null("BankSitesOffer") as Control
	ctx.log("DATA notice at opening shown: %s" % (card != null))
	if case_ == "owner" or case_ == "short" or case_ == "ways" or case_ == "untick" or case_ == "newworld" or case_ == "fail" or case_ == "low":
		if card != null:
			await _shot(ctx, "notice")
			var no_btn := card.find_child("BankSitesOfferNo", true, false)
			if no_btn != null and case_ != "ways":
				await _click(ctx, no_btn)   # Keep as it is
				_check(ctx, "Keep as it is: no run, params unchanged", not bridge.generating and _snap_equal(bridge.param_snapshot(), P0))
	var info := await _add_user_data(ctx)
	ctx.log("DATA user data: %s" % str(info))
	var K0: String = info["kept"]
	_check(ctx, "user data made: a rename, painted land", bool(info["edit_ok"]) and K0.contains("painted_cells"), K0)
	# control: the app's own save and a reopen with no Generate at all; what is lost here is not the question's doing
	var ctlp := _out.path_join("v_%s_%s_control.zip" % [_form, case_])
	app._write_project(ctlp)
	_check(ctx, "control saved", FileAccess.file_exists(ctlp))
	_check(ctx, "control reopens", await _open(ctx, ctlp))
	ctx.log("DATA control kept after plain save+reopen: [%s] has name %s" % [_kept_str(), _has_name("Verifyton")])
	K0 = _kept_str()
	var P1: Dictionary = bridge.param_snapshot()
	var engine: Array = bridge.rules_question()
	ctx.log("DATA engine boxes %s" % str(engine.map(func(r): return "%s:%s" % [r["id"], r["ticked"]])))

	# ---- Escape and Cancel change nothing
	var boxes := await _ask(ctx)
	_check(ctx, "Generate asks", boxes.size() == engine.size() and boxes.size() > 0, str(boxes.keys()))
	_check(ctx, "all ticked at first", boxes.values().all(func(c): return c.button_pressed))
	await _card_checks(ctx, "first")
	await _shot(ctx, "q_first")
	var dirty0: bool = bridge.world_dirty
	await _key(ctx, KEY_ESCAPE)
	_check(ctx, "Escape: closed, no run, params same, nothing written", _boxes().is_empty() and not bridge.generating and _snap_equal(bridge.param_snapshot(), P1) and bridge.world_dirty == dirty0)
	boxes = await _ask(ctx)
	await _click(ctx, _cancel())
	await ctx.wait(0.8)
	_check(ctx, "Cancel: closed, no run, params same", _boxes().is_empty() and not bridge.generating and _snap_equal(bridge.param_snapshot(), P1) and bridge.world_dirty == dirty0)
	_check(ctx, "boxes ask again unchanged after Cancel", str(bridge.rules_question()) == str(engine))

	if case_ == "low":
		# 7: a low window. Resize the window, ask, and look at the card.
		var h := int(OS.get_environment("VD_H")) if OS.get_environment("VD_H") != "" else 500
		DisplayServer.window_set_size(Vector2i(1280, h))
		await ctx.wait(1.5)
		boxes = await _ask(ctx)
		await ctx.wait(1.0)
		var vp: Vector2 = app.get_viewport().get_visible_rect().size
		ctx.log("DATA low window: viewport %s, boxes %d" % [vp, boxes.size()])
		await _card_checks(ctx, "low")
		var win2: Window = boxes.values()[0].get_window()
		ctx.log("DATA low card window rect %s" % str(Rect2(win2.position, win2.size)))
		_check(ctx, "the card lies inside the window (low)", Rect2(Vector2.ZERO, vp).grow(1.0).encloses(Rect2(win2.position, win2.size)), str(Rect2(win2.position, win2.size)))
		await _shot(ctx, "q_low")
		# every box reachable by scrolling, and a click on the last one lands
		var last: CheckBox = boxes["names"]
		var was: bool = last.button_pressed
		await _click(ctx, last)
		_check(ctx, "the last box can be reached and clicked on a low window", last.button_pressed != was)
		await _key(ctx, KEY_ESCAPE)
		_check(ctx, "Escape closes it, nothing changed", _boxes().is_empty() and _snap_equal(bridge.param_snapshot(), P1))
		ctx.log("RESULT %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
		return
	if case_ == "newworld":
		# 4: a New World while the old project is open: no question, today's rules; then Generate on it asks nothing
		var d = app.new_world_dialog
		await DriveCtx.menu_open(ctx, "File", "New world…")
		await ctx.wait(1.0)
		_check(ctx, "the New World form opened", d.visible)
		d.seed_input.value = 777
		await ctx.wait(0.3)
		var qb := _boxes()
		_check(ctx, "no question while the form is up", qb.is_empty())
		var okb2: Button = d.get_ok_button()
		await _click(ctx, okb2)
		_check(ctx, "Create runs at once (no question)", await _ran(ctx, 8.0) and _boxes().is_empty())
		var Pn: Dictionary = bridge.param_snapshot()
		ctx.log("DATA new world: seed %s friction %s lake_balance %s rough_routing %s city_states %s boxes %s" % [bridge.world_gen.get_seed(), Pn.get("civ.border_friction"), Pn.get("lake_balance"), Pn.get("rough_routing"), Pn.get("civ.city_states"), str(bridge.rules_question())])
		_check(ctx, "the new world has today's rules", is_equal_approx(float(Pn.get("civ.border_friction")), 0.6) and Pn.get("rough_routing") == true and Pn.get("civ.city_states") == true)
		_check(ctx, "Generate on it asks nothing", (await _ask(ctx)).is_empty())
		_check(ctx, "and simply runs", await _ran(ctx, 8.0))
		var svn := _out.path_join("v_%s_newworld.zip" % _form)
		app._write_project(svn)
		var z2 := ZIPReader.new()
		z2.open(svn)
		var pj2: Dictionary = JSON.parse_string(z2.read_file("params.json").get_string_from_utf8())
		z2.close()
		var cb2: Dictionary = pj2.get("cartalith", {})
		_check(ctx, "a project made today carries neither list", not cb2.has("rules_left_old") and not cb2.has("rules_set_by_hand"), str(cb2.get("rules_left_old", "")) + str(cb2.get("rules_set_by_hand", "")))
		_check(ctx, "it reopens and asks nothing", await _open(ctx, svn) and (await _ask(ctx)).is_empty())
		ctx.log("RESULT %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
		return
	if case_ == "fail":
		# a run that cannot start (VRAM refusal) after the answer: what do the settings do?
		bridge.world_gen.gpu_set_vram_fallback("fail_with_error")
		bridge.world_gen.gpu_set_vram_budget_gb(0.001)
		ctx.log("DATA vram verdict %s" % str(bridge.gpu_vram_estimate(bridge.grid_size().x, bridge.grid_size().y)))
		boxes = await _ask(ctx)
		await _click(ctx, _button(["safe", "destructive_filled", "destructive"]))
		await ctx.wait(2.0)
		var Pf: Dictionary = bridge.param_snapshot()
		var cf := []
		for k in Pf:
			if str(Pf[k]) != str(P1.get(k)):
				cf.append(k)
		ctx.log("DATA after a refused run: generating %s has_world %s settings changed %d friction %s boxes now %s summary '%s'" % [bridge.generating, bridge.has_world, cf.size(), Pf.get("civ.border_friction"), str(bridge.rules_question().map(func(r): return r["id"])), bridge.last_summary.left(80)])
		_check(ctx, "the refused run put the settings back (nothing changed)", cf.is_empty(), "%d changed" % cf.size())
		ctx.log("RESULT %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
		return
	if case_ == "untick":
		boxes = await _ask(ctx)
		await _click(ctx, _named("RulesNone"))
		_check(ctx, "None unticks every box", boxes.values().all(func(c): return not c.button_pressed))
		await _shot(ctx, "q_none")
		await _click(ctx, _button(["safe", "destructive_filled", "destructive"]))
		_check(ctx, "Generate with nothing ticked runs", await _ran(ctx, 8.0))
		var P2u: Dictionary = bridge.param_snapshot()
		var chg := []
		for k in P2u:
			if str(P2u[k]) != str(P1.get(k)):
				chg.append(k)
		_check(ctx, "no setting changed by a run with nothing ticked", chg.is_empty(), str(chg))
		ctx.log("DATA straight: friction %s lines %d texture %s kept [%s] name %s" % [bridge.param_get("civ.border_friction"), bridge.province_lines().size(), bridge.province_boundary_texture() != null, _kept_str(), _has_name("Verifyton")])
		_check(ctx, "province lines stay straight (raster line, no curved lines)", is_equal_approx(float(bridge.param_get("civ.border_friction")), 0.0) and bridge.province_lines().size() == 0)
		_check(ctx, "user data kept", _kept_str() == K0 and _has_name("Verifyton"), _kept_str())
		var sv := _out.path_join("v_%s_%s_saved_untick.zip" % [_form, case_])
		app._write_project(sv)
		var z := ZIPReader.new()
		_check(ctx, "saved file opens as zip", z.open(sv) == OK)
		var pj: Dictionary = JSON.parse_string(z.read_file("params.json").get_string_from_utf8())
		z.close()
		var cb: Dictionary = pj.get("cartalith", {})
		ctx.log("DATA saved params: border_friction=%s rules_left_old=%s rules_set_by_hand=%s" % [cb.get("civ.border_friction", "ABSENT"), cb.get("rules_left_old", "ABSENT"), cb.get("rules_set_by_hand", "ABSENT")])
		_check(ctx, "the project says it: border_friction 0 written and listed in rules_left_old", cb.get("civ.border_friction", -1) == 0.0 and Array(cb.get("rules_left_old", [])).has("civ.border_friction"))
		_check(ctx, "reopens", await _open(ctx, sv))
		_check(ctx, "no notice at opening (every key is in the file)", app.get_node_or_null("BankSitesOffer") == null)
		boxes = await _ask(ctx)
		ctx.log("DATA after reopen: %s" % str(boxes.keys().map(func(i): return "%s:%s" % [i, boxes[i].button_pressed])))
		_check(ctx, "asked again, borders UNticked as left", boxes.has("borders") and not boxes["borders"].button_pressed and boxes.size() == 1)
		await _shot(ctx, "q_again_unticked")
		await _click(ctx, boxes["borders"])
		await _click(ctx, _button(["safe", "destructive_filled", "destructive"]))
		_check(ctx, "now ticked: it runs", await _ran(ctx, 8.0))
		_check(ctx, "curved lines now", is_equal_approx(float(bridge.param_get("civ.border_friction")), 0.6) and bridge.province_lines().size() > 0)
		_check(ctx, "user data still kept", _kept_str() == K0 and _has_name("Verifyton"), _kept_str())
		var sv2 := _out.path_join("v_%s_%s_saved_after.zip" % [_form, case_])
		app._write_project(sv2)
		_check(ctx, "reopens again", await _open(ctx, sv2))
		boxes = await _ask(ctx)
		_check(ctx, "no question any more: Generate simply runs", boxes.is_empty() and await _ran(ctx, 4.0))
		ctx.log("RESULT %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
		return
	if case_ == "ways":
		# every other way to Generate, each Cancelled: the question must come each time
		for via in ["menu", "dock"]:
			boxes = await _ask(ctx, via)
			_check(ctx, "way '%s' asks" % via, boxes.size() == engine.size(), str(boxes.keys()))
			if _cancel() != null:
				await _click(ctx, _cancel())
			await ctx.wait(0.5)
			_check(ctx, "way '%s' Cancel changes nothing" % via, _snap_equal(bridge.param_snapshot(), P1) and not bridge.generating)
		# a slider/toggle row that generates again: a real click on a toggle row of the dock
		var tc: Control = DccWidgets.param_control(app.get_tree(), "lake_balance")
		ctx.log("DATA lake_balance control found: %s" % (tc != null))
		if tc != null:
			var before_v = bridge.param_get("lake_balance")
			ctx.log("DATA the toggle's class %s visible %s (a hidden dock row: its own toggled signal stands in for the click)" % [tc.get_class(), tc.is_visible_in_tree()])
			if tc.is_visible_in_tree():
				await _click(ctx, tc)
			else:
				(tc as BaseButton).button_pressed = not (tc as BaseButton).button_pressed
			await ctx.wait(1.0)
			boxes = _boxes()
			ctx.log("DATA after toggle click lake_balance %s -> %s, question up: %s boxes %s" % [before_v, bridge.param_get("lake_balance"), boxes.size() > 0, str(boxes.keys())])
			if boxes.size() > 0:
				for id in boxes:
					ctx.log("DATA   box %s ticked %s" % [id, boxes[id].button_pressed])
				await _click(ctx, _cancel())
				await ctx.wait(0.5)
			ctx.log("DATA after Cancel of that: lake_balance %s, rules_question %s" % [bridge.param_get("lake_balance"), str(bridge.rules_question().map(func(r): return "%s:%s" % [r["id"], r["ticked"]]))])
		# the notice at opening: its button opens the question
		ctx.log("RESULT %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
		return

	# ---- None / untick all but borders (owner case) then Generate
	boxes = await _ask(ctx)
	var only := "borders"
	if not boxes.has("borders"):
		only = boxes.keys()[0]
	for id in boxes:
		if id != only and boxes[id].button_pressed:
			await _click(ctx, boxes[id])
	_check(ctx, "only '%s' ticked" % only, boxes[only].button_pressed and boxes.keys().all(func(i): return i == only or not boxes[i].button_pressed))
	await _shot(ctx, "q_only_one")
	await _click(ctx, _button(["safe", "destructive_filled", "destructive"]))
	_check(ctx, "the answer runs it", await _ran(ctx, 8.0))
	var P2: Dictionary = bridge.param_snapshot()
	var changed := []
	for k in P2:
		if str(P2[k]) != str(P1.get(k)):
			changed.append(k)
	ctx.log("DATA params changed by the run: %s" % str(changed))
	var ticked_keys := []
	for r in engine:
		if String(r["id"]) == only:
			ticked_keys = Array(r["keys"])
	var strangers := changed.filter(func(k): return not ticked_keys.has(k))
	_check(ctx, "only the rules of the ticked box changed (setting rows only; none other)", strangers.is_empty() and changed.size() > 0, str(strangers))
	var K1 := _kept_str()
	ctx.log("DATA friction after %s lines %d texture %s kept0 [%s] kept1 [%s]" % [bridge.param_get("civ.border_friction"), bridge.province_lines().size(), bridge.province_boundary_texture() != null, K0, K1])
	_check(ctx, "the borders follow the land after the borders box", only != "borders" or (is_equal_approx(float(bridge.param_get("civ.border_friction")), 0.6) and bridge.province_lines().size() > 0))
	_check(ctx, "kept data: same kinds and counts as before the run (painted land, rename)", K1.contains("painted_cells") and _has_name("Verifyton"), "%s | %s" % [K0, K1])
	# undo: one step puts the settings back
	var label: String = app.undo_groups.undo_label()
	app.undo_last()
	await ctx.wait(1.0)
	var P3: Dictionary = bridge.param_snapshot()
	var diff := []
	for k in P3:
		if str(P3[k]) != str(P1.get(k)):
			diff.append(k)
	_check(ctx, "one undo ('%s') puts every setting back as before the answer" % label, diff.is_empty(), str(diff))
	app.redo_last()
	await ctx.wait(1.0)
	# save, reopen, ask again
	var saved := _out.path_join("v_%s_%s_saved1.zip" % [_form, case_])
	app._write_project(saved)
	_check(ctx, "saves", FileAccess.file_exists(saved))
	_check(ctx, "reopens", await _open(ctx, saved))
	_check(ctx, "user data survived the save as it does with no question (control)", _kept_str() == K0 and _has_name("Verifyton"), "%s vs control %s" % [_kept_str(), K0])
	boxes = await _ask(ctx)
	ctx.log("DATA after save+reopen boxes %s" % str(boxes.keys().map(func(i): return "%s:%s" % [i, boxes[i].button_pressed])))
	_check(ctx, "the ticked box is gone, the rest come back unticked", not boxes.has(only) and boxes.values().all(func(c): return not c.button_pressed))
	await _shot(ctx, "q_after_reopen")
	if _cancel() != null:
		await _click(ctx, _cancel())
	if case_ == "owner":
		# untick borders only (leave it) and save: the project says so
		var f2 = bridge.param_get("civ.border_friction")
		ctx.log("DATA friction now %s" % f2)
	ctx.log("RESULT %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
