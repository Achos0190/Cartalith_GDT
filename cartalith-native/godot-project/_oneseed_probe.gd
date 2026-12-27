extends Node
## **One seed, one world, by every route a user has** (refactor R1.5, 2026-12-27; Rulings HP and LE).
##
## Makes the world of one seed through the real shell, one route after another, and checks that the ground, the rock, the towns
## and the roads are the same each time. Each world is also saved in `--out`, so that `digest.py` (evidence folder
## `refactor-r1.5-one-seed-2026-12-27/tools/`) can compare climate, rivers and borders too, and worlds of different processes.
##   01 create      New World, Create, all passes on          02 create2     the same again, over 01
##   03 other       another seed: the positive control        04 back        the first seed again
##   05 generate    WORLD > Generate of the open world        06 populate    the CIVIL dock's Auto-populate on it
##   07 reopened    04 opened from its file, generated again  08 after_old   New World after `--old` was opened
##   09 gpu         the same seed with GPU acceleration the other way: another world by design (DECISIONS.md section 7a)
##   10 after_gpu   the switch put back, 09 opened, New World: the user's own choice must count, not 09's
##   11 over_limit  the same with a video memory limit that refuses this grid, which concerns the GPU alone
##
## Run (headless is right, no pixel is read; the scratch APPDATA is not optional):
##   godot --headless --path <project copy> res://_oneseed_probe.tscn -- --out DIR --old FILE [--seed N] [--grid N] [--gpu]
## `--gpu`: the user has GPU acceleration on. Exit 0 all held, 1 a check failed, 2 bad arguments, 4 no GPU to make 09 with.
##
## Must never read the owner's settings or write outside `--out`. Sets a box through `.value` and never calls `apply()` after
## it: that reads the box's old text back (`_create` checks the world it got).

const WIDTH_KM := 800.0

var app: Node
var bridge: Node
var dlg: Node
var out := ""
var sd := 4242
var grid := 384
var fails := 0
var skips := 0
## The first world, which every other one is held against.
var first := {}


