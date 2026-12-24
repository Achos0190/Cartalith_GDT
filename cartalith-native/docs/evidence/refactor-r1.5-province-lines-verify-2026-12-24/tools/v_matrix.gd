extends Node
## Verify lane: per fixture, each box ticked alone through app.take_rules (the real answer function), params diffed.
var app: Node
var bridge
func p(s: String) -> void:
	print("VM  ", s)
func w(t: float) -> void:
	await get_tree().create_timer(t).timeout
func _open(path: String) -> bool:
	var ok = await app.open_project_busy(path)
	await w(1.5)
	for n in ["welcome_dialog", "open_project_dialog"]:
		if app.get(n) is Window:
			app.get(n).hide()
	return ok
func _ready() -> void:
	var a := OS.get_cmdline_user_args()
	var fixtures: PackedStringArray = a[a.find("--fx") + 1].split(",")
	get_tree().create_timer(900.0).timeout.connect(func(): p("FAIL WATCHDOG"); get_tree().quit(3))
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await w(2.0)
	bridge = app.bridge
	for n in ["welcome_dialog", "open_project_dialog"]:
		if app.get(n) is Window:
			app.get(n).hide()
	for fx in fixtures:
		var okk = await _open(fx)
		p("== %s open %s" % [fx.get_file(), okk])
		var s0: Dictionary = bridge.param_snapshot()
		var q: Array = bridge.rules_question()
		var all_ids := []
		var boxed := {}
		for r in q:
			all_ids.append(String(r["id"]))
			for k in r["keys"]:
				boxed[k] = String(r["id"])
			p("box %s ticked=%s keys=%s" % [r["id"], r["ticked"], ",".join(Array(r["keys"]))])
		# differs from default and not in any box
		var odd := []
		for k in s0:
			var d = bridge.param_default(k)
			if d != null and typeof(d) == typeof(s0[k]) and d != s0[k] and not boxed.has(k):
				odd.append("%s=%s(def %s)" % [k, s0[k], d])
		p("not boxed, differs from default: %d: %s" % [odd.size(), "; ".join(odd).left(1500)])
		# a key that is in two boxes? engine test covers; here: each box alone
		for id in all_ids:
			if not (await _open(fx)):
				p("FAIL reopen")
			var before: Dictionary = bridge.param_snapshot()
			var left := PackedStringArray()
			for o in all_ids:
				if o != id:
					left.append(o)
			var q2: Array = bridge.rules_question()
			var named := []
			for r in q2:
				if String(r["id"]) == id:
					named = Array(r["keys"])
			var ok2: bool = app.take_rules(left)
			var after: Dictionary = bridge.param_snapshot()
			var changed := []
			for k in after:
				if after[k] != before.get(k):
					changed.append(k)
			var extra := changed.filter(func(k): return not named.has(k))
			var missed := named.filter(func(k): return not changed.has(k))
			p("alone %s: take_rules %s | named %d changed %d | EXTRA(not named) %s | NAMED-BUT-UNCHANGED %s | undo label '%s'" % [id, ok2, named.size(), changed.size(), extra, missed, app.undo_groups.undo_label()])
			# boxes after
			var after_q: Array = bridge.rules_question()
			p("   after: boxes %s" % str(after_q.map(func(r): return "%s:%s" % [r["id"], r["ticked"]])))
			# undo
			app.undo_last()
			await w(0.5)
			var back: Dictionary = bridge.param_snapshot()
			var diff := []
			for k in back:
				if back[k] != before.get(k):
					diff.append(k)
			p("   undo restores all: %s %s ; boxes %s" % [diff.is_empty(), diff, str(bridge.rules_question().map(func(r): return "%s:%s" % [r["id"], r["ticked"]]))])
	p("DONE")
	get_tree().quit(0)
