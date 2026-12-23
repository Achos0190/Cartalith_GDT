extends SceneTree

## C-9 verifier, item 4 (2026-12-23): an old project through the app's own routes, with the switch off (no C9_ON in the environment) and on (C9_ON=1; the library
## is built by `wire_c9v_dll.py`, which makes `collapse_below_sea` follow that variable). Headless, scratch APPDATA, writes only into `--out`.
##   mode make   : generates a world with calderas (isl archetype, seed 2417, 800 km, 1024 wide) and saves it as `old.ctl`: the project of an app before the switch
##   mode check  : opens `old.ctl` and the populated fixture (`--fixture`), compares the key, saves and reopens, then regenerates (plan, run, kept, unfitted)
## Prints `C9V|` lines: key before/after, the plan, the answers; the caller compares the two runs.
##   Godot_v4.8-stable_win64_console.exe --headless --path <project copy> --script _c9v_probe.gd -- --mode check --out <dir> --fixture <ctl>

func _arg(a: PackedStringArray, f: String) -> String:
	var i := a.find(f)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else ""

func _save(g: WorldGen, path: String) -> bool:
	var s: Dictionary = g.project_save_with_documents(path, g.project_engine_built_documents())
	return bool(s.get("ok", false))

func _open(path: String) -> WorldGen:
	var g := WorldGen.new()
	var o: Dictionary = g.project_open(path)
	print("C9V|open|", path.get_file(), "|ok ", o.get("ok", false), "|substrate ", o.get("substrate", ""), "|warnings ", str(o.get("warnings", [])).left(160))
	return g

func _regen(g: WorldGen, tag: String) -> void:
	var w := g.get_width()
	var h := g.get_height()
	var plan: Dictionary = g.regenerate_plan(g.get_seed(), g.get_map_width_km(), w, h)
	print("C9V|", tag, "|plan ok ", plan.get("ok"), "|kept ", str(plan.get("kept", [])).left(200), "|lost ", str(plan.get("lost", [])).left(120))
	var ok: bool = g.regenerate_sized(g.get_seed(), g.get_map_width_km(), w, h)
	print("C9V|", tag, "|regenerate ", ok, "|key ", g.atlas_world_key(), "|unfitted ", g.regenerate_unfitted().size(), "|kept after ", g.regenerate_kept().size())

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var out := _arg(a, "--out")
	var mode := _arg(a, "--mode")
	if mode == "make":
		var g := WorldGen.new()
		g.set_params({"world_structure.enabled": true, "world_structure.continentality": 0.05, "world_structure.fragmentation": 0.85, "world_structure.tectonic_energy": 0.25,
			"world_structure.ocean_depth": 0.85, "world_structure.hotspot_density": 1.0, "use_gpu": false})
		var gh: int = g.reference_grid_height(1024, false)
		print("C9V|make|generated ", g.generate_sized(2417, 800.0, 1024, gh), "|key ", g.atlas_world_key())
		print("C9V|make|saved ", _save(g, out.path_join("old.ctl")))
		quit(0)
		return
	for src in [out.path_join("old.ctl"), _arg(a, "--fixture")]:
		var tag: String = src.get_file().get_basename().left(12)
		var g := _open(src)
		var k0 := String(g.atlas_world_key())
		print("C9V|", tag, "|key after open ", k0, "|size ", g.get_width(), "x", g.get_height(), "|seed ", g.get_seed())
		var dst: String = out.path_join(tag + "_resaved.ctl")
		print("C9V|", tag, "|saved ", _save(g, dst))
		var g2 := _open(dst)
		print("C9V|", tag, "|key after save and reopen ", g2.atlas_world_key(), "|same ", String(g2.atlas_world_key()) == k0)
		_regen(g2, tag)
	print("C9V|DONE")
	quit(0)
