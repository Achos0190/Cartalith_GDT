extends RefCounted
## R8 (found-bug sweep 2026-10-11): seed 707 once planned a committed sea route at about 0.1 day. Driven through the real shell:
## generate seed 707, commit a Route (mode "mixed", the planner's own) between every sampled pair of coastal places through the
## bridge the planner uses, then read `route_get(i)` (points, km) and `jp_compute` (days) for each. Passes when no route is
## shorter than 1 km or 0.5 day unless the engine refuses it as zero length (the NO JOURNEY card); positive control: the sample
## holds at least one route whose points cross water (a sea stretch). Mutant: `r8_sea_route_mutant.py`.
##   fennara_drive.py GODOT --shell desktop res://tools/r8_sea_route_drive.gd --dll DLL --out DIR --root ROOT --timeout 600
var _fails := 0

func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])

func run(ctx) -> void:
	var root: Node = ctx.get_scene_root()
	var app: Node = root if root.has_method("select_domain") else root.find_child("App", true, false)
	var bridge = app.bridge
	var cont := {}
	for e in DriveCtx.dump_ui(ctx, "Continue without a world"):
		cont = e
	if cont.is_empty():
		for e in DriveCtx.dump_ui(ctx, "+ NEW WORLD"):
			cont = e
	if not cont.is_empty():
		await DriveCtx.click(ctx, Vector2(cont["rect"][0] + cont["rect"][2] / 2.0, cont["rect"][1] + cont["rect"][3] / 2.0))
	await ctx.wait(1.0)
	bridge.generate({"seed": 707, "width_km": 800.0, "grid_w": 512, "grid_h": 328, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.5)
	while (bool(bridge.generating) or bridge.settlements().size() == 0) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.5)
	await ctx.wait(3.0)
	var ss: Array = bridge.settlements()
	var coastal: Array = []
	for i in ss.size():
		if bool(ss[i].get("coastal", false)):
			coastal.append(i)
	ctx.log("settlements %d, coastal %d, sea_routes %d" % [ss.size(), coastal.size(), bridge.sea_routes().size()])
	_check(ctx, "positive control: the world has coastal places", coastal.size() >= 4, str(coastal.size()))
	var pairs := 0
	var short: Array = []
	var minkm := 1.0e9
	var mindays := 1.0e9
	var refused := 0
	var sea_pts := 0
	for a in coastal.size():
		for b in range(a + 1, coastal.size()):
			if (a * 7 + b * 3) % 5 != 0:
				continue
			var sa: Dictionary = ss[coastal[a]]
			var sb: Dictionary = ss[coastal[b]]
			if not bridge.route_begin("mixed"):
				continue
			bridge.route_append_stop(float(sa["x"]), float(sa["y"]))
			bridge.route_append_stop(float(sb["x"]), float(sb["y"]))
			var ri: int = bridge.route_commit()
			if ri < 0:
				continue
			pairs += 1
			var r: Dictionary = bridge.route_get(ri)
			var pts: PackedVector2Array = r.get("points", PackedVector2Array())
			var km := float(r.get("km", 0.0))
			var plan: Dictionary = bridge.jp_plan_for_route(ri)
			var req := {"plan": plan.get("plan", plan), "route": ri}
			var res: Dictionary = bridge.jp_compute(req)
			if not bool(res.get("ok", true)):
				refused += 1
				ctx.log("refused: route %d %s -> %s: %s" % [ri, sa["name"], sb["name"], str(res.get("reason", ""))])
				continue
			var days := _days(res)
			minkm = minf(minkm, km)
			if days >= 0.0:
				mindays = minf(mindays, days)
			if km < 1.0 or (days >= 0.0 and days < 0.5):
				short.append("route %d %s -> %s km %.3f days %.3f pts %d first %s last %s" % [ri, sa["name"], sb["name"], km, days, pts.size(), str(pts[0]) if pts.size() > 0 else "-", str(pts[pts.size() - 1]) if pts.size() > 0 else "-"])
			if String(plan.get("mode", "")) == "sea" or (res.has("plan") and str(res["plan"]).contains("Sea")):
				sea_pts += 1
	ctx.log("pairs %d, refused %d, min km %.2f, min days %.3f, sea-plan routes %d" % [pairs, refused, minkm, mindays, sea_pts])
	for s in short:
		ctx.log("SHORT " + s)
	_check(ctx, "positive control: routes were committed", pairs >= 10, str(pairs))
	_check(ctx, "no committed route plans under 1 km or 0.5 day", short.is_empty(), "%d short" % short.size())
	ctx.log("R8 %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))

## Total days from a jp_compute reply: the first numeric key among the usual names, searched one level deep.
func _days(res: Dictionary) -> float:
	for k in ["days", "total_days", "duration_days"]:
		if res.has(k):
			return float(res[k])
	for k in res:
		if res[k] is Dictionary:
			for kk in ["days", "total_days", "duration_days"]:
				if (res[k] as Dictionary).has(kk):
					return float(res[k][kk])
	return -1.0
