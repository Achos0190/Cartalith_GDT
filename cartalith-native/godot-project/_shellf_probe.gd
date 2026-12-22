extends Node
## Ruling LC item 24 (2026-12-22), the two shell follow-ups: how far a wide river may shrink a town's opening frame
## (`CityViewerWindow.fit_with_water`, shared by the dock's thumbnail and the City Viewer), and the faction names in CIVIL's
## "Territory, food and resources" list. HEADLESS: nothing here reads a pixel. The pictures come from
## `_shellc_dump_probe.tscn --boxes --ids` (dock) and `_viewerframe_probe.tscn --shots` (viewer).
##
##   godot --headless --path <project copy> _shellf_probe.tscn                                literal checks
##   godot --headless --path <project copy> _shellf_probe.tscn -- --seed 1200 --out <file>    also one real world: its faction
##       list against its roster, and one line a town in <file>, which `shellf_compare.py` compares between two trees
##
## Exit 0 held, 1 a check failed. The named mutants are in `docs/evidence/refactor-r1.5-shell-followup-2026-12-22/tools/`.

## The layout keys `fit_with_water` reads as water (`drawn_river` since Ruling LC item 25); without them `fit_box` answers the frame of the built mass alone.
const WATER_KEYS := ["river", "water_poly", "water_mask_runs", "drawn_river"]

var _fails := 0
var _checks := 0


func _check(ok: bool, what: String) -> void:
	_checks += 1
	if not ok:
		_fails += 1
	print(("OK   " if ok else "FAIL ") + what)


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	_leg_river()
	_leg_factions_literal()
	if args.has("--seed"):
		await _world(int(args[args.find("--seed") + 1]), args[args.find("--out") + 1])
	print("SHELLF RESULT: %s checks=%d fails=%d" % ["PASS" if _fails == 0 else "FAIL", _checks, _fails])
	get_tree().quit(0 if _fails == 0 else 1)


# -- Very wide rivers -------------------------------------------------------------

## Protects the limit, literal by literal: the numbers below are worked by hand from "the houses keep 60 %", not read from
## the constant. `built` is 120 x 60 m, so no frame may be wider than 200 m or taller than 100 m.
func _leg_river() -> void:
	var built := Rect2(100, 100, 120, 60)
	## The bank of a 400 m river, 10 m south of the town, nearest at the middle of its south side, so the margin widens the
	## frame to both sides. (A closed band: its near edge is the bank.)
	var south := {"river_w": 400.0, "water_poly": PackedVector2Array([Vector2(160, 170), Vector2(1100, 170), Vector2(1100, 570), Vector2(-900, 570), Vector2(-900, 170)])}
	var g := CityViewerWindow.fit_with_water(built, south)
	_check(is_equal_approx(g.position.x, 60.0) and is_equal_approx(g.end.x, 260.0) and is_equal_approx(g.end.y, 200.0) and is_equal_approx(g.position.y, 100.0),
		"RIVER a 400 m river: 200 x 100 m, growth south and to both sides, 30 m of water past the bank %s" % g)
	## The same river north, west and east: always its own side only.
	var north := {"river_w": 400.0, "water_poly": PackedVector2Array([Vector2(-900, 90), Vector2(1100, 90), Vector2(1100, -310), Vector2(-900, -310)])}
	g = CityViewerWindow.fit_with_water(built, north)
	_check(is_equal_approx(g.position.y, 60.0) and is_equal_approx(g.end.y, 160.0), "RIVER north: grows north only %s" % g)
	var east := {"river_w": 400.0, "water_poly": PackedVector2Array([Vector2(230, -900), Vector2(230, 1100), Vector2(630, 1100), Vector2(630, -900)])}
	g = CityViewerWindow.fit_with_water(built, east)
	_check(is_equal_approx(g.end.x, 300.0) and is_equal_approx(g.position.x, 100.0) and g.size.y <= 100.01, "RIVER east: grows east only %s" % g)
	## A 20 m river does not reach the limit: one river width past the bank on every side, as before.
	south["river_w"] = 20.0
	g = CityViewerWindow.fit_with_water(built, south)
	_check(is_equal_approx(g.end.y, 190.0) and is_equal_approx(g.position.x, 100.0) and is_equal_approx(g.end.x, 220.0), "RIVER a 20 m river keeps its whole margin %s" % g)
	## A hamlet too small for both halves of the ruling: the water still shows, 10 m of it.
	g = CityViewerWindow.fit_with_water(Rect2(0, 0, 20, 20), {"river_w": 400.0, "river": PackedVector2Array([Vector2(45, -900), Vector2(45, 900)])})
	_check(is_equal_approx(g.end.x, 55.0), "RIVER a 20 m hamlet 25 m from its river still reaches it %s" % g)


# -- Faction names by id ----------------------------------------------------------

## Answers the two reads of `_fill_faction_economy` with the given rows.
class StubBridge extends EngineBridge:
	var facs: Array = []
	var econ: Array = []
	func get_factions() -> Array:
		return facs
	func civ_faction_economy() -> Array:
		return econ


