extends SceneTree

## The verifier's second look at AK-1 (2026-12-23), complementing the builder's `_ak1_probe.gd`: the routes that probe does not take.
## Sculpt commit, undo and redo of it (the key must come back with the heights), Carve fjords, GPU against CPU, a regenerate that
## makes the same land twice, a planet and Center landmasses (what happens to the old tiles on disk), a locked world's refusals and
## Un-finalize. Headless, a scratch APPDATA, writes only into `--out`. Prints `OK ` / `FAIL:` per fact, `AK1V DONE fails=<n>`.
##   Godot_v4.8-stable_win64_console.exe --headless --path <project copy> --script _ak1v_probe.gd -- --out <scratch dir>

var _fails := 0

func _step(what: String, ok: bool, got: Variant = null) -> void:
	print("  OK " if ok else "  FAIL: ", what, "" if ok or got == null else " (%s)" % str(got).left(300))
	_fails += 0 if ok else 1

func _chunks(g: WorldGen) -> int:
	return int(g.atlas_status()["chunks"])

## Files under `path`, recursively (the atlas folders on disk).
func _files(path: String) -> int:
	var d := DirAccess.open(path)
	if d == null:
		return 0
	var n := 0
	for f in d.get_files():
		n += 1
	for sub in d.get_directories():
		n += _files(path.path_join(sub))
	return n

func _gen(out: String) -> WorldGen:
	var g := WorldGen.new()
	g.atlas_set_root(out.path_join("atlas"))
	g.atlas_set_tile_size(64)
	return g

