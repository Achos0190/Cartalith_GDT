extends Node
## Refactor R1.5 block C, shell items: writes down what the screens SAY, so the same probe on the tree before and after the
## change can be compared by script (`docs/evidence/refactor-r1.5-shell-c-2026-12-22/tools/shellc_compare.py`). WINDOWED
## (the town thumbnails are read off the framebuffer). It judges nothing about the change itself; it only fails when it
## collected too little to compare.
##
##   Godot --path <project copy> res://_shellc_dump_probe.tscn -- --vp 1600x900 --out <dir>
##   (`--boxes`, `--ids`, `--seed` and `--no-pixels` below cut it down)
##   phone: --vp 1080x2340 --density 2.8125 --force-touch ; tablet: --vp 1280x800 --force-touch
##
## Files in <dir>: `menu_index.txt`, `menu_index_refreshed.txt` (every command-index row, all plain fields), `shortcuts.txt`
## (S-03); `texts.txt` (every text, tooltip and list item of every window and dock it opened, FX-13 and FX-03);
## `boxes.txt` and `thumb84_<n>.png` / `thumb336_<n>.png` (the dock's town thumbnail of every town, S-04) and
## `dock_<n>.png` (with `--boxes --ids`: the shell with the first of them selected);
## `glyph.txt` (U+202F's drawn width and ink per face and size, FX-13).

## The world: seed 1200, 800 km, 384 x 288 with villages, the viewer-frame probe's own kind of world, which has river,
## coast, bay and dry towns and hamlets.
const WORLD := {"seed": 1200, "width_km": 800.0, "grid_w": 384, "grid_h": 288, "archetype": "", "villages": true}
## Menu rows never pressed: they leave the app, open a native dialog, or change or destroy the world (the walk probe's list).
const SKIP := "quit|exit|open|save|load|import|browse|generate|new world|new seed|clear|reset|delete|remove|bake|finalize|restart|undo|redo|recompute|regenerate|storage|assistant|re-lay|random"

var app: Node
var _vp: SubViewport
var _out := ""
var _texts: PackedStringArray = []
## `--no-pixels`: only the lists, the texts and the fitted boxes, which need no rasteriser and so no window lock.
var _pixels := true
## `--boxes`: only `boxes.txt` and, with pixels, the thumbnails. `--ids 1,2,3` limits both to those settlements. `--seed n`
## makes another world of the same kind.
var _boxes_only := false
var _ids: PackedInt32Array = []
var _seed := 1200


func _frames(n: int) -> void:
	for _i in n:
		await get_tree().process_frame


func _write(name: String, text: String) -> void:
	var f := FileAccess.open(_out.path_join(name), FileAccess.WRITE)
	f.store_string(text)
	f.close()


func _ready() -> void:
	var size := Vector2i(1600, 900)
	var args := OS.get_cmdline_user_args()
	for i in args.size():
		if args[i] == "--vp":
			var wh := String(args[i + 1]).split("x")
			size = Vector2i(int(wh[0]), int(wh[1]))
		elif args[i] == "--out":
			_out = args[i + 1]
		elif args[i] == "--no-pixels":
			_pixels = false
		elif args[i] == "--boxes":
			_boxes_only = true
		elif args[i] == "--ids":
			for t in String(args[i + 1]).split(","):
				_ids.append(int(t))
		elif args[i] == "--seed":
			_seed = int(args[i + 1])
	if _out == "" or (_pixels and DisplayServer.get_name() == "headless"):
		print("DUMP FAIL needs --out, and a window or --no-pixels")
		get_tree().quit(2)
		return
	DirAccess.make_dir_recursive_absolute(_out)
	get_tree().create_timer(1500.0).timeout.connect(func() -> void:
		print("DUMP FAIL watchdog")
		get_tree().quit(3))
	_vp = SubViewport.new()
	_vp.size = size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.4).timeout
	if app.get("open_project_dialog") != null:
		app.open_project_dialog.hide()
	print("DUMP form phone=%s tablet=%s" % [DccTheme.is_phone(), DccTheme.is_tablet()])
	if _pixels:
		await _glyph()
	app.bridge.generate(WORLD.merged({"seed": _seed}, true))
	while app.bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	await _frames(20)
	if _boxes_only:
		var n: int = await _thumbs()
		if _pixels and not _ids.is_empty():
			## The thumbnail in its place: the whole shell with the first town selected, as Inspect draws it.
			app.select("settlement", _ids[0])
			await _frames(60)
			for t in app.find_children("*", "Panel", true, false):
				## 84 px square, or more on the phone, where `phone_fit` scales it.
				var s: Vector2 = t.custom_minimum_size
				if t.clip_contents and s.x >= 84.0 and is_equal_approx(s.x, s.y) and t.is_visible_in_tree():
					var up: Node = t.get_parent()
					while up != null and not up is ScrollContainer:
						up = up.get_parent()
					if up != null:
						up.ensure_control_visible(t)
					await _frames(6)
					print("DUMP dock thumbnail at %s" % t.get_global_rect())
			await RenderingServer.frame_post_draw
			_vp.get_texture().get_image().save_png(_out.path_join("dock_%d.png" % _ids[0]))
		print("DUMP RESULT: %s towns=%d" % ["PASS" if n > 0 else "FAIL", n])
		get_tree().quit(0 if n > 0 else 1)
		return
	_menus()
	await _screens()
	_write("texts.txt", "\n".join(_texts))
	var towns: int = await _thumbs()
	var ok := _texts.size() > 3000 and towns > 40
	print("DUMP RESULT: %s texts=%d towns=%d" % ["PASS" if ok else "FAIL", _texts.size(), towns])
	get_tree().quit(0 if ok else 1)


