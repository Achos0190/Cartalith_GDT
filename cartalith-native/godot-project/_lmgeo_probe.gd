extends Node
## M8's two geographic landmark kinds (2026-11-30), Saddle and River crossing, in the live shell over
## a real generated world: what `cargo test` cannot see is the shell drawing them and the right dock
## opening on a click.
##
##   godot --path . --resolution 1600x900 _lmgeo_probe.tscn -- --out <dir>
##
## Windowed, never `--headless` (it saves framebuffer crops). Boots `shell/app.tscn`, generates a
## pinned world through the bridge, runs the landmark pass, and for each of the two kinds:
##   G1  the engine lists it buildable;
##   G2  the pass placed at least one, and the overlay holds the same list as the bridge;
##   G3  a press pushed through the overlay's own `_gui_input` on one of them selects exactly that
##       landmark and puts the right dock in the Landmark context with the kind's label shown;
##   and saves a fit frame and a 96 px crop of each kind's glyph to `--out`.
## Mutant: the kind table's `buildable: false` for either kind turns G1 and G2 red.
##
## Every line is prefixed `LMGEO `; a final `---- PASS ----` or `---- N FAILED ----`; exit 1 on a
## failure, 2 on an argument problem.

const KINDS := ["saddle", "river_crossing"]
var app: Node
var _out := ""
var _fail := 0
var _sel: Array = []


func _p(s: String) -> void:
	print("LMGEO %s" % s)


func _check(name: String, cond: bool, detail: String = "") -> void:
	_p("%s  %s%s" % ["ok  " if cond else "FAIL", name, ("  -- " + detail) if detail != "" else ""])
	if not cond:
		_fail += 1


func _frames(n: int) -> void:
	for _i in n:
		await get_tree().process_frame


func _press(ov: Control, local: Vector2) -> void:
	for down in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_LEFT
		ev.pressed = down
		ev.position = local
		ev.device = 0
		ov._gui_input(ev)
	await _frames(2)


## Every Label under the right dock's body, as `_lmglyph_probe.gd` reads it.
func _dock_texts() -> Array:
	var out := []
	var stack := [app.right_dock_body]
	while not stack.is_empty():
		var n: Node = stack.pop_back()
		if n is Label:
			out.append(String((n as Label).text))
		for c in n.get_children():
			stack.append(c)
	return out


