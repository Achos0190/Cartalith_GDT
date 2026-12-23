extends SceneTree

## **NQ-5: a project with damaged maps opens repaired and says so** (Ruling LC items 19 and 22), in the real library. The
## damaged files come from `crates/cartalith-godot/tests/damaged_saves.rs`.
##
##   Godot_v4.8-stable_win64_console.exe --headless --path <project copy> --script _damagedsave_probe.gd -- --out <dir>
##
## Run it on a **debug** library: `build_water_bodies` asserts there that every height is a number (H-02), and a save that
## reached it unrepaired would panic. Headless is right: no pixel is judged. It writes only into `--out`; run it under a
## scratch APPDATA. Prints `OK` or `FAIL:` a line, exit code 1 on any `FAIL:`.

## Failed checks so far.
var _fails := 0

## One checked fact.
func _step(what: String, ok: bool, got: Variant = null) -> void:
	print("  OK " if ok else "  FAIL: ", what, "" if ok or got == null else " (%s)" % str(got).left(400))
	_fails += 0 if ok else 1

## Everything the app does with a world right after opening it that reads its water: draw it, read a cell, the lakes.
func _use(g: WorldGen) -> bool:
	g.build_color_texture()
	var c: Dictionary = g.sample_cell(g.get_width() / 2, g.get_height() / 2)
	return is_finite(float(c.get("elevation_m", NAN))) and is_finite(float(c.get("temperature_c", NAN))) and is_finite(float(c.get("precipitation", NAN)))

## The first thing an opening said, `""` for nothing.
func _first(r: Dictionary) -> String:
	return String(r["warnings"][0]) if r.get("warnings", []).size() > 0 else ""

## The checks.
func _init() -> void:
	var args := OS.get_cmdline_user_args()
	var out := args[args.find("--out") + 1]
	var g := WorldGen.new()
	g.atlas_set_root(out.path_join("atlas"))

	var r: Dictionary = g.project_open(out.path_join("sound.ctl"))
	_step("a sound project opens with nothing to say", bool(r["ok"]) and r["warnings"].is_empty(), r.get("warnings"))
	g.bake_all(0)
	var key := String(g.atlas_world_key())
	_step("premise: it has a baked map", int(g.atlas_status()["chunks"]) > 0, g.atlas_status())
	g.project_open(out.path_join("sound.ctl"))
	_step("opening it again keeps that", int(g.atlas_status()["chunks"]) > 0)

	var gw: int = g.get_width()
	r = g.project_open(out.path_join("maps.ctl"))
	_step("a damaged one opens", bool(r["ok"]), r)
	_step("and says how many cells in which map, first", _first(r) == "1 damaged cell in the height map, 64 in the temperature map and %d in the rainfall map were filled in from the cells around them; your file is unchanged until you save" % gw, r["warnings"])
	_step("its water, heights and climate can be read", _use(g))
	## AK-1: the key holds a digest of the heights, so the repaired world is another namespace than the sound one: it has no
	## tile of the damaged maps (nothing is cleared for it), and the sound project's own atlas is still where it was.
	_step("tiles baked for the sound project are not served to the repaired one", String(g.atlas_world_key()) != key and int(g.atlas_status()["chunks"]) == 0, g.atlas_status())
	var kept: Dictionary = g.project_open(out.path_join("sound.ctl"))
	_step("and the sound project still finds its own", bool(kept["ok"]) and String(g.atlas_world_key()) == key and int(g.atlas_status()["chunks"]) > 0, g.atlas_status())
	g.project_open(out.path_join("maps.ctl"))
	var saved: Dictionary = g.project_save_with_documents(out.path_join("maps_saved.ctl"), g.project_engine_built_documents())
	r = g.project_open(out.path_join("maps_saved.ctl"))
	_step("saved again it is sound", bool(saved["ok"]) and bool(r["ok"]) and r.get("warnings", []).is_empty(), r)

	r = g.project_open(out.path_join("no_height.ctl"))
	_step("one without any height is refused, and says why", not bool(r["ok"]) and String(r["error"]).contains("no cell holds a usable height"), r)
	_step("the open world is untouched by that", g.get_width() == gw and _use(g))
	_step("the other reader refuses it as well", not g.load_save(out.path_join("no_height.ctl")))
	_step("and repairs the damaged one", WorldGen.new().load_save(out.path_join("maps.ctl")))

	r = g.project_open(out.path_join("flow.ctl"))
	_step("damage in another map is only named", bool(r["ok"]) and _first(r) == "some saved maps hold damaged cells and were left as they are: flow discharge (64)", r["warnings"])
	_use(g)
	print("damaged saves: ", "PASS" if _fails == 0 else "%d FAILURE(S)" % _fails)
	quit(1 if _fails > 0 else 0)
