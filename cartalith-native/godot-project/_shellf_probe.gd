extends Node
## Ruling LC item 24 (2026-12-22): the faction names in CIVIL's "Territory, food and resources" list. HEADLESS: nothing here
## reads a pixel.
##
##   godot --headless --path <project copy> _shellf_probe.tscn                                literal checks
##   godot --headless --path <project copy> _shellf_probe.tscn -- --seed 1200 --out <file>    also one real world: its faction
##       list against its roster, and one line a town in <file>
##
## Exit 0 held, 1 a check failed. The named mutants are in `docs/evidence/refactor-r1.5-shell-followup-2026-12-22/tools/`.

## The three layout keys `fit_with_water` reads as water; without them `fit_box` answers the frame of the built mass alone.
const WATER_KEYS := ["river", "water_poly", "water_mask_runs"]

var _fails := 0
var _checks := 0


func _check(ok: bool, what: String) -> void:
	_checks += 1
	if not ok:
		_fails += 1
	print(("OK   " if ok else "FAIL ") + what)


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	_leg_factions_literal()
	if args.has("--seed"):
		await _world(int(args[args.find("--seed") + 1]), args[args.find("--out") + 1])
	print("SHELLF RESULT: %s checks=%d fails=%d" % ["PASS" if _fails == 0 else "FAIL", _checks, _fails])
	get_tree().quit(0 if _fails == 0 else 1)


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