## The two menu lists as each surface builds them.
func _menus() -> void:
	for refreshed in [false, true]:
		var idx := CommandIndex.new()
		idx.build(app, app.bridge, refreshed)
		var out: PackedStringArray = []
		for r: Dictionary in idx.all():
			var keys := r.keys()
			keys.sort()
			var parts: PackedStringArray = []
			for k in keys:
				if not (r[k] is Object or r[k] is Callable):
					parts.append("%s=%s" % [k, str(r[k]).replace("\n", "\\n")])
			out.append("\t".join(parts))
		_write("menu_index_refreshed.txt" if refreshed else "menu_index.txt", "\n".join(out))
	var acc: PackedStringArray = []
	for e: Array in app.shortcuts_dialog._collect_from_menus():
		acc.append("\t".join([str(e[0]), str(e[1]), str(e[2]), str(e[3]), str((e[4] as Node).name), str(e[5])]))
	_write("shortcuts.txt", "\n".join(acc))


## Fills every category that waits for its first look, then notes every text under `root`, internal children included.
func _note(phase: String, root: Node) -> void:
	for c in root.find_children("*", "Control", true, false):
		if DccWidgets.has_pending_fill(c):
			DccWidgets.flush_pending_fill(c)
	await _frames(2)
	var stack: Array = [root]
	while not stack.is_empty():
		var n: Node = stack.pop_back()
		var kids := n.get_children(true)
		kids.reverse()
		stack.append_array(kids)
		for p in ["text", "tooltip_text", "title"]:
			var v: Variant = n.get(p)
			if v is String and v != "":
				_line(phase, n, p, v)
		if n is PopupMenu or n is ItemList or n is OptionButton:
			for i in n.item_count:
				_line(phase, n, "item", n.get_item_text(i))
				if not n is OptionButton:
					_line(phase, n, "tip", n.get_item_tooltip(i))


func _line(phase: String, n: Node, what: String, v: String) -> void:
	if v != "":
		_texts.append("%s\t%s\t%s\t%s" % [phase, n.get_class(), what, v.replace("\n", "\\n")])


func _open_windows() -> Array:
	return app.find_children("*", "Window", true, false).filter(func(w): return not w is PopupMenu and w.visible)


## Notes every window opened since `before`, then hides it.
func _close_new(phase: String, before: Array) -> void:
	await _frames(12)
	for w in _open_windows():
		if not before.has(w):
			await _note(phase, w)
			w.hide()
	await _frames(2)


func _screens() -> void:
	await _note("boot", app)
	## The docks, for the largest place, a faction and each domain.
	var places: Array = app.bridge.settlements()
	var big := 0
	for i in places.size():
		if int(places[i]["population"]) > int(places[big]["population"]):
			big = i
	for d in ["world", "civilization", "cartography"]:
		app.select_domain(d)
		await _frames(6)
		await _note("domain " + d, app)
	for sel in [["settlement", big], ["faction", 1]]:
		app.select(sel[0], sel[1])
		await _frames(10)
		await _note("select " + sel[0], app)
	## The windows that print most numbers, straight from their openers.
	var before := _open_windows()
	for tab in FactionRosterWindow.TAB_IDS:
		app.open_faction_roster(1, tab)
		await _close_new("roster " + tab, before)
	app.open_place_editor(big)
	await _close_new("place editor", before)
	app.open_world_data()
	await _close_new("world data", before)
	app.open_export_dialog()
	await _close_new("export", before)
	## A committed route and its journey: distances, ascent, loads.
	if app.bridge.route_begin("mixed"):
		var other := (big + 1) % places.size()
		for k in [big, other]:
			app.bridge.route_append_stop(float(places[k]["x"]), float(places[k]["y"]))
		var ri: int = app.bridge.route_commit()
		if ri >= 0:
			app.open_journey_planner_with_route(ri)
			await _frames(30)
			await _note("journey", app)
	## Then every other window a menu command opens.
	var idx := CommandIndex.new()
	idx.build(app, app.bridge, true)
	var skip := RegEx.create_from_string("(?i)(" + SKIP + ")")
	var done := {}
	for r: Dictionary in idx.all():
		var t := String(r.get("title", ""))
		if String(r.get("kind", "")) != "menu" or not bool(r.get("available", true)) or bool(r.get("checkable", false)) or skip.search(t) != null or done.has(t):
			continue
		done[t] = true
		before = _open_windows()
		idx._fire(r)
		await _close_new("menu " + t, before)


