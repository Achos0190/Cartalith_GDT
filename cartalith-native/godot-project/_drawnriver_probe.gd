extends Node
## Ruling LC item 25 (step LC-25, 2026-12-22): a town's opening frame, the dock's thumbnail and the City Viewer alike, is
## fitted to the river the picture DRAWS wherever it would show little water without that (`CityViewerWindow.fit_with_water` over `urban_shore.gd`'s `draws_map_river`).
## HEADLESS: nothing here reads a pixel; the pictures come from `_shellc_dump_probe.tscn` and `_viewerframe_probe.tscn`.
##
##   godot --headless --path <project copy> _drawnriver_probe.tscn                                 literal checks
##   godot --headless --path <project copy> _drawnriver_probe.tscn -- --seed 1200 --out <file>     also every town of one real
##       world, one JSON line a town in <file> (its water, its houses, its frame, and the frame with the map's strokes taken
##       away, which is the frame of before this step), measured by `drawnriver_measure.py`
##
## Exit 0 held, 1 a check failed. The measure and the named mutants: `docs/evidence/refactor-r1.5-drawn-river-2026-12-22/tools/`.

const SHORE := preload("res://shell/urban_shore.gd")

var _fails := 0
var _checks := 0


func _check(ok: bool, what: String) -> void:
	_checks += 1
	if not ok:
		_fails += 1
	print(("OK   " if ok else "FAIL ") + what)


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	_literal()
	if args.has("--seed"):
		await _world(int(args[args.find("--seed") + 1]), args[args.find("--out") + 1])
	print("DRAWNRIVER RESULT: %s checks=%d fails=%d" % ["PASS" if _fails == 0 else "FAIL", _checks, _fails])
	get_tree().quit(0 if _fails == 0 else 1)


## Protects the choice of river, its bank and its margin. Every number is worked by hand from a town of 120 x 60 m whose model
## river lies 10 m north (y 90 and up, 40 m wide) while the map draws a 10 m river along x = 60, its bank 35 m west of the town.
func _literal() -> void:
	var built := Rect2(100, 100, 120, 60)
	var town := {"river_w": 40.0, "river": PackedVector2Array([Vector2(-900, 70), Vector2(1100, 70)]),
		"water_poly": PackedVector2Array([Vector2(-900, 50), Vector2(1100, 50), Vector2(1100, 90), Vector2(-900, 90)])}
	var g := CityViewerWindow.fit_with_water(built, town)
	_check(is_equal_approx(g.position.y, 60.0) and is_equal_approx(g.end.x, 220.0), "MODEL no strokes: the frame grows north to the model's river %s" % g)
	town["drawn_river"] = PackedVector2Array([Vector2(60, -500), Vector2(60, 800)])
	town["drawn_river_w"] = PackedFloat32Array([10.0])
	g = CityViewerWindow.fit_with_water(built, town)
	_check(is_equal_approx(g.position.x, 55.0) and is_equal_approx(g.end.x, 220.0) and is_equal_approx(g.position.y, 90.0) and is_equal_approx(g.end.y, 160.0),
		"DRAWN the frame grows west, one stroke width past the bank at its nearest corner, and no longer 40 m north %s" % g)
	## A lake quad nearer than the river still wins, with the margin it always had (`river_w`, here held to 200 m by the 60 % rule).
	town["water_mask_runs"] = [PackedVector2Array([Vector2(230, 120), Vector2(300, 120), Vector2(300, 140), Vector2(230, 140)])]
	g = CityViewerWindow.fit_with_water(built, town)
	_check(is_equal_approx(g.end.x, 270.0) and is_equal_approx(g.position.x, 100.0), "DRAWN a nearer lake keeps its own rule %s" % g)
	town.erase("water_mask_runs")
	## The 60 % rule on a wide stroke: 400 m, bank 10 m east, so the frame stops at 120 / 0.6 = 200 m.
	town["drawn_river"] = PackedVector2Array([Vector2(430, -900), Vector2(430, 1100)])
	town["drawn_river_w"] = PackedFloat32Array([400.0])
	g = CityViewerWindow.fit_with_water(built, town)
	_check(is_equal_approx(g.end.x, 300.0) and is_equal_approx(g.position.x, 100.0), "DRAWN a 400 m stroke: the houses keep 60 %% %s" % g)
	## How far off a drawn river may be: 90 m from this town of 120 m is still shown, 100 m is not; the model's river stops at 72 m.
	town["drawn_river_w"] = PackedFloat32Array([20.0])
	town["drawn_river"] = PackedVector2Array([Vector2(0, -900), Vector2(0, 1100)])
	_check(is_equal_approx(CityViewerWindow.fit_with_water(built, town).position.x, 0.0), "REACH a drawn river 90 m off shows, 10 m of it")
	town["drawn_river"] = PackedVector2Array([Vector2(-10, -900), Vector2(-10, 1100)])
	_check(CityViewerWindow.fit_with_water(built, town) == built, "REACH a drawn river 100 m off is left outside")
	town["drawn_river_w"] = PackedFloat32Array([400.0])
	_only_where_it_helps()
	## Its band over the town's edge, its middle line 150 m off: the water is in the frame already.
	town["drawn_river"] = PackedVector2Array([Vector2(370, -900), Vector2(370, 1100)])
	var alone := {"drawn_river": town["drawn_river"], "drawn_river_w": town["drawn_river_w"]}
	_check(CityViewerWindow.fit_with_water(built, alone) == built, "DRAWN a band that covers the town's edge needs no growth")
	## Strokes without their widths draw nothing: draw and frame must fall back to the model's river together.
	town.erase("drawn_river_w")
	g = CityViewerWindow.fit_with_water(built, town)
	_check(is_equal_approx(g.position.y, 60.0) and SHORE.smooth_water_poly(town).size() >= 3 and SHORE.smooth_river(town).size() == 2,
		"ONE TEST strokes without widths: the model's river is framed and drawn %s" % g)


