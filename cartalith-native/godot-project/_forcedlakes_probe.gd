extends Node
## Protects: the forced-lake and maar-lake fixes of OG-11a (`REFACTOR_PLAN.md`; `FABLE_REVIEW.md` L-05, L-06, L-07;
## Ruling LC item 18) where a Rust test cannot reach, because `WorldGen` is a Godot class. Drives the engine's own
## `#[func]`s, no shell:
##
##   A  (L-05) A Lake stamp in arid ground, forced into the water. The exported channel atlas must hold lake (biome 13)
##      on the stamped cell. Before the fix it held the land biome.
##   P  (L-06) The project is saved, its settlement document is renamed inside the archive (so it opens without a
##      civilisation layer), and opened again. A land-only paint dab on the forced lake must paint nothing; one on land
##      must paint (the control).
##   Q  (item 5) In that same world a second lake is stamped and forced. The paint gate must refuse it too, and a
##      land-only colour-paint mark lying wholly on it must count as "on water".
##   M  (L-07, pictures only) `--maar SEED,WxH,KM` renders the map with Biome blend at full strength, for a before and
##      after comparison between two DLLs. The assertion for L-07 is `a_kept_maar_lake_gets_a_biome_band_at_its_edge`.
##
##   Godot_v4.8-stable_win64_console.exe --path . _forcedlakes_probe.tscn -- --out DIR [--maar SEED,WxH,KM]...
##
## Result: `FORCEDLAKES ok|FAIL  <what>` rows and a last line `FORCEDLAKES ---- <n> checks, PASS|<n> FAILED ----`. Exit 0
## every check held, 1 one failed, 2 could not run. Writes PNGs, an atlas and two project files under `--out` only.
## Run it windowed: the pictures are engine textures read back from the renderer.

## Below `cartalith_civ::LAKE_RAIN` (0.22) with a margin, so the stamped bowl stays dry until it is forced.
const ARID := 0.18
## `cartalith_civ::BIOME_LAKE`, by literal: the value an atlas reader sees.
const BIOME_LAKE := 13
const GRID := Vector2i(512, 384)
const SEED := 483920
const KM := 1200.0

var _out := ""
var _fail := 0
var _checks := 0


func _ok(cond: bool, what: String, detail: Variant = "") -> void:
	_checks += 1
	print("FORCEDLAKES %s  %s  -- %s" % ["ok  " if cond else "FAIL", what, detail])
	if not cond:
		_fail += 1


func _ready() -> void:
	var maars: PackedStringArray = []
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i + 1 < args.size():
		match args[i]:
			"--out": _out = args[i + 1]
			"--maar": maars.append(args[i + 1])
			_:
				printerr("PROBE-CANNOT-RUN: unknown argument %s" % args[i])
				get_tree().quit(2)
				return
		i += 2
	if _out == "" or DisplayServer.get_name() == "headless":
		printerr("PROBE-CANNOT-RUN: --out DIR is required, and a window")
		get_tree().quit(2)
		return
	DirAccess.make_dir_recursive_absolute(_out)
	if maars.is_empty():
		_legs()
	for m in maars:
		_maar(m)
	print("FORCEDLAKES ---- %d checks, %s ----" % [_checks, "PASS" if _fail == 0 else "%d FAILED" % _fail])
	get_tree().quit(1 if _fail > 0 else 0)


## The centre of the first patch of dry high land 24 cells round, at least 80 cells from `not_near`; (-1, -1) for none.
func _arid_spot(g: WorldGen, not_near: Vector2i) -> Vector2i:
	for gy in range(40, GRID.y - 40, 8):
		for gx in range(40, GRID.x - 40, 8):
			var c := Vector2i(gx, gy)
			if not_near.x >= 0 and Vector2(c).distance_to(Vector2(not_near)) < 80.0:
				continue
			var good := true
			for oy in range(-24, 25, 6):
				for ox in range(-24, 25, 6):
					if not good:
						break
					var s: Dictionary = g.sample_cell(gx + ox, gy + oy)
					good = String(s.get("water", "")) == "land" and float(s.get("elevation_m", 0.0)) >= 300.0 and float(s.get("precipitation", 1.0)) < ARID
			if good:
				return c
	return Vector2i(-1, -1)


## Stamps a Lake at `c`, commits it and counts it as water: the shell's "Count painted lakes as water".
func _force(g: WorldGen, c: Vector2i) -> int:
	g.sculpt_set_feature("lake")
	g.sculpt_set_globals({"brush_size": 9.0})
	g.sculpt_begin_stroke()
	g.sculpt_add_point(c.x + 0.5, c.y + 0.5)
	g.sculpt_end_stroke()
	g.sculpt_commit("forced lakes probe")
	return int(g.apply_force_lake().get("forced", -1))


## Cells one land-only dab of radius 14 round `c` paints, with the paint drawn over the map saved as `name`.png.
func _dab(g: WorldGen, c: Vector2i, name: String) -> int:
	g.paint_set_layer("biome")
	g.paint_set_brush(5, 14.0, 1.0, 0.0, false, true)
	var before := int(g.paint_painted_counts().get("total", -1))
	g.paint_stroke_at(c.x, c.y)
	var n := int(g.paint_painted_counts().get("total", -1)) - before
	var img := _map(g)
	var p: Texture2D = g.build_paint_preview_texture()
	if p != null:
		var o := p.get_image()
		o.convert(Image.FORMAT_RGBA8)
		img.blend_rect(o, Rect2i(Vector2i.ZERO, o.get_size()), Vector2i.ZERO)
	_crop(img, c, name)
	return n