## Every row of the drawn list, as `[name, people]`; the "Strategic:" lines and the closing notes have no "people".
func _drawn(facs: Array, econ: Array) -> Array:
	var ws := CivilizationWorkspace.new()
	var br := StubBridge.new()
	br.facs = facs
	br.econ = econ
	ws.bridge = br
	var box := VBoxContainer.new()
	add_child(box)
	ws._fill_faction_economy(box)
	var out: Array = []
	var re := RegEx.create_from_string("^(.*) -- (?:.*, )?([\\d\\x{202F} ]+) people[.,]")
	for l in box.find_children("*", "Label", true, false):
		var m := re.search((l as Label).text)
		if m != null:
			out.append([m.get_string(1), int(m.get_string(2).replace(char(0x202F), "").replace(" ", ""))])
	box.free()
	br.free()
	ws.free()
	return out


## Protects: each row's name is that of the faction with the row's ID, with the ids in the middle missing, in both row forms
## (claims known and not), and an id outside the roster says "Faction N" instead of a neighbour's name.
func _leg_factions_literal() -> void:
	var facs := [{"id": 2, "name": "Beta"}, {"id": 5, "name": "Epsilon"}, {"id": 1, "name": "Alpha"}]
	var econ := [{"faction": 1, "pop": 11.0, "food_surplus": 1.0, "territory_km2": 4.0}, {"faction": 2, "pop": 2222.0, "absent": "no_claim_grid"},
		{"faction": 5, "pop": 55.0, "food_surplus": -1.0, "territory_km2": 4.0}, {"faction": 7, "pop": 77.0, "territory_km2": 4.0}]
	var got := _drawn(facs, econ)
	_check(got == [["Alpha", 11], ["Beta", 2222], ["Epsilon", 55], ["Faction 7", 77]], "FACTION ids 1, 2, 5 and a stranger: %s" % [got])


## Protects the same on a real world: `econ`'s rows against the roster by id, name and population.
func _match_roster(what: String, facs: Array, econ: Array) -> void:
	var want: Array = []
	for e in econ:
		for f in facs:
			if int(f["id"]) == int(e["faction"]):
				want.append([String(f["name"]), int(f["population"])])
	var got := _drawn(facs, econ)
	_check(got == want and want.size() == econ.size() and want.size() >= 3, "FACTION %s: %d rows %s" % [what, got.size(), got])


# -- One real world -----------------------------------------------------------------

## The points of `pts` outside `box`.
func _outside(pts: PackedVector2Array, box: Rect2) -> int:
	var n := 0
	for p in pts:
		n += int(not box.has_point(p))
	return n


## Makes the world of `_shellc_dump_probe` with seed `seed_n` (384 x 288, 800 km, villages), checks its faction list, and
## writes one tab-separated line a town: index, name, kind, site kind, river width, the frame, the frame without water, and
## how many house, wall and quay points lie outside each of the two.
func _world(seed_n: int, out: String) -> void:
	var app: Node = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(1.4).timeout
	app.bridge.generate({"seed": seed_n, "width_km": 800.0, "grid_w": 384, "grid_h": 288, "archetype": "", "villages": true})
	while app.bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	var facs: Array = app.bridge.get_factions()
	var econ: Array = app.bridge.civ_faction_economy()
	_match_roster("the world's own list", facs, econ)
	_match_roster("factions 1 and 3 removed", facs.filter(func(f): return not int(f["id"]) in [1, 3]),
		econ.filter(func(e): return not int(e["faction"]) in [1, 3]))
	var lines: PackedStringArray = []
	var places: Array = app.bridge.settlements()
	for k in places.size():
		var got: Array = app.bridge.urban_layouts(PackedInt32Array([k]))
		if got.is_empty():
			continue
		var lay: Dictionary = got[0]
		var dry := lay.duplicate()
		for w in WATER_KEYS:
			dry.erase(w)
		var line: Array = [k, places[k]["name"], places[k]["kind"], lay.get("site_kind", "?"), "%.0f" % float(lay.get("river_w", 0.0))]
		var boxes := [CityViewerWindow.fit_box(lay), CityViewerWindow.fit_box(dry)]
		for b: Rect2 in boxes:
			line.append_array(["%.4f" % b.position.x, "%.4f" % b.position.y, "%.4f" % b.size.x, "%.4f" % b.size.y])
		for b: Rect2 in boxes:
			var houses := 0
			for h in lay.get("buildings", []):
				houses += _outside(h, b)
			line.append_array([houses, _outside(lay.get("wall_ring", PackedVector2Array()), b),
				_outside((lay.get("streets", {}) as Dictionary).get("quay", PackedVector2Array()), b)])
		lines.append("\t".join(line.map(func(v): return str(v))))
	var f := FileAccess.open(out, FileAccess.WRITE)
	f.store_string("\n".join(lines))
	f.close()
	_check(lines.size() > 200, "TOWNS %d written" % lines.size())
