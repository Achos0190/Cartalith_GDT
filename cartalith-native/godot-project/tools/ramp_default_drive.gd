extends RefCounted
## Ruling IC item 6: `ramp_strength` ships at 0.3. The real shell, desktop 1600x900: a fresh world is generated, the live
## appearance is READ BACK (positive control: it is 0.3 with nobody having touched it), then the same view is captured at
## fit, x4 and x16 with 0.3 and with 0.0, and the pixel difference is measured (an empty difference is a failure).
## Run: python -I fennara_drive.py GODOT --shell desktop res://tools/ramp_default_drive.gd --dll DLL --out DIR  (env RAMPD_OUT = frames dir)
## Never writes the owner's data (scratch APPDATA).

var _fails := 0
var app: Node
var bridge
var host


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := DriveCtx.dump_ui(ctx, t)
		if not e.is_empty():
			return e[0]
		await ctx.wait(0.25)
	return {}


func _view_on(ctx, gpt: Vector2, k: float) -> void:
	host.reset_view()
	await ctx.wait(0.4)
	if k > 1.0:
		var ov = host.overlay
		var rect: Rect2 = ov._displayed_rect()
		var local: Vector2 = rect.position + Vector2(gpt.x / ov._gw, gpt.y / ov._gh) * rect.size
		host._zoom = clampf(host._zoom * k, host.ZOOM_MIN, host._zoom_max)
		host._camera.scale = Vector2(host._zoom, host._zoom)
		host._camera.position = host.size * 0.5 - local * host._zoom
		host._update_zoom_readout()
		host.overlay.set_camera_zoom(host._zoom)
		host._update_lod()
	await ctx.wait(4.0 if k > 1.0 else 1.5)


func _stats(a: Image, b: Image) -> Dictionary:
	## Over the MAP rect only (the shell around it is identical in both frames and would dilute the figure).
	var f: float = app.get_window().content_scale_factor
	var box := Rect2i(host.get_global_rect().position * f, host.get_global_rect().size * f).intersection(Rect2i(Vector2i.ZERO, a.get_size()))
	a = a.get_region(box)
	b = b.get_region(box)
	var n := 0
	var sum := 0.0
	var mx := 0.0
	var w := a.get_width()
	var h := a.get_height()
	for y in range(0, h, 2):
		for x in range(0, w, 2):
			var p := a.get_pixel(x, y)
			var q := b.get_pixel(x, y)
			var d := (absf(p.r - q.r) + absf(p.g - q.g) + absf(p.b - q.b)) / 3.0
			sum += d
			mx = maxf(mx, d)
			if d > 2.0 / 255.0:
				n += 1
	var total := float((w / 2) * (h / 2))
	return {"frac": float(n) / total, "mean8": sum / total * 255.0, "max8": mx * 255.0}


## A frame once the map has stopped changing (zoomed views stream LOD tiles after a refresh): two captures 1.5 s apart
## that differ on < 0.2 % of the map's pixels, within 60 s. A view that never settles fails its check.
func _settled(ctx) -> Image:
	var prev: Image = app.get_viewport().get_texture().get_image()
	for _i in 40:
		await ctx.wait(1.5)
		var cur: Image = app.get_viewport().get_texture().get_image()
		if float(_stats(prev, cur)["frac"]) < 0.002:
			return cur
		prev = cur
	_check(ctx, "the view settled within 60 s", false)
	return prev


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	host = app.viewport
	var out := OS.get_environment("RAMPD_OUT")
	if out != "":
		DirAccess.make_dir_recursive_absolute(out)
	var cont := await _wait_for(ctx, "Continue without a world")
	if not cont.is_empty():
		var r: Array = cont["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	await ctx.wait(0.5)
	bridge.generate({"seed": 483920, "width_km": 800.0, "grid_w": 1024, "grid_h": 655, "archetype": "", "villages": true, "sea_level": 0.45}, true)
	await ctx.wait(0.2)
	var t0 := Time.get_ticks_msec()
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.25)
	await ctx.wait(3.0)
	_check(ctx, "a world exists", bool(bridge.has_world))
	var live := float(bridge.appearance().get("ramp_strength", -1.0))
	_check(ctx, "an untouched fresh world's live ramp_strength is 0.3", absf(live - 0.3) < 1e-9, str(live))
	var gw := 1024.0
	var gh := 655.0
	for case in [["fit", 1.0], ["x4", 4.0], ["x16", 16.0]]:
		var tag: String = case[0]
		await _view_on(ctx, Vector2(470.0, 392.0), float(case[1]))
		var on: Image = await _settled(ctx)
		bridge.set_appearance({"ramp_strength": 0.0})
		host.refresh()
		await _view_on(ctx, Vector2(470.0, 392.0), float(case[1]))  # refresh() re-fits the view
		var off: Image = await _settled(ctx)
		bridge.set_appearance({"ramp_strength": 0.3})
		host.refresh()
		await _view_on(ctx, Vector2(470.0, 392.0), float(case[1]))
		var back: Image = await _settled(ctx)
		var s := _stats(on, off)
		var s2 := _stats(on, back)
		ctx.log("%s: 0.3 vs 0.0: %.1f%% of pixels move by > 2/255, mean %.2f/255, max %.1f/255; 0.3 vs 0.3-again: %.2f%%" % [
			tag, s["frac"] * 100.0, s["mean8"], s["max8"], s2["frac"] * 100.0])
		_check(ctx, "%s: 0.3 differs from 0.0 (positive control, > 5%% of pixels)" % tag, s["frac"] > 0.05, str(s["frac"]))
		_check(ctx, "%s: restoring 0.3 restores the frame (< 0.5%% differ)" % tag, s2["frac"] < 0.005, str(s2["frac"]))
		if out != "":
			on.save_png(out.path_join("ramp03_%s.png" % tag))
			off.save_png(out.path_join("ramp00_%s.png" % tag))
	ctx.log("RESULT fails=%d" % _fails)
