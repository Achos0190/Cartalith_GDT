extends Node
## Ruling LC item 28, bug 2: whatever changes a faction's colour or the number of factions, the pins, the claim wash, the
## border lines and the dock show it at once. The pins used to keep the last full refresh's colours, so a picked colour
## never reached them and a place moved into an added faction drew a fallback orange.
##
##   godot --path <project copy> res://_factioncolour_probe.tscn -- --vp 1600x900                                  desktop
##   godot --path <project copy> res://_factioncolour_probe.tscn -- --vp 1280x800 --force-touch                    tablet
##   godot --path <project copy> res://_factioncolour_probe.tscn -- --vp 1080x2340 --density 2.8125 --force-touch  phone
##   (`--grid 2048x1311` for the timing of the picker drag on a big world; `--shots <dir>` saves the picked frame)
##
## Windowed: pin colours are read off the frame, with the claim wash hidden so that only pins can carry them. The hub's
## buttons, the picker and its OK and Cancel are pressed with input pushed through the SubViewport that hosts the shell.
## Prints `FCO ok|FAIL <what>`, `FCO info` lines and `FCO RESULT`; exit 0 held, 1 a check failed, 2 could not run,
## 3 watchdog. Saves one project under the scratch profile only.

var app: Node
var ov: Control
var ws: Node
var hub: Node
var _vp: SubViewport
var _shots := ""
var _grid := Vector2i(384, 288)
var _n := 0
var _bad := 0


func _ok(what: String, cond: bool, detail: String = "") -> void:
	_n += 1
	_bad += int(not cond)
	print("FCO %s %s%s" % ["ok  " if cond else "FAIL", what, "  -- " + detail if detail != "" else ""])


func _frames(k: int) -> void:
	for _i in k:
		await get_tree().process_frame


func _motion(p: Vector2, held: bool) -> void:
	var mv := InputEventMouseMotion.new()
	mv.position = p
	mv.global_position = p
	mv.button_mask = MOUSE_BUTTON_MASK_LEFT if held else 0
	_vp.push_input(mv, true)


func _button(p: Vector2, down: bool) -> void:
	var ev := InputEventMouseButton.new()
	ev.button_index = MOUSE_BUTTON_LEFT
	ev.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
	ev.pressed = down
	ev.position = p
	ev.global_position = p
	_vp.push_input(ev, true)


func _click(c: Control) -> void:
	var sc: Node = c.get_parent()
	while sc != null:
		if sc is ScrollContainer:
			(sc as ScrollContainer).ensure_control_visible(c)
		sc = sc.get_parent()
	await _frames(3)
	var p := _at(c, Vector2(0.5, 0.5))
	_motion(p, false)
	await _frames(1)
	_button(p, true)
	await _frames(1)
	_button(p, false)
	await _frames(5)


## The SubViewport point at fraction `f` of control `c`, through however many embedded, scaled windows it sits in.
func _at(c: Control, f: Vector2) -> Vector2:
	var p := c.get_global_transform_with_canvas() * (c.size * f)
	var w := c.get_window()
	if w != null and w != get_tree().root and w.is_embedded():
		p = w.get_final_transform() * (c.get_global_transform_with_canvas() * (c.size * f)) + Vector2(w.position)
	return p


func _ready() -> void:
	get_tree().create_timer(400.0).timeout.connect(func() -> void:
		print("FCO FAIL watchdog")
		get_tree().quit(3))
	var size := Vector2i(1600, 900)
	var a := OS.get_cmdline_user_args()
	for i in a.size():
		match a[i]:
			"--vp": size = Vector2i(int(a[i + 1].get_slice("x", 0)), int(a[i + 1].get_slice("x", 1)))
			"--grid": _grid = Vector2i(int(a[i + 1].get_slice("x", 0)), int(a[i + 1].get_slice("x", 1)))
			"--shots": _shots = a[i + 1]
	_vp = SubViewport.new()
	_vp.size = size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.5).timeout
	app.open_project_dialog.hide()
	_vp.notification(Node.NOTIFICATION_VP_MOUSE_ENTER)
	await _generate(1200)
	ov = app.viewport.overlay
	hub = app.faction_roster_window
	for w in app._workspaces:
		if w.has_method("_tl_push_marks"):
			ws = w
	if ws == null or app.bridge.civ_faction_count() < 2:
		print("FCO ABORT no CIVIL workspace or fewer than two factions")
		get_tree().quit(2)
		return
	print("FCO form phone=%s tablet=%s grid=%s factions=%d" % [DccTheme.is_phone(), DccTheme.is_tablet(), _grid, app.bridge.civ_faction_count()])
	app.select_domain("civilization")
	await _frames(6)
	await _run()
	print("FCO RESULT %s checks=%d fails=%d" % ["PASS" if _bad == 0 else "FAIL", _n, _bad])
	get_tree().quit(0 if _bad == 0 else 1)


