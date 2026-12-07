extends RefCounted
## The Label manager's fix probe (Ruling JM, 2026-12-07): the defects an independent verifier found in LM-0..LM-2
## (`docs/evidence/label-manager-verify-2026-12-07/README.md`, D1..D14), each checked in the REAL desktop shell with real
## clicks and keys, on what the map draws (pixels, and the built layers' own pick paths), not on the fix's own answer.
##
## Run (windowed; the launcher holds `C:/cw/.win_lock` and scratches APPDATA, LOCALAPPDATA and CARTALITH_CONFIG_PATH):
##   python -I tools/fennara_drive.py GODOT --shell desktop res://tools/lm_fix_drive.gd --dll DLL --out DIR --root ROOT
## Env: LMF_MODE `desktop` (UI scale 1.0, text 100 %; the default), `scale` (UI scale 1.5 and text size 150 %, applied
## live and restored) or `oldsave` (opens the save LMF_OLD, hides and shows one generated label with real clicks, and
## writes the world to LMF_SAVE/old_resaved.ctl for the caller to compare `annotations/labels.json` byte for byte);
## LMF_SHOTS a folder for full-resolution frames; LMF_LEGS a comma list of legs (`_leg_on`). Logs `ok` / `FAIL` / `GAP` /
## `INFO` lines; one FAIL makes the launcher exit 1. Every leg's mutant is named in
## `docs/evidence/label-manager-fix-2026-12-07/README.md`.
##
## Saves only in `oldsave`, and only to LMF_SAVE (a scratch folder; LMF_OLD must be a copy, it is only read). Never leaves
## a setting changed: `scale` puts UI scale and text size back on every path.

const STEP := 1.35   ## the navpad's zoom step as a literal (`ViewportHost.ZOOM_BUTTON_STEP`), not read back from the code

var _ctx
var _app
var _b
var _fails := 0
var _n := 0
var _shots := ""
var _mode := ""
## The Label manager's size when the Records menu first opened it (before any Locate docked it).
var _open_size := Vector2i.ZERO
## The key the shell remembers this window's size under (`DccWidgets.window_key`: the script's file name and the form).
const WIN_KEY := "label_manager_window@desktop"


func _check(what: String, cond: bool, detail: String = "") -> bool:
	_n += 1
	if not cond:
		_fails += 1
	_ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])
	return cond


func _info(s: String) -> void:
	_ctx.log("INFO " + s)


func _gap(s: String) -> void:
	_ctx.log("GAP  " + s)


func _env(k: String, d: String) -> String:
	var v := OS.get_environment(k)
	return v if v != "" else d


func _frames(n: int) -> void:
	await DriveCtx._frames(_ctx, n)


## A full-resolution frame of the window (never the downscaled capture), saved when LMF_SHOTS is set.
func _shot(label: String) -> Image:
	await _frames(3)
	var img: Image = await _ctx.frame(4096)
	if img != null and _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		img.save_png("%s/%s_%s.png" % [_shots, _mode, label])
	return img


