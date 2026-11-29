extends Node
## Ruling IK, IA-0 (`MENU_REORGANISATION_PROPOSAL.md`, "Migration rule" (iii)): `DccSettings.PIN_KEY_MOVES` and the
## read path that applies it (`_scan_pins` via `moved_pin_key`).
##
##   CARTALITH_CONFIG_PATH=<scratch>/s.cfg godot --headless --path . _pinmoves_probe.tscn
##
## Headless is right here: no pixel is read. It refuses to run without `CARTALITH_CONFIG_PATH` (exit 2), so it can
## never touch the owner's settings. No arguments are read.
##
## What it protects, each expectation a LITERAL:
##   A. A current-format `[quick_bar]` written by the shipped writer (`quick_bar_add`, the call the right-click and
##      Customise paths make) round-trips through a relaunch with the shipped table: the same keys, titles, domains
##      and order, and a re-store of what was read writes the file byte-identically. Its keys include `menu:17`
##      (X-18's dead pin) and `menu:82` (Deselect, the id Export atlas shared).
##   B. The rule, through the seam: with a fixture table an old key reads as its new key, keeping its title; an
##      old and a new key stored together read as one pin; a key no entry names is unchanged (a key with no row is
##      kept, rule (iv)); the shipped `[quick_bar]` read path applies the shipped table.
##   C. The shipped table maps no key to itself and no two keys to one (a move never merges commands).
##   D. IA-3: the shipped table is exactly `menu:17` -> `menu:56`, `menu:727` -> `tool:conflict` and
##      `dock:civilization.generation_rules` -> `menu:740`, and those stored keys read as their new keys.
##      A uses `menu:12` since IA-3 moved `menu:17`.
## Mutant: `_scan_pins`' `k = moved_pin_key(String(k), moves)` deleted; B goes red.
## Result: `RESULT: PASS|FAIL (<n> failed, <m> checks)`. Exit 0 pass, 1 fail, 2 refused.

var _fails := 0
var _checks := 0


func _ok(cond: bool, what: String) -> void:
	_checks += 1
	print(("  ok    " if cond else "  FAIL  ") + what)
	if not cond:
		_fails += 1


func _reload() -> void:
	DccSettings._loaded = false
	DccSettings._cfg = null


func _text(path: String) -> String:
	var f := FileAccess.open(path, FileAccess.READ)
	return f.get_as_text() if f != null else ""


func _keys(pins: Array) -> Array:
	var out: Array = []
	for e in pins:
		out.append(String(e["k"]))
	return out