## Protects "only where it helps" (Ruling LC item 25, continued): the frame of the model's river stays unless at least one of the
## two pictures, the square and the 5:3 one, is then under a tenth water. The shares are worked by hand.
func _only_where_it_helps() -> void:
	## 40 x 200 m, so the pictures are 232 m high and 232 and 387 m wide round x = 120. A 400 m river, bank 10 m east at x = 150,
	## fills 37 and 42 % of them.
	var tall := Rect2(100, 100, 40, 200)
	var town := {"river_w": 400.0, "drawn_river": PackedVector2Array([Vector2(350, -900), Vector2(350, 1300)]), "drawn_river_w": PackedFloat32Array([400.0])}
	_check(CityViewerWindow.fit_with_water(tall, town) == tall, "SHOWN a river that fills 37 and 42 % of the pictures: the houses keep their size")
	## A 20 m river there fills 8.6 and 5.2 %.
	town["drawn_river"] = PackedVector2Array([Vector2(160, -900), Vector2(160, 1300)])
	town["drawn_river_w"] = PackedFloat32Array([20.0])
	_check(is_equal_approx(CityViewerWindow.fit_with_water(tall, town).end.x, 166.6667), "HIDDEN a river of 8.6 and 5.2 %: the frame grows to it, to the 60 % limit")
	## With a lake over the pictures' west, over a third of them, 20 m off and so farther than the river, the water shows.
	town["water_mask_runs"] = [PackedVector2Array([Vector2(-200, -100), Vector2(80, -100), Vector2(80, 500), Vector2(-200, 500)])]
	var no_strokes := {"river_w": 400.0, "water_mask_runs": town["water_mask_runs"]}
	_check(CityViewerWindow.fit_with_water(tall, town) == CityViewerWindow.fit_with_water(tall, no_strokes), "SHOWN a lake that fills the pictures counts as their water")
	## The model's river west, the map's 400 m one east: the frame of before grew west and shows the east river well, so it stays.
	town = {"river_w": 20.0, "river": PackedVector2Array([Vector2(90, -900), Vector2(90, 1300)]),
		"drawn_river": PackedVector2Array([Vector2(350, -900), Vector2(350, 1300)]), "drawn_river_w": PackedFloat32Array([400.0])}
	var g := CityViewerWindow.fit_with_water(tall, town)
	_check(is_equal_approx(g.position.x, 73.3333) and is_equal_approx(g.end.x, 140.0), "SHOWN a frame that shows the drawn river well stays as it was %s" % g)
	## The larger of river and sea, not their sum: they overlap at a mouth. A lake 30 m west (x 50 to 70) is what the town
	## model's frame grows to; both pictures then hold 20 m of lake and 20 m of river, 8.6 % each of the square and 5.2 % each
	## of the wide one, over 10 % only together. So neither shows its water well, and the frame goes to the river, 10 m east.
	town = {"river_w": 5.0, "water_mask_runs": [PackedVector2Array([Vector2(50, -900), Vector2(70, -900), Vector2(70, 1300), Vector2(50, 1300)])],
		"drawn_river": PackedVector2Array([Vector2(160, -900), Vector2(160, 1300)]), "drawn_river_w": PackedFloat32Array([20.0])}
	g = CityViewerWindow.fit_with_water(tall, town)
	_check(is_equal_approx(g.position.x, 100.0) and g.end.x > 150.0, "HIDDEN a river and a lake that only together fill a tenth %s" % g)
	## The picture has 8 % round the frame, and water there is seen: a 40 m river 72 m east (x 212 to 252) fills 24 m of the 232 m
	## square and 40 of the 387 m wide one, 10.3 % each. Without that edge the square would end at x 220 and show 8 m of it, 4 %.
	town = {"river_w": 40.0, "drawn_river": PackedVector2Array([Vector2(232, -900), Vector2(232, 1300)]), "drawn_river_w": PackedFloat32Array([40.0])}
	_check(CityViewerWindow.fit_with_water(tall, town) == tall, "SHOWN a river that comes in with the picture's own edge")
	## A river that ends 140 m west of the middle of the town's west side. It may be 160 m off (0.8 of 200 m) and lies 172 m from the
	## nearest corner, so a frame that did not measure that one side would leave it out.
	town = {"river_w": 10.0, "drawn_river": PackedVector2Array([Vector2(-900, 200), Vector2(-40, 200)]), "drawn_river_w": PackedFloat32Array([10.0])}
	g = CityViewerWindow.fit_with_water(tall, town)
	_check(g.position.x < -40.0 and is_equal_approx(g.end.x, 140.0) and is_equal_approx(g.position.y, 100.0) and is_equal_approx(g.end.y, 300.0), "DRAWN a river that ends off the west side %s" % g)
	## 120 x 60 m with the 400 m river 10 m south: 21 % of the square, 2 % of the wide picture.
	var wide := Rect2(100, 100, 120, 60)
	town = {"river_w": 400.0, "drawn_river": PackedVector2Array([Vector2(-900, 370), Vector2(1100, 370)]), "drawn_river_w": PackedFloat32Array([400.0])}
	_check(is_equal_approx(CityViewerWindow.fit_with_water(wide, town).size.y, 100.0), "HIDDEN a river that only the square shows: the frame grows for the wide picture")


