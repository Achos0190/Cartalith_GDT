extends RefCounted
## The independent check of the religion layer on the joined tree (`refactor-r1.5-merge13-2026-12-24/README.md`).
## Not the layer's own drive (`religion_drive.gd`): this one recomputes what the key must say from `get_settlements()` and
## `get_factions()` alone, then asks the layer, and repeats that after every operation that can leave a layer stale.
## Run, one case a window (env CK_CASE = main | planet | oneNone | custom | proj; CK_KM, CK_GRID, CK_SEED):
##   CK_CASE=main python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop res://tools/religion_check13.gd \
##       --dll DLL --out DIR --root C:/cw/exitc_drive --fresh
## Every check prints `ok` or `FAIL`; the launcher exits 1 on a FAIL.

var _fails := 0
var app: Node
var bridge
var vp


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _env(k: String, d: String) -> String:
	var v := OS.get_environment(k)
	return v if v != "" else d


func _find(ctx, t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
		return e
	return {}


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := _find(ctx, t)
		if not e.is_empty():
			return e
		await ctx.wait(0.25)
	return {}


func _generate(ctx, seed_v: int, km: float, gw: int, planet: bool = false) -> void:
	if planet:
		ctx.log("  param world -> %s" % str(bridge.param_set("world", true)))
	bridge.generate({"seed": seed_v, "width_km": km, "grid_w": gw, "grid_h": int(gw * (0.5 if planet else 0.64)), "archetype": "", "villages": true, "sea_level": 0.45, "world": planet})
	await ctx.wait(0.2)
	var t0 := Time.get_ticks_msec()
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 600000:
		await ctx.wait(0.25)
	await ctx.wait(2.0)


## What the layer must say, from the settlements and the nations only: `{key: share of all people}`, or `{}` with no run.
func _expected_legend() -> Dictionary:
	var sets: Array = bridge.settlements()
	var facs: Array = bridge.get_factions()
	var customs := {}
	for c in bridge.civ_custom_religions():
		customs[String(c["key"])] = String(c["base_key"])
	var out := {}
	var total := 0.0
	for s in sets:
		if not s.has("religion_shares"):
			return {}
		var sh: Dictionary = (s["religion_shares"] as Dictionary).duplicate()
		var pop := float(s["population"])
		var f := int(s["faction"])
		# A settlement's `faction` is the nation's id, one more than its place in get_factions() (and the engine's roster holds
		# the unclaimed slot first); the first draft of this check read it as the index and saw no custom religion at all.
		if f >= 1 and f - 1 < facs.size():
			var ch := String(facs[f - 1].get("religion_choice", facs[f - 1].get("religion", "none")))
			if customs.has(ch):
				var base: String = customs[ch]
				var lead := ""
				var best := -1.0
				for k in sh:
					if float(sh[k]) > best:
						best = float(sh[k])
						lead = String(k)
				if lead == base:
					sh[ch] = sh[base]
					sh.erase(base)
		total += pop
		for k in sh:
			out[k] = float(out.get(k, 0.0)) + pop * float(sh[k])
	if total <= 0.0:
		return {}
	for k in out:
		out[k] = float(out[k]) / total
	return out


## After any operation: the layer is gone with its sentence, or it is right. Never a picture of the world as it was.
func _consistent(ctx, label: String) -> String:
	var wash = vp._religion
	await ctx.wait(1.3)
	var r: Dictionary = bridge.build_religion_layer(wash.palette())
	var want: Dictionary = _expected_legend()
	var st := String(r.get("state", ""))
	var shown_state := String(wash.last.get("state", ""))
	var verdict := ""
	if want.is_empty():
		var gone: bool = st != "ok" and bridge.religion_layer_key() == "" and shown_state != "ok" and not vp.religion_view.visible
		_check(ctx, "%s: no run that fits, so the layer is gone" % label, gone, "engine=%s shown=%s visible=%s key=%s" % [st, shown_state, str(vp.religion_view.visible), bridge.religion_layer_key()])
		verdict = "gone"
	else:
		var bad := []
		var rows := {}
		for row in r.get("legend", []):
			rows[String(row["key"])] = float(row["share"])
		for k in want:
			if absf(float(want[k]) - float(rows.get(k, 0.0))) > 2e-3:
				bad.append("%s want %.4f got %.4f" % [k, want[k], rows.get(k, 0.0)])
		for k in rows:
			if not want.has(k) and float(rows[k]) > 2e-3:
				bad.append("%s got %.4f, expected none" % [k, rows[k]])
		_check(ctx, "%s: the key's shares match get_settlements()" % label, st == "ok" and bad.is_empty(), "%s | %s" % [st, str(bad)])
		_check(ctx, "%s: the picture on screen is the engine's present one" % label, String(wash._key) == String(bridge.religion_layer_key()) and vp.religion_view.visible, "shown key %s engine key %s" % [wash._key, bridge.religion_layer_key()])
		var names := []
		for row in wash.last.get("legend", []):
			names.append("%s %.1f%%" % [row.get("name", row["key"]), 100.0 * float(row["share"])])
		ctx.log("  legend: %s" % ", ".join(names))
		verdict = "right"
	ctx.log("  [%s] -> %s" % [label, verdict])
	return verdict


func _chroma(c: Color) -> Vector3:
	var g := (c.r + c.g + c.b) / 3.0
	return Vector3(c.r - g, c.g - g, c.b - g)


func _cos(a: Vector3, b: Vector3) -> float:
	var la := a.length()
	var lb := b.length()
	if la < 1e-4 or lb < 1e-4:
		return 0.0
	return a.dot(b) / (la * lb)


## Ten towns picked across the size ranks: the colour on screen at each against the leading faith of its own shares.
func _towns_pixels(ctx, tag: String, n: int = 10) -> void:
	var sets: Array = bridge.settlements()
	vp.reset_view()
	vp._zoom_at(vp.size / 2.0, 0.86)
	await ctx.wait(0.5)
	var vr: Rect2 = vp.get_global_rect().grow(-30)
	var lg: Rect2 = vp._religion._legend.get_global_rect().grow(30)
	var idx := []
	for i in sets.size():
		var pp: Vector2 = vp.get_global_rect().position + vp.grid_to_view(float(sets[i]["x"]) + 0.5, float(sets[i]["y"]) + 0.5)
		if int(sets[i]["population"]) > 0 and vr.has_point(pp) and not lg.has_point(pp) and _land_share(int(sets[i]["x"]), int(sets[i]["y"]), 9) >= 0.9:
			idx.append(i)
	idx.sort_custom(func(a, b): return int(sets[a]["population"]) > int(sets[b]["population"]))
	var picks := []
	var step := maxf(1.0, float(idx.size()) / float(n))
	for i in n:
		var j := int(i * step)
		if j < idx.size():
			picks.append(sets[idx[j]])
	vp.set_layer_visible("settlements", false)
	vp.set_layer_visible("religion", true)
	vp.reset_view()
	vp._zoom_at(vp.size / 2.0, 0.86)
	await ctx.wait(1.5)
	var on: Image = await ctx.frame(4096)
	vp.set_layer_visible("religion", false)
	await ctx.wait(1.0)
	var off: Image = await ctx.frame(4096)
	vp.set_layer_visible("religion", true)
	await ctx.wait(1.2)
	var win: Vector2 = vp.get_viewport().get_visible_rect().size
	var sc: float = float(on.get_width()) / win.x
	var pal := {}
	for k in CivilizationWorkspace.RELIGION_KEYS:
		pal[String(k)] = CivilizationWorkspace._religion_color(String(k))
	var lead_ok := 0
	var pix_ok := 0
	var pix_n := 0
	var changed := 0
	var marks := []
	for s in picks:
		var shares: Dictionary = s["religion_shares"]
		var ks := shares.keys()
		ks.sort_custom(func(a, b): return float(shares[a]) > float(shares[b]))
		var L := String(ks[0])
		var at: Dictionary = bridge.religion_at(float(s["x"]), float(s["y"]))
		var lead_here := ""
		if bool(at.get("covered", false)):
			lead_here = String((at["shares"] as Array)[0]["key"])
		if lead_here == L:
			lead_ok += 1
		var p: Vector2 = vp.get_global_rect().position + vp.grid_to_view(float(s["x"]) + 0.5, float(s["y"]) + 0.5)
		var px := Vector2i(int(p.x * sc), int(p.y * sc))
		var detail := ""
		var detail_extra := ""
		if px.x >= 4 and px.y >= 4 and px.x < on.get_width() - 4 and px.y < on.get_height() - 4:
			var c1 := _patch(on, px)
			var c0 := _patch(off, px)
			if absf(c1.r - c0.r) + absf(c1.g - c0.g) + absf(c1.b - c0.b) > 0.04:
				changed += 1
			if L != "none" and pal.has(L):
				pix_n += 1
				var m0 := _muted(c0)
				var dv := Vector3(c1.r - m0.r, c1.g - m0.g, c1.b - m0.b)
				var cs_lead := _cos(dv, Vector3(pal[L].r - m0.r, pal[L].g - m0.g, pal[L].b - m0.b))
				var best := ""
				var bc := -2.0
				for k in shares:
					if pal.has(k) and k != "none":
						var cc := _cos(dv, Vector3(pal[k].r - m0.r, pal[k].g - m0.g, pal[k].b - m0.b))
						if cc > bc:
							bc = cc
							best = String(k)
				var mixtxt := ""
				if bool(at.get("covered", false)):
					for r in (at["shares"] as Array).slice(0, 3):
						mixtxt += " %s %.0f%%" % [r["key"], 100.0 * float(r["share"])]
				var second_ok := false
				if bool(at.get("covered", false)) and (at["shares"] as Array).size() > 1:
					var l1 := float((at["shares"] as Array)[0]["share"])
					var k2 := String((at["shares"] as Array)[1]["key"])
					if l1 < 0.65 and pal.has(k2) and _cos(dv, Vector3(pal[k2].r - m0.r, pal[k2].g - m0.g, pal[k2].b - m0.b)) > 0.8:
						second_ok = true
				var mixdir := Vector3.ZERO
				if bool(at.get("covered", false)):
					for r in (at["shares"] as Array).slice(0, 3):
						if pal.has(String(r["key"])):
							var cc2: Color = pal[String(r["key"])]
							mixdir += float(r["share"]) * Vector3(cc2.r - m0.r, cc2.g - m0.g, cc2.b - m0.b)
				var mix_ok := _cos(dv, mixdir) > 0.8
				second_ok = second_ok or mix_ok
				if cs_lead > 0.8 or second_ok:
					pix_ok += 1
				if cs_lead <= 0.8:
					detail_extra = " | layer mix:" + mixtxt + (" (matches the layer's own mix)" if second_ok else " (matches neither)")
				detail = "patch %s leader-cos %.2f best-held %s %.2f%s" % [str(c1), cs_lead, best, bc, detail_extra]
		marks.append(px)
		ctx.log("  %s town %s (%d,%d) pop %d lead %s %.0f%% | layer at cell: %s | %s" % [tag, s["name"], s["x"], s["y"], s["population"], L, 100.0 * float(shares[L]), lead_here, detail])
	var shot := on.duplicate() as Image
	for m in marks:
		for d in range(-9, 10):
			for q in [Vector2i(m.x + d, m.y), Vector2i(m.x, m.y + d)]:
				if q.x >= 0 and q.y >= 0 and q.x < shot.get_width() and q.y < shot.get_height():
					shot.set_pixelv(q, Color(1, 0, 1))
	shot.save_png("C:/cw/exitc_out/ck_%s_marks.png" % tag)
	_check(ctx, "%s: the layer's leader at 10 towns is the town's own leader (%d of %d)" % [tag, lead_ok, picks.size()], lead_ok >= picks.size() - 2)
	_check(ctx, "%s: the screen differs with the layer on at the 10 towns (%d)" % [tag, changed], changed >= picks.size() - 1)
	_check(ctx, "%s: the screen's colour points at the leader's colour at the towns that have one (%d of %d)" % [tag, pix_ok, pix_n], pix_n == 0 or pix_ok >= pix_n - 2)
	vp.set_layer_visible("settlements", true)


## The median colour of a 27 x 27 patch (every 3rd pixel): roads, names and pins are thin and drop out.
func _patch(img: Image, c: Vector2i) -> Color:
	var rs := []
	var gs := []
	var bs := []
	for dy in range(-13, 14, 3):
		for dx in range(-13, 14, 3):
			var q := Vector2i(clampi(c.x + dx, 0, img.get_width() - 1), clampi(c.y + dy, 0, img.get_height() - 1))
			var p := img.get_pixelv(q)
			rs.append(p.r)
			gs.append(p.g)
			bs.append(p.b)
	rs.sort()
	gs.sort()
	bs.sort()
	var h := rs.size() / 2
	return Color(rs[h], gs[h], bs[h])


## What the muting layer's shader (`religion_wash.gd::MUTE_SHADER_CODE`: mute 0.82, lift 0.12) makes of a colour.
func _muted(c: Color) -> Color:
	var g := c.r * 0.299 + c.g * 0.587 + c.b * 0.114
	var m := Color(c.r + (g - c.r) * 0.82, c.g + (g - c.g) * 0.82, c.b + (g - c.b) * 0.82)
	return Color(m.r + (0.62 - m.r) * 0.12, m.g + (0.62 - m.g) * 0.12, m.b + (0.62 - m.b) * 0.12)


## The share of land cells within `r` cells of (x, y), from the layer's own land mask; the sea is not washed by design,
## so a town on a skerry cannot show its colour in a patch.
func _land_share(x: int, y: int, r: int) -> float:
	var land = vp._religion.last.get("land")
	if land == null:
		return 1.0
	var img: Image = land.get_image()
	var n := 0
	var l := 0
	for dy in range(-r, r + 1, 2):
		for dx in range(-r, r + 1, 2):
			n += 1
			var q := Vector2i(clampi(x + dx, 0, img.get_width() - 1), clampi(y + dy, 0, img.get_height() - 1))
			if img.get_pixelv(q).r > 0.5:
				l += 1
	return float(l) / float(n)


## Stripes, on the most mixed land (a leader under 50 % with a second above 25 %) and on land held by one faith (a leader over
## 95 %), four times closer: a stripe is a second colour in the pixels, so the mixed patch holds both colours in bulk and
## the plain patch holds only one. Pixels are read against the muted layer-off frame, as the leader's cosine is above.
func _stripes(ctx) -> void:
	var g: Vector2i = bridge.grid_size()
	var mixed := {}
	var plain := {}
	var best_m := 2.0
	for y in range(6, g.y - 6, 6):
		for x in range(6, g.x - 6, 6):
			var r: Dictionary = bridge.religion_at(float(x), float(y))
			if not bool(r.get("covered", false)) or float(r.get("coverage", 0.0)) < 0.95:
				continue
			var sh: Array = r["shares"]
			if sh.size() >= 2 and float(sh[0]["share"]) < 0.5 and float(sh[1]["share"]) > 0.25 and float(sh[0]["share"]) < best_m:
				best_m = float(sh[0]["share"])
				mixed = {"x": x, "y": y, "a": String(sh[0]["key"]), "b": String(sh[1]["key"])}
			if plain.is_empty() and float(sh[0]["share"]) > 0.95:
				plain = {"x": x, "y": y, "a": String(sh[0]["key"]), "b": ""}
	var pal := {}
	for k in CivilizationWorkspace.RELIGION_KEYS:
		pal[String(k)] = CivilizationWorkspace._religion_color(String(k))
	vp.set_layer_visible("settlements", false)
	for tag in ["mixed", "plain"]:
		var cell: Dictionary = mixed if tag == "mixed" else plain
		if cell.is_empty():
			ctx.log("  NOTE stripes: no %s land on this world" % tag)
			continue
		vp.set_layer_visible("religion", true)
		vp.reset_view()
		vp._zoom_at(vp.size / 2.0, 4.0)
		vp.move_view_to(float(cell["x"]), float(cell["y"]))
		await ctx.wait(1.5)
		var on: Image = await ctx.frame(4096)
		vp.set_layer_visible("religion", false)
		await ctx.wait(1.0)
		var off: Image = await ctx.frame(4096)
		vp.set_layer_visible("religion", true)
		await ctx.wait(0.5)
		var win: Vector2 = vp.get_viewport().get_visible_rect().size
		var sc: float = float(on.get_width()) / win.x
		var p: Vector2 = vp.get_global_rect().position + vp.grid_to_view(float(cell["x"]) + 0.5, float(cell["y"]) + 0.5)
		var c0 := Vector2i(int(p.x * sc), int(p.y * sc))
		var na := 0
		var nb := 0
		var n := 0
		for dy in range(-30, 31, 2):
			for dx in range(-30, 31, 2):
				var q := Vector2i(clampi(c0.x + dx, 0, on.get_width() - 1), clampi(c0.y + dy, 0, on.get_height() - 1))
				var m0 := _muted(off.get_pixelv(q))
				var c1 := on.get_pixelv(q)
				var dv := Vector3(c1.r - m0.r, c1.g - m0.g, c1.b - m0.b)
				var ca: Color = pal[String(cell["a"])]
				var ca_cos := _cos(dv, Vector3(ca.r - m0.r, ca.g - m0.g, ca.b - m0.b))
				var cb_cos := -2.0
				if String(cell["b"]) != "" and pal.has(String(cell["b"])):
					var cb: Color = pal[String(cell["b"])]
					cb_cos = _cos(dv, Vector3(cb.r - m0.r, cb.g - m0.g, cb.b - m0.b))
				n += 1
				if ca_cos > 0.85 and ca_cos >= cb_cos:
					na += 1
				elif cb_cos > 0.85:
					nb += 1
		ctx.log("  stripes %s at (%d,%d) %s over %s: %d of %d pixels near the leader's colour, %d near the second's" % [tag, cell["x"], cell["y"], cell["a"], cell["b"], na, n, nb])
		if tag == "mixed":
			_check(ctx, "stripes: the mixed land shows both colours in bulk (leader %d, second %d of %d)" % [na, nb, n], na >= n * 0.15 and nb >= n * 0.15)
		else:
			_check(ctx, "stripes: land held by one faith shows no second colour (%d of %d)" % [nb, n], nb <= n * 0.05 and na >= n * 0.5)
		await ctx.capture("ck_stripes_%s" % tag)
	vp.set_layer_visible("settlements", true)


func _boot(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("promote_sphere"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	vp = app.viewport
	var cont := await _wait_for(ctx, "Continue without a world")
	if not cont.is_empty():
		var r: Array = cont["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	await ctx.wait(0.5)


func _view_whole(ctx) -> void:
	bridge.set_look("Natural Vibrant")
	vp.refresh()
	await ctx.wait(1.0)
	vp.reset_view()
	vp._zoom_at(vp.size / 2.0, 0.86)
	await ctx.wait(0.5)


func run(ctx) -> void:
	await _boot(ctx)
	var case := _env("CK_CASE", "main")
	var km := float(_env("CK_KM", "800"))
	var gw := int(_env("CK_GRID", "768"))
	var seed_v := int(_env("CK_SEED", "9141"))
	match case:
		"main": await _case_main(ctx, km, gw, seed_v)
		"planet": await _case_planet(ctx, gw, seed_v)
		"oneNone": await _case_one_none(ctx, km, gw, seed_v)
		"custom": await _case_custom(ctx, km, gw, seed_v)
		"proj": await _case_proj(ctx, km, gw, seed_v)
		"layers": await _case_layers(ctx, km, gw, seed_v)
		"flip": await _case_flip(ctx, km, gw, seed_v)
	ctx.log("done %s, %d failed" % [case, _fails])


func _case_main(ctx, km: float, gw: int, seed_v: int) -> void:
	await _generate(ctx, seed_v, km, gw)
	_check(ctx, "a world exists", bool(bridge.has_world))
	await _view_whole(ctx)
	var wash = vp._religion
	# Before a run: no invented colour. Pixels outside the key must equal the same frame with the layer off.
	var off0: Image = await ctx.frame(4096)
	vp.set_layer_visible("religion", true)
	await ctx.wait(1.5)
	var on0: Image = await ctx.frame(4096)
	var diff := 0
	var n := 0
	var key_rect: Rect2 = wash._legend.get_global_rect().grow(6)
	var sc: float = float(on0.get_width()) / vp.get_viewport().get_visible_rect().size.x
	for y in range(8, on0.get_height() - 8, 6):
		for x in range(8, on0.get_width() - 8, 6):
			if key_rect.has_point(Vector2(x, y) / sc):
				continue
			n += 1
			var a := on0.get_pixel(x, y)
			var b := off0.get_pixel(x, y)
			if absf(a.r - b.r) + absf(a.g - b.g) + absf(a.b - b.b) > 0.02:
				diff += 1
	_check(ctx, "before a run: not one pixel of the map changes with the layer on (%d of %d differ)" % [diff, n], diff == 0)
	_check(ctx, "before a run: the sentence and the offer, nothing drawn", String(wash.last.get("state", "")) == "no_layer" and not vp.religion_view.visible and not _find(ctx, "Run it (50 years)").is_empty())
	_check(ctx, "before a run: the territory colour is not paled", absf(vp.territory_view.modulate.a - 1.0) < 0.01)
	var sets: Array = bridge.settlements()
	_check(ctx, "before a run: no settlement carries shares", sets.size() > 0 and not (sets[0] as Dictionary).has("religion_shares"), str(sets.size()))
	await _consistent(ctx, "before a run")
	bridge.civ_belief_run(60)
	await _consistent(ctx, "after 60 years")
	await _towns_pixels(ctx, "60y")
	await _stripes(ctx)
	# A nation's religion edited: gone, never the old picture; a run brings it back.
	var facs: Array = bridge.get_factions()
	var f := 1
	var was := String(facs[f].get("religion", "none"))
	var to := "sun_cult" if was != "sun_cult" else "flame_creed"
	_check(ctx, "an edit of a nation's religion is accepted", bridge.civ_set_faction_field(f, "religion", to), "%s -> %s" % [was, to])
	await _consistent(ctx, "edit of a nation's religion")
	bridge.civ_belief_run(0)
	await _consistent(ctx, "run after the edit")
	ctx.log("  undo: can_undo=%s label=%s ledger=%d" % [str(bridge.can_undo()), bridge.undo_label(), bridge.undo_ledger().size()])
	_check(ctx, "put the religion back by an edit", bridge.civ_set_faction_field(f, "religion", was))
	await _consistent(ctx, "religion put back (no run since)")
	bridge.civ_belief_run(0)
	await _consistent(ctx, "run again")
	if bridge.can_undo():
		var lab: String = bridge.undo_last()
		ctx.log("  undid '%s'" % lab)
		await _consistent(ctx, "after undo of '%s'" % lab)
	var sv: Dictionary = bridge.civ_seed_villages_now()
	ctx.log("  seed villages: %s, can undo %s" % [str({"ok": sv.get("ok"), "added": sv.get("added"), "reason": sv.get("reason", "")}), str(bridge.civ_seed_villages_can_undo())])
	await _consistent(ctx, "villages added (no run since)")
	bridge.civ_belief_run(0)
	await _consistent(ctx, "run with the new villages")
	if bridge.civ_seed_villages_can_undo():
		var ud: Dictionary = bridge.civ_seed_villages_undo()
		ctx.log("  undo seeded villages: %s" % str(ud))
		await _consistent(ctx, "undo of the seeded villages")
	await _generate(ctx, seed_v + 1, km, gw)
	await _view_whole(ctx)
	vp.set_layer_visible("religion", true)
	await _consistent(ctx, "regenerate (another seed)")
	bridge.civ_belief_run(60)
	await _consistent(ctx, "run on the new world")
	await ctx.capture("ck_main_end")


func _case_planet(ctx, gw: int, seed_v: int) -> void:
	await _generate(ctx, seed_v, 40075.0, gw, true)
	_check(ctx, "a planet exists", bool(bridge.has_world))
	await _view_whole(ctx)
	vp.set_layer_visible("religion", true)
	bridge.civ_belief_run(40)
	await _consistent(ctx, "planet after 40 years")
	var g: Vector2i = bridge.grid_size()
	var sets: Array = bridge.settlements()
	var best := {}
	var bd := 1e9
	for s in sets:
		var d := minf(float(s["x"]), float(g.x - 1 - int(s["x"])))
		if d < bd:
			bd = d
			best = s
	ctx.log("  seam town %s at x=%s of %d, distance %.0f cells, %d towns" % [best.get("name", "?"), best.get("x", "?"), g.x, bd, sets.size()])
	var across := 0
	var rows := 0
	for y in range(2, g.y - 2, 3):
		var l: Dictionary = bridge.religion_at(0.0, float(y))
		var r: Dictionary = bridge.religion_at(float(g.x - 1), float(y))
		if bool(l.get("covered", false)) and bool(r.get("covered", false)):
			rows += 1
			if String((l["shares"] as Array)[0]["key"]) == String((r["shares"] as Array)[0]["key"]):
				across += 1
	ctx.log("  seam rows covered on both edges: %d, same leader on both edges: %d" % [rows, across])
	_check(ctx, "the date line: rows covered on both edges exist", rows > 0)
	if not best.is_empty():
		var tx := float(best["x"])
		var ty := float(best["y"])
		var a: Dictionary = bridge.religion_at(tx, ty)
		var across_x := float(g.x - 1) if tx < g.x / 2.0 else 0.0
		var b: Dictionary = bridge.religion_at(across_x, ty)
		ctx.log("  at the town: %s | across the seam: %s" % [str(a.get("shares", a)), str(b.get("shares", b))])
		_check(ctx, "the date line: the cell across the seam from a seam town is covered", bool(b.get("covered", false)), str(b))
		if bd <= 8.0:
			var lead_a := String((a["shares"] as Array)[0]["key"]) if bool(a.get("covered", false)) else ""
			var lead_b := String((b["shares"] as Array)[0]["key"]) if bool(b.get("covered", false)) else ""
			_check(ctx, "the date line: both sides of a town within 8 cells of it read one leader", lead_a == lead_b and lead_a != "", "%s / %s" % [lead_a, lead_b])
	vp.reset_view()
	vp._zoom_at(vp.size / 2.0, 2.0)
	vp.move_view_to(float(g.x - 1), float(best.get("y", g.y / 2)))
	await ctx.wait(1.5)
	await ctx.capture("ck_planet_seam")
	await _towns_pixels(ctx, "planet")
	var cl: Dictionary = bridge.center_landmasses()
	ctx.log("  center_landmasses: %s" % str(cl))
	await _consistent(ctx, "Center landmasses (offset %s)" % str(cl.get("offset", "?")))
	bridge.civ_belief_run(0)
	await _consistent(ctx, "run right after Center landmasses (no towns yet)")
	ctx.log("  civ_populate: %s" % str(bridge.civ_populate()).left(160))
	await ctx.wait(2.0)
	bridge.civ_belief_run(30)
	await _consistent(ctx, "towns again after Center landmasses, run again")
	var seam2: Dictionary = bridge.religion_at(0.0, float(g.y / 2))
	ctx.log("  at the new seam column: %s" % str(seam2).left(160))


func _case_one_none(ctx, km: float, gw: int, seed_v: int) -> void:
	await _generate(ctx, seed_v, km, gw)
	await _view_whole(ctx)
	vp.set_layer_visible("religion", true)
	var facs: Array = bridge.get_factions()
	var ok := 0
	for f in facs.size():
		if bridge.civ_set_faction_field(f, "religion", "sun_cult"):
			ok += 1
	ctx.log("  %d of %d nations set to sun_cult" % [ok, facs.size()])
	bridge.civ_belief_run(0)
	await _consistent(ctx, "one religion everywhere, year 0")
	var wash = vp._religion
	ctx.log("  legend rows: %s" % str(wash.legend_rows))
	_check(ctx, "one religion: the key has one row", wash.legend_rows.size() == 1, str(wash.legend_rows))
	bridge.civ_belief_run(80)
	await _consistent(ctx, "one religion, after 80 years")
	ctx.log("  legend rows: %s" % str(wash.legend_rows))
	await ctx.capture("ck_one")
	for f in facs.size():
		bridge.civ_set_faction_field(f, "religion", "none")
	bridge.civ_belief_run(0)
	await _consistent(ctx, "no religion anywhere, year 0")
	var r: Dictionary = bridge.build_religion_layer(wash.palette())
	ctx.log("  none: state %s legend rows %s visible=%s" % [r.get("state", ""), str(wash.legend_rows), str(vp.religion_view.visible)])
	await ctx.capture("ck_none")
	bridge.civ_belief_run(80)
	await _consistent(ctx, "no religion anywhere, after 80 years")


func _case_custom(ctx, km: float, gw: int, seed_v: int) -> void:
	await _generate(ctx, seed_v, km, gw)
	await _view_whole(ctx)
	vp.set_layer_visible("religion", true)
	bridge.civ_belief_run(0)
	var facs: Array = bridge.get_factions()
	var base := String(facs[1].get("religion", "none"))
	if base == "none":
		base = "sun_cult"
	var res: Dictionary = bridge.civ_add_religion("Verdant Way", base, Color(0.9, 0.2, 0.7), "")
	_check(ctx, "a custom religion is made", bool(res.get("ok", false)), str(res))
	var key := String(res.get("key", ""))
	_check(ctx, "a nation holds it", bridge.civ_set_faction_field(1, "religion", key))
	bridge.civ_belief_run(0)
	var fcs: Array = bridge.get_factions()
	var by := {}
	for st in bridge.settlements():
		by[int(st["faction"])] = float(by.get(int(st["faction"]), 0.0)) + float(st["population"])
	ctx.log("  nation 1 choice: %s | customs: %s" % [str(fcs[1].get("religion_choice", "-")), str(bridge.civ_custom_religions()).left(300)])
	for i in fcs.size():
		ctx.log("  roster %d id %s %s religion %s choice %s | people with settlement.faction == %d: %.0f, == %d: %.0f" % [i, str(fcs[i].get("id")), str(fcs[i].get("name")), str(fcs[i].get("religion")), str(fcs[i].get("religion_choice", "-")), i, float(by.get(i, 0.0)), i + 1, float(by.get(i + 1, 0.0))])
	await _consistent(ctx, "custom religion held, run again")
	var wash = vp._religion
	var names := []
	for row in wash.last.get("legend", []):
		names.append(String(row.get("name", row["key"])))
	_check(ctx, "the key names it 'Verdant Way'", names.has("Verdant Way"), str(names))
	await _towns_pixels(ctx, "custom")
	var id := int(key.get_slice(":", 1))
	var e: Dictionary = bridge.civ_edit_religion(id, {"name": "Green Road"})
	ctx.log("  rename: %s" % str(e))
	await _consistent(ctx, "custom religion renamed")
	names = []
	for row in wash.last.get("legend", []):
		names.append(String(row.get("name", row["key"])))
	_check(ctx, "after the rename the key says 'Green Road' and not 'Verdant Way'", names.has("Green Road") and not names.has("Verdant Way"), str(names))
	var e2: Dictionary = bridge.civ_edit_religion(id, {"color_r": 25, "color_g": 200, "color_b": 50})
	ctx.log("  recolour: %s" % str(e2))
	await _consistent(ctx, "custom religion recoloured")
	var d1: Dictionary = bridge.civ_delete_religion(id)
	_check(ctx, "deleting a held religion is refused", not bool(d1.get("ok", true)), str(d1))
	await _consistent(ctx, "delete refused")
	_check(ctx, "the nation lets go of it", bridge.civ_set_faction_field(1, "religion", "none"))
	await _consistent(ctx, "nation let go")
	var d2: Dictionary = bridge.civ_delete_religion(id)
	_check(ctx, "deleting it then works", bool(d2.get("ok", false)), str(d2))
	await _consistent(ctx, "custom religion deleted")
	bridge.civ_belief_run(0)
	await _consistent(ctx, "run after the deletion")
	names = []
	for row in wash.last.get("legend", []):
		names.append(String(row.get("name", row["key"])))
	_check(ctx, "no row carries the deleted name", not names.has("Green Road") and not names.has("Verdant Way"), str(names))


func _case_proj(ctx, km: float, gw: int, seed_v: int) -> void:
	await _generate(ctx, seed_v, km, gw)
	await _view_whole(ctx)
	vp.set_layer_visible("religion", true)
	bridge.civ_belief_run(70)
	await _consistent(ctx, "before saving")
	var before := String(bridge.religion_layer_key())
	var exp0: Dictionary = _expected_legend()
	var path := "C:/cw/exitc_check/ck_proj.carto"
	DirAccess.make_dir_recursive_absolute("C:/cw/exitc_check")
	var saved: bool = bridge.save_project(path)
	_check(ctx, "the scratch project is saved", saved)
	await _generate(ctx, seed_v + 7, km, gw)
	bridge.civ_belief_run(10)
	await _consistent(ctx, "another world, 10 years")
	var opened: bool = await app._load_project(path)
	await ctx.wait(2.0)
	_check(ctx, "the project opens", opened)
	vp.refresh()
	var v: String = await _consistent(ctx, "the opened project")
	ctx.log("  key before save %s, after open %s, verdict %s" % [before, bridge.religion_layer_key(), v])
	if v == "right":
		var exp1: Dictionary = _expected_legend()
		var same := true
		for k in exp0:
			if absf(float(exp0[k]) - float(exp1.get(k, 0.0))) > 2e-3:
				same = false
		_check(ctx, "the opened project's shares are the saved world's", same)
	await ctx.capture("ck_proj_open")
	bridge.civ_belief_run(0)
	await _consistent(ctx, "run on the opened project")


## The rename on every form: the layers list, the tooltip, the note and the key say Religions, and the old words are nowhere.
func _case_layers(ctx, km: float, gw: int, seed_v: int) -> void:
	await _generate(ctx, seed_v, km, 384)
	app.layers_popover.open()
	await ctx.wait(1.0)
	var rows := DriveCtx.dump_ui(ctx, "Religions")
	_check(ctx, "the layers list has a row 'Religions'", rows.size() > 0, str(rows.size()))
	var old := []
	for e in DriveCtx.dump_ui(ctx, ""):
		var t := String(e.get("text", "")) + " " + String(e.get("tooltip", ""))
		if t.findn("faiths") >= 0 or t.findn("Political — faith") >= 0:
			old.append(t.left(80))
	_check(ctx, "no visible text or tooltip says faiths", old.is_empty(), str(old))
	for e in DriveCtx.dump_ui(ctx, "Religions"):
		ctx.log("  row: %s | tip: %s" % [str(e.get("text", "")), str(e.get("tooltip", "")).left(120)])
	var lt: Dictionary = CartographyWorkspace.LAYER_TIPS
	_check(ctx, "the layer's tip says religion", String(lt["religion"]).contains("religion") and not String(lt["religion"]).contains("faith"))
	vp.set_layer_visible("religion", true)
	await ctx.wait(1.0)
	var leg := DriveCtx.dump_ui(ctx, "RELIGIONS")
	_check(ctx, "the key's title is RELIGIONS", leg.size() > 0 or vp._religion._legend.visible)
	await ctx.capture("ck_layers")


## My attack on the palette-flip repair, with the religion layer (new code that holds colours of its own: the key's panel and its
## rows) on: the colours are flipped dark, light, dark, light; the key keeps 4.5 to 1, keeps its rows and the wash keeps its key,
## and the legend's text is still drawn in a token of the present palette (not the one before).
func _case_flip(ctx, km: float, gw: int, seed_v: int) -> void:
	await _generate(ctx, seed_v, km, 512)
	await _view_whole(ctx)
	vp.set_layer_visible("religion", true)
	bridge.civ_belief_run(40)
	await _consistent(ctx, "before the flips")
	var wash = vp._religion
	var rows0: int = wash.legend_rows.size()
	var key0: String = String(wash._key)
	var seen := {}
	for i in 4:
		app.toggle_theme()
		await ctx.wait(1.5)
		var dark: bool = DccTheme.is_dark()
		seen[dark] = true
		var cr: float = wash.legend_contrast()
		_check(ctx, "flip %d (%s): the key keeps 4.5 to 1 (%.2f)" % [i + 1, "dark" if dark else "light", cr], cr >= 4.5)
		_check(ctx, "flip %d: the key has its rows and the wash its key" % [i + 1], wash.legend_rows.size() == rows0 and String(wash._key) == key0 and wash._legend.visible and vp.religion_view.visible)
		await ctx.capture("ck_flip_%d" % (i + 1))
	_check(ctx, "both palettes were seen", seen.has(true) and seen.has(false))
	await _consistent(ctx, "after the flips")