func _arg(n: String, d: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d


func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame


func _check(ok: bool, what: String) -> void:
	print("  OK   " if ok else "  FAIL ", what)
	fails += 0 if ok else 1


func _ready() -> void:
	out = _arg("--out", "")
	var old := _arg("--old", "")
	sd = int(_arg("--seed", "4242"))
	grid = int(_arg("--grid", "384"))
	if out == "" or old == "":
		print("usage: -- --out DIR --old FILE [--seed N] [--grid N] [--gpu]")
		get_tree().quit(2)
		return
	DirAccess.make_dir_recursive_absolute(out)
	var vp := SubViewport.new()
	vp.size = Vector2i(1280, 900)
	vp.gui_embed_subwindows = true
	add_child(vp)
	app = load("res://shell/app.tscn").instantiate()
	vp.add_child(app)
	await get_tree().create_timer(1.6).timeout
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	await _frames(6)
	bridge = app.bridge
	dlg = app.new_world_dialog
	var gpu := "--gpu" in OS.get_cmdline_user_args()
	bridge.param_set("use_gpu", gpu)   ## what the row in Preferences does
	app.open_new_world()
	await _frames(20)

	await _create(sd)
	first = _world("01_create")
	_check(int(first["towns_n"]) > 0, "the first world has towns (%d)" % int(first["towns_n"]))
	await _create(sd)
	_same("02_create2")
	await _create(sd + 1)
	var other := _world("03_other")
	_check(other["ground"] != first["ground"] and other["towns"] != first["towns"], "03_other: another seed is another world")
	await _create(sd)
	_same("04_back")
	await _generate()
	_same("05_generate")
	bridge.civ_populate()
	await _frames(4)
	_same("06_populate")
	_check(await app.open_project_busy(out.path_join("04_back.ctl")), "04_back.ctl opens")
	await _frames(10)
	await _generate()
	_same("07_reopened")
	_check(await app.open_project_busy(old), "the older project opens")
	await _after_open("08_after_old")

	bridge.param_set("use_gpu", not gpu)
	await _create(sd)
	var there := _world("09_gpu")
	if there["ground"] == first["ground"]:
		print("  SKIP 09_gpu: no other world, so this machine has no GPU path to test with")
		skips += 1
	bridge.param_set("use_gpu", gpu)
	_check(await app.open_project_busy(out.path_join("09_gpu.ctl")), "09_gpu.ctl opens")
	_check(bridge.param_get("use_gpu") == (not gpu), "an opened project keeps the path it was made on")
	await _after_open("10_after_gpu")
	if not gpu:   ## a video memory limit the grid is over, which must not stop a world made on the processor
		_check(await app.open_project_busy(out.path_join("09_gpu.ctl")), "09_gpu.ctl opens again")
		_check(bridge.gpu_set_vram_fallback("fail_with_error"), "the limit is set to refuse")
		bridge.gpu_set_vram_budget_gb(0.001)
		await _after_open("11_over_limit")
	bridge.reset_params()
	_check(bridge.param_get("use_gpu") == gpu, "a reset of the generation settings leaves the preference as it was")
	print("RESULT oneseed fail=%d skip=%d" % [fails, skips])
	get_tree().quit(1 if fails > 0 else (4 if skips > 0 else 0))


func _after_open(name: String) -> void:
	await _frames(10)
	app.open_new_world()
	await _frames(20)
	await _create(sd)
	_same(name)


## WORLD > Generate of the open world, with the request the dock sends.
func _generate() -> void:
	bridge.generate(dlg.generate_request(), false)
	await bridge.generation_finished
	await _frames(8)


## New World's Create at seed `s`, with every setting the form takes over from an opened project set again.
func _create(s: int) -> void:
	dlg.seed_input.value = s
	dlg.width_input.value = WIDTH_KM
	dlg.grid_w_input.value = grid
	await _frames(2)
	dlg.grid_h_input.value = roundi(grid * 0.64)
	await _frames(2)
	bridge._set_dirty(false)   ## Create would ask about the unsaved world and wait for an answer
	var done := {"v": false}
	dlg.auto_populate_finished.connect(func(_r): done["v"] = true, CONNECT_ONE_SHOT)
	dlg.get_ok_button().pressed.emit.call_deferred()   ## a refusal answers at once, before the next line could listen
	var ok: bool = await bridge.generation_finished
	if not ok:
		_check(false, "Create made a world: %s" % bridge.last_summary)
		return
	while not done["v"]:
		await get_tree().process_frame
	await _frames(6)
	var g = bridge.world_gen
	_check(g.get_seed() == s and g.get_width() == grid and is_equal_approx(g.get_map_width_km(), WIDTH_KM),
		"the world is the one asked for: seed %d, %d x %d cells, %.0f km" % [g.get_seed(), g.get_width(), g.get_height(), g.get_map_width_km()])


## Saves the open world as `name` and answers what is compared here. Without the ids: Auto-populate deals new ones on purpose.
## The towns a road joins are compared by cell and name.
func _world(name: String) -> Dictionary:
	var g = bridge.world_gen
	_check(bool(g.project_save_with_documents(out.path_join(name + ".ctl"), g.project_engine_built_documents()).get("ok", false)), "%s is saved" % name)
	var town := {}
	for s in bridge.settlements():
		town[int(s["tid"])] = "%d,%d %s" % [int(s["x"]), int(s["y"]), s["name"]]
	var plain := func(rows: Array) -> int: return var_to_str(rows.map(func(r: Dictionary) -> Dictionary:
		var c := r.duplicate()
		c.erase("tid")
		for end in ["town_a", "town_b"]:
			if c.has(end):
				c[end] = town.get(int(c[end]), "no town %d" % int(c[end]))
		return c)).hash()
	var d: Dictionary = bridge.edit_state_digest()
	return {"ground": d.get("field"), "rock": d.get("column"), "towns_n": bridge.settlements().size(), "towns": plain.call(bridge.settlements()), "roads": plain.call(bridge.roads())}


func _same(name: String) -> void:
	var w := _world(name)
	_check(w == first, "%s: the same world as 01_create%s" % [name, "" if w == first else " (%s, not %s)" % [w, first]])
