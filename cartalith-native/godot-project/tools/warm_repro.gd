extends SceneTree
## 2026-12-12, the 6T's warm step (`docs/evidence/device-6t-2026-12-12/README.md`, defect 1), off-device and headless:
## a generate on the worker's own calls (`generate_sized`, then `warm_render_caches`), each timed, then the markers'
## table's answers digested, so a before and after extension can be compared. Two checks (`ok` / `FAIL`, then `RESULT`):
## the warm-up starts the markers' table as a job and builds none in place, and an exact read joins that job. Against
## an extension from before 2026-12-12 both fail (the warm-up built the table in place): that is the control.
##   godot --headless --path godot-project -s res://tools/warm_repro.gd -- <seed> <width_km> <gw> <gh> <world 0|1>
## Set `CARTALITH_SLOW_TOWN_MS` to name every town over that many ms (`cartalith-gen` lines on stderr).
func _initialize() -> void:
	var a := OS.get_cmdline_user_args()
	var seed_v := int(a[0]) if a.size() > 0 else 483920
	var width := float(a[1]) if a.size() > 1 else 800.0
	var gw := int(a[2]) if a.size() > 2 else 2048
	var gh := int(a[3]) if a.size() > 3 else 1024
	var world := (a[4] == "1") if a.size() > 4 else false
	var wg = ClassDB.instantiate("WorldGen")
	if world:
		wg.set_params({"world": true, "tect.plates": 36})
	wg.set_sea_level(0.5)
	## `<save>` (optional 6th argument): open that save instead of generating when it exists, else generate and
	## save it there, so repeated runs skip the terrain (the warm's table is then timed by the exact read below).
	var save_path := a[5] if a.size() > 5 else ""
	var t0 := Time.get_ticks_msec()
	if save_path != "" and FileAccess.file_exists(save_path):
		print("OPEN ", wg.project_open(save_path).get("ok"))
	else:
		wg.generate_sized(seed_v, width, gw, gh)
		if save_path != "":
			print("SAVE ", wg.project_save(save_path).get("ok"))
	var t1 := Time.get_ticks_msec()
	print("GEN generate_sized ms=", t1 - t0)
	wg.warm_render_caches()
	var t2 := Time.get_ticks_msec()
	print("GEN warm_render_caches ms=", t2 - t1)
	var st: Dictionary = wg.market_points_stats()
	print("STATS after warm ", st)
	## 2026-12-12: the warm-up starts the markers' table as a job and builds nothing in place (`market_job_ensure`).
	_check("the warm-up started the markers' job and built no table in place", int(st["jobs"]) == 1 and int(st["main"]) == 0 and int(st["worker"]) == 0, str(st))
	## The exact read (`settlement_bank_offsets` with markers_async off, as an export asks) joins that job rather than
	## building the table again (`market_job_join`).
	var tj := Time.get_ticks_msec()
	var offsets: PackedVector2Array = wg.settlement_bank_offsets(1.0, 0.0)
	st = wg.market_points_stats()
	print("MAIN exact offsets ms=", Time.get_ticks_msec() - tj, " STATS ", st)
	_check("the exact read joined the job (one table, built off this thread)", int(st["jobs"]) == 1 and int(st["main"]) == 0 and int(st["worker"]) == 1, str(st))
	## The labels' exact read (`settlement_points` through the label pass is not a #[func]; `get_roads` finishes every
	## road at the exact table, and `urban_layout_boxes` lays out every drawn town).
	var tb := Time.get_ticks_msec()
	var roads: Array = wg.get_roads()
	print("MAIN get_roads ms=", Time.get_ticks_msec() - tb)
	tb = Time.get_ticks_msec()
	var boxes: Dictionary = wg.urban_layout_boxes()
	print("MAIN urban_layout_boxes ms=", Time.get_ticks_msec() - tb, " boxes=", boxes.size())
	print("DIGEST roads ", str(roads).md5_text(), " boxes ", str(boxes).md5_text(), " offsets ", str(offsets).md5_text())
	print("RESULT ", "PASS" if _fails == 0 else "FAIL (%d)" % _fails)
	quit()

var _fails := 0

func _check(what: String, cond: bool, detail: String) -> void:
	if not cond:
		_fails += 1
	print("%s  %s  -- %s" % ["ok  " if cond else "FAIL", what, detail])