func _generate(world_seed: int) -> void:
	app.bridge.generate({"seed": world_seed, "width_km": 800.0, "grid_w": _grid.x, "grid_h": _grid.y, "villages": true})
	while app.bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout


## Every surface against the engine's own answer: the pins' table, the claim wash's pixels, the border lines, the picks'
## flags. `after` names what was just done.
func _agree(after: String) -> void:
	await _frames(3)
	var want: Array = []
	var custom: Array = []
	for f in app.bridge.get_factions():
		want.append(Color8(f["color_r"], f["color_g"], f["color_b"]))
		custom.append(bool(f["color_custom"]))
	_ok("%s: the pins' colours are the engine's, one per faction" % after, ov._faction_colors == want and ov._faction_custom == custom,
		"%d colours for %d factions" % [ov._faction_colors.size(), want.size()])
	var off := 0
	for s in app.bridge.settlements():
		var f := int(s["faction"])
		off += int(f > 0 and ov._styled_factions.is_empty() and not ov._faction_color(f).is_equal_approx(want[f - 1]))
	_ok("%s: no place draws another colour than its faction's" % after, off == 0, "%d places" % off)
	var wash: Texture2D = app.viewport.territory_view.texture
	var fresh: Texture2D = app.bridge.territory_texture()
	_ok("%s: the claim wash is the engine's" % after, (wash == null) == (fresh == null)
		and (fresh == null or wash.get_image().get_data() == fresh.get_image().get_data()))
	_ok("%s: the border lines are the engine's" % after, ov._border_lines == app.bridge.border_lines(),
		"%d lines against %d" % [ov._border_lines.size(), app.bridge.border_lines().size()])
	## FX-16d: the province lines, or their raster on a world whose provinces do not follow the terrain.
	var raster: Texture2D = app.viewport.province_view.texture
	var want_raster: Texture2D = app.bridge.province_boundary_texture(ov.layer_visible("coast"))
	_ok("%s: the province lines are the engine's" % after, ov._province_lines == app.bridge.province_lines()
		and (raster == null) == (want_raster == null)
		and (raster == null or raster.get_image().get_data() == want_raster.get_image().get_data()),
		"%d lines against %d" % [ov._province_lines.size(), app.bridge.province_lines().size()])


## Frame pixels of the map within a small distance of `c` (0.04 a channel: anti-aliased edges are left out), with the
## claim wash off, so only pins can answer.
func _ink(c: Color, save := "") -> int:
	app.viewport.set_layer_visible("territory", false)
	hub.hide()
	await get_tree().create_timer(0.6).timeout
	await RenderingServer.frame_post_draw
	var img := _vp.get_texture().get_image()
	if save != "" and _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		img.save_png(_shots.path_join(save))
	var r := Rect2i(app.viewport.get_global_rect()).intersection(Rect2i(Vector2i.ZERO, img.get_size()))
	var n := 0
	for y in range(r.position.y, r.end.y, 2):
		for x in range(r.position.x, r.end.x, 2):
			var p := img.get_pixel(x, y)
			n += int(absf(p.r - c.r) < 0.04 and absf(p.g - c.g) < 0.04 and absf(p.b - c.b) < 0.04)
	app.viewport.set_layer_visible("territory", true)
	return n