## Frame, water and houses of every town of a real world, at the settings of `_shellf_probe.gd`'s worlds. On seed 1200 it also
## holds the town the owner was shown: 86 Viknordness must have its drawn river in the frame.
func _world(seed_n: int, out: String) -> void:
	var root := SubViewport.new()
	root.size = Vector2i(1600, 900)
	add_child(root)
	var app: Node = load("res://shell/app.tscn").instantiate()
	root.add_child(app)
	await get_tree().create_timer(1.4).timeout
	app.bridge.generate({"seed": seed_n, "width_km": 800.0, "grid_w": 384, "grid_h": 288, "archetype": "", "villages": true})
	while app.bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	var pts := func(v: PackedVector2Array) -> Array:
		return Array(v).map(func(p: Vector2) -> Array: return [p.x, p.y])
	var box := func(r: Rect2) -> Array:
		return [r.position.x, r.position.y, r.size.x, r.size.y]
	var f := FileAccess.open(out, FileAccess.WRITE)
	var places: Array = app.bridge.settlements()
	var n := 0
	for k in places.size():
		var got: Array = app.bridge.urban_layouts(PackedInt32Array([k]))
		if got.is_empty():
			continue
		var lay: Dictionary = got[0]
		var old := lay.duplicate()
		old.erase("drawn_river")
		var dry := old.duplicate()
		for w in ["river", "water_poly", "water_mask_runs"]:
			dry.erase(w)
		var line := {"id": k, "name": places[k]["name"], "kind": places[k]["kind"], "site": lay.get("site_kind", "?"), "river_w": lay.get("river_w", 0.0),
			"mapped": SHORE.draws_map_river(lay), "drawn_w": Array(lay.get("drawn_river_w", PackedFloat32Array()))}
		for key in ["river", "water_poly", "drawn_river", "wall_ring"]:
			line[key] = pts.call(lay.get(key, PackedVector2Array()))
		line["quay"] = pts.call((lay.get("streets", {}) as Dictionary).get("quay", PackedVector2Array()))
		line["runs"] = Array(lay.get("water_mask_runs", [])).map(pts)
		line["buildings"] = Array(lay.get("buildings", [])).map(pts)
		line["new"] = box.call(CityViewerWindow.fit_box(lay))
		line["old"] = box.call(CityViewerWindow.fit_box(old))
		## The frame if every town were refitted, whatever it shows: which towns the threshold decides about.
		var built := CityViewerWindow.fit_box(dry)
		built = built.grow_individual(-built.size.x * 0.08 / 1.16, -built.size.y * 0.08 / 1.16, -built.size.x * 0.08 / 1.16, -built.size.y * 0.08 / 1.16)
		var refit := CityViewerWindow._padded(CityViewerWindow._grown_to_water(built, lay, true)) if line["mapped"] else CityViewerWindow.fit_box(old)
		line["refit"] = box.call(refit)
		line["dry"] = box.call(CityViewerWindow.fit_box(dry))
		f.store_line(JSON.stringify(line))
		n += 1
		## The three the owner's answer was about: their pictures show water well, so they keep the frame they had.
		if seed_n == 483920 and k in [31, 116, 233]:
			_check(line["new"] == line["old"], "TOWN %d %s keeps its size" % [k, places[k]["name"]])
		if seed_n == 1200 and k == 86:
			var fr := CityViewerWindow.fit_box(lay)
			var ends: PackedVector2Array = lay["drawn_river"]
			var deep := 0.0
			for i in ends.size() / 2:
				## How far the band reaches into the frame, sampled along the stroke at its middle line and at both sides.
				for t in 101:
					var p := ends[2 * i].lerp(ends[2 * i + 1], t / 100.0)
					var q := p.clamp(fr.position, fr.end)
					deep = maxf(deep, float(lay["drawn_river_w"][i]) * 0.5 - p.distance_to(q))
			_check(deep >= 10.0, "TOWN 86 %s: the drawn river reaches %.1f m into the frame" % [places[k]["name"], deep])
	f.close()
	_check(n > 200, "TOWNS %d written" % n)
	root.free()
