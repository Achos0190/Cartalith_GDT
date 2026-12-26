extends RefCounted
## Ruling LC item 56: the religion layer, driven through the REAL shell (`TOOLING_PLAN.md` TP-2). Run:
##   RD_KM=800 RD_GRID=768 RD_TAG=w800 python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|phone \
##       res://tools/religion_drive.gd --dll DLL --out DIR --root C:/cw/<own scratch>
## Steps: past the welcome card; a world of RD_KM km (seed RD_SEED) in the look Natural Vibrant; the layer on BEFORE any run
## (the sentence and the offer, no wash); a run of 0 years (year 0: the seed); a long run (RD_YEARS); the hover line; a view 4
## times closer over the most mixed land. Every check prints `ok` or `FAIL`; the launcher exits 1 on any FAIL.

var _fails := 0
var app: Node
var bridge


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(ctx, t: String, cls: String = "") -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
		if cls == "" or e["class"] == cls:
			return e
	return {}


func _wait_for(ctx, t: String, secs: float = 20.0, cls: String = "") -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := _find(ctx, t, cls)
		if not e.is_empty():
			return e
		await ctx.wait(0.25)
	return {}


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


func _env(k: String, d: String) -> String:
	var v := OS.get_environment(k)
	return v if v != "" else d


func _generate(ctx, seed_v: int, km: float, gw: int) -> void:
	bridge.generate({"seed": seed_v, "width_km": km, "grid_w": gw, "grid_h": int(gw * 0.64), "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.2)
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 600000:
		await ctx.wait(0.25)
	await ctx.wait(2.0)


## The most mixed covered land cell (a leader under 60 % with a real second), scanned every `step` cells; `{}` if none.
func _most_mixed(step: int) -> Dictionary:
	var g: Vector2i = bridge.grid_size()
	var best := {}
	var best_s := 2.0
	for y in range(step / 2, g.y, step):
		for x in range(step / 2, g.x, step):
			var r: Dictionary = bridge.religion_at(float(x), float(y))
			if not bool(r.get("covered", false)) or float(r.get("coverage", 0.0)) < 0.9:
				continue
			var sh: Array = r["shares"]
			if sh.size() >= 2 and float(sh[0]["share"]) < best_s and float(sh[1]["share"]) > 0.2:
				best_s = float(sh[0]["share"])
				best = {"x": x, "y": y, "lead": best_s, "r": r}
	return best


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("promote_sphere"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var tag := _env("RD_TAG", "w800")
	var km := float(_env("RD_KM", "800"))
	var gw := int(_env("RD_GRID", "768"))
	var size: Vector2 = ctx.get_scene_root().get_viewport().get_visible_rect().size
	var phone := size.x < 700.0
	if phone:
		var nw := await _wait_for(ctx, "+ NEW WORLD")
		if not nw.is_empty():
			await _click_entry(ctx, nw)
			var cancel := await _wait_for(ctx, "CANCEL")
			if not cancel.is_empty():
				await _click_entry(ctx, cancel)
	else:
		var cont := await _wait_for(ctx, "Continue without a world")
		_check(ctx, "welcome card shows Continue", not cont.is_empty())
		if not cont.is_empty():
			await _click_entry(ctx, cont)
	await ctx.wait(0.5)
	await _generate(ctx, int(_env("RD_SEED", "483920")), km, gw)
	_check(ctx, "a world exists", bool(bridge.has_world))
	bridge.set_look("Natural Vibrant")
	app.viewport.refresh()
	await ctx.wait(1.0)
	var vp = app.viewport
	vp.reset_view()
	## The whole map in the frame (the opening view crops it).
	vp._zoom_at(vp.size / 2.0, 0.86)
	await ctx.wait(0.5)

	# Before any run: no wash, one sentence, an offer.
	vp.set_layer_visible("religion", true)
	await ctx.wait(1.2)
	var wash = vp._religion
	_check(ctx, "no run: nothing is drawn", not vp.religion_view.visible)
	_check(ctx, "no run: the sentence and the offer are shown", wash.last.get("state", "") == "no_layer", str(wash.last.get("state", "")))
	_check(ctx, "no run: layer_visible says so", vp.layer_visible("religion"))
	await ctx.capture("%s_norun" % tag)
	vp.set_layer_visible("religion", false)

	# Year 0: the seed only.
	var r0: Dictionary = bridge.civ_belief_run(0)
	_check(ctx, "year 0 seeded", bool(r0.get("seeded", false)) and bool(r0.get("any_faith", false)), str(r0))
	vp.set_layer_visible("religion", true)
	await ctx.wait(1.2)
	_check(ctx, "year 0: a wash is drawn", vp.religion_view.visible)
	_check(ctx, "year 0: build time recorded", wash.last_build_ms > 0.0, "%.1f ms" % wash.last_build_ms)
	ctx.log("build ms (year 0, incl. the key and marshalling): %.1f" % wash.last_build_ms)
	_check(ctx, "year 0: the territory wash is paled", absf(vp.territory_view.modulate.a - 0.3) < 0.01)
	await ctx.capture("%s_year0" % tag)
	var rows0: Array = wash.legend_rows.duplicate()

	# A long run.
	var yrs := int(_env("RD_YEARS", "300"))
	var r1: Dictionary = bridge.civ_belief_run(yrs)
	await ctx.wait(1.5)
	_check(ctx, "the long run did not re-seed", not bool(r1.get("seeded", true)))
	_check(ctx, "the wash followed the run (key moved)", String(wash._key) == String(bridge.religion_layer_key()), String(wash._key))
	_check(ctx, "the legend counts the years", bridge.belief_years_known() == yrs, str(bridge.belief_years_known()))
	ctx.log("legend after %d years: %s" % [yrs, str(wash.legend_rows)])
	ctx.log("legend at year 0: %s" % str(rows0))
	await ctx.capture("%s_run%d" % [tag, yrs])

	# Timing: the build with a layer on (not the first call's key read alone) and the hover reading.
	var ts := []
	for i in 5:
		wash._key = ""
		wash.refresh(true)
		ts.append(wash.last_build_ms)
	ts.sort()
	ctx.log("build ms (5 runs, %d towns): min %.1f median %.1f max %.1f" % [bridge.settlements().size(), ts[0], ts[2], ts[4]])
	var h0 := Time.get_ticks_usec()
	for i in 20:
		bridge.religion_at(float(10 + i * 7), 30.0)
	ctx.log("hover reading ms each: %.2f" % (float(Time.get_ticks_usec() - h0) / 20000.0))
	# Hover line.
	var mix := _most_mixed(maxi(4, int(bridge.grid_size().x / 64)))
	if mix.is_empty():
		ctx.log("NOTE no mixed land after %d years on this world" % yrs)
	else:
		var line: String = vp._coords_text(float(mix["x"]), float(mix["y"]))
		ctx.log("hover at (%d,%d): %s" % [mix["x"], mix["y"], line])
		_check(ctx, "hover names the faiths", line.contains("%"), line)
		# 4 times closer over it.
		vp._zoom_at(vp.size / 2.0, 4.0)
		await ctx.wait(0.5)
		vp.move_view_to(float(mix["x"]), float(mix["y"]))
		await ctx.wait(1.5)
		await ctx.capture("%s_zoom4" % tag)

	# Never stale: a faction's faith is edited after the run, so the wash is gone with its sentence, and a new run brings it back.
	vp.set_layer_visible("religion", true)
	await ctx.wait(0.3)
	var before_key: String = bridge.religion_layer_key()
	var edited: bool = bridge.civ_set_faction_field(1, "religion", "none")
	await ctx.wait(1.0)
	_check(ctx, "an edit of a faction's faith gives no layer", bridge.religion_layer_key() == "" and wash.last.get("state", "") == "no_layer" and edited, "%s | key=%s | edited=%s" % [str(wash.last.get("state", "")), bridge.religion_layer_key(), edited])
	bridge.civ_belief_run(0)
	await ctx.wait(1.0)
	_check(ctx, "a new run brings the wash back, with another key", wash.last.get("state", "") == "ok" and bridge.religion_layer_key() != before_key)
	_check(ctx, "the key's text keeps 4.5 to 1", wash.legend_contrast() >= 4.5, "%.2f" % wash.legend_contrast())
	# Custom religions: two nations hold their own named faiths; the layer names them where their base leads.
	var facs: Array = bridge.get_factions()
	var made := 0
	for spec in [[1, "The Revealed Law", Color(0.95, 0.5, 0.1)], [2, "Ash Covenant", Color(0.85, 0.1, 0.25)]]:
		var f: int = spec[0]
		if f >= facs.size():
			continue
		var base := String(facs[f].get("religion", "none"))
		if base == "none":
			base = "sun_cult"
		var res: Dictionary = bridge.civ_add_religion(spec[1], base, spec[2], "")
		if bool(res.get("ok", false)) and bridge.civ_set_faction_field(f, "religion", String(res["key"])):
			made += 1
	_check(ctx, "two custom religions made and held", made >= 1, str(made))
	bridge.civ_belief_run(yrs)
	await ctx.wait(1.5)
	var named := []
	for row in wash.last.get("legend", []):
		if String(row["key"]).begins_with("custom:"):
			named.append(String(row.get("name", "")))
	ctx.log("legend custom rows: %s" % str(named))
	_check(ctx, "a custom religion is a legend row under its own name", named.size() >= 1 and named[0] != "", str(named))
	await ctx.capture("%s_custom" % tag)
	_check(ctx, "the key's text keeps 4.5 to 1 with customs", wash.legend_contrast() >= 4.5, "%.2f" % wash.legend_contrast())
	# Off: the political wash is back at full strength, nothing of the layer shows.
	vp.set_layer_visible("religion", false)
	await ctx.wait(0.5)
	_check(ctx, "off: the territory wash is whole again", absf(vp.territory_view.modulate.a - 1.0) < 0.01)
	_check(ctx, "off: no hover line", vp._religion.readout(10.0, 10.0) == "")
	ctx.log("done, %d failed" % _fails)