## Cells within a radius-14 dab round `c` that the map draws as land.
func _land(g: WorldGen, c: Vector2i) -> int:
	var n := 0
	for y in range(-14, 15):
		for x in range(-14, 15):
			if x * x + y * y <= 196 and String(g.sample_cell(c.x + x, c.y + y).get("water", "")) == "land":
				n += 1
	return n


func _map(g: WorldGen) -> Image:
	var img: Image = g.build_color_texture().get_image()
	img.convert(Image.FORMAT_RGBA8)
	return img


## A 64 x 64 cell window round `c`, one pixel per cell.
func _crop(img: Image, c: Vector2i, name: String) -> void:
	img.get_region(Rect2i(c - Vector2i(32, 32), Vector2i(64, 64))).save_png("%s/%s.png" % [_out, name])


func _legs() -> void:
	var g: WorldGen = WorldGen.new()
	g.generate_sized(SEED, KM, GRID.x, GRID.y)
	var spot := _arid_spot(g, Vector2i(-1, -1))
	_ok(spot.x >= 0, "A0 premise: arid high ground for a Lake stamp", spot)
	if spot.x < 0:
		return
	var forced := _force(g, spot)
	_ok(forced > 0 and String(g.sample_cell(spot.x, spot.y).get("water", "")) == "lake", "A1 premise: the stamp is forced, and the map draws lake there", "%d cells" % forced)
	_crop(_map(g), spot, "A_map")
	var r: Dictionary = g.export_channel_atlas(_out + "/atlas_export")
	var classes := Image.load_from_file(_out + "/atlas_export/atlas/classes.png")
	_ok(classes != null, "A2 premise: the atlas was written", r.get("reason", r.get("error", "")))
	if classes == null:
		return
	var b := classes.get_pixel(spot.x, spot.y).r8
	_ok(b == BIOME_LAKE, "A3 the atlas's biome channel holds lake on the forced lake", "biome %d" % b)

	# --- P: a project without a civilisation layer.
	var path := _out + "/world.ctl"
	var s: Dictionary = g.project_save(path)
	_ok(bool(s.get("ok", false)), "P0 premise: the project saves", s.get("reason", s.get("error", "")))
	var bytes := FileAccess.get_file_as_bytes(path)
	# Same length, in the entry's own header and in the archive's index: the document is then a foreign entry.
	var hex := bytes.hex_encode()
	var a := "entities/settlements.json".to_utf8_buffer().hex_encode()
	_ok(hex.count(a) >= 2, "P1 premise: the archive names its settlement document", hex.count(a))
	var f := FileAccess.open(_out + "/world_nociv.ctl", FileAccess.WRITE)
	f.store_buffer(hex.replace(a, "entities/settlementz.json".to_utf8_buffer().hex_encode()).hex_decode())
	f.close()
	var h: WorldGen = WorldGen.new()
	var o: Dictionary = h.project_open(_out + "/world_nociv.ctl")
	_ok(bool(o.get("ok", false)) and h.get_settlements().is_empty(), "P2 premise: it opens without a civilisation layer", o.get("restored", o))
	_ok(String(h.sample_cell(spot.x, spot.y).get("water", "")) == "lake", "P3 premise: and still draws the forced lake")
	var open_land := _dab(h, spot + Vector2i(48, 0), "P_control")
	_ok(open_land > 0 and open_land == _land(h, spot + Vector2i(48, 0)), "P4 control: a land-only dab beside it paints every land cell under it", open_land)
	h.paint_discard()
	var n := _dab(h, spot, "P_paint")
	_ok(n == _land(h, spot), "P5 a land-only dab over the forced lake paints only the land round it", "%d painted, %d land cells" % [n, _land(h, spot)])
	h.paint_discard()

	# --- Q: forcing a lake in that world.
	var spot2 := _arid_spot(h, spot)
	_ok(spot2.x >= 0, "Q0 premise: a second arid spot", spot2)
	if spot2.x < 0:
		return
	var forced2 := _force(h, spot2)
	_ok(forced2 > 0, "Q1 premise: a second lake is forced", "%d cells" % forced2)
	h.paint_set_brush(5, 1.0, 1.0, 0.0, false, true)
	var c0 := int(h.paint_painted_counts().get("total", -1))
	h.paint_stroke_at(spot2.x, spot2.y)
	var c1 := int(h.paint_painted_counts().get("total", -1))
	_ok(c1 == c0, "Q2 the paint gate refuses the newly forced lake", "%d cells painted" % (c1 - c0))
	var k := KM / GRID.x
	var p := Vector2(spot2) + Vector2(0.5, 0.5)
	var mark := {"shape": {"kind": "line", "points_km": [[p.x * k, p.y * k], [(p.x + 1.0) * k, p.y * k]], "radius_km": k},
		"rgb": [200, 40, 40], "opacity": 0.8, "hardness": 0.5, "blend": "colour", "land_only": true}
	var m: Dictionary = h.colour_paint_add_mark(JSON.stringify(mark))
	_ok(bool(m.get("ok", false)), "Q3 premise: a land-only colour mark on it", m)
	_ok(int(h.colour_paint_marks_on_water()) == 1, "Q4 the mark counts as on water", h.colour_paint_marks_on_water())


## Leg M: `SEED,WxH,KM`. Saves the map with Biome blend at 1.
func _maar(spec: String) -> void:
	var p := spec.split(",")
	var wh := p[1].split("x")
	var g: WorldGen = WorldGen.new()
	g.generate_sized(int(p[0]), float(p[2]), int(wh[0]), int(wh[1]))
	g.set_appearance({"sdf_biomes": 1.0})
	_map(g).save_png("%s/maar_%s.png" % [_out, p[0]])
	print("FORCEDLAKES maar world %s drawn" % spec)