func _init() -> void:
	var args := OS.get_cmdline_user_args()
	var out := args[args.find("--out") + 1]
	var root := out.path_join("atlas")

	## 1. Sculpt commit, undo, redo.
	var g := _gen(out)
	_step("a world is generated", g.generate_sized(4242, 800.0, 192, 120))
	var k0 := String(g.atlas_world_key())
	g.bake_all(1)
	var n0 := _chunks(g)
	_step("a baked atlas", n0 == 5, n0)
	var k1 := ""
	## Two strokes, one in the last rows and one in the first: a digest of half the field, or of the wrong half, sees only one.
	for spot in [Vector2(100.0, 104.0), Vector2(100.0, 8.0)]:
		g.sculpt_begin_stroke()
		g.sculpt_add_point(spot.x, spot.y)
		g.sculpt_add_point(spot.x + 8.0, spot.y + 4.0)
		var stamp := g.sculpt_end_stroke()
		_step("a stroke at row %d" % int(spot.y), stamp >= 0, stamp)
		var c: Dictionary = g.sculpt_commit("verify")
		_step("it commits", int(c.get("stamps_applied", 0)) > 0, c)
		k1 = String(g.atlas_world_key())
		_step("the commit moved the key", k1 != k0, k1)
		_step("no old tile is served", _chunks(g) == 0, _chunks(g))
		g.bake_all(0)
		_step("the sculpted land bakes its own tile", _chunks(g) == 1, _chunks(g))
		_step("undo says what it undid", String(g.undo_last()) != "")
		_step("undo: the old key again, bit for bit", String(g.atlas_world_key()) == k0, g.atlas_world_key())
		_step("and the old atlas, whole", _chunks(g) == n0, _chunks(g))
		_step("redo runs", g.redo_last())
		_step("redo: the sculpted key again", String(g.atlas_world_key()) == k1, g.atlas_world_key())
		_step("and its tile", _chunks(g) == 1, _chunks(g))
		g.undo_last()
		_step("undo again: the old key", String(g.atlas_world_key()) == k0)

	## 1b. A small local edit (6 x 6 cells, a region raise), one in the last rows and one in the first: the sculpt stamps above are
	## wide, so only this tells a digest of half the field from a digest of all of it.
	for at in [Vector2(140.0, 108.0), Vector2(4.0, 4.0)]:
		var e: Dictionary = g.region_edit_apply({"rect": [at.x, at.y, 6.0, 6.0]}, [{"operation": "raise", "amount_m": 200.0, "falloff": "linear", "softness": 0.0}], "verify")
		_step("a local edit at (%d, %d) applies" % [int(at.x), int(at.y)], bool(e.get("ok", false)), e)
		_step("it moved the key", String(g.atlas_world_key()) != k0, g.atlas_world_key())
		_step("no old tile is served", _chunks(g) == 0, _chunks(g))
		_step("undo says what it undid", String(g.undo_last()) != "")
		_step("undo: the old key again", String(g.atlas_world_key()) == k0, g.atlas_world_key())
		_step("and the old atlas", _chunks(g) == n0, _chunks(g))

	## 2. Carve fjords (a whole-field edit) moves it and undo gives it back.
	var f: Dictionary = g.carve_fjords()
	if bool(f.get("ok", false)) and int(f.get("cells_carved", 0)) > 0:
		_step("carve fjords moved the key", String(g.atlas_world_key()) != k0)
		g.undo_last()
		_step("and its undo gave the old key back", String(g.atlas_world_key()) == k0, g.atlas_world_key())
	else:
		print("  (carve fjords carved nothing here: ", str(f).left(120), ")")

	## 3. Same land twice by regenerate; CPU against GPU.
	_step("a regenerate runs", g.regenerate_sized(4242, 800.0, 192, 120))
	_step("same params, same land: the same key", String(g.atlas_world_key()) == k0, g.atlas_world_key())
	var gc := _gen(out)
	gc.set_params({"use_gpu": false})
	gc.generate_sized(777, 800.0, 192, 120)
	var kc := String(gc.atlas_world_key())
	gc.generate_sized(777, 800.0, 192, 120)
	_step("CPU twice: one key", String(gc.atlas_world_key()) == kc)
	var gg := _gen(out)
	gg.set_params({"use_gpu": true})
	gg.generate_sized(777, 800.0, 192, 120)
	var kg1 := String(gg.atlas_world_key())
	gg.generate_sized(777, 800.0, 192, 120)
	var kg2 := String(gg.atlas_world_key())
	print("  info: CPU key ", kc, " GPU keys ", kg1, " ", kg2)
	_step("GPU twice: one key (else every regenerate is a miss)", kg1 == kg2, [kg1, kg2])
	print("  info: GPU and CPU are ", "the same land" if kg1 == kc else "different lands (different keys)")

	## 4. A planet: Center landmasses leaves the old tiles on disk, under a key nobody asks for.
	var p := _gen(out.path_join("planet"))
	p.atlas_set_root(out.path_join("planet_atlas"))
	p.set_params({"tect.plates": 9, "world": true})
	var seed := -1
	for s in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]:
		p.generate_sized(s, 640.0, 192, 128)
		var kk := String(p.atlas_world_key())
		p.bake_all(1)
		var files0 := _files(out.path_join("planet_atlas"))
		var r: Dictionary = p.center_landmasses()
		if bool(r.get("ok", false)) and int(r.get("offset", 0)) != 0:
			seed = s
			var files1 := _files(out.path_join("planet_atlas"))
			_step("center moved the land (offset %d)" % int(r.get("offset", 0)), true)
			_step("it moved the key", String(p.atlas_world_key()) != kk, p.atlas_world_key())
			_step("the old tiles are still on disk (nothing deleted)", files1 == files0 and files0 > 0, [files0, files1])
			_step("none is served to the turned land", _chunks(p) == 0, _chunks(p))
			## Locked world: bake, finalize, Center refused, Un-finalize, Center works.
			p.bake_all(0)
			_step("the turned land bakes", _chunks(p) == 1, _chunks(p))
			var kt := String(p.atlas_world_key())
			_step("it finalizes", p.set_finalized(true))
			var r2: Dictionary = p.center_landmasses()
			_step("a locked world refuses Center", not bool(r2.get("ok", true)), r2)
			_step("and its key is the same", String(p.atlas_world_key()) == kt)
			_step("Un-finalize", p.set_finalized(false) and not p.is_finalized())
			_step("and the tile is still there", _chunks(p) == 1, _chunks(p))
			## The size cap reaches the orphans (the tiles of the land before Center): a world keeps its coarsest tile, not more.
			var before := _files(out.path_join("planet_atlas"))
			var freed := int(p.atlas_evict_to(0))
			var d := DirAccess.open(out.path_join("planet_atlas"))
			for w in d.get_directories():
				print("  info: after the cap, world ", w, " holds ", _files(out.path_join("planet_atlas").path_join(w)), " files")
			_step("the cap frees bytes from the old atlas (files %d -> %d)" % [before, _files(out.path_join("planet_atlas"))], freed > 0, freed)
			_step("and every world keeps something (a cap is not a clear button)", _files(out.path_join("planet_atlas")) > 0)
			break
	_step("a seed was found whose map Center moves", seed >= 0)
	## 5. The red `_damagedsave_probe` question: does a town frozen by THIS build open without the older-rules line? (The fixture's town
	## says rules_version 30; the code is at 31 since FX-10c, so its line is true. A town frozen now records 31.)
	var tg := _gen(out.path_join("town"))
	tg.atlas_set_root(out.path_join("town_atlas"))
	_step("a world for a town", tg.generate_sized(4242, 800.0, 192, 120))
	var froze := false
	for idx in range(0, 12):
		if tg.town_freeze(idx):
			froze = true
			break
	_step("a town is frozen", froze)
	var tp := out.path_join("town.ctl")
	var sv: Dictionary = tg.project_save_with_documents(tp, tg.project_engine_built_documents())
	_step("the project saves", bool(sv.get("ok", false)), sv)
	var tg2 := _gen(out.path_join("town"))
	var ro: Dictionary = tg2.project_open(tp)
	_step("it opens", bool(ro.get("ok", false)), ro)
	var ws: Array = ro.get("warnings", [])
	var says := false
	for w in ws:
		if String(w).contains("older rules"):
			says = true
	_step("and says nothing about older rules", not says, ws)
	## 6. Edited land saved and reopened: the same land must keep its key (else one land has two keys and its tiles are lost). The world is
	## edited three ways (a region raise, a sculpt commit, an erosion), baked, saved as a project and opened in a fresh WorldGen.
	var eg := _gen(out.path_join("edited"))
	eg.atlas_set_root(out.path_join("edited_atlas"))
	eg.atlas_set_tile_size(64)
	_step("a world to edit", eg.generate_sized(4242, 800.0, 192, 120))
	var er: Dictionary = eg.region_edit_apply({"rect": [140.0, 100.0, 6.0, 6.0]}, [{"operation": "raise", "amount_m": 200.0, "falloff": "linear", "softness": 0.0}], "verify")
	_step("a local edit", bool(er.get("ok", false)), er)
	eg.sculpt_begin_stroke()
	eg.sculpt_add_point(60.0, 50.0)
	eg.sculpt_add_point(70.0, 55.0)
	eg.sculpt_end_stroke()
	_step("a sculpt commit", int(eg.sculpt_commit("verify").get("stamps_applied", 0)) > 0)
	_step("an erosion", bool(eg.erode_op({"droplets": 2000}).get("ok", false)))
	var ke := String(eg.atlas_world_key())
	eg.bake_all(1)
	var ne := _chunks(eg)
	var ep := out.path_join("edited.ctl")
	var es: Dictionary = eg.project_save_with_documents(ep, eg.project_engine_built_documents())
	_step("the edited project saves", bool(es.get("ok", false)), es)
	var eg2 := _gen(out.path_join("edited"))
	eg2.atlas_set_root(out.path_join("edited_atlas"))
	eg2.atlas_set_tile_size(64)
	var eo: Dictionary = eg2.project_open(ep)
	_step("it opens", bool(eo.get("ok", false)), eo)
	_step("the reopened edited land has the same key", String(eg2.atlas_world_key()) == ke, [ke, eg2.atlas_world_key()])
	_step("and finds its tiles", _chunks(eg2) == ne, [ne, _chunks(eg2)])
	print("AK1V DONE fails=%d" % _fails)
	quit(1 if _fails > 0 else 0)
