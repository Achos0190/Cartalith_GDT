extends Node
## Boots the real shell and renders CIVIL > Religion over a real world, by
## calling `CivilizationWorkspace._fill_religion` itself -- not by
## re-implementing its formatting here, which is how a verification pass talks
## itself into agreeing with the bug (`_diagdash_probe.gd`'s own words).
##
## What only this can reach: that the category builds at all through
## `DccWidgets`, that every one of the three "no adherence" states renders its
## own reason rather than a blank, that the stacked bar is a real container of
## real segments, and that the culture-staleness warning -- the half of the
## guard the engine deliberately does not cover -- actually fires on a culture
## edit and only on one.
##
## Run: godot4 --headless --path . _religionpanel_probe.tscn
##
## Result: an assertion with a transcript. Prints `  PASS  |  FAIL  <what>` rows and, for each state, a `== state '<name>' ... ==` banner followed by the panel text (`no_world`, `not_run`, `secular`,
## `live`, `invalidated`, and the culture-staleness leg), then `RESULT: ALL PASS` or `RESULT: <n> FAILURES`. Exit 0 on ALL PASS, 1 otherwise, 2 after `PROBE FAIL: no CivilizationWorkspace`, 3 after
## `WATCHDOG TIMEOUT`.

var _app: Node
var _fails := 0

func _chk(ok: bool, what: String) -> void:
	print(("  PASS  " if ok else "  FAIL  ") + what)
	if not ok:
		_fails += 1

## Every Label/Button/CheckBox text under `node`, depth-first, plus a marker
## for each stacked bar found (an HBoxContainer of ColorRects).
func _harvest(node: Node, out: Array) -> void:
	for c in node.get_children():
		if c is Label or c is Button or c is CheckBox:
			var t := String(c.text)
			if not t.is_empty():
				out.append(t)
		if c is HBoxContainer:
			var rects := 0
			for g in c.get_children():
				if g is ColorRect:
					rects += 1
			if rects > 0:
				out.append("<bar:%d>" % rects)
		_harvest(c, out)

## Renders one pane. `_fill_religion` draws a single pane at a time since the
## 2026-09-05 segmented rebuild: ADHERENCE (default) carries the roll-up, bar and
## lists; DIFFUSION the years field, last-run line and culture-staleness warning;
## DIVERGENCE the divergence sentence and the "Show on map" toggle. The view is
## restored to ADHERENCE afterwards.
func _render(ws: Control, view: String = "adherence") -> Array:
	var host := VBoxContainer.new()
	add_child(host)
	ws._religion_view = view
	ws._fill_religion(host)
	ws._religion_view = "adherence"
	var lines: Array = []
	_harvest(host, lines)
	remove_child(host)
	host.queue_free()
	return lines

func _joined(lines: Array) -> String:
	return " | ".join(PackedStringArray(lines))