## Every town's fitted box and thumbnail, through the dock's own `_plan_thumb`, at its real 84 px and at 336 px for a person
## to look at. The box is recomputed by whichever function the tree under test has, so the "before" tree answers too.
func _thumbs() -> int:
	var dock = app.right_dock_ctrl
	var places: Array = app.bridge.settlements()
	var lines: PackedStringArray = []
	var vp := SubViewport.new()
	vp.size = Vector2i(440, 340)
	vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(vp)
	var n := 0
	for k in places.size():
		if not _ids.is_empty() and not _ids.has(k):
			continue
		var got: Array = app.bridge.urban_layouts(PackedInt32Array([k]))
		if got.is_empty():
			continue
		var lay: Dictionary = got[0]
		var box: Rect2 = dock._plan_fit_box(lay) if dock.has_method("_plan_fit_box") else (CityViewerWindow as GDScript).call("fit_box", lay)
		lines.append("%d\t%s\t%s\t%s\t%d\t%.3f\t%.3f\t%.3f\t%.3f" % [k, places[k]["name"], places[k]["kind"], lay.get("site_kind", "?"),
			int(places[k]["population"]), box.position.x, box.position.y, box.size.x, box.size.y])
		n += 1
		if not _pixels:
			continue
		var small: Control = dock._plan_thumb(lay)
		var large: Control = dock._plan_thumb(lay)
		large.custom_minimum_size = Vector2(336, 336)
		vp.add_child(large)
		vp.add_child(small)
		large.position = Vector2(1, 1)
		small.position = Vector2(345, 1)
		large.size = Vector2(336, 336)
		small.size = Vector2(84, 84)
		await _frames(2)
		await RenderingServer.frame_post_draw
		var img := vp.get_texture().get_image()
		img.get_region(Rect2i(1, 1, 336, 336)).save_png(_out.path_join("thumb336_%d.png" % k))
		img.get_region(Rect2i(345, 1, 84, 84)).save_png(_out.path_join("thumb84_%d.png" % k))
		small.free()
		large.free()
	_write("boxes.txt", "\n".join(lines))
	return n


## U+202F in each face the shell draws text with, at this form's real sizes: its advance, the advance of `0`, and the ink
## it leaves between two bars drawn in the framebuffer (a missing-glyph box would leave some). Bars, because a blank
## picture must not pass: `ink_bars` is the control.
func _glyph() -> void:
	var vp := SubViewport.new()
	vp.size = Vector2i(400, 80)
	vp.transparent_bg = true
	vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(vp)
	var lines: PackedStringArray = []
	## `sans_no_system` is the case of a device whose system fonts lack the character: Fira Sans does not carry it either, and
	## the shaper must still give it a width and no box.
	var alone: FontFile = load("res://fonts/FiraSans-Regular.ttf").duplicate()
	alone.allow_system_fallback = false
	var faces := {"theme": app.get_theme_default_font() if app is Control else ThemeDB.fallback_font, "sans": load("res://fonts/FiraSans-Regular.ttf"),
		"sans_no_system": alone, "mono": DccTheme.mono(0), "mono_medium": DccTheme.mono(0, true)}
	for face in faces:
		var f: Font = faces[face]
		for px in [DccTheme.FS_MICRO, DccTheme.FS_TINY, DccTheme.FS_SMALL, 28, 40]:
			var ink := []
			for s in ["|" + char(0x202F) + "|", "||", char(0x202F)]:
				var l := Label.new()
				l.add_theme_font_override("font", f)
				l.add_theme_font_size_override("font_size", px)
				l.add_theme_color_override("font_color", Color.WHITE)
				l.text = s
				vp.add_child(l)
				await _frames(2)
				await RenderingServer.frame_post_draw
				var img := vp.get_texture().get_image()
				var c := 0
				for y in img.get_height():
					for x in img.get_width():
						c += int(img.get_pixel(x, y).a > 0.05)
				ink.append(c)
				l.free()
			var adv := f.get_string_size(char(0x202F), HORIZONTAL_ALIGNMENT_LEFT, -1, px).x
			var line := "%s\tpx=%d\tadvance=%.2f\tzero=%.2f\tspace=%.2f\tink_sep=%d\tink_bars_with=%d\tink_bars=%d" % [face, px, adv,
				f.get_string_size("0", HORIZONTAL_ALIGNMENT_LEFT, -1, px).x, f.get_string_size(" ", HORIZONTAL_ALIGNMENT_LEFT, -1, px).x, ink[2], ink[0], ink[1]]
			lines.append(line)
			print("DUMP GLYPH " + line)
	_write("glyph.txt", "\n".join(lines))
	vp.queue_free()