## The hub's button that reads `text`, whatever its case (the phone draws them in capitals), or null with a line saying
## what is there instead.
func _hub_button(text: String) -> Button:
	for b in hub.find_children("*", "Button", true, false):
		if (b as Button).text.strip_edges().to_lower() == text.to_lower() and (b as Button).is_visible_in_tree():
			return b
	print("FCO info no button '%s' on screen; the hub is %s and draws %s" % [text, "open" if hub.visible else "closed",
		str(hub.find_children("*", "Button", true, false).filter(func(b): return b.is_visible_in_tree()).map(func(b): return b.text))])
	return null


func _picker() -> ColorPickerButton:
	for b in hub.find_children("*", "ColorPickerButton", true, false):
		if (b as Control).is_visible_in_tree():
			return b
	return null


func _open_hub(fid: int) -> void:
	app.open_faction_roster(fid, "identity")
	await _frames(8)


func _popup_button(pick: ColorPickerButton, text: String) -> Button:
	for b in pick.get_popup().find_children("*", "Button", true, false):
		if (b as Button).text.strip_edges().to_lower() == text.to_lower():
			return b
	return null


## Opens the picker with a click and drags over its colour field to `to`. Answers the slowest and the median frame in ms.
## Another preview needs another `to`: a drag to the same spot ends on the colour that is there already.
func _drag_pick(pick: ColorPickerButton, steps: int, to := Vector2(0.75, 0.06)) -> Vector2:
	await _click(pick)
	var picker := pick.get_picker()
	var a := _at(picker, Vector2(0.35, 0.12))
	var b := _at(picker, to)
	_motion(a, false)
	await _frames(1)
	_button(a, true)
	var ms: Array = []
	for i in steps:
		var t := Time.get_ticks_usec()
		_motion(a.lerp(b, float(i + 1) / steps), true)
		await get_tree().process_frame
		ms.append((Time.get_ticks_usec() - t) / 1000.0)
	_button(b, false)
	await _frames(3)
	ms.sort()
	return Vector2(ms[-1], ms[ms.size() / 2])


