extends SceneTree
## Off-device reproduction of the 004 "hangs in generation around stage 10" and "loading saves hangs" reports
## (2026-11-30): the generation worker's own steps (`generate_sized`, `warm_render_caches`), the main thread's first reads
## after it (`urban_layout_boxes`, `get_settlements`, `build_color_texture`, `get_roads_live`) and, with a save path, the
## open path (`project_save`, a second `WorldGen`'s `project_open`, `get_roads_live`, `market_table_ready`, the markers'
## job), each timed, on a whole-planet world at the owner's parameters (40 075 km, 36 plates, no villages, GPU on).
##
## Run headless against a build of the extension (the release `cartalith_godot.dll` copied to `target/debug/`), with a
## scratch APPDATA and config:
##   godot --headless --path godot-project -s res://tools/hang_repro.gd -- <seed> <grid_w> <gpu 0|1> [<save path>]
## `CARTALITH_SLOW_TOWN_MS=1000` names every town whose context takes a second or more (`cartalith-gen` lines on stderr);
## the worker's own steps and a watchdog line every 5 s come from `gen_watch.rs`. A measurement: it asserts nothing.
## Seed 123 is the slow-town case (town 26 took 28 to 40 s before the river band's window was clipped).
func _initialize() -> void:
	var a := OS.get_cmdline_user_args()
	var seed_v := int(a[0]) if a.size() > 0 else 810621
	var gw := int(a[1]) if a.size() > 1 else 2048
	var gpu := (a[2] == "1") if a.size() > 2 else true
	var save_path := a[3] if a.size() > 3 else ""
	var gh := gw / 2
	var wg = ClassDB.instantiate("WorldGen")
	var r: Dictionary = wg.set_params({"world": true, "tect.plates": 36, "use_gpu": gpu, "civ.villages": false})
	print("set_params -> ", r)
	wg.set_villages_enabled(false)
	wg.set_sea_level(0.5)
	var t0 := Time.get_ticks_msec()
	wg.generate_sized(seed_v, 40075.0, gw, gh)
	var t1 := Time.get_ticks_msec()
	print("GEN generate_sized ms=", t1 - t0)
	wg.warm_render_caches()
	var t2 := Time.get_ticks_msec()
	print("GEN warm_render_caches ms=", t2 - t1)
	var tb := Time.get_ticks_msec()
	var boxes: Dictionary = wg.urban_layout_boxes()
	print("MAIN urban_layout_boxes ms=", Time.get_ticks_msec() - tb, " boxes=", boxes.size())
	tb = Time.get_ticks_msec()
	var sts: Array = wg.get_settlements()
	print("MAIN get_settlements ms=", Time.get_ticks_msec() - tb, " n=", sts.size())
	tb = Time.get_ticks_msec()
	var tex = wg.build_color_texture()
	print("MAIN build_color_texture ms=", Time.get_ticks_msec() - tb, " tex=", tex != null)
	var roads: Array = wg.get_roads_live()
	var t3 := Time.get_ticks_msec()
	var pend := 0
	for w in roads:
		if (w as Dictionary).has("pending"):
			pend += 1
	print("OPEN get_roads_live ms=", t3 - t2, " roads=", roads.size(), " pending=", pend)
	var ready: bool = wg.market_table_ready()
	var t4 := Time.get_ticks_msec()
	print("OPEN market_table_ready=", ready, " ms=", t4 - t3)
	var polls := 0
	while wg.market_points_poll() == 0 and polls < 100000:
		OS.delay_msec(20)
		polls += 1
	print("OPEN market job landed polls=", polls, " ms=", Time.get_ticks_msec() - t4)
	if save_path != "":
		var tS := Time.get_ticks_msec()
		var sr: Dictionary = wg.project_save(save_path)
		print("SAVE ", sr.get("ok"), " bytes=", sr.get("bytes"), " ms=", Time.get_ticks_msec() - tS)
		var w2 = ClassDB.instantiate("WorldGen")
		w2.set_params({"use_gpu": gpu})
		var tO := Time.get_ticks_msec()
		var orr: Dictionary = w2.project_open(save_path)
		var tO2 := Time.get_ticks_msec()
		print("OPEN project_open ok=", orr.get("ok"), " ms=", tO2 - tO, " warnings=", orr.get("warnings"))
		var rr: Array = w2.get_roads_live()
		var tO3 := Time.get_ticks_msec()
		print("OPEN get_roads_live ms=", tO3 - tO2, " roads=", rr.size())
		print("OPEN market_table_ready=", w2.market_table_ready(), " ms=", Time.get_ticks_msec() - tO3)
		var pl := 0
		while w2.market_points_poll() == 0 and pl < 100000:
			OS.delay_msec(20)
			pl += 1
		print("OPEN job landed polls=", pl, " total ms=", Time.get_ticks_msec() - tO)
		print("OPEN market_table_ready after=", w2.market_table_ready())
	quit(0)
