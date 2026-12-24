extends Node
## Verify lane: what a real run does to the settings that no box names (peak altitude), and to counts of the user's edits,
## ticked all / ticked none, and what one undo gives back. Headless: no pixel is read.
var app: Node
var bridge
func p(s: String) -> void:
	print("VP  ", s)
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
func _ready() -> void:
	var a := OS.get_cmdline_user_args()
	var fx: String = a[a.find("--fx") + 1]
	get_tree().create_timer(1200.0).timeout.connect(func(): p("FAIL WATCHDOG"); get_tree().quit(3))
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await w(2.0)
	bridge = app.bridge
	for n in ["welcome_dialog", "open_project_dialog"]:
		if app.get(n) is Window:
			app.get(n).hide()
	# control: nothing ticked
	await _open(fx)
	bridge.civ_edit_settlement(0, {"name": "Verifyton"})
	var all_ids := PackedStringArray()
	for r in bridge.rules_question():
		all_ids.append(String(r["id"]))
	_st("NONE   before")
	var s_before: Dictionary = bridge.param_snapshot()
	await _run(all_ids)
	_st("NONE   after run")
	# all ticked
	await _open(fx)
	bridge.civ_edit_settlement(0, {"name": "Verifyton"})
	_st("ALL    before")
	var s1: Dictionary = bridge.param_snapshot()
	await _run(PackedStringArray())
	_st("ALL    after run")
	var s2: Dictionary = bridge.param_snapshot()
	var ch := []
	for k in s2:
		if str(s2[k]) != str(s1.get(k)):
			ch.append(k)
	p("ALL changed %d: %s" % [ch.size(), str(ch).left(400)])
	p("undo label '%s'" % app.undo_groups.undo_label())
	app.undo_last()
	await w(1.0)
	_st("ALL    after undo")
	var s3: Dictionary = bridge.param_snapshot()
	var d := []
	for k in s3:
		if str(s3[k]) != str(s1.get(k)):
			d.append("%s: %s -> %s" % [k, s1.get(k), s3[k]])
	p("after undo, settings that differ from before the answer: %s" % str(d))
	# a second Generate after the undo: what is asked, and what peak does
	_st("pre-second")
	p("second question boxes: %s" % str(bridge.rules_question().map(func(r): return "%s:%s" % [r["id"], r["ticked"]])))
	for i in 1:
		await w(0.1)
	p("DONE")
	get_tree().quit(0)