func _run() -> void:
	var bridge = app.bridge
	var t0 := Time.get_ticks_usec()
	bridge.border_lines()
	var t1 := Time.get_ticks_usec()
	bridge.territory_texture()
	var t2 := Time.get_ticks_usec()
	bridge.get_factions()
	var t3 := Time.get_ticks_usec()
	bridge.coast_lines()
	print("FCO info coast_lines %.1f ms" % [(Time.get_ticks_usec() - t3) / 1000.0])
	print("FCO info engine reads: border_lines %.1f ms, territory_texture %.1f ms, get_factions %.1f ms" % [(t1 - t0) / 1000.0, (t2 - t1) / 1000.0, (t3 - t2) / 1000.0])
	await _agree("generate")

	## The faction with the most places, so its pins are on screen.
	var per := {}
	for s in bridge.settlements():
		per[int(s["faction"])] = int(per.get(int(s["faction"]), 0)) + 1
	per.erase(0)
	var fid: int = per.keys().reduce(func(x, y): return x if per[x] >= per[y] else y)

	var idle: Array = []
	for _i in 20:
		var ti := Time.get_ticks_usec()
		await get_tree().process_frame
		idle.append((Time.get_ticks_usec() - ti) / 1000.0)
	idle.sort()
	print("FCO info idle frame: median %.1f ms" % idle[10])
	# -- pick, by dragging in the picker, then OK --------------------------------
	await _open_hub(fid)
	var was: Color = ov._faction_colors[fid - 1]
	var pick := _picker()
	_ok("the hub shows the colour picker", pick != null)
	if pick == null:
		return
	var d := await _drag_pick(pick, 40)
	print("FCO info picker drag: slowest frame %.1f ms, median %.1f ms" % [d.x, d.y])
	## 100 ms: a labelled judgement between the 20 ms measured here and the 347 ms of the days when every tick re-read
	## every place (2026-12-22, this grid). A bigger grid is measured, not judged.
	if _grid.x <= 384:
		_ok("the picker drags without a stall", d.y < 100.0, "median frame %.1f ms" % d.y)
	var picked: Color = pick.color
	_ok("the drag changed the colour", picked != was, "%s from %s" % [picked.to_html(false), was.to_html(false)])
	await _agree("while the picker is open")
	await _click(_popup_button(pick, "OK"))
	await _agree("picked")
	var now: Color = ov._faction_color(fid)
	var ink := await _ink(now, "picked.png")
	_ok("pins on the map are drawn in the picked colour", now.is_equal_approx(Color8(picked.r8, picked.g8, picked.b8)) and ink > 20, "%d px of %s" % [ink, now.to_html(false)])

	# -- the dock's faction page ----------------------------------------------------
	app.select("faction", fid)
	await _frames(6)
	var sw: Array = app.right_dock_body.find_children("*", "ColorRect", true, false).map(func(n): return (n as ColorRect).color)
	_ok("the dock's faction page shows the picked colour", sw.any(func(c): return (c as Color).is_equal_approx(now)), str(sw.slice(0, 4).map(func(c): return c.to_html(false))))

	# -- pick, then Cancel -----------------------------------------------------------
	await _open_hub(fid)
	pick = _picker()
	await _drag_pick(pick, 10, Vector2(0.5, 0.1))
	_ok("control: the second drag moved the colour", pick.color.to_html(false) != picked.to_html(false), pick.color.to_html(false))
	await _click(_popup_button(pick, "Cancel"))
	await _agree("cancelled")
	_ok("a cancelled pick is back on the first", ov._faction_colors[fid - 1].is_equal_approx(Color8(picked.r8, picked.g8, picked.b8)))

	# -- the picker torn down while open, by a rebuild of the hub ----------------------
	## The hub is opened again, or the click on the picker that is just closing opens nothing and this leg tears down no preview.
	await _open_hub(fid)
	var held: Array = app.bridge.get_factions()
	await _drag_pick(_picker(), 10, Vector2(0.5, 0.1))
	_ok("control: the preview is on the map when the rebuild comes", str(app.bridge.get_factions()) != str(held))
	hub._rebuild()
	await _frames(4)
	_ok("a rebuild takes the preview back", str(app.bridge.get_factions()) == str(held))
	await _agree("picker torn down by a rebuild")

	# -- Reset ------------------------------------------------------------------------
	await _open_hub(fid)
	await _click(_hub_button("Reset"))
	await _agree("reset")

	# -- + Add faction, then a place moved into it --------------------------------------
	var count: int = bridge.civ_faction_count()
	hub._set_phone_list_open(true)   ## the phone's list screen holds the roster buttons; nothing on the other forms
	await _frames(3)
	await _click(_hub_button("+ Add faction"))
	_ok("+ Add faction added one", bridge.civ_faction_count() == count + 1, str(bridge.civ_faction_count()))
	await _agree("added")
	var mine: int = bridge.settlements().find_custom(func(s): return int(s["faction"]) == fid)
	app.place_editor_window._label_only_faction(mine, count + 1)
	await _agree("a place moved into the added faction")
	print("FCO info the added faction's pin %s" % ov._faction_color(count + 1).to_html(false))

	# -- − Remove last, twice: the added one, then one that holds land --------------------
	for k in 2:
		await _open_hub(1)
		hub._set_phone_list_open(true)
		await _frames(3)
		await _click(_hub_button("− Remove last"))
		for dlg in _vp.find_children("*", "ConfirmationDialog", true, false):
			if (dlg as Window).visible and (dlg as Window).title == "Remove the last faction?":
				await _click((dlg as ConfirmationDialog).get_ok_button())
		_ok("− Remove last removed one", bridge.civ_faction_count() == count - k, str(bridge.civ_faction_count()))
		await _agree("removed (%d)" % (k + 1))

	# -- FX-16d: Recompute civilisation, after a province lost its seat -----------------------
	## Every other city and town goes, so the provinces they were the seats of are drawn anew. Pressed by the dock's own button.
	for i in range(bridge.settlements().size() - 1, -1, -1):
		if i % 2 == 1 and String(bridge.settlements()[i]["kind"]) in ["city", "town"]:
			bridge.civ_delete_settlement(i)
	ws._on_civ_edited()
	await _agree("the seats deleted")
	var seams: Array = bridge.province_lines()
	ws._recompute_btn.pressed.emit()
	await get_tree().create_timer(0.5).timeout
	while ws._recompute_btn != null and is_instance_valid(ws._recompute_btn) and ws._recompute_btn.disabled:
		await get_tree().create_timer(0.25).timeout
	_ok("control: Recompute moved the engine's province lines", not seams.is_empty() and seams != bridge.province_lines(),
		"%d lines, then %d" % [seams.size(), bridge.province_lines().size()])
	await _agree("Recompute civilisation")

	# -- a sphere made a faction, undone, redone -------------------------------------------
	while bridge.civ_faction_count() > 0:
		bridge.civ_remove_faction()
	hub.roster_changed.emit()
	await _agree("no faction left")
	var seats: Array = bridge.civ_spheres().get("seats", [])
	_ok("there is a city-state to promote", not seats.is_empty())
	if not seats.is_empty():
		app.promote_sphere(int(seats[0]["index"]))
		_ok("control: the promotion made a faction", bridge.civ_faction_count() == 1)
		await _agree("a sphere made a faction")
		app.undo_last()
		_ok("control: undo unmade it", bridge.civ_faction_count() == 0)
		await _agree("undone")
		app.redo_last()
		_ok("control: redo made it again", bridge.civ_faction_count() == 1)
		await _agree("redone")

	# -- the Timeline's year: a recorded year's claims -------------------------------------------
	hub.hide()
	bridge.civ_add_year(0)
	bridge.civ_add_year(100)
	bridge.civ_goto_year(100)
	bridge.civ_clear_territory()
	bridge.civ_add_year(200)
	app.tl_set_year(0, true)
	await _agree("year 0 on the strip")
	app.tl_set_year(100, true)
	await _agree("year 100 on the strip")

	# -- another world, then a project opened -----------------------------------------------------
	var path := OS.get_user_data_dir().path_join("fco.zip")
	bridge.save_project(path)
	await _generate(77021)
	await _agree("another world generated")
	bridge.load_save(path)
	await get_tree().create_timer(1.5).timeout
	await _agree("a project opened")

	# -- straight province borders: the raster line (FX-16d), which every world above lacks -------
	## Every world above follows the terrain (`civ.border_friction` 0.6), so `province_boundary_texture` is null there and
	## `_agree`'s raster check was `null == null`: a shell that never read the raster, or asked for it with the wrong
	## Coastline flag, passed (two mutants of the check of 2026-12-23 survived). `civ.border_friction` 0 gives the raster.
	bridge.param_set("civ.border_friction", 0.0)
	await _generate(1200)
	var plain: Texture2D = bridge.province_boundary_texture(false)
	var inland: Texture2D = bridge.province_boundary_texture(true)
	_ok("premise: straight borders have the raster, not smoothed lines", plain != null and bridge.province_lines().is_empty())
	_ok("premise: the Coastline flag changes it on this world (else a wrong flag cannot show)", plain != null and inland != null
		and plain.get_image().get_data() != inland.get_image().get_data())
	app.viewport.set_layer_visible("coast", true)
	## The refresh the shell makes after any claim edit (`refresh_territory`) reads the raster with the layer's own state; a
	## refresh that asks with the wrong Coastline flag is only seen from here, not from the layer's toggle.
	app.viewport.refresh_territory()
	_ok("premise: the Coastline layer is on", ov.layer_visible("coast"))
	await _agree("straight borders, coast on")
	_ok("the raster is on the map and is the inland one", app.viewport.province_view.texture != null and inland != null
		and app.viewport.province_view.texture.get_image().get_data() == inland.get_image().get_data())
	app.viewport.set_layer_visible("coast", false)
	app.viewport.refresh_territory()
	await _agree("straight borders, coast off")
	_ok("the raster is the full one with the Coastline layer off", app.viewport.province_view.texture != null and plain != null
		and app.viewport.province_view.texture.get_image().get_data() == plain.get_image().get_data())