func _ready() -> void:
	var wd := Timer.new()
	wd.wait_time = 300.0
	wd.one_shot = true
	add_child(wd)
	wd.timeout.connect(func():
		print("WATCHDOG TIMEOUT")
		get_tree().quit(3))
	wd.start()

	_app = load("res://shell/app.tscn").instantiate()
	add_child(_app)
	await get_tree().create_timer(1.0).timeout
	var bridge = _app.bridge

	var ws: Control = null
	for w in _app._workspaces:
		if w.name == "CivilizationWorkspace":
			ws = w
	if ws == null:
		print("PROBE FAIL: no CivilizationWorkspace")
		get_tree().quit(2)
		return

	print("== state 'no_world' (built at launch, before any generate) ==")
	var l0 := _render(ws)
	print("  ", _joined(l0))
	_chk(_joined(l0).contains("generate a world first"),
		"an empty engine says what to do, and does not draw an empty roster")

	bridge.generate({
		"seed": 77021, "width_km": 2000.0, "grid_w": 256, "grid_h": 192,
		"archetype": "", "villages": true, "sea_level": 0.45,
	})
	while bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	print("  generated: ", bridge.settlements().size(), " settlements")

	print("== state 'not_run' ==")
	var l1 := _render(ws)
	print("  ", _joined(l1))
	_chk(_joined(l1).contains("Not run yet: press Run"),
		"a world with no layer says so; it does not show an empty breakdown")
	_chk(not _joined(l1).contains("<bar:"), "and draws no bar over data it does not have")
	_chk(_joined(l1).contains("Run diffusion"), "the run control is reachable in that state")

	## Corrected 2026-10-12 (FH-R2 R2-0): this state used to be reached by the
	## generated roster itself ("roster is all None, as generated"), true until
	## 2026-09-23, when fresh factions started taking a real default religion
	## (`civ_default_religion`). It is now set up by hand: every faction to None.
	## The expected sentence is the shell's own (`_religion_state`), not the
	## engine's, and it now names both causes.
	print("== state 'secular' (every faction set to None by hand) ==")
	var set_none := 0
	for f in bridge.get_factions():
		if bridge.civ_set_faction_field(int((f as Dictionary).get("id", 0)), "religion", "none"):
			set_none += 1
	_chk(set_none > 0, "the fixture set at least one faction's religion to None (%d)" % set_none)
	ws._religion_run()
	var l2 := _render(ws)
	var l2d := _render(ws, "diffusion")
	print("  ", _joined(l2))
	_chk(_joined(l2).contains("no settlement's faction holds a religion"),
		"the secular state names its cause rather than showing an empty breakdown")
	_chk(_joined(l2).contains("Factions"), "with the action that fixes it")
	_chk(_joined(l2d).contains("Last run:"), "and the run is still reported as having happened")

	print("== state 'live' ==")
	bridge.civ_set_faction_field(1, "religion", "sun_cult")
	bridge.civ_set_faction_field(3, "religion", "old_gods")
	ws._religion_run()
	var l3 := _render(ws)
	print("  ", _joined(l3).substr(0, 1400))
	var bars := 0
	var empties := 0
	for t in l3:
		if String(t).begins_with("<bar:"):
			bars += 1
		if String(t).strip_edges().is_empty():
			empties += 1
	_chk(bars > 1, "the roll-up and the settlement rows both draw a real bar (%d bars)" % bars)
	_chk(empties == 0, "no rendered row is blank (%d blanks)" % empties)
	_chk(not _joined(l3).contains("None / secular"),
		"the unaffiliated slot never renders with the vocabulary's own confusing label")
	_chk(_joined(l3).contains("No religion"), "it renders as words instead")
	var l3v := _render(ws, "divergence")
	_chk(_joined(l3v).contains("share their ruler"), "the divergence count is stated")
	_chk(_joined(l3v).contains("Show on map"), "and the map layer is reachable from here")
	_chk(not _joined(_render(ws, "diffusion")).contains("OUT OF DATE"),
		"no staleness warning fires immediately after a run")

	print("== state 'invalidated': a religion set AFTER a run drops the layer ==")
	bridge.civ_set_faction_field(4, "religion", "sea_lords")
	var li := _render(ws)
	print("  ", _joined(li).substr(0, 700))
	_chk(_joined(li).contains("last run no longer fits"),
		"the panel says the run was thrown away, not that none ever happened")
	_chk(not _joined(li).contains("Not run yet: press Run"),
		"and does not contradict what the user just did")
	ws._religion_run()

	print("== the culture half of the guard, which the engine does not cover ==")
	var before_key: PackedStringArray = ws._religion_culture_key.duplicate()
	bridge.civ_set_faction_field(1, "name", "Renamed Polity")
	var l4 := _render(ws, "diffusion")
	_chk(not _joined(l4).contains("culture changed since"),
		"a rename does NOT raise the culture warning")
	print("  culture column before: ", before_key)
	var cults: PackedStringArray = bridge.civ_culture_vocabulary()
	var target := ""
	for c in cults:
		if String(c) != before_key[0]:
			target = String(c)
			break
	print("  setting faction 1 culture: ", before_key[0], " -> ", target)
	var ok: bool = bridge.civ_set_faction_field(1, "culture", target)
	var l5 := _render(ws, "diffusion")
	print("  ", _joined(l5).substr(0, 700))
	_chk(ok, "the culture edit was accepted by the roster")
	_chk(_joined(l5).contains("culture changed since"),
		"a CULTURE edit raises the warning the engine's belief_current cannot")
	_chk(_joined(l5).contains("OUT OF DATE"), "and it is marked STALE where the reader will see it")
	_chk(bridge.civ_belief_run(0).get("seeded", true) == false,
		"while the ENGINE still reports the layer current -- which is the whole point")

	ws._religion_run()
	var l6 := _render(ws, "diffusion")
	_chk(not _joined(l6).contains("culture changed since"),
		"re-running clears the warning")

	print("")
	print("RESULT: ", "ALL PASS" if _fails == 0 else "%d FAILURES" % _fails)
	get_tree().quit(0 if _fails == 0 else 1)