func _ready() -> void:
	var path := OS.get_environment("CARTALITH_CONFIG_PATH")
	if path == "":
		print("RESULT: REFUSED (set CARTALITH_CONFIG_PATH to a scratch file)")
		get_tree().quit(2)
		return
	DirAccess.remove_absolute(path)
	_reload()

	## IA-3 moved `menu:17` (Change locations… is gone; its pins read as `menu:56`), so A uses `menu:12` (Save project),
	## a key no move names: the round trip it checks is the writer's and reader's, not a move's.
	## A. Written by the shipped writer, then a relaunch.
	_ok(DccSettings.quick_bar_add("bar", "menu:12", "Save project") == "", "A: pin menu:12 stored")
	_ok(DccSettings.quick_bar_add("bar", "menu:82", "Deselect") == "", "A: pin menu:82 stored")
	_ok(DccSettings.quick_bar_add("bar", "tool:measure", "Measure", ["world", "cartography"]) == "", "A: tool pin with domains stored")
	_ok(DccSettings.quick_bar_add("dock", "menu:12", "Save project") == "", "A: dock pin stored")
	var before := _text(path)
	_ok(before.contains("[quick_bar]") and before.contains("menu:12"), "A: the file holds a [quick_bar] section with menu:12")
	_reload()
	var bar: Array = DccSettings.quick_bar_value("bar")
	_ok(_keys(bar) == ["menu:12", "menu:82", "tool:measure"], "A: bar keys and order survive a relaunch (%s)" % str(_keys(bar)))
	_ok(String(bar[0]["t"]) == "Save project" and String(bar[1]["t"]) == "Deselect", "A: titles survive")
	_ok(bar[2].get("d", []) == ["world", "cartography"], "A: domains survive (%s)" % str(bar[2].get("d", [])))
	_ok(_keys(DccSettings.quick_bar_value("dock")) == ["menu:12"], "A: dock survives")
	DccSettings.set_quick_bar_value("bar", bar)
	DccSettings.set_quick_bar_value("dock", DccSettings.quick_bar_value("dock"))
	_ok(_text(path) == before, "A: re-storing what was read writes the file byte-identically")

	## B. The rule through the seam, with a fixture table.
	var moves := {"menu:17": "menu:9017"}
	var raw := [{"k": "menu:17", "t": "Change locations"}, {"k": "menu:82", "t": "Deselect"},
		{"k": "menu:9017", "t": "Change locations"}, {"k": "menu:55555", "t": "Gone row"}]
	var got: Dictionary = DccSettings._scan_pins(raw, 20, true, moves)
	_ok(_keys(got["pins"]) == ["menu:9017", "menu:82", "menu:55555"], "B: old key reads as new, old+new is one pin, unknown key kept (%s)" % str(_keys(got["pins"])))
	_ok(String(got["pins"][0]["t"]) == "Change locations", "B: the moved pin keeps its stored title")
	_ok(int(got["dropped"]) == 1, "B: the duplicate is counted, not silent (%d)" % int(got["dropped"]))
	_ok(DccSettings.moved_pin_key("menu:82", moves) == "menu:82", "B: a key no entry names is unchanged")
	var shipped: Dictionary = DccSettings._scan_pins(raw, 20, true)
	var want: Array = []
	for e in raw:
		var k := String(DccSettings.PIN_KEY_MOVES.get(String(e["k"]), String(e["k"])))
		if not want.has(k):
			want.append(k)
	_ok(_keys(shipped["pins"]) == want, "B: the default read path applies the shipped table")

	## C. The shipped table's shape.
	var targets := {}
	var shape_ok := true
	for k in DccSettings.PIN_KEY_MOVES:
		var v := String(DccSettings.PIN_KEY_MOVES[k])
		if v == String(k) or targets.has(v):
			shape_ok = false
		targets[v] = true
	_ok(shape_ok, "C: no self-move and no two keys merged (%d entries)" % DccSettings.PIN_KEY_MOVES.size())

	## D. IA-3's entries, as literals (each a door removed while its command lives on under another key), and a stored
	## old key reading as its new one through the shipped read path. That each target runs the old row's command is
	## the shell's question: `tools/x18_pin_drive.gd` pins `menu:17` and opens the storage dialog from the chip.
	_ok(DccSettings.PIN_KEY_MOVES == {"menu:17": "menu:56", "menu:727": "tool:conflict",
		"dock:civilization.generation_rules": "menu:740"}, "D: the shipped table is IA-3's three moves (%s)" % str(DccSettings.PIN_KEY_MOVES))
	var old_pins := [{"k": "menu:17", "t": "Change locations"}, {"k": "menu:727", "t": "Draw a conflict"},
		{"k": "dock:civilization.generation_rules", "t": "Generation rules"}]
	var read: Dictionary = DccSettings._scan_pins(old_pins, 20, true)
	_ok(_keys(read["pins"]) == ["menu:56", "tool:conflict", "menu:740"], "D: the three old keys read as their new keys (%s)" % str(_keys(read["pins"])))
	_ok(String(read["pins"][0]["t"]) == "Change locations", "D: a moved pin keeps its stored title until the bar redraws it")

	DirAccess.remove_absolute(path)
	print("RESULT: %s (%d failed, %d checks)" % ["PASS" if _fails == 0 else "FAIL", _fails, _checks])
	get_tree().quit(0 if _fails == 0 else 1)
