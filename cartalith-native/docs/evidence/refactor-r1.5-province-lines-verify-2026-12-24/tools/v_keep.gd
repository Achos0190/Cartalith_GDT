extends Node
## Verify lane: what a real run does to the settings that no box names (peak altitude), and to counts of the user's edits,
## ticked all / ticked none, and what one undo gives back. Headless: no pixel is read.
var app: Node
var bridge
func p(s: String) -> void:
	print("VK  ", s)
func w(t: float) -> void:
	await get_tree().create_timer(t).timeout
func _open(path: String) -> void:
	await app.open_project_busy(path)
	await w(1.5)
	for n in ["welcome_dialog", "open_project_dialog"]:
		if app.get(n) is Window:
			app.get(n).hide()
func _run(left: PackedStringArray) -> void:
	app._world_workspace()._regenerate_now(left)
	var t0 := Time.get_ticks_msec()
	while not bridge.generating and Time.get_ticks_msec() - t0 < 6000:
		await w(0.1)
	while bridge.generating:
		await w(0.3)
	await w(2.5)
func _kept() -> String:
	var rows: Array = Array(bridge.world_gen.regenerate_kept())
	rows.sort_custom(func(a, b): return String(a["kind"]) < String(b["kind"]))
	return ",".join(rows.map(func(r): return "%s:%s" % [r["kind"], r["count"]]))
func _st(tag: String) -> void:
	var s: Dictionary = bridge.param_snapshot()
	p("%s | peak_m %s peak_auto %s | friction %s | kept [%s] | settlements %d | dirty %s" % [tag, s.get("peak_m"), s.get("peak_auto"), s.get("civ.border_friction"), _kept(), bridge.settlements().size(), bridge.world_dirty])
func _unf() -> String:
	var rows: Array = bridge.regenerate_unfitted()
	return ",".join(rows.map(func(r): return "%s/%s" % [r.get("kind"), r.get("name", "")]))
func _ready() -> void:
	var a := OS.get_cmdline_user_args()
	var fx: String = a[a.find("--fx") + 1]
	var only: String = a[a.find("--only") + 1] if a.has("--only") else ""
	get_tree().create_timer(1200.0).timeout.connect(func(): p("FAIL WATCHDOG"); get_tree().quit(3))
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await w(2.0)
	bridge = app.bridge
	for n in ["welcome_dialog", "open_project_dialog"]:
		if app.get(n) is Window:
			app.get(n).hide()
	for mode in ["PLAIN(none ticked)", "TICKED"]:
		await _open(fx)
		var ids := PackedStringArray()
		for r in bridge.rules_question():
			ids.append(String(r["id"]))
		p("%s boxes %s" % [mode, str(bridge.rules_question().map(func(r): return "%s:%s" % [r["id"], r["ticked"]]))])
		_st(mode + " before")
		p("  unfitted before [%s]" % _unf())
		var left := PackedStringArray()
		if mode.begins_with("PLAIN"):
			left = ids
		elif only != "":
			for i in ids:
				if i != only:
					left.append(i)
		await _run(left)
		_st(mode + " after")
		p("  unfitted after [%s]" % _unf())
		var tl: Array = Array(bridge.world_gen.get_town_layouts()) if bridge.world_gen.has_method("get_town_layouts") else []
		p("  frozen town rows %d" % tl.size())
	p("DONE")
	get_tree().quit(0)
