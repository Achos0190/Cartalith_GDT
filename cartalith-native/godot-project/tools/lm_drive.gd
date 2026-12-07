extends RefCounted
## `LABEL_MANAGER_SCOPE.md` LM-0 and LM-2 (Ruling JK, 2026-12-07): the Label manager's read model measured on real worlds,
## and its window driven with real input in the REAL shell.
## Run: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop res://tools/lm_drive.gd --dll DLL --out DIR
##       --root C:/cw/<own scratch> --timeout 1500` with env
##   LM_MODE    `measure` (LM-0: counts and timings, no window) or `window` (LM-2: the window's bars), default `window`;
##   LM_SHOTS   a directory for frames (window mode);
##   LM_SEED, LM_GRID (`WxH`), LM_KM, LM_SEA: the world (default the shell's default world: 483920, 2048x1311, 1200, 0.42);
##   LM_SYNTH   hand labels added to reach this many rows (default 5000; 0 = none);
##   LM_MUTATE  a probe-side mutant: `ungrouped` (bulk Hide as one engine call per row, so it is 200 undo steps),
##              `nolocate` (Locate skips the centring) -- each must turn a check red (exit 1).
## Steps (window): past the welcome card with a real click; the world by the engine call Create makes; the markers, the
## landmark run and the labelling pass the shell runs; synthetic hand labels; Records > Label manager... through the menu
## bar with real clicks and keys; then the LM-2 bars below, every verb pressed as a real click on its button.
## Logs `ok  ...` / `FAIL ...` lines (the launcher exits 1 on a FAIL), `LM0 ...` and `TIME ...` lines (median of 7 with
## min..max, run alone).

var _app: Node
var _fails := 0
var _ctx