func _centre(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


func _entries(pred: Callable) -> Array:
	var out: Array = []
	for e in DriveCtx.dump_ui(_ctx):
		if pred.call(e):
			out.append(e)
	return out


func _wait_entry(pred: Callable, secs: float = 30.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var es := _entries(pred)
		if not es.is_empty():
			return es[0]
		await _ctx.wait(0.25)
	return {}


func _text_is(t: String) -> Callable:
	return func(e): return str(e["text"]).strip_edges() == t


## A real click on control `c` (its centre, in click space).
func _click(c: Control) -> void:
	await DriveCtx.click(_ctx, DriveCtx.rect_of(c).get_center())
	await _frames(2)


func _k() -> float:
	return _app.get_tree().root.content_scale_factor


# ------------------------------------------------------------------------------------------------- world

func _wait_world() -> void:
	await _ctx.wait(2.0)
	var end := Time.get_ticks_msec() + 600000
	while Time.get_ticks_msec() < end and (_b.generating or not _b.has_world \
			or (_app.busy_overlay != null and _app.busy_overlay.visible)):
		await _ctx.wait(1.0)
	await _ctx.wait(4.0)
	await _frames(20)


## Past the welcome card, then New World through the File menu (real clicks) with its defaults, but for the seed, typed
## into the dialog's Seed field with real keys (LMF_SEED, default 490060) so every run and every mutant sees one world: a
## default New World draws a new seed each time, and the first runs showed worlds with no region or range row to test.
func _new_world() -> void:
	var cont := await _wait_entry(_text_is("Continue without a world"), 40.0)
	_check("boot: Continue without a world offered", not cont.is_empty())
	await DriveCtx.click(_ctx, _centre(cont))
	await _ctx.wait(0.8)
	var ok: bool = await DriveCtx.menu_open(_ctx, "File", "New world")
	_check("File > New world opens", ok)
	await _ctx.wait(1.5)
	var gen := await _wait_entry(func(e): return e["class"].contains("Button") and e["enabled"] \
		and str(e["text"]).strip_edges().to_lower() in ["generate world", "create", "create world"] \
		and (_app.get_node(NodePath(e["path"])) as Node).get_window() != _app.get_window(), 20.0)
	_check("New World offers its generate button", not gen.is_empty())
	if gen.is_empty():
		return
	var want_seed := _env("LMF_SEED", "490060")
	var seed_box: SpinBox = null
	var typed := ""
	for nd in _app.get_tree().root.find_children("*", "SpinBox", true, false):
		var holder: Node = nd.get_parent()
		while holder != null and seed_box == null:
			if "seed_input" in holder and holder.get("seed_input") == nd:
				seed_box = nd
			holder = holder.get_parent()
	if _check("New World has its Seed field", seed_box != null and seed_box.is_visible_in_tree()):
		typed = await DriveCtx.type_text(_ctx, seed_box.get_line_edit(), want_seed)
		_check("the Seed field holds the typed seed", typed == want_seed, typed)
	await DriveCtx.click(_ctx, _centre(gen))
	await _wait_world()
	_check("a world from New World's defaults exists", _b.has_world and _b.grid_size().x >= 1024, str(_b.grid_size()))
	_info("world: seed typed %s (the field read %s); grid %s; label rows %d" % [want_seed, typed, str(_b.grid_size()), int(_rows().get("count", 0))])


## Hand labels for the checks (engine calls, setup only): three beside claimed settlements, one in the map's corner.
var _hand_names := ["LMF Hand A", "LMF Hand B", "LMF Hand C", "LMF Sea Note"]
var _hand_spots: Array = []     ## where they stand, grid cells
var _crowded_key := ""          ## the settlement LMF Hand A stands beside: at deep zoom the growing hand label crowds its name out
func _add_hand_labels() -> void:
	var d := _rows()
	var keys: PackedStringArray = d["keys"]
	var fl: PackedByteArray = d["flags"]
	var xs: PackedFloat64Array = d["x"]
	var ys: PackedFloat64Array = d["y"]
	var spots: Array = []
	var gx: float = _b.grid_size().x
	var names: PackedStringArray = d["text"]
	for i in range(keys.size() - 1, -1, -1):
		## a name no other row's name contains, as `_pick_rows` asks of every row it hands a leg (the search finds it alone)
		var holders := 0
		for nm in names:
			holders += 1 if nm.to_lower().contains(names[i].to_lower()) else 0
		if _kind_of(d, i) == "settlement" and holders == 1 and (fl[i] & 8) != 0 and xs[i] > gx * 0.3 and xs[i] < gx * 0.7:
			spots.append(Vector2(xs[i] + 3.0, ys[i] + 2.0))
			if spots.size() == 1:
				_crowded_key = keys[i]
		if spots.size() >= 3:
			break
	while spots.size() < 3:
		spots.append(Vector2(gx * 0.5 + spots.size() * 10, _b.grid_size().y * 0.5))
	spots.append(Vector2(2.5, 2.5))
	_hand_spots = spots
	for k in 4:
		_b.world_gen.label_create(spots[k].x, spots[k].y, _hand_names[k])
	_b.world_gen.label_select(-1)
	_app.viewport.refresh_annotations()
	await _frames(5)


# ------------------------------------------------------------------------------------------------- read model

func _rows() -> Dictionary:
	return _b.label_manager_rows()


func _lm():
	return _app.get("label_manager_window")


func _kind_of(d: Dictionary, i: int) -> String:
	return String((d["kind_keys"] as PackedStringArray)[(d["kind"] as PackedByteArray)[i]])


func _flags(key: String) -> int:
	var d := _rows()
	var i := (d["keys"] as PackedStringArray).find(key)
	return int((d["flags"] as PackedByteArray)[i]) if i >= 0 else -1


func _key_named(name: String) -> String:
	var d := _rows()
	var i := (d["text"] as PackedStringArray).find(name)
	return (d["keys"] as PackedStringArray)[i] if i >= 0 else ""


# ------------------------------------------------------------------------------------------------- window helpers

func _open_from_menu() -> bool:
	var ok: bool = await DriveCtx.menu_open(_ctx, "Records", "Label manager")
	await _ctx.wait(0.8)
	var w = _lm()
	return ok and w != null and w.visible


func _close_window() -> void:
	var w = _lm()
	if w == null or not w.visible:
		return
	await _click(w.get_ok_button())
	await _ctx.wait(0.4)


func _ensure_open() -> void:
	var w = _lm()
	if w == null or not w.visible:
		await _open_from_menu()


## Empties the window's search with real keys (select all, then Backspace), so the whole list is shown again.
func _clear_search() -> void:
	var w = _lm()
	if w == null or not w.visible or String((w.get("_search") as LineEdit).text) == "":
		return
	## A click first, always: the field can still be its own window's focus owner while another window is the active
	## one (after a dialog closed), and the keys would then go to that other window.
	await _click(w.get("_search"))
	await DriveCtx.type_text(_ctx, w.get("_search"), "")
	await DriveCtx.tap_key(_ctx, KEY_BACKSPACE)
	await _frames(3)


## Finds row `key` by typing its name into the window's search (real keys) and scrolling it into the list's view; its
## slot, or null when the row is not listed or its slot is not inside the list (a click there would land elsewhere).
func _find_row(key: String, name: String) -> Control:
	var w = _lm()
	await _click(w.get("_search"))
	await DriveCtx.type_text(_ctx, w.get("_search"), name)
	await _frames(3)
	w.scroll_to_key(key)
	await _frames(3)
	var s: Control = w.slot_for_key(key)
	if s == null:
		return null
	var list: Control = w.get("_scroll")
	var lr: Rect2 = list.get_screen_transform() * Rect2(Vector2.ZERO, list.size)
	var sr: Rect2 = s.get_screen_transform() * Rect2(Vector2.ZERO, s.size)
	return s if lr.grow(1.0).encloses(sr) else null


## A real click on one of a row's verbs (`Locate`, `Edit`, `Hide` (also Show), `Delete`).
func _verb(key: String, name: String, verb: String) -> bool:
	var s := await _find_row(key, name)
	if s == null:
		_ctx.log("     no slot for %s (%s)" % [key, name])
		return false
	var b: Button = s.get_node("Row/Acts/" + ("Hide" if verb == "Show" else verb))
	if not b.is_visible_in_tree() or b.disabled:
		_ctx.log("     %s on %s is %s" % [verb, key, "hidden" if not b.is_visible_in_tree() else "disabled"])
		return false
	await _click(b)
	await _ctx.wait(0.4)
	return true


func _confirm() -> ConfirmationDialog:
	for nd in _app.get_tree().root.find_children("*", "ConfirmationDialog", true, false):
		if (nd as ConfirmationDialog).visible:
			return nd
	return null


## The window WITH its title bar, in the root's canvas units (an embedded window's `position` is its content's corner).
func _win_rect() -> Rect2:
	var w = _lm()
	var th := float(w.get_theme_constant("title_height"))
	return Rect2(Vector2(w.position) - Vector2(0, th), Vector2(w.size) + Vector2(0, th))


func _grid_canvas(x: float, y: float) -> Vector2:
	var vp: Control = _app.viewport
	return vp.get_screen_transform() * vp.grid_to_view(x, y)


func _vp_rect() -> Rect2:
	var vp: Control = _app.viewport
	return vp.get_screen_transform() * Rect2(Vector2.ZERO, vp.size)


func _screen() -> Rect2:
	return Rect2(Vector2.ZERO, _app.get_viewport().get_visible_rect().size)


## Pixels of `a` against `b` inside canvas rect `r` whose largest channel differs by more than 24/255 (a name's ink against
## the terrain under it is far past that in both palettes; an unchanged region measures 0, the control).
func _diff(a: Image, b: Image, r: Rect2) -> int:
	if a == null or b == null:
		return -1
	var k := _k()
	var x0 := clampi(int(r.position.x * k), 0, a.get_width() - 1)
	var y0 := clampi(int(r.position.y * k), 0, a.get_height() - 1)
	var x1 := clampi(int(r.end.x * k), 0, a.get_width())
	var y1 := clampi(int(r.end.y * k), 0, a.get_height())
	var n := 0
	for y in range(y0, y1):
		for x in range(x0, x1):
			var p := a.get_pixel(x, y)
			var q := b.get_pixel(x, y)
			if maxf(maxf(absf(p.r - q.r), absf(p.g - q.g)), absf(p.b - q.b)) > 24.0 / 255.0:
				n += 1
	return n


## The canvas rect of a box given in grid cells.
func _box_canvas(b: Rect2) -> Rect2:
	var p0 := _grid_canvas(b.position.x, b.position.y)
	return Rect2(p0, _grid_canvas(b.end.x, b.end.y) - p0)


## Does the BUILT map hold the name `key`, by the paths a tap on the map uses (independent of `label_draw_state`'s dry
## run): a settlement's name through the front settlement layer's own placement plan (`pin_name_key_at`), a river's
## through the laid glyphs, any other through the live cull's list.
func _built_draws(kind: String, key: String, box: Rect2) -> bool:
	var ov = _app.viewport.overlay
	if kind == "settlement":
		var c := box.get_center()
		return String(ov.pin_name_key_at(c.x, c.y)) == key
	if kind == "river":
		for e in ov.get("_river_glyphs"):
			if String(((e as Dictionary)["row"] as Dictionary).get("key", "")) == key:
				return true
		return false
	return not (ov.undrawn_label_keys() as PackedStringArray).has(key)


## Lets the cached layers finish building for the view a Locate left (they build in the background after a zoom).
func _settle() -> void:
	await _frames(30)
	await _ctx.wait(1.2)
	await _frames(10)


# ------------------------------------------------------------------------------------------------- picking rows

## One row per kind, away from the map's edges and from the probe's hand labels, with a name no other row's name contains
## (so the search lists that row alone); plus `deep` (a settlement whose name the opening view does NOT draw: D1's case),
## `river_unlaid` (a river whose name the opening view does not lay: D2's) and `crowded` (the settlement beside LMF Hand A).
func _pick_rows() -> Dictionary:
	var d := _rows()
	var keys: PackedStringArray = d["keys"]
	var t: PackedStringArray = d["text"]
	var xs: PackedFloat64Array = d["x"]
	var ys: PackedFloat64Array = d["y"]
	var fl: PackedByteArray = d["flags"]
	var ov = _app.viewport.overlay
	var laid: Dictionary = ov.laid_line_keys()
	var out := {}
	var gx: float = _b.grid_size().x
	var gy: float = _b.grid_size().y
	var lower := PackedStringArray()
	for nm in t:
		lower.append(nm.to_lower())
	for i in keys.size():
		var k := _kind_of(d, i)
		if t[i] == "" or (fl[i] & 1) != 0:
			continue
		var holders := 0
		for nm in lower:
			holders += 1 if nm.contains(lower[i]) else 0
		if holders != 1:
			continue
		var row := {"key": keys[i], "name": t[i], "x": xs[i], "y": ys[i], "kind": k}
		if keys[i] == _crowded_key:
			out["crowded"] = row
			continue
		if k != "hand" and (xs[i] < gx * 0.2 or xs[i] > gx * 0.8 or ys[i] < gy * 0.2 or ys[i] > gy * 0.8):
			continue
		if k == "hand" and not t[i].begins_with("LMF Hand"):
			continue
		var near_hand := false
		for sp in _hand_spots:
			near_hand = near_hand or (k != "hand" and Vector2(xs[i], ys[i]).distance_to(sp) < 60.0)
		if near_hand:
			continue
		if k == "settlement" and not out.has("deep") and not bool(ov.label_draw_state(keys[i]).get("drawn", false)) \
				and String(ov.pin_name_key_at(xs[i], ys[i])) != keys[i]:
			out["deep"] = row
			continue
		if k == "river" and not out.has("river_unlaid") and not laid.has(keys[i]):
			out["river_unlaid"] = row
			continue
		if not out.has(k):
			out[k] = row
	## A landmark's name is its kind's ("Sacred grove") and repeats, so a world may have none that is the only holder
	## of its name: seed 490060 had one at `5230a845` and has none at `b5e8574d`. The legs reach a row by its key
	## (`_find_row`), so a shared name will do then; the same position rules as above still apply.
	if not out.has("landmark"):
		for i in keys.size():
			if _kind_of(d, i) != "landmark" or t[i] == "" or (fl[i] & 1) != 0:
				continue
			if xs[i] < gx * 0.2 or xs[i] > gx * 0.8 or ys[i] < gy * 0.2 or ys[i] > gy * 0.8:
				continue
			var clear := true
			for sp in _hand_spots:
				clear = clear and Vector2(xs[i], ys[i]).distance_to(sp) >= 60.0
			if clear:
				out["landmark"] = {"key": keys[i], "name": t[i], "x": xs[i], "y": ys[i], "kind": "landmark"}
				break
	## The shortest river course of at least five cells (among the rows a leg may use): its name has room only deep in
	## the zoom range (seed 490060: "Aelel'ashade River", first laid at zoom 80.6, 14 navpad steps from the
	## opening view), so a Locate that gives up after a dozen steps never shows it.
	var shortest := INF
	for r in ov.get("_river_label_rows"):
		var pts: PackedVector2Array = (r as Dictionary).get("points", PackedVector2Array())
		var rk := String((r as Dictionary).get("key", ""))
		var ri := keys.find(rk)
		if ri < 0 or pts.size() < 2 or (fl[ri] & 1) != 0 or t.count(t[ri]) != 1:
			continue
		var holders := 0
		for nm in lower:
			holders += 1 if nm.contains(lower[ri]) else 0
		var length := 0.0
		for pi in range(1, pts.size()):
			length += pts[pi - 1].distance_to(pts[pi])
		if holders == 1 and length >= 5.0 and length < shortest:
			shortest = length
			out["river_short"] = {"key": rk, "name": t[ri], "x": xs[ri], "y": ys[ri], "kind": "river", "length": length}
	return out


# ------------------------------------------------------------------------------------------------- legs

## D11: the footer's Undo is disabled while the shell has nothing to undo, enabled by a step, disabled again by undoing it.
func _leg_undo(row: Dictionary) -> void:
	await _ensure_open()
	var w = _lm()
	var undo: Button = w.get("_undo_btn")
	if _app.can_undo_any():
		_gap("U the shell already holds an undo step on a fresh world (%s): the disabled state cannot be shown here" % _app.undo_target_label())
		return
	_check("U1 nothing to undo: the footer's Undo is disabled", undo.disabled)
	await _shot("undo_disabled")
	await _verb(row["key"], row["name"], "Hide")
	_check("U2 after a Hide the footer's Undo is enabled", not undo.disabled)
	await _click(undo)
	await _ctx.wait(0.5)
	_check("U3 Undo (real click) shows the label again", (_flags(row["key"]) & 1) == 0, "flags %d" % _flags(row["key"]))
	_check("U4 with the step undone the footer's Undo is disabled again", undo.disabled)
	await _clear_search()


## D12: the filter chips flow like the mockup's (short chips share a line), D5's row pitch at this text size, LM-2's bars.
func _leg_layout(tag: String) -> void:
	await _ensure_open()
	var w = _lm()
	await _frames(4)
	var flow: Control = w.get("_type_flow")
	var ys := {}
	var chips := 0
	for c in flow.get_children():
		if (c as Control).visible:
			chips += 1
			ys[int((c as Control).position.y)] = true
	if is_equal_approx(DccSettings.text_size(), 1.0):
		_check("%s C1 the type chips flow: at least two share a line (%d chips on %d lines)" % [tag, chips, ys.size()],
			chips >= 4 and ys.size() < chips, "%d chips, %d lines" % [chips, ys.size()])
		_check("%s C2 the type chips take at most 5 lines (the mockup's eight take 4)" % tag, ys.size() <= 5, "%d lines" % ys.size())
	else:
		_info("%s chips: %d on %d lines at text size %.2f (a 150 %% chip is wider than half the 208 px column)" % [tag, chips, ys.size(), DccSettings.text_size()])
	var out_of_col := 0
	for c in flow.get_children():
		if (c as Control).visible and (c as Control).position.x + (c as Control).size.x > flow.size.x + 0.5:
			out_of_col += 1
	_check("%s C3 no chip runs past the filters column" % tag, out_of_col == 0, str(out_of_col))
	# D5: every listed row's two text lines fit the row
	var rh: float = float(w.get("_row_h"))
	var clipped := []
	var rows := 0
	var need_max := 0.0
	for s in (w.get("_pool") as Array):
		var sl := s as Control
		if not sl.visible or not (sl.get_node("Row") as Control).visible:
			continue
		rows += 1
		var main: Control = sl.get_node("Row/Main")
		var need: float = main.get_combined_minimum_size().y
		need_max = maxf(need_max, need)
		var meta: Control = sl.get_node("Row/Main/Meta")
		var mr: Rect2 = meta.get_screen_transform() * Rect2(Vector2.ZERO, meta.size)
		var sr: Rect2 = sl.get_screen_transform() * Rect2(Vector2.ZERO, sl.size)
		if need > sl.size.y + 0.5 or mr.end.y > sr.end.y + 0.5 or mr.position.y < sr.position.y - 0.5:
			if clipped.size() < 4:
				clipped.append("needs %.0f in %.0f, second line %.0f..%.0f in row %.0f..%.0f" % [need, sl.size.y, mr.position.y, mr.end.y, sr.position.y, sr.end.y])
	_info("%s ROWH pitch %.0f, two text lines need %.0f, %d rows listed, text size %.2f" % [tag, rh, need_max, rows, DccSettings.text_size()])
	_check("%s R1 rows are listed" % tag, rows >= 3, str(rows))
	_check("%s R2 every row's name and second line fit inside its row" % tag, clipped.is_empty(), str(clipped))
	if is_equal_approx(DccSettings.text_size(), 1.0):
		_check("%s R3 at text size 100 %% the row pitch is the mockup's 38 px" % tag, is_equal_approx(rh, 38.0), str(rh))
	else:
		_check("%s R3 at text size 150 %% the row pitch grew past 38 px to hold the 46 px the lines need" % tag, rh >= 46.0 and rh <= 56.0, str(rh))
	var pc: Dictionary = w.probe_counts()
	_info("%s LM-2 %s last_bind_ms %.2f" % [tag, str(pc), float(w.get("last_bind_ms"))])
	_check("%s R4 LM-2: at most 60 row nodes" % tag, int(pc.get("pool", 999)) <= 60, str(pc))
	_check("%s R5 LM-2: the last re-bind took at most 8 ms" % tag, float(w.get("last_bind_ms")) <= 8.0, str(w.get("last_bind_ms")))
	await _shot("layout_" + tag)


## D1 / D2 / D3 for one row: a real click on Locate, then the name must be DRAWN (the built map says so and pixels move
## when it is hidden), inside the map, clear of the window, with the window still open and on the screen.
func _leg_locate(tag: String, row: Dictionary, expect: String) -> void:
	await _ensure_open()
	var w = _lm()
	var kind: String = row["kind"]
	var key: String = row["key"]
	var vp = _app.viewport
	var ov = vp.overlay
	var z0: float = vp.zoom()
	var ok := await _verb(key, row["name"], "Locate")
	_check("%s: Locate pressed on '%s'" % [tag, row["name"]], ok)
	if not ok:
		return
	await _settle()
	var z1: float = vp.zoom()
	var steps: int = int(w.get("last_locate_steps"))
	var st: Dictionary = ov.label_draw_state(key)
	var status: String = (w.get("_status") as Label).text
	_info("%s LOCATE zoom %.3f -> %.3f (%d steps); state %s; window %s; status: %s" % [tag, z0, z1, steps, str(st), str(_win_rect()), status])
	var box: Rect2
	if kind == "hand":
		# a hand-placed label is always drawn; its box is the one the map inks (the overlay's own measure of the row)
		box = Rect2(row["x"] - 0.01, row["y"] - 0.01, 0.02, 0.02)
		var g: Vector2 = Vector2(_b.grid_size())
		var dr: Rect2 = ov._displayed_rect()
		for lb in ov.get("_labels"):
			if String((lb as Dictionary).get("text", "")) == String(row["name"]) and not bool((lb as Dictionary).get("generated", false)):
				var lbx: Rect2 = ov._label_local_box(lb, dr)
				box = Rect2((lbx.position - dr.position) / dr.size * g, lbx.size / dr.size * g)
	else:
		if expect == "maybe" and not bool(st.get("drawn", false)):
			## A name another label crowds out at every zoom tried: Locate must say so and put the zoom back.
			_check("%s: no zoom draws the name, and the status line says so" % tag, status.contains("no zoom tried draws its name"), status)
			_check("%s: and the zoom is back where it was" % tag, is_equal_approx(z1, z0), "%.3f -> %.3f" % [z0, z1])
			await _shot("%s_not_drawn_said_so" % tag)
			await _clear_search()
			return
		if not _check("%s: after Locate the map says the name is drawn" % tag, bool(st.get("drawn", false)), str(st)):
			await _shot("%s_not_drawn" % tag)
			return
		box = st["box"]
		_check("%s: the BUILT map holds the name (the pick path of its own layer)" % tag, _built_draws(kind, key, box))
	var r := _box_canvas(box)
	var pane := _vp_rect()
	var win := _win_rect()
	_check("%s: the name lies inside the map" % tag, pane.grow(1.0).encloses(r), "name %s map %s" % [str(r), str(pane)])
	_check("%s: the window does not cover the name" % tag, not win.intersects(r.grow(2.0)), "name %s window %s" % [str(r), str(win)])
	_check("%s: the window is still open, on the screen" % tag, w.visible and _screen().grow(1.0).encloses(win), "window %s screen %s" % [str(win), str(_screen())])
	_check("%s: Locate selects it and arms the Label tool" % tag, _app.armed_tool == "label", str(_app.armed_tool))
	match expect:
		"in":
			_check("%s: Locate raised the zoom to reach the name" % tag, steps > 0 and z1 > z0 * 1.2, "%.3f -> %.3f, %d steps" % [z0, z1, steps])
		"out":
			_check("%s: Locate came back OUT to where the name draws (it does not inherit the last zoom)" % tag, steps < 0 and z1 < z0 / 1.2, "%.3f -> %.3f, %d steps" % [z0, z1, steps])
		"same":
			_check("%s: a name already drawn at this zoom is located without a zoom change" % tag, steps == 0 and is_equal_approx(z1, z0), "%.3f -> %.3f, %d steps" % [z0, z1, steps])
	# pixels: with the window OPEN, hiding the name must move pixels where it is drawn, and nowhere in a control patch
	var A := await _shot("%s_A_located" % tag)
	ok = await _verb(key, row["name"], "Hide")
	_check("%s: Hide pressed" % tag, ok)
	await _settle()
	var B := await _shot("%s_B_hidden" % tag)
	var probe := r.grow(4.0).intersection(pane)
	var ctl := Rect2(pane.position + Vector2(8, 8), Vector2(80, 50))
	if ctl.intersects(r.grow(30.0)) or ctl.intersects(win):
		ctl = Rect2(Vector2(pane.end.x - 88, pane.position.y + 8), Vector2(80, 50))
	if ctl.intersects(r.grow(30.0)) or ctl.intersects(win):
		ctl = Rect2(Vector2(pane.position.x + 8, pane.end.y - 58), Vector2(80, 50))
	var dab := _diff(A, B, probe)
	var dctl := _diff(A, B, ctl)
	_check("%s: the name is really on screen: hiding it moves pixels in its box, not in the control patch" % tag,
		dab > 40 and dab > 8 * dctl, "moved %d px in %s; control %d px in %s" % [dab, str(probe), dctl, str(ctl)])
	ok = await _verb(key, row["name"], "Show")
	_check("%s: Show pressed" % tag, ok)
	await _settle()
	var C := await _shot("%s_C_shown" % tag)
	var dac := _diff(A, C, probe)
	_check("%s: Show brings it back (A against C far closer than A against B)" % tag, dac >= 0 and dac * 4 < dab, "A-C %d, A-B %d" % [dac, dab])
	if kind != "hand":
		# D7: Hide then Show of a label nobody edited leaves it unedited (no override left behind)
		var f := _flags(key)
		_check("%s: Hide then Show leaves the row unedited (flags without EDITED, bit 2)" % tag, f >= 0 and (f & 2) == 0, "flags %d" % f)
		var listed := false
		for a in _b.auto_label_list():
			if String((a as Dictionary).get("key", "")) == key:
				listed = true
				_check("%s: the override store agrees (auto_label_list: not edited, not hidden)" % tag,
					not bool((a as Dictionary).get("edited", true)) and not bool((a as Dictionary).get("hidden", true)), str((a as Dictionary).get("edited")))
		if not listed:
			_info("%s: not a row of auto_label_list (a pin or river name the run's cull left out)" % tag)
	# the least zoom: one navpad step further out the built map must NOT hold the name
	if expect == "in":
		vp.zoom_step(1.0 / STEP)
		await _settle()
		var st2: Dictionary = ov.label_draw_state(key)
		var built := false
		if kind == "settlement":
			built = String(ov.pin_name_key_at(row["x"], row["y"])) == key or (st2.get("box") is Rect2 and _built_draws(kind, key, st2["box"]))
		elif kind == "river":
			# a river's name is laid for the rivers that meet the view; one step out it must not be laid at all
			built = _built_draws(kind, key, Rect2())
		_check("%s: one step further out the name is not drawn, so Locate stopped at the least zoom that draws it" % tag,
			not built and not bool(st2.get("drawn", false)), "state %s built %s" % [str(st2), str(built)])
		vp.zoom_step(STEP)
		await _settle()
	await _clear_search()


## D13: the ON A LINE tag is per label, from the map: shown on a river whose name is laid, absent on a settlement and on
## a river whose name the view does not lay.
func _leg_on_line(rows: Dictionary) -> void:
	await _ensure_open()
	var w = _lm()
	var ov = _app.viewport.overlay
	## A river located first (a real click) from the opening view, so the view lays its name: the shortest one
	## (`_pick_rows`' `river_short`), whose name first has room 14 navpad steps in on seed 490060, so a Locate that
	## gives up after a dozen steps leaves it unlaid.
	_app.viewport.reset_view()
	await _settle()
	var z0: float = _app.viewport.zoom()
	var located := ""
	for which in ["river_short", "river_unlaid", "river"]:
		if rows.has(which):
			located = rows[which]["key"]
			_check("T Locate pressed on the river '%s'" % rows[which]["name"], await _verb(located, rows[which]["name"], "Locate"))
			await _settle()
			break
	var laid: Dictionary = ov.laid_line_keys()
	if located != "":
		_check("T Locate from the opening view ends with the river's name laid along its line", laid.has(located),
			"zoom %.3f -> %.3f, %d steps" % [z0, _app.viewport.zoom(), int(w.get("last_locate_steps"))])
	_info("T names laid along a line in this view: %d; status: %s" % [laid.size(), (w.get("_status") as Label).text])
	var d := _rows()
	var keys: PackedStringArray = d["keys"]
	var t: PackedStringArray = d["text"]
	var shown := {}
	var want := {}
	for i in keys.size():
		var k := _kind_of(d, i)
		if t.count(t[i]) != 1 or t[i] == "":
			continue
		if k == "river" and laid.has(keys[i]) and not want.has("laid river"):
			want["laid river"] = [keys[i], t[i], true]
		elif k == "river" and not laid.has(keys[i]) and not want.has("unlaid river"):
			want["unlaid river"] = [keys[i], t[i], false]
		elif k == "settlement" and not want.has("settlement"):
			want["settlement"] = [keys[i], t[i], false]
		elif k == "lake" and laid.has(keys[i]) and not want.has("lake laid on its axis"):
			want["lake laid on its axis"] = [keys[i], t[i], true]
	for what in want:
		var s := await _find_row(want[what][0], want[what][1])
		if s == null:
			_gap("T no slot for the %s '%s'" % [what, want[what][1]])
			continue
		var tag: Control = s.get_node("Row/Main").get_child(0).get_node("TagLine")
		shown[what] = tag.is_visible_in_tree()
		_check("T the %s '%s' %s the ON A LINE tag" % [what, want[what][1], "shows" if want[what][2] else "does not show"],
			tag.is_visible_in_tree() == bool(want[what][2]))
		if what == "laid river":
			await _shot("tag_on_line")
	if not want.has("laid river"):
		_gap("T no river's name is laid in this view: the shown state of the tag was not checked")
	if not want.has("unlaid river"):
		_gap("T every river's name is laid in this view: the absent state of the tag on a river was not checked")
	await _clear_search()


## D4 (and D3 for the form): Edit pressed while the shell is in WORLD ends in CARTO with the label's form on screen.
func _leg_edit(row: Dictionary) -> void:
	_app.select_domain_category("world", "")
	await _ctx.wait(0.6)
	_check("E0 the shell is in WORLD before Edit", _app.active_domain() == "world", _app.active_domain())
	await _ensure_open()
	var w = _lm()
	var ok := await _verb(row["key"], row["name"], "Edit")
	_check("E1 Edit pressed on '%s'" % row["name"], ok)
	await _settle()
	_check("E2 Edit switched the shell to CARTO", _app.active_domain() == "cartography", _app.active_domain())
	_check("E3 Edit arms the Label tool", _app.armed_tool == "label", str(_app.armed_tool))
	var fields := _entries(func(e): return e["class"] == "LineEdit" and str(e["text"]) == String(row["name"]) \
		and (_app.get_node(NodePath(e["path"])) as Node).get_window() == _app.get_window())
	_check("E4 the label's form shows its name in an editable field", not fields.is_empty())
	var k := _k()
	var win := _win_rect()
	if not fields.is_empty():
		var fr: Array = fields[0]["rect"]
		var frc := Rect2(Vector2(fr[0], fr[1]) / k, Vector2(fr[2], fr[3]) / k)
		_check("E5 the form's name field is not under the window", not win.intersects(frc), "field %s window %s" % [str(frc), str(win)])
	var st: Dictionary = _app.viewport.overlay.label_draw_state(row["key"])
	if st.get("box") is Rect2:
		var r := _box_canvas(st["box"])
		_check("E6 the edited label is on the map, clear of the window", _vp_rect().grow(1.0).encloses(r) and not win.intersects(r), "name %s window %s" % [str(r), str(win)])
	else:
		_check("E6 the edited label is drawn", false, str(st))
	_info("E status: %s" % (w.get("_status") as Label).text)
	await _shot("edit_from_world")
	## D7 by the dock's own door: the form's Hide then Show (real clicks) leaves the label unedited too.
	var key: String = row["key"]
	for step in ["Hide", "Show"]:
		var hb: Button = _app.find_child("AutoLabelHide", true, false)
		if hb == null or not hb.is_visible_in_tree() or hb.text != step or win.intersects(Rect2(DriveCtx.rect_of(hb).position / k, DriveCtx.rect_of(hb).size / k)):
			_gap("E7 the form's %s button is not reachable (%s)" % [step, "missing" if hb == null else "text '%s' at %s" % [hb.text, str(DriveCtx.rect_of(hb))]])
			break
		## The form is at the foot of a scrolling dock, and it grows by a line once the label is hidden: bring the button
		## into the dock's view before the click (a click on a clipped button lands on the bar under the dock).
		var sc: Node = hb.get_parent()
		while sc != null and not sc is ScrollContainer:
			sc = sc.get_parent()
		if sc != null:
			(sc as ScrollContainer).ensure_control_visible(hb)
			await _ctx.wait(0.2)
			if not (sc as ScrollContainer).get_global_rect().encloses(hb.get_global_rect()):
				_gap("E7 the form's %s button does not fit in the dock's view" % step)
				break
		await _click(hb)
		await _ctx.wait(0.5)
		if step == "Hide":
			_check("E7 the dock form's Hide hides the label", (_flags(key) & 1) == 1, "flags %d" % _flags(key))
		else:
			_check("E8 the dock form's Show after it leaves the label unedited (no override left)", (_flags(key) & 3) == 0, "flags %d" % _flags(key))
	await _clear_search()


## D6: the delete question wraps inside its dialog (the mixed Delete's last sentence was cut off at 380 px).
func _leg_confirm(rows: Dictionary) -> void:
	## Closed and opened again, so the window is at its own size (a Locate docked it), with room for the rows. W: the
	## docked size is not what the shell remembers for the next session, and not the size it reopens at.
	var w = _lm()
	var docked: Vector2i = w.size
	await _close_window()
	if docked != _open_size:
		_check("W1 a docked window closes with its own size remembered, not the docked one", DccSettings.window_size(WIN_KEY) == _open_size,
			"remembered %s, docked %s, first opened at %s" % [str(DccSettings.window_size(WIN_KEY)), str(docked), str(_open_size)])
	else:
		_gap("W no Locate docked the window before this leg: the remembered size was not checked")
	await _ensure_open()
	if docked != _open_size:
		_check("W2 and reopens at its own size", w.size == _open_size, "%s, first opened at %s" % [str(w.size), str(_open_size)])
	for nm in ["LMF Hand A", "LMF Hand C"]:
		var s := await _find_row(_key_named(nm), nm)
		if s != null:
			await _click(s.get_node("Row/Select"))
	var gen := 0
	for kind in ["region", "lake", "landmark"]:
		if rows.has(kind) and gen < 2:
			var s := await _find_row(rows[kind]["key"], rows[kind]["name"])
			if s != null:
				await _click(s.get_node("Row/Select"))
				gen += 1
	var sel: Dictionary = w.get("_sel")
	_check("Q1 a mixed selection: 2 hand-placed and %d generated" % gen, sel.size() == 2 + gen and gen >= 1, str(sel.keys()))
	await _click(w.get("_b_delete"))
	await _ctx.wait(0.5)
	var cf := _confirm()
	if not _check("Q2 a mixed Delete asks", cf != null):
		return
	await _frames(4)
	var lbl: Label = cf.get_label()
	var dr := Rect2(Vector2(cf.position), Vector2(cf.size))
	var lr: Rect2 = Rect2(Vector2(cf.position), Vector2.ZERO)
	lr = Rect2(Vector2(cf.position) + lbl.get_global_rect().position, lbl.size)
	var font := lbl.get_theme_font("font")
	var one_line: float = font.get_string_size(cf.dialog_text, HORIZONTAL_ALIGNMENT_LEFT, -1, lbl.get_theme_font_size("font_size")).x
	_info("Q dialog %s label %s lines %d visible %d; the sentence on one line is %.0f px; text: %s" % [str(dr), str(lr), lbl.get_line_count(), lbl.get_visible_line_count(), one_line, cf.dialog_text])
	_check("Q3 the question is wider than the dialog on one line (so it must wrap)", one_line > float(cf.size.x), "%.0f vs %d" % [one_line, cf.size.x])
	_check("Q4 the question wraps: more than one line, every line visible", lbl.get_line_count() >= 2 and lbl.get_visible_line_count() == lbl.get_line_count(),
		"%d lines, %d visible" % [lbl.get_line_count(), lbl.get_visible_line_count()])
	_check("Q5 the question's text lies inside the dialog", dr.grow(1.0).encloses(lr) and lbl.size.x <= float(cf.size.x), "label %s dialog %s" % [str(lr), str(dr)])
	_check("Q6 the dialog keeps its 380 px width (at this UI scale) and lies on the screen", cf.size.x == 380 and _screen().grow(1.0).encloses(dr), "dialog %s screen %s" % [str(dr), str(_screen())])
	_check("Q7 the sentence naming the generated labels left alone is in the question", cf.dialog_text.contains("left alone"))
	await _shot("confirm_mixed_delete")
	await _click(cf.get_cancel_button())
	await _ctx.wait(0.4)
	# the shared widget's other callers: a short question is one line in a 380 px dialog, as before
	var hits := [0]
	var short := DccWidgets.confirm(_app, "Probe", "Discard the draft?", "Discard", func() -> void: hits[0] += 1)
	await _ctx.wait(0.4)
	await _frames(4)
	if short is AcceptDialog:
		var sl: Label = (short as AcceptDialog).get_label()
		_info("Q short question dialog %s label %s lines %d" % [str((short as AcceptDialog).size), str(sl.size), sl.get_line_count()])
		_check("Q8 a short question (another caller of the shared confirm) stays one line in a 380 px dialog", sl.get_line_count() == 1 and (short as AcceptDialog).size.x == 380,
			"%d lines, %s" % [sl.get_line_count(), str((short as AcceptDialog).size)])
		await _shot("confirm_short")
		await _click((short as AcceptDialog).get_ok_button())
		await _ctx.wait(0.3)
		_check("Q9 its confirm button still answers", hits[0] == 1, str(hits[0]))
	else:
		_gap("Q DccWidgets.confirm returned no dialog to measure")
	# clear the selection
	await _ensure_open()
	(w.get("_sel") as Dictionary).clear()
	w.refresh()
	await _clear_search()


## D8: a hand-placed label's context card (CARTO) offers "Label manager…", which opens the window on that label's row.
func _leg_context_card() -> void:
	await _close_window()
	_app.select_domain_category("cartography", "Labels")
	await _ctx.wait(0.6)
	var key := _key_named("LMF Hand B")
	var d := _rows()
	var i := (d["keys"] as PackedStringArray).find(key)
	if i < 0:
		_gap("X no hand label to right-click")
		return
	var x: float = (d["x"] as PackedFloat64Array)[i]
	var y: float = (d["y"] as PackedFloat64Array)[i]
	_app.viewport.move_view_to(x - 0.5, y - 0.5)
	await _settle()
	var at: Vector2 = _grid_canvas(x, y) * _k()
	DriveCtx._motion(_ctx, at)
	await _frames(2)
	await DriveCtx._button(_ctx, at, true, MOUSE_BUTTON_RIGHT)
	await DriveCtx._button(_ctx, at, false, MOUSE_BUTTON_RIGHT)
	await _ctx.wait(0.8)
	await _shot("context_card")
	## the card's row, not the CARTO dock's own "Label manager…" button (which is inside the workspace's panel)
	var entry := _entries(func(e): return str(e["text"]).strip_edges().begins_with("Label manager") and not str(e["path"]).contains("CartographyWorkspace"))
	if not _check("X1 a hand-placed label's context card offers Label manager…", not entry.is_empty(),
			str(_entries(func(e): return str(e["text"]).contains("abel")).map(func(e): return "%s %s %s" % [str(e["text"]), str(e["class"]), str(e["path"])]))):
		await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
		return
	await DriveCtx.click(_ctx, _centre(entry[0]))
	await _ctx.wait(0.8)
	var w = _lm()
	_check("X2 the entry opens the Label manager", w != null and w.visible)
	if w == null or not w.visible:
		return
	var sel: Dictionary = w.get("_sel")
	_check("X3 with that label's row selected and listed", sel.has(key) and sel.size() == 1 and w.slot_for_key(key) != null, str(sel.keys()))
	await _shot("context_card_opened_manager")
	(w.get("_sel") as Dictionary).clear()
	w.refresh()


## A hidden row: Locate centres it and says it is hidden (4.3), and does not hunt through the zoom range for it.
func _leg_hidden(row: Dictionary) -> void:
	await _ensure_open()
	var w = _lm()
	await _verb(row["key"], row["name"], "Hide")
	var z0: float = _app.viewport.zoom()
	await _verb(row["key"], row["name"], "Locate")
	await _settle()
	var status: String = (w.get("_status") as Label).text
	_check("H1 Locate on a hidden row says it is hidden", status.contains("hidden"), status)
	_check("H2 and leaves the zoom alone", is_equal_approx(_app.viewport.zoom(), z0), "%.3f -> %.3f" % [z0, _app.viewport.zoom()])
	var p := _grid_canvas(row["x"], row["y"])
	_check("H3 its spot is in the map, clear of the window", _vp_rect().has_point(p) and not _win_rect().has_point(p), "spot %s window %s" % [str(p), str(_win_rect())])
	await _verb(row["key"], row["name"], "Show")
	await _clear_search()


## D5 live: the text size changed while the window is open re-pitches the rows, and 100 % puts 38 px back.
func _leg_text_size_live() -> void:
	await _ensure_open()
	var w = _lm()
	DccSettings.set_text_size(1.5)
	_app.apply_text_size()
	await _ctx.wait(1.5)
	w.refresh()
	await _frames(6)
	await _leg_layout("text150-live")
	DccSettings.set_text_size(1.0)
	_app.apply_text_size()
	await _ctx.wait(1.5)
	w.refresh()
	await _frames(6)
	_check("R6 back at 100 % the row pitch is 38 px again", is_equal_approx(float(w.get("_row_h")), 38.0), str(w.get("_row_h")))


# ------------------------------------------------------------------------------------------------- run

func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_b = _app.bridge
	_shots = _env("LMF_SHOTS", "")
	_mode = _env("LMF_MODE", "desktop")
	if _mode == "oldsave":
		await _run_oldsave()
		_ctx.log("RESULT %s checks=%d fails=%d" % [_mode, _n, _fails])
		return
	await _new_world()
	if not _b.has_world:
		_fails += 1
		_ctx.log("RESULT %s checks=%d fails=%d (no world)" % [_mode, _n, _fails])
		return
	if _mode == "scale":
		DccSettings.set_ui_scale(1.5)
		DccSettings.set_text_size(1.5)
		_app.ui_scale_changed()
		_app.apply_text_size()
		await _ctx.wait(2.0)
	_info("mode %s root scale %.2f text size %.2f ui scale %.2f screen %s map %s" % [_mode, _k(), DccSettings.text_size(), DccSettings.ui_scale(),
		str(_screen().size), str(_vp_rect())])
	await _run_legs()
	if _mode == "scale":
		DccSettings.set_ui_scale(1.0)
		DccSettings.set_text_size(1.0)
	_ctx.log("RESULT %s checks=%d fails=%d" % [_mode, _n, _fails])


## D7 on a save from before the Label manager: Hide then Show of a generated label (real clicks) must leave the world's
## `annotations/labels.json` as it was, byte for byte. This run writes the re-saved world; the caller compares the bytes.
func _run_oldsave() -> void:
	var cont := await _wait_entry(_text_is("Continue without a world"), 40.0)
	if not cont.is_empty():
		await DriveCtx.click(_ctx, _centre(cont))
		await _ctx.wait(0.8)
	var old := _env("LMF_OLD", "")
	var ok: bool = await _app.open_project_busy(old)
	await _wait_world()
	if not _check("O1 the old save opens", ok and _b.has_world, old):
		return
	_check("O2 the Records menu opens the Label manager on it", await _open_from_menu())
	var rows := _pick_rows()
	var row: Dictionary = rows.get("settlement", rows.get("lake", rows.get("continental", {})))
	if not _check("O3 a generated row to hide and show", not row.is_empty(), str(rows.keys())):
		return
	var f0 := _flags(row["key"])
	_check("O4 Hide pressed on '%s'" % row["name"], await _verb(row["key"], row["name"], "Hide"))
	_check("O5 the row is hidden, and edited while hidden", (_flags(row["key"]) & 3) == 3, "flags %d" % _flags(row["key"]))
	_check("O6 Show pressed", await _verb(row["key"], row["name"], "Show"))
	_check("O7 the row's flags are what they were before the Hide", _flags(row["key"]) == f0 and (f0 & 2) == 0, "%d -> %d" % [f0, _flags(row["key"])])
	await _shot("after_hide_show")
	await _close_window()
	var dir := _env("LMF_SAVE", "")
	if not _check("O8 a scratch save folder is given", dir != "" and not dir.to_lower().contains("writing")):
		return
	DirAccess.make_dir_recursive_absolute(dir)
	var path := dir + "/old_resaved.ctl"
	_app._write_project(path)
	await _ctx.wait(1.0)
	_check("O9 the world re-saved to the scratch folder", FileAccess.file_exists(path), path)


## Is leg `name` asked for? LMF_LEGS is a comma list (`undo,layout,locate,online,hidden,edit,confirm,card,textlive`, and
## `locate:<row>` such as `locate:deep` for one Locate leg); unset runs every leg. A mutant run names the one leg it needs.
func _leg_on(name: String) -> bool:
	var legs := _env("LMF_LEGS", "")
	if legs == "":
		return true
	for l in legs.split(","):
		if l == name or (name.begins_with("locate:") and l == "locate"):
			return true
	return false


func _run_legs() -> void:
	var first := _pick_rows()
	## The shell remembers a tool window's size per install; an earlier run's must not size this one's window. The
	## window is not built yet, so this is read when it is (`DccWidgets._desktop_window_size`; zero is "none stored").
	DccSettings.set_window_size(WIN_KEY, Vector2i.ZERO)
	## The same for the two questions the Q leg measures: a confirm is remembered under its title, so a run that
	## left one wide (the no-wrap mutant does, at 869 px) would hand that width to this run's dialog.
	for title in ["Delete hand-placed labels", "Probe"]:
		DccSettings.set_window_size("%s@desktop" % title, Vector2i.ZERO)
	_check("the Records menu opens the Label manager (real clicks)", await _open_from_menu())
	var w = _lm()
	if w == null:
		return
	_open_size = w.size
	_info("MINH window %s min %s contents minimum %s" % [str(w.size), str(w.min_size), str(w.get_contents_minimum_size())])
	if first.has("region") and _leg_on("undo"):
		await _leg_undo(first["region"])
	await _add_hand_labels()
	w.refresh()
	var rows := _pick_rows()
	_info("picked: %s" % str(rows))
	if _leg_on("layout"):
		await _leg_layout(_mode)
	## One chain without a view reset (each Locate starts from the zoom the last one left: region at the opening view,
	## a small settlement that needs more zoom, two rivers, then a continent that must come back OUT, then the settlement
	## a hand label crowds out at deep zoom), then four legs each from the opening view.
	var order := [["region", "same", false], ["deep", "in", false], ["river_unlaid", "", false], ["river", "", false],
		["continental", "out", false], ["crowded", "maybe", false], ["settlement", "", true], ["lake", "", true], ["range", "", true],
		["landmark", "", true], ["hand", "", true]]
	for o in order:
		if not _leg_on("locate:" + String(o[0])):
			continue
		if not rows.has(o[0]):
			_gap("no %s row on this world to locate" % o[0])
			continue
		if o[2]:
			_app.viewport.reset_view()
			await _settle()
		if o[0] == "crowded":
			## from deep in, where LMF Hand A (which grows with the map) covers every place this name could take
			_app.viewport.move_view_to(rows["crowded"]["x"], rows["crowded"]["y"])
			while _app.viewport.zoom() < 30.0:
				var zc: float = _app.viewport.zoom()
				_app.viewport.zoom_step(STEP)
				if is_equal_approx(_app.viewport.zoom(), zc):
					break
			await _settle()
			_info("L crowded: before Locate, at zoom %.2f, the map says %s" % [_app.viewport.zoom(), str(_app.viewport.overlay.label_draw_state(rows["crowded"]["key"]))])
		await _leg_locate("L " + String(o[0]), rows[o[0]], o[1])
	if _leg_on("online"):
		await _leg_on_line(rows)
	if rows.has("landmark") and _leg_on("hidden"):
		await _leg_hidden(rows["landmark"])
	if rows.has("region") and _leg_on("edit"):
		await _leg_edit(rows["region"])
	if _leg_on("confirm"):
		await _leg_confirm(rows)
	if _leg_on("card"):
		await _leg_context_card()
	if _mode == "desktop" and _leg_on("textlive"):
		await _leg_text_size_live()
	await _close_window()
