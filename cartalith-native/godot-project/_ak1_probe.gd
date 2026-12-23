extends SceneTree

## **AK-1: the atlas key follows the land** (`REFACTOR_PLAN.md` AK-1), in the real library, headless. The Rust half is
## `bake_bridge.rs`'s tests (the digest, the regenerate case and the save round trip through the engine and the writers);
## this half is what only a `WorldGen` can say: that `world_key()` really carries the digest, through a project saved and
## opened (the tree route and the flat `load_save` route), a regenerate, an edit of the heights, a finalized world and an
## undo. The bake is hidden in the app, so this is the way to reach it: the same `#[func]`s the shell calls.
##
##   Godot_v4.8-stable_win64_console.exe --headless --path <project copy> --script _ak1_probe.gd -- --out <scratch dir>
##
## Run it on a debug library, under a scratch APPDATA. It writes only into `--out`. Prints `OK ` or `FAIL:` per check and a
## last line `AK1 DONE fails=<n>`; exit code 1 on any failure.

var _fails := 0

## One checked fact.
func _step(what: String, ok: bool, got: Variant = null) -> void:
	print("  OK " if ok else "  FAIL: ", what, "" if ok or got == null else " (%s)" % str(got).left(300))
	_fails += 0 if ok else 1

## The number of chunks baked for the open world.
func _chunks(g: WorldGen) -> int:
	return int(g.atlas_status()["chunks"])

func _init() -> void:
	var args := OS.get_cmdline_user_args()
	var out := args[args.find("--out") + 1]
	var g := WorldGen.new()
	g.atlas_set_root(out.path_join("atlas"))
	g.atlas_set_tile_size(64)

	## 1. A world, baked.
	_step("a world is generated", g.generate_sized(4242, 800.0, 192, 120))
	var k0 := String(g.atlas_world_key())
	_step("it has a key", k0.length() > 0, k0)
	_step("which is the same when asked again", String(g.atlas_world_key()) == k0)
	g.bake_all(1)
	var n0 := _chunks(g)
	_step("a baked atlas (z 0..1: 5 tiles)", n0 == 5, n0)

	## 2. Save and reopen: the key, and the atlas, survive both routes.
	var tree := out.path_join("w.ctl")
	var saved: Dictionary = g.project_save_with_documents(tree, g.project_engine_built_documents())
	_step("the project saves", bool(saved.get("ok", false)), saved)
	var flat := out.path_join("w_flat.zip")
	_step("the flat archive saves", g.save_project(flat))
	var g2 := WorldGen.new()
	g2.atlas_set_root(out.path_join("atlas"))
	g2.atlas_set_tile_size(64)
	var r: Dictionary = g2.project_open(tree)
	_step("the project opens", bool(r.get("ok", false)), r)
	_step("reopened (the world rebuilt from its substrate): the same key", String(g2.atlas_world_key()) == k0, g2.atlas_world_key())
	_step("and the same atlas", _chunks(g2) == n0, _chunks(g2))
	var g3 := WorldGen.new()
	g3.atlas_set_root(out.path_join("atlas"))
	g3.atlas_set_tile_size(64)
	_step("the flat archive loads", g3.load_save(flat))
	_step("loaded (terrain only): the same key", String(g3.atlas_world_key()) == k0, g3.atlas_world_key())
	_step("and the same atlas", _chunks(g3) == n0, _chunks(g3))

	## 3. A regenerate that makes the same land finds its tiles again.
	_step("a regenerate runs", g2.regenerate_sized(4242, 800.0, 192, 120))
	_step("same parameters, same land: the same key", String(g2.atlas_world_key()) == k0, g2.atlas_world_key())
	_step("and the tiles are still there", _chunks(g2) == n0)

	## 4. An edit of the heights is other land: another key, no tile, and the old world's atlas untouched.
	var e: Dictionary = g.erode_op({"droplets": 3000})
	_step("an erosion runs", bool(e.get("ok", false)), e)
	var k1 := String(g.atlas_world_key())
	_step("it moved the key", k1 != k0, k1)
	_step("no tile of the old land is served to the new", _chunks(g) == 0, _chunks(g))
	g.bake_all(0)
	_step("the new land bakes its own tile", _chunks(g) == 1, _chunks(g))
	var k1b := String(g.atlas_world_key())
	_step("baking did not move the key", k1b == k1, k1b)
	g.undo_last()
	_step("undo gives the old land back: the old key", String(g.atlas_world_key()) == k0, g.atlas_world_key())
	_step("and the old atlas, whole", _chunks(g) == n0, _chunks(g))

	## 5. A locked world keeps its bake and its Un-finalize; nothing it refuses moves the key.
	_step("it finalizes (it has tiles)", g.set_finalized(true))
	_step("a regenerate is refused", not g.regenerate_sized(4242, 800.0, 192, 120))
	_step("an erosion is refused", not bool(g.erode_op({"droplets": 3000}).get("ok", false)))
	_step("the key is the same", String(g.atlas_world_key()) == k0)
	_step("and so are the tiles", _chunks(g) == n0)
	_step("Un-finalize works", g.set_finalized(false) and not g.is_finalized())
	_step("and the tiles are still there", _chunks(g) == n0)

	print("AK1 DONE fails=%d" % _fails)
	quit(1 if _fails > 0 else 0)
