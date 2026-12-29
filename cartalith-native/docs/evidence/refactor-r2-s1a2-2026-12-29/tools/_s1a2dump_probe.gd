extends Node
## S1-a2: what the merged functions answer inside the real shell, printed as `ok <family> ...` lines for `pair.py` to compare
## between the parent's copy and the step's (this file names nothing that only one of them has). Four families whose screens no
## probe of the project reads: the generate gate, the ramp's metres, the export question, the LOD labels.
## Headless, in a project copy: `_s1a2dump_probe.tscn`. Exit 0 when every part printed something, 1 when one was empty.

var app: Node
var _n := {}

func _say(fam: String, text: String) -> void:
	_n[fam] = int(_n.get(fam, 0)) + 1
	print("ok %s %s" % [fam, text])

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame

## Every node under `n`, internal children too.
func _all(n: Node, out: Array = []) -> Array:
	out.append(n)
	for c in n.get_children(true):
		_all(c, out)
	return out

func _texts(root: Node, pattern: String) -> Array:
	var re := RegEx.create_from_string(pattern)
	var out: Array = []
	for x in _all(root):
		if x is Label or x is Button:
			if re.search(x.text) != null:
				out.append(x.text)
		if x is OptionButton or x is PopupMenu:
			for i in x.item_count:
				if re.search(x.get_item_text(i)) != null:
					out.append(x.get_item_text(i))
	return out

## The functions of `o`'s script that stand behind the gate, read from its source so both copies are asked the same way.
func _gated(o: Object) -> Array:
	var out: Array = []
	var name := ""
	for l in (o.get_script() as GDScript).source_code.replace("\r\n", "\n").split("\n"):
		if l.begins_with("func "):
			name = l.substr(5).get_slice("(", 0)
		if l.begins_with("\tif ") and "engine_busy(" in l and not name in out:
			out.append(name)
	return out

func _args(o: Object, f: String) -> Array:
	for m in o.get_method_list():
		if m["name"] == f:
			return (m["args"] as Array).map(func(a): return type_convert(1, int(a["type"])) if int(a["type"]) != TYPE_NIL else 1)
	return []

func _browser() -> Node:
	for x in _all(get_tree().root):
		if x is DccBrowseDialog and not x.is_queued_for_deletion() and x.visible:
			return x
	return null

func _ready() -> void:
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(1.2).timeout
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	var b = app.bridge
	b.generate({"seed": 41207, "width_km": 2000.0, "grid_w": 256, "grid_h": 192, "archetype": "", "villages": true, "sea_level": 0.45})
	while b.generating:
		await get_tree().create_timer(0.25).timeout
	await _frames(8)

	# The ramp editors: every "N m" either draws, and the bar's own callable.
	var dock: Node = null
	var rend: Node = null
	var world: Node = null
	for x in _all(app):
		if x is RightDock: dock = x
		elif x is RenderWorkspace: rend = x
		elif x is WorldWorkspace: world = x
	print("nodes: dock=%s render=%s world=%s" % [dock != null, rend != null, world != null])
	dock.show_stops()
	await _frames(4)
	_say("ramp", "peak_m=%s labels of the whole shell: %s" % [b.param_get("peak_m"), _texts(app, "^-?\\d+ m$")])
	for bar in _all(app).filter(func(x): return x.get("metres_fn") is Callable):
		for i in 11:
			_say("ramp", "bar at %.1f: %s" % [i / 10.0, bar.metres_fn.call(i / 10.0)])

	# The LOD labels of the WORLD dock's Finalize section, which the shell builds only while a bake is offered. The menu's
	# are `_lodlevels_probe`'s.
	var box := VBoxContainer.new()
	app.add_child(box)
	DccWidgets.bake_offered = true
	world._build_finalize(box)
	for t in _texts(box, "^LOD 0"):
		_say("lod", t)
	DccWidgets.bake_offered = false

	# The gate: every function behind it, called while a run is said to be in flight.
	for o in [dock, world]:
		var fs := _gated(o)
		for f in fs:
			app.set_status("hint", "-", "")
			b.generating = true
			o.callv(f, _args(o, f))
			b.generating = false
			_say("gate", "%s::%s -> %s" % [(o.get_script() as GDScript).get_global_name(), f, app._status_labels["hint"].text])

	# The export question: each picker of the two windows, answered with a file that is there.
	var path := OS.get_user_data_dir() + "/there.png"
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_string("old")
	f.close()
	app.open_data_manager()
	app.open_asset_library()
	await _frames(6)
	for pick in [[app.data_manager_window, "_pick_heightmap_destination"], [app.data_manager_window, "_pick_destination"],
			[app.data_manager_window, "_pick_geojson_destination"], [app.asset_library_window, "_export_pack_confirmed"]]:
		pick[0].call(pick[1])
		await _frames(4)
		var dlg := _browser()
		if dlg == null:
			_say("export", "%s opened no picker; status %s" % [pick[1], app._status_labels["hint"].text])
			continue
		var before := _all(get_tree().root)
		dlg.hide()
		dlg._on_choose.call(path)
		await _frames(4)
		var words: Array = []
		var go: Button = null
		for x in _all(get_tree().root):
			if not x in before and (x is Label or x is Button) and x.text != "":
				words.append(x.text)
				if x is Button and x.text == "Overwrite":
					go = x
		_say("export", "%s asks: %s; the file still reads '%s'" % [pick[1], words, FileAccess.get_file_as_string(path).left(3)])
		if go != null and pick[1] == "_pick_heightmap_destination":
			go.pressed.emit()
			await get_tree().create_timer(3.0).timeout
			_say("export", "after Overwrite the file is a PNG: %s" % (FileAccess.get_file_as_bytes(path).slice(1, 4).get_string_from_ascii() == "PNG"))
			FileAccess.open(path, FileAccess.WRITE).store_string("old")
	print("counts %s" % _n)
	get_tree().quit(0 if _n.size() == 4 else 1)
