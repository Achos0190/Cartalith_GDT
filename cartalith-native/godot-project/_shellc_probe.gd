extends SceneTree
## Refactor R1.5 block C, the shell items: one leg per item, HEADLESS (nothing here reads a pixel; the pixel legs are the
## windowed runs named in `docs/evidence/refactor-r1.5-shell-c-2026-12-22/README.md`).
##
##   godot --headless --path <project copy> --script res://_shellc_probe.gd            (exit 0 held, 1 a check failed)
##
## Each leg has a named literal mutant in that folder's `tools/shellc_mutants.py`, which must turn this probe red.

var _fails := 0
var _checks := 0

func _check(ok: bool, what: String) -> void:
	_checks += 1
	if not ok:
		_fails += 1
	print(("OK   " if ok else "FAIL ") + what)


func _init() -> void:
	_leg_fx03()
	print("SHELLC RESULT: %s checks=%d fails=%d" % ["PASS" if _fails == 0 else "FAIL", _checks, _fails])
	quit(0 if _fails == 0 else 1)


# -- FX-03: equal populations keep one order ----------------------------------

## The population lists and how many of their sorts go through `DccWidgets.largest_first`. Counted at the sites on
## 2026-12-22; a list that goes back to its own comparator lowers its count.
const LARGEST_FIRST_SITES := {
	"res://shell/faction_roster_window.gd": 3,
	"res://shell/right_dock.gd": 2,
	"res://shell/workspaces/civilization_workspace.gd": 3,
	"res://shell/world_data_window.gd": 1,
}

## Answers `VaultWindow._pwn_compute`'s three reads with 60 places that differ only in their row.
class StubBridge extends EngineBridge:
	func vault_all_links() -> Array:
		return []
	func get_factions() -> Array:
		return []
	func settlements() -> Array:
		var out: Array = []
		for i in 60:
			out.append({"tid": 1000 - i, "name": "Alike", "kind": "town", "population": 700, "faction": 0, "x": 1, "y": 1})
		return out


## Protects: rows of equal population keep the engine's row order, whatever else is in the list. 60 rows, because
## Godot's sort is an insertion sort (stable) up to 16 elements and only shuffles ties above that.
func _leg_fx03() -> void:
	var rows: Array = []
	for i in 60:
		rows.append({"index": i, "tid": 900 - i, "faction": 1, "pop": [500, 80, 500, 1200][i % 4]})
	var want: Array = []
	for p in [1200, 500, 80]:
		for r in rows:
			if r["pop"] == p:
				want.append(r["index"])
	var got: Array = DccWidgets.largest_first(rows, func(r): return r["pop"]).map(func(r): return r["index"])
	_check(got == want, "FX-03 60 rows, three populations: largest first, ties in row order")
	_check(rows[0]["index"] == 0 and rows[59]["index"] == 59, "FX-03 the caller's own array is left as it was")
	## The composite key: garrison, then population, then the row; no garrison figure last, and never read as 0.
	var g: Array = []
	for i in 60:
		var r := {"index": i, "faction": 1, "pop": 100 + (i % 2)}
		if i % 3 != 0:
			r["garrison"] = 0 if i % 3 == 1 else 7
		g.append(r)
	var want_g: Array = []
	for k in [[2, 101], [2, 100], [1, 101], [1, 100], [0, 101], [0, 100]]:
		for i in 60:
			if i % 3 == k[0] and 100 + (i % 2) == k[1]:
				want_g.append(i)
	_check(FactionRosterWindow._garrison_places(g, 1).map(func(r): return r["index"]) == want_g,
		"FX-03 garrison places: garrison, then population, then row order; no figure sorts last")
	## The vault's own three-key list (class, population, name): places alike in all three keep the row order.
	var vw := VaultWindow.new()
	vw.bridge = StubBridge.new()
	var ids: Array = (vw._pwn_compute("settlement")["rows"] as Array).map(func(r): return r["index"])
	_check(ids == range(60), "FX-03 places without notes: 60 alike places in row order")
	vw.bridge.free()
	vw.free()
	for f in LARGEST_FIRST_SITES:
		var n: int = FileAccess.get_file_as_string(f).count("DccWidgets.largest_first(")
		_check(n == LARGEST_FIRST_SITES[f], "FX-03 %s sorts %d population lists through largest_first (%d)" % [f, LARGEST_FIRST_SITES[f], n])