func _check(what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	_ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _env(k: String, d: String) -> String:
	var v := OS.get_environment(k)
	return v if v != "" else d


func _find(t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(_ctx, t):
		return e
	return {}


func _wait_for(t: String, secs: float = 30.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := _find(t)
		if not e.is_empty():
			return e
		await _ctx.wait(0.25)
	return {}


func _click_entry(e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(_ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


## A real click on control `c` (its centre in click space), with Shift held when `shift`.
func _click(c: Control, shift: bool = false) -> void:
	var at := DriveCtx.rect_of(c).get_center()
	if not shift:
		await DriveCtx.click(_ctx, at)
		return
	DriveCtx._motion(_ctx, at)
	await DriveCtx._frames(_ctx, 2)
	for down in [true, false]:
		var e := InputEventMouseButton.new()
		e.button_index = MOUSE_BUTTON_LEFT
		e.pressed = down
		e.shift_pressed = true
		e.position = at
		e.global_position = at
		e.button_mask = 1 if down else 0
		DriveCtx._vp(_ctx).push_input(e)
		await DriveCtx._frames(_ctx, 2)
	await DriveCtx._frames(_ctx, 2)


func _shot(label: String) -> void:
	var dir := _env("LM_SHOTS", "")
	var img: Image = await _ctx.frame(4096)
	if img != null and dir != "":
		DirAccess.make_dir_recursive_absolute(dir)
		img.save_png("%s/%s.png" % [dir, label])


## "median (min..max)" of `xs` in ms.
func _med(xs: Array) -> String:
	var s := xs.duplicate()
	s.sort()
	return "%.2f ms (%.2f..%.2f, n=%d)" % [s[s.size() / 2], s[0], s[s.size() - 1], s.size()]


func _median(xs: Array) -> float:
	var s := xs.duplicate()
	s.sort()
	return s[s.size() / 2]


## Median-of-7 wall time of `f` (ms).
func _time7(f: Callable) -> Array:
	var xs: Array = []
	for _k in 7:
		var t0 := Time.get_ticks_usec()
		f.call()
		xs.append((Time.get_ticks_usec() - t0) / 1000.0)
	return xs


func _carto():
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CartographyWorkspace":
			return w
	return null


## The world the shell's Create makes, then what the shell runs after it: the markers, the landmark run, the labelling pass
## and the river names (`viewport.refresh`).
func _make_world() -> void:
	var size: Vector2 = _app.get_viewport().get_visible_rect().size
	if size.x < 700.0:
		await _click_entry(await _wait_for("+ NEW WORLD"))
		await _click_entry(await _wait_for("CANCEL"))
	else:
		await _click_entry(await _wait_for("Continue without a world"))
	await _ctx.wait(1.0)
	var grid := _env("LM_GRID", "2048x1311").split("x")
	_app.bridge.generate({"seed": int(_env("LM_SEED", "483920")), "width_km": float(_env("LM_KM", "1200")),
		"grid_w": int(grid[0]), "grid_h": int(grid[1]), "archetype": "", "villages": true, "sea_level": float(_env("LM_SEA", "0.42"))}, true)
	while _app.bridge.generating:
		await _app.get_tree().create_timer(0.25).timeout
	await _ctx.wait(2.0)
	var t_end := Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < t_end and not _app.bridge.market_table_ready():
		await _ctx.wait(0.5)
	var lr: Dictionary = await _app.bridge.landmark_run()
	_ctx.log("landmark run ok %s placed %s" % [str(lr.get("ok", false)), str(lr.get("placed", 0))])
	_app.viewport.refresh()
	await _ctx.wait(1.0)
	_carto()._regenerate_labels()
	await _ctx.wait(1.5)
	_app.viewport.refresh()
	await _ctx.wait(1.0)


## Per-kind counts of `label_manager_rows` columns, `{kind_key: n}`.
func _kind_counts(d: Dictionary) -> Dictionary:
	var out := {}
	var kk: PackedStringArray = d.get("kind_keys", PackedStringArray())
	for c in (d.get("kind", PackedByteArray()) as PackedByteArray):
		out[kk[c]] = int(out.get(kk[c], 0)) + 1
	return out


## LM-0's contract checks and timings on the current world.
func _measure(tag: String) -> void:
	var b = _app.bridge
	var d: Dictionary = b.label_manager_rows()
	var keys: PackedStringArray = d["keys"]
	var kc := _kind_counts(d)
	var total := 0
	for k in kc:
		total += int(kc[k])
	var uniq := {}
	var empty_keys := 0
	for k in keys:
		uniq[k] = true
		if k == "":
			empty_keys += 1
	var flags: PackedByteArray = d["flags"]
	var fac: PackedInt32Array = d["faction"]
	var unclaimed_zero := 0
	var claimed := 0
	for i in keys.size():
		if (flags[i] & 8) == 0 and fac[i] == 0:
			unclaimed_zero += 1
		if (flags[i] & 8) != 0:
			claimed += 1
	var named := 0
	for s in b.settlements():
		if String((s as Dictionary).get("name", "")) != "":
			named += 1
	_ctx.log("LM0 %s rows=%d per_kind=%s claimed=%d settlements_named=%d render_rows=%d auto_rows=%d hand=%d" % [tag, keys.size(), str(kc),
		claimed, named, b.labels_render_list().size(), b.auto_label_list().size(), b.label_list().size()])
	_check("%s: every row has a key, keys unique" % tag, empty_keys == 0 and uniq.size() == keys.size(), "empty %d unique %d of %d" % [empty_keys, uniq.size(), keys.size()])
	_check("%s: category counts sum to the row count" % tag, total == keys.size(), "%d vs %d" % [total, keys.size()])
	_check("%s: one settlement row per named settlement" % tag, int(kc.get("settlement", 0)) == named, "%d rows, %d settlements" % [int(kc.get("settlement", 0)), named])
	_check("%s: no Unclaimed row carries faction 0" % tag, unclaimed_zero == 0, "%d" % unclaimed_zero)
	var wg = b.world_gen
	_ctx.log("TIME %s n=%d label_list %s" % [tag, keys.size(), _med(_time7(func() -> void: wg.label_list()))])
	_ctx.log("TIME %s n=%d auto_label_list %s" % [tag, keys.size(), _med(_time7(func() -> void: wg.auto_label_list()))])
	_ctx.log("TIME %s n=%d labels_render_list %s" % [tag, keys.size(), _med(_time7(func() -> void: wg.labels_render_list()))])
	var cols := _time7(func() -> void: wg.label_manager_rows())
	_ctx.log("TIME %s n=%d label_manager_rows(columnar) %s" % [tag, keys.size(), _med(cols)])
	if keys.size() >= 5000:
		_check("%s: the columnar read at %d rows is at most 40 ms (median of 7)" % [tag, keys.size()], _median(cols) <= 40.0, _med(cols))


## Hand labels added (one engine call each, as the Label tool adds them) until the read model lists `n` rows.
func _synth(n: int) -> void:
	var g: Vector2i = _app.bridge.grid_size()
	var have: int = (_app.bridge.label_manager_rows()["keys"] as PackedStringArray).size()
	var t0 := Time.get_ticks_msec()
	var k := 0
	while have + k < n:
		_app.bridge.world_gen.label_create(float((k * 37) % g.x) + 0.5, float((k * 53) % g.y) + 0.5, "Synth %04d" % k)
		k += 1
	_app.bridge.world_gen.label_select(-1)
	_ctx.log("synth: %d hand labels added in %d ms" % [k, Time.get_ticks_msec() - t0])
	_app.viewport.refresh_annotations() if _app.viewport.has_method("refresh_annotations") else null
	await _ctx.wait(1.0)


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	var mode := _env("LM_MODE", "window")
	await _make_world()
	if mode == "measure":
		await _measure("world")
		var n := int(_env("LM_SYNTH", "5000"))
		if n > 0:
			await _synth(n)
			await _measure("synth")
		_ctx.log("measure done, fails %d" % _fails)
		return
	var n := int(_env("LM_SYNTH", "5000"))
	if n > 0:
		await _synth(n)
	await _window()
	_ctx.log("window done, fails %d" % _fails)


# ---------------------------------------------------------------------------- LM-2 window bars

func _lm():
	return _app.get("label_manager_window")


func _rows() -> Dictionary:
	return _app.bridge.label_manager_rows()


func _key_where(pred: Callable) -> String:
	var d := _rows()
	var keys: PackedStringArray = d["keys"]
	for i in keys.size():
		if pred.call(d, i):
			return keys[i]
	return ""


func _flags_of(key: String) -> int:
	var d := _rows()
	var i := (d["keys"] as PackedStringArray).find(key)
	return int((d["flags"] as PackedByteArray)[i]) if i >= 0 else -1


## Brings row `key` into view (the window's own scroll) and returns its slot.
func _slot(key: String) -> Control:
	var w = _lm()
	w.scroll_to_key(key)
	await DriveCtx._frames(_ctx, 3)
	return w.slot_for_key(key)


func _press_verb(key: String, verb: String) -> bool:
	var s := await _slot(key)
	if s == null:
		_ctx.log("   no slot for %s" % key)
		return false
	var b: Button = s.get_node("Row/Acts/" + verb)
	if not b.visible or b.disabled:
		_ctx.log("   %s on %s is %s" % [verb, key, "hidden" if not b.visible else "disabled"])
		return false
	await _click(b)
	await _ctx.wait(0.3)
	return true


## The open confirmation dialog's OK button (`DccWidgets.confirm`), or null.
func _confirm_ok() -> Button:
	for n in _app.get_tree().root.find_children("*", "ConfirmationDialog", true, false):
		var c := n as ConfirmationDialog
		if c.visible:
			return c.get_ok_button()
	return null


func _confirm_text() -> String:
	for n in _app.get_tree().root.find_children("*", "ConfirmationDialog", true, false):
		var c := n as ConfirmationDialog
		if c.visible:
			return c.dialog_text
	return ""


func _window() -> void:
	var mut := _env("LM_MUTATE", "")
	var opened: bool = await DriveCtx.menu_open(_ctx, "Records", "Label manager")
	await _ctx.wait(1.0)
	var w = _lm()
	_check("Records > Label manager... opens the window", opened and w != null and w.visible)
	if w == null:
		return
	var d := _rows()
	var n: int = (d["keys"] as PackedStringArray).size()
	await _shot("lm_open_desktop")
	# -- open time at n rows, and the pool bound
	var opens: Array = []
	for _k in 7:
		w.hide()
		await DriveCtx._frames(_ctx, 2)
		var t0 := Time.get_ticks_usec()
		_app.open_label_manager()
		opens.append((Time.get_ticks_usec() - t0) / 1000.0)
		await DriveCtx._frames(_ctx, 2)
	_ctx.log("TIME open n=%d %s" % [n, _med(opens)])
	_check("%d rows open in at most 150 ms (median of 7)" % n, n >= 5000 and _median(opens) <= 150.0, _med(opens))
	# -- scroll with real wheel events: re-bind time and the node count at several positions
	var scroll: ScrollContainer = w.get("_scroll")
	var at := DriveCtx.rect_of(scroll).get_center()
	DriveCtx._motion(_ctx, at)
	var binds: Array = []
	var max_pool := 0
	for _k in 7:
		DriveCtx._button(_ctx, at, true, MOUSE_BUTTON_WHEEL_DOWN)
		DriveCtx._button(_ctx, at, false, MOUSE_BUTTON_WHEEL_DOWN)
		await DriveCtx._frames(_ctx, 2)
		binds.append(float(w.last_bind_ms))
		max_pool = maxi(max_pool, int(w.probe_counts()["pool"]))
	_check("a wheel step scrolls the list", scroll.scroll_vertical > 0, "scroll %d" % scroll.scroll_vertical)
	_ctx.log("TIME rebind %s" % _med(binds))
	_check("a scroll step re-binds in at most 8 ms (median of 7)", _median(binds) <= 8.0, _med(binds))
	var vbar := scroll.get_v_scroll_bar()
	for frac in [0.25, 0.5, 0.75, 1.0]:
		vbar.value = vbar.max_value * frac
		await DriveCtx._frames(_ctx, 2)
		max_pool = maxi(max_pool, int(w.probe_counts()["pool"]))
	var pc: Dictionary = w.probe_counts()
	_check("at most 60 row nodes at any scroll position", max_pool <= 60 and max_pool > 0, "max pool %d, %s" % [max_pool, str(pc)])
	vbar.value = 0
	await DriveCtx._frames(_ctx, 2)
	# -- every category and faction count in the window equals the read model's
	# (a chip reads "<name> <count>" with one space since the Ruling JM fixes narrowed the chips; it was two)
	var kc := _kind_counts(d)
	var bad := []
	for k in kc:
		var chip: Button = w.find_child("LmType_" + String(k), true, false)
		if chip == null or not chip.text.ends_with(" %d" % int(kc[k])):
			bad.append("%s=%d chip %s" % [k, int(kc[k]), chip.text if chip != null else "missing"])
	var per_fac := {}
	for i in n:
		var f: int = (d["faction"] as PackedInt32Array)[i] if ((d["flags"] as PackedByteArray)[i] & 8) != 0 else -1
		per_fac[f] = int(per_fac.get(f, 0)) + 1
	for f in per_fac:
		var chip: Button = w.find_child("LmFaction_%d" % int(f), true, false)
		if chip == null or not chip.text.ends_with(" %d" % int(per_fac[f])):
			bad.append("faction %d=%d chip %s" % [int(f), int(per_fac[f]), chip.text if chip != null else "missing"])
	_check("every category and faction chip count equals the read model's", bad.is_empty(), str(bad))
	# -- Hide and Reset never delete a generated row
	var lake := _key_where(func(dd, i): return String((dd["kind_keys"] as PackedStringArray)[(dd["kind"] as PackedByteArray)[i]]) == "lake" and ((dd["flags"] as PackedByteArray)[i] & 3) == 0)
	if lake == "":
		lake = _key_where(func(dd, i): return String((dd["kind_keys"] as PackedStringArray)[(dd["kind"] as PackedByteArray)[i]]) == "region" and ((dd["flags"] as PackedByteArray)[i] & 3) == 0)
	var n0 := n
	_check("Hide on a generated row (%s) is pressed" % lake, await _press_verb(lake, "Hide"))
	_check("Hide keeps the generated row listed, hidden and edited", _rows()["count"] == n0 and _flags_of(lake) & 3 == 3, "flags %d count %d" % [_flags_of(lake), int(_rows()["count"])])
	await _shot("lm_hidden_row")
	_check("Reset on it is pressed", await _press_verb(lake, "Reset"))
	_check("Reset keeps the generated row listed, shown, unedited", _rows()["count"] == n0 and _flags_of(lake) & 3 == 0, "flags %d" % _flags_of(lake))
	# -- Delete on one hand label removes exactly it; one Undo restores it
	var hand_before: Array = _app.bridge.label_list()
	var victim := "h:%d" % (hand_before.size() - 1)
	var victim_name := String((hand_before[hand_before.size() - 1] as Dictionary).get("text", ""))
	_check("Delete on a hand row is pressed", await _press_verb(victim, "Delete"))
	await _ctx.wait(0.3)
	var ok_btn := _confirm_ok()
	_check("Delete asks first", ok_btn != null)
	if ok_btn != null:
		await _click(ok_btn)
		await _ctx.wait(0.5)
	var hand_after: Array = _app.bridge.label_list()
	var names_after := hand_after.map(func(x): return String(x.get("text", "")))
	_check("Delete removed exactly that hand label", hand_after.size() == hand_before.size() - 1 and not names_after.has(victim_name), "%d -> %d" % [hand_before.size(), hand_after.size()])
	await _click(w.get("_undo_btn"))
	await _ctx.wait(0.5)
	var hand_undo: Array = _app.bridge.label_list()
	_check("one Undo restores it", hand_undo.size() == hand_before.size() and String((hand_undo[hand_undo.size() - 1] as Dictionary).get("text", "")) == victim_name, "%d labels" % hand_undo.size())
	# -- a 200-row bulk Hide is one undo step; one Undo restores all 200 (Shift-click range over hand rows)
	var search: LineEdit = w.get("_search")
	await DriveCtx.type_text(_ctx, search, "synth ")
	await _ctx.wait(0.5)
	var flat: Array = w.get("_flat")
	var first_row := -1
	for j in flat.size():
		if flat[j] is int:
			first_row = j
			break
	var keys: PackedStringArray = w.get("_keys")
	var k_first := keys[int(flat[first_row])]
	var k_last := keys[int(flat[first_row + 199])]
	await _click(await _slot(k_first))
	await _click(await _slot(k_last), true)
	var nsel: int = (w.get("_sel") as Dictionary).size()
	_check("a click then a Shift-click selects 200 rows", nsel == 200, "%d selected" % nsel)
	var hidden0 := 0
	for f in (_rows()["flags"] as PackedByteArray):
		hidden0 += 1 if (f & 1) != 0 else 0
	if mut == "ungrouped":
		## The mutant: what a window without the bulk form would do, one engine call (one undo step) per row.
		for k in (w.get("_sel") as Dictionary).keys():
			_app.bridge.label_manager_hide(PackedStringArray([k]), true)
		w.refresh()
	else:
		await _click(w.get("_b_hide"))
	await _ctx.wait(0.5)
	var hidden1 := 0
	for f in (_rows()["flags"] as PackedByteArray):
		hidden1 += 1 if (f & 1) != 0 else 0
	var step: String = _app.undo_target_label()
	_check("bulk Hide hid 200 rows", hidden1 - hidden0 == 200, "%d -> %d" % [hidden0, hidden1])
	_check("bulk Hide is one undo step", step == "Hide 200 labels", "next undo: %s" % step)
	await _shot("lm_bulk_hidden")
	await _click(w.get("_undo_btn"))
	await _ctx.wait(0.5)
	var hidden2 := 0
	for f in (_rows()["flags"] as PackedByteArray):
		hidden2 += 1 if (f & 1) != 0 else 0
	_check("one Undo restores all 200", hidden2 == hidden0, "%d hidden after Undo" % hidden2)
	# -- a mixed bulk Delete reports the generated rows it left
	## Clear the search as a hand does: select all (type_text's Ctrl+A), then Backspace.
	await DriveCtx.type_text(_ctx, search, "")
	await DriveCtx.tap_key(_ctx, KEY_BACKSPACE)
	await _ctx.wait(0.5)
	_check("the search clears with real keys", search.text == "" and int(w.probe_counts()["flat"]) > 5000, "text '%s' %s" % [search.text, str(w.probe_counts())])
	var gen_key := _key_where(func(dd, i): return String((dd["kind_keys"] as PackedStringArray)[(dd["kind"] as PackedByteArray)[i]]) == "region")
	var hand_key := "h:0"
	(w.get("_sel") as Dictionary).clear()
	await _click(await _slot(gen_key))
	var s2 := await _slot(hand_key)
	await _click(s2.get_node("Row/Select"))
	nsel = (w.get("_sel") as Dictionary).size()
	_check("a click and a select box make a mixed selection of 2", nsel == 2, "%d" % nsel)
	var hand_n: int = _app.bridge.label_list().size()
	await _click(w.get("_b_delete"))
	await _ctx.wait(0.3)
	var ctext := _confirm_text()
	_check("the mixed Delete's confirm names the generated row it leaves", ctext.contains("1 generated label in the selection is left alone"), ctext)
	var ok2 := _confirm_ok()
	if ok2 != null:
		await _click(ok2)
		await _ctx.wait(0.5)
	var st: String = (w.get("_status") as Label).text
	_check("the mixed Delete removed the hand label only and reports the generated one", _app.bridge.label_list().size() == hand_n - 1 and (_rows()["keys"] as PackedStringArray).has(gen_key) and st.contains("1 generated label left alone"), st)
	await _click(w.get("_undo_btn"))
	await _ctx.wait(0.5)
	# -- Locate leaves the label inside the view and selected
	var reg := gen_key
	var dd := _rows()
	var ri := (dd["keys"] as PackedStringArray).find(reg)
	var p := Vector2((dd["x"] as PackedFloat64Array)[ri], (dd["y"] as PackedFloat64Array)[ri])
	## Move the view away first (the far corner from the label), so only Locate's centring can bring it back.
	var gs: Vector2i = _app.bridge.grid_size()
	_app.viewport.zoom_step(4.0)
	_app.viewport.move_view_to(0.0 if p.x > gs.x * 0.5 else gs.x - 1.0, 0.0 if p.y > gs.y * 0.5 else gs.y - 1.0)
	await DriveCtx._frames(_ctx, 2)
	if mut == "nolocate":
		## The mutant: the row is handed to the Label tool without the centring.
		_app.arm_tool("label")
		_carto().select_label_for_manager(reg, false)
	else:
		_check("Locate on a region row is pressed", await _press_verb(reg, "Locate"))
	await _ctx.wait(0.5)
	var vr: Rect2 = Rect2(Vector2.ZERO, _app.viewport.size)
	var view_pt: Vector2 = _app.viewport.grid_to_view(p.x - 0.5, p.y - 0.5)
	var ws = _carto()
	_check("Locate leaves the label inside the view", vr.has_point(view_pt), "label at %s in %s" % [str(view_pt), str(vr)])
	_check("Locate selects it with the Label tool", _app.armed_tool == "label" and String(ws.get("_auto_sel")) == reg, "tool %s sel %s" % [_app.armed_tool, String(ws.get("_auto_sel"))])
	var ov = _app.viewport.overlay
	var glow_rows: Dictionary = ov.get("_sel_label_rows")
	var glow_reg := false
	for li in glow_rows:
		glow_reg = glow_reg or String((ov._labels[li] as Dictionary).get("key", "")) == reg
	_check("Locate's label glows (selected on the map and resolved to its drawn row)", (ov.get("_sel_label_keys") as PackedStringArray).has(reg) and glow_reg,
		"keys %s rows %d" % [str(ov.get("_sel_label_keys")), glow_rows.size()])
	await _shot("lm_located")
	# Locate on a hand row selects it through the engine's selection. Hand label 1 is hidden first, so hand label 3's rank in
	# the drawn list (2) differs from its index (3): the glow must follow the index.
	_check("Hide on hand label 1 is pressed", await _press_verb("h:1", "Hide"))
	_check("Locate on a hand row is pressed", await _press_verb("h:3", "Locate"))
	await _ctx.wait(0.3)
	_check("Locate selects the hand label", _app.bridge.label_get_selected() == 3, "selected %d" % _app.bridge.label_get_selected())
	var first_idx := []
	for lb in ov._labels:
		if not bool((lb as Dictionary).get("generated", true)) and first_idx.size() < 5:
			first_idx.append(int((lb as Dictionary).get("index", -1)))
	_ctx.log("   drawn hand rows start with indices %s (hand label 1 hidden: %s)" % [str(first_idx), str(_flags_of("h:1") & 1 == 1)])
	_check("a hand label hidden in the manager leaves the map at once (no drawn row with index 1)", _flags_of("h:1") & 1 == 1 and not first_idx.has(1), str(first_idx))
	var hrows: Dictionary = ov.get("_sel_label_rows")
	var hidx := []
	for li in hrows:
		hidx.append(int((ov._labels[li] as Dictionary).get("index", -1)))
	_check("the hand label Locate took glows: its drawn row is hand index 3", (ov.get("_sel_label_keys") as PackedStringArray) == PackedStringArray(["hand:3"]) and hidx == [3],
		"keys %s row indices %s" % [str(ov.get("_sel_label_keys")), str(hidx)])
	## The row's Hide button reads "Show" on a hidden row; its node keeps the name "Hide".
	_check("Show on hand label 1 is pressed", await _press_verb("h:1", "Hide"))
	_check("the glow survives a frame with the Label tool armed", _app.armed_tool == "label" and not (ov.get("_sel_label_keys") as PackedStringArray).is_empty())
	# Edit opens the Labels category with the label's form.
	_check("Edit on a region row is pressed", await _press_verb(reg, "Edit"))
	await _ctx.wait(0.5)
	_check("Edit holds the label in the Label tool", String(ws.get("_auto_sel")) == reg)
	await _shot("lm_edit")
	# -- group by faction
	await _click(w.get("_group_fac"))
	await _ctx.wait(0.3)
	await _shot("lm_by_faction")
	var heads := 0
	for e in w.get("_flat"):
		if e is Dictionary:
			heads += 1
	_check("Group by Faction lists faction groups", String(w.get("_group")) == "faction" and heads >= 1, "%d groups" % heads)
	await _click(w.get("_group_type"))
	await _ctx.wait(0.3)
	# -- risk 2: scroll and select with real input at three window sizes (narrower than the floor, so the window's 1000 px width floor
	# applies; the mockup's; a larger one). Asked 760 wide, the window must stay at least 1000 or the bulk bar overflows.
	for sz in [Vector2i(760, 460), Vector2i(1180, 760), Vector2i(1500, 860)]:
		w.size = sz
		await DriveCtx._frames(_ctx, 4)
		var sc: ScrollContainer = w.get("_scroll")
		var c := DriveCtx.rect_of(sc).get_center()
		DriveCtx._motion(_ctx, c)
		for _k in 3:
			DriveCtx._button(_ctx, c, true, MOUSE_BUTTON_WHEEL_DOWN)
			DriveCtx._button(_ctx, c, false, MOUSE_BUTTON_WHEEL_DOWN)
			await DriveCtx._frames(_ctx, 2)
		var target: Control = null
		for s in w.get("_pool"):
			var fi: int = (s as Control).get_meta("flat", -1)
			if (s as Control).visible and fi >= 0 and (w.get("_flat") as Array)[fi] is int:
				target = s
				break
		var want := ""
		if target != null:
			want = (w.get("_keys") as PackedStringArray)[int((w.get("_flat") as Array)[int(target.get_meta("flat"))])]
			await _click(target.get_node("Row/Main"))
		var sel: Dictionary = w.get("_sel")
		_check("at %s a wheel scroll then a click selects exactly the clicked row" % str(sz), sc.scroll_vertical > 0 and sel.size() == 1 and sel.has(want),
			"scroll %d selected %s want %s" % [sc.scroll_vertical, str(sel.keys()), want])
		var past := []
		for nm in ["LmBulkClear", "LmUndo", "LmCount"]:
			var c2: Control = w.find_child(nm, true, false)
			if c2 == null or c2.get_global_rect().end.x > float(w.size.x) + 0.5:
				past.append("%s %s" % [nm, str(c2.get_global_rect().end.x) if c2 != null else "missing"])
		_check("at %s the bulk bar, the count and Undo end inside the window" % str(sz), past.is_empty(), "window %d: %s" % [w.size.x, str(past)])
		_check("at %s the pool stays at most 60 nodes" % str(sz), int(w.probe_counts()["pool"]) <= 60, str(w.probe_counts()))
		await _shot("lm_size_%dx%d" % [sz.x, sz.y])
