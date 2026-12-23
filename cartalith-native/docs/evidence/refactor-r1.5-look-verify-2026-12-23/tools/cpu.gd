extends SceneTree
## CPU time (all threads of this process) of a whole-map draw, arms in turn; every draw has a sun of its own. args: arms, repeats, grid
const PY := "import ctypes,ctypes.wintypes as w,sys\nk=ctypes.windll.kernel32\nk.OpenProcess.restype=w.HANDLE\nh=k.OpenProcess(0x1000,False,int(sys.argv[1]))\na=[w.FILETIME() for _ in range(4)]\nk.GetProcessTimes(w.HANDLE(h),*[ctypes.byref(x) for x in a])\nprint(sum((x.dwHighDateTime<<32)+x.dwLowDateTime for x in a[2:])/1e4)"
func cpu() -> float:
	var o := []; OS.execute("python", ["-I", "-c", PY, str(OS.get_process_id())], o); return float(o[0])
func _init() -> void:
	var a := OS.get_cmdline_user_args(); var arms := a[0].split(","); var reps := int(a[1]); var gw := int(a[2])
	for w in [[810621, 800.0], [810621, 40075.0], [24601, 150.0]]:
		var g = ClassDB.instantiate("WorldGen"); var wr: bool = w[1] >= 40075.0; g.set_params({"use_gpu": false, "world": wr}); g.set_quality_tier("Quality"); g.set_look("Natural Vibrant"); g.generate_sized(w[0], w[1], gw, g.reference_grid_height(gw, wr)); g.warm_render_caches()
		var q := 0; var r := {}; var t := {}
		for e in arms: r[e] = []; t[e] = []
		for i in reps + 1:
			for k in arms.size():
				var e: String = arms[(k + i) % arms.size()]; q += 1; var s := {"sun_alt_deg": 45.0 + q * 0.01}
				if e != "-": s["coast_edge"] = float(e)
				g.set_appearance(s); var c0 := cpu(); var t0 := Time.get_ticks_usec(); g.build_color_texture(); var dt := (Time.get_ticks_usec() - t0) / 1000.0; var c1 := cpu()
				if i > 0: r[e].append(c1 - c0); t[e].append(dt)
		for e in arms:
			r[e].sort(); t[e].sort(); print("C|", w[1], "|edge ", e, "|cpu ms min ", r[e][0], " quart ", r[e][r[e].size() / 4], " median ", r[e][r[e].size() / 2], "|wall min ", snappedf(t[e][0], 1), " median ", snappedf(t[e][t[e].size() / 2], 1))
	quit()