## The view zoomed to `z` and centred on cell (gx, gy), as `_owner5_probe.gd` does it.
func _zoom_to(z: float, gx: float, gy: float) -> void:
	var host = app.viewport
	host.reset_view()
	await _frames(2)
	host.zoom_step(z / maxf(host.zoom(), 0.0001))
	await _frames(2)
	host.move_view_to(gx, gy)
	await get_tree().create_timer(1.5).timeout


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		if args[i] == "--out" and i + 1 < args.size():
			_out = args[i + 1]
			i += 2
		else:
			_p("ABORT: unknown argument %s" % args[i])
			get_tree().quit(2)
			return
	if _out == "":
		_p("ABORT: --out <dir> is required")
		get_tree().quit(2)
		return
	DirAccess.make_dir_recursive_absolute(_out)
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(1.2).timeout
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	await _frames(3)
	app.bridge.generate({"seed": 234476, "width_km": 800.0, "grid_w": 1024, "grid_h": 656,
		"archetype": "", "villages": true, "sea_level": 0.45})
	var waited := 0
	while app.bridge.generating and waited < 3000:
		await get_tree().process_frame
		waited += 1
	await _frames(8)
	if not app.bridge.has_world:
		_check("a world generated", false)
		_finish()
		return
	var buildable := {}
	for k: Dictionary in app.bridge.landmark_kinds():
		buildable[String(k["key"])] = bool(k.get("buildable", false))
	for key in KINDS:
		_check("G1 %s is listed buildable" % key, buildable.get(key, false))
	app.bridge.landmark_run()
	waited = 0
	while app.bridge.generating and waited < 3000:
		await get_tree().process_frame
		waited += 1
	await _frames(8)
	var lms: Array = app.bridge.landmarks()
	var ov: Control = app.viewport.overlay
	_check("G2 the overlay holds the bridge's landmarks", lms.size() > 0 and ov._landmarks.size() == lms.size(),
		"bridge=%d overlay=%d" % [lms.size(), ov._landmarks.size()])
	get_viewport().get_texture().get_image().save_png(_out.path_join("lmgeo_fit.png"))
	app.viewport.landmark_selected.connect(func(_d, idx): _sel.append(idx))
	for key in KINDS:
		app.viewport.reset_view()
		await _frames(4)
		var rect: Rect2 = ov._displayed_rect()
		var interior: Rect2 = ov._interior_rect(rect)
		var xf: Transform2D = ov.get_global_transform_with_canvas()
		var idx := []
		for j in lms.size():
			if String(lms[j]["kind"]) == key:
				idx.append(j)
		_p("%s placed: %d" % [key, idx.size()])
		_check("G2 %s placed at least once" % key, idx.size() > 0)
		# The first of this kind the overlay would pick on a press at its own position.
		var pick := -1
		for j in idx:
			var lp: Vector2 = ov._cell_to_screen(Vector2(lms[j]["x"], lms[j]["y"]), rect)
			if interior.has_point(lp) and ov._pick_mark(lp, interior, rect)["l"] == j:
				pick = j
				break
		# At fit a crossing often shares its pixel with a town; zoom in on the first one and look again.
		for j in idx:
			if pick >= 0:
				break
			await _zoom_to(32.0, float(lms[j]["x"]), float(lms[j]["y"]))
			rect = ov._displayed_rect()
			interior = ov._interior_rect(rect)
			xf = ov.get_global_transform_with_canvas()
			var lp: Vector2 = ov._cell_to_screen(Vector2(lms[j]["x"], lms[j]["y"]), rect)
			var got: Dictionary = ov._pick_mark(lp, interior, rect) if interior.has_point(lp) else {}
			_p("%s #%d at x32: pick %s" % [key, j, got])
			if got.get("l", -1) == j:
				pick = j
		_check("G3 an uncontested %s to press" % key, pick >= 0)
		if pick < 0:
			continue
		var lp2: Vector2 = ov._cell_to_screen(Vector2(lms[pick]["x"], lms[pick]["y"]), rect)
		var sp: Vector2 = xf * lp2
		var fb := get_viewport().get_texture().get_image()
		var r := Rect2i(int(sp.x) - 24, int(sp.y) - 24, 48, 48)
		if r.position.x >= 0 and r.position.y >= 0 and r.end.x <= fb.get_width() and r.end.y <= fb.get_height():
			var crop := fb.get_region(r)
			crop.resize(96, 96, Image.INTERPOLATE_NEAREST)
			crop.save_png(_out.path_join("lmgeo_%s_glyph.png" % key))
		_sel.clear()
		await _press(ov, lp2)
		_check("G3 the press selected %s #%d" % [key, pick], _sel.size() == 1 and int(_sel[0]) == pick, str(_sel))
		_check("G3 the dock is in the Landmark context", app.right_dock_ctrl._context == "landmark",
			String(app.right_dock_ctrl._context))
		var label: String = app.right_dock_ctrl._landmark_label(key)
		var texts := _dock_texts()
		_check("G3 the dock shows '%s'" % label, texts.has(label), str(texts.slice(0, 10)))
		_p("%s #%d causal: %s" % [key, pick, lms[pick]["causal"]])
		get_viewport().get_texture().get_image().save_png(_out.path_join("lmgeo_%s_selected.png" % key))
	_finish()


func _finish() -> void:
	_p("---- PASS ----" if _fail == 0 else "---- %d FAILED ----" % _fail)
	get_tree().quit(0 if _fail == 0 else 1)
