extends RefCounted
## CS-3 (Ruling IX, `urban_landing`): the plan's drawing of a hard and its boathouses
## (`UrbanLayoutDraw._draw_landings`, the `landing` and `boathouse` details of `cartalith_urban::setback::lay_hard`).
## Driven in the REAL shell, so the renderer, the canvas and the draw function are the app's own:
##   python -I cartalith-native/tools/fennara_drive.py GODOT <project copy> res://tools/landing_draw_drive.gd \
##       --scene res://shell/app.tscn -- <the form's window and user args>
## (take `C:/cw/.win_lock` yourself, with an owner file; `run_frames.py` in
## `docs/evidence/coastal-setback-ix-2026-12-06/` does both with `CS_SCRIPT` set to this file).
## Inputs: LD_OUT, the directory the frame is saved to (required); LD_MUTATE=1 hands the details over under kinds
## the drawing has no branch for, so every ink check below must FAIL (the control that the checks see the drawing).
##
## Why a plate and not a town: on the worlds measured for Ruling IX (seeds 483920, 912345 and the owner's 532187 at
## 2 048 x 1 311) every town the coastal rule places has harbour works, so no generated town carries a hard to
## frame. The plate is a Control over the shell that hands `UrbanLayoutDraw._draw_details` the two details exactly
## as `urban_bridge::layout_dict` packs them (`detail_kind`, `detail_geom`), at 4 px a metre on plain paper.
## Checks (each prints `ok` or `FAIL`; the launcher exits 1 on any FAIL), read from the framebuffer:
##   1. the hard is drawn in the log boom's timber (rgb 110, 86, 58) along its 30 m, 6 m wide: the pixel at its
##      middle, and one 2 m to the side of its axis, are timber; one 6 m to the side is paper;
##   2. the boathouse is a filled footprint in the same timber: its centre is timber, a point 2 m outside it paper;
##   3. the paper is the plate's own colour away from both (the control for the two "is paper" readings).
## The frame is saved as <LD_OUT>/<form>_landing_plate.png.

const PAPER := Color(0.93, 0.90, 0.80)
const TIMBER := Color(0.431, 0.337, 0.227)   ## `UrbanLayoutDraw.LOGBOOM`, as a literal: the check must not read the constant back
const PX_PER_M := 4.0

var _fails := 0
var app: Node


## The plate: plain paper with the two details drawn by the app's own function.
class Plate extends Control:
	var kinds := PackedStringArray()
	var geoms: Array = []

	func _draw() -> void:
		draw_rect(Rect2(Vector2.ZERO, size), Color(0.93, 0.90, 0.80))
		var layout := {"detail_kind": kinds, "detail_geom": geoms,
			"detail_r": PackedFloat32Array([0.0, 0.0]), "detail_flags": PackedByteArray([0, 0])}
		UrbanLayoutDraw._draw_details(self, layout, func(p: Vector2) -> Vector2: return p * 4.0, 4.0, 1.0, 1.0, 1.0, false)


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		for e in DriveCtx.dump_ui(ctx, t):
			return e
		await ctx.wait(0.25)
	return {}


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


func _near(a: Color, b: Color) -> bool:
	return absf(a.r - b.r) < 0.04 and absf(a.g - b.g) < 0.04 and absf(a.b - b.b) < 0.04


func run(ctx) -> void:
	app = ctx.get_scene_root()
	var out := OS.get_environment("LD_OUT")
	if out == "":
		ctx.error("LD_OUT is required")
		return
	DirAccess.make_dir_recursive_absolute(out)
	var size: Vector2 = app.get_viewport().get_visible_rect().size
	var form := "phone" if size.x < 700.0 else ("tablet" if bool(DccTheme.is_tablet()) else "desktop")
	await ctx.wait(1.0)
	## Past the boot surface with real clicks, as the other drives do: the tablet's worlds grid and the phone's
	## worlds list are windows over the whole shell, and a plate under them reads their colour (measured
	## 2026-12-06: every check red on both).
	if form == "phone":
		var nw := await _wait_for(ctx, "+ NEW WORLD")
		if not nw.is_empty():
			await _click_entry(ctx, nw)
			var cancel := await _wait_for(ctx, "CANCEL")
			if not cancel.is_empty():
				await _click_entry(ctx, cancel)
	else:
		var cont := await _wait_for(ctx, "Continue without a world")
		if not cont.is_empty():
			await _click_entry(ctx, cont)
	await ctx.wait(1.0)
	var mutate := OS.get_environment("LD_MUTATE") == "1"
	var plate := Plate.new()
	plate.kinds = PackedStringArray(["landingx", "boathousex"] if mutate else ["landing", "boathouse"])
	## Metres on the plate: the hard from (20, 10) to (50, 10); a 5 x 8 m shed centred (30, 30).
	plate.geoms = [PackedVector2Array([Vector2(20, 10), Vector2(50, 10)]),
		PackedVector2Array([Vector2(27.5, 26), Vector2(32.5, 26), Vector2(32.5, 34), Vector2(27.5, 34)])]
	plate.position = Vector2(20, 20)
	plate.size = Vector2(70, 45) * PX_PER_M
	plate.mouse_filter = Control.MOUSE_FILTER_IGNORE
	## On its own canvas layer above the shell's own controls.
	var layer := CanvasLayer.new()
	layer.layer = 120
	app.add_child(layer)
	layer.add_child(plate)
	await ctx.wait(1.0)
	var img: Image = app.get_viewport().get_texture().get_image()
	var k: float = float(img.get_width()) / size.x
	var at := func(m: Vector2) -> Color:
		var p: Vector2 = (plate.position + m * PX_PER_M) * k
		return img.get_pixelv(Vector2i(p))
	var mid: Color = at.call(Vector2(35, 10))
	var edge: Color = at.call(Vector2(35, 12))
	var off: Color = at.call(Vector2(35, 16))
	var shed: Color = at.call(Vector2(30, 30))
	var beside: Color = at.call(Vector2(36, 30))
	var far: Color = at.call(Vector2(8, 38))   ## bottom-left: clear of both details and of the shell's own bars
	img.get_region(Rect2i(Vector2i(plate.position * k), Vector2i(plate.size * k))).save_png(out.path_join("%s_landing_plate.png" % form))
	_check(ctx, "the paper is the plate's colour away from the details (the control)", _near(far, PAPER), str(far))
	_check(ctx, "the hard is timber at its middle", _near(mid, TIMBER), str(mid))
	_check(ctx, "the hard is timber 2 m off its axis (6 m wide)", _near(edge, TIMBER), str(edge))
	_check(ctx, "6 m off the hard's axis is paper", _near(off, PAPER), str(off))
	_check(ctx, "the boathouse is filled with timber", _near(shed, TIMBER), str(shed))
	_check(ctx, "2 m outside the boathouse is paper", _near(beside, PAPER), str(beside))
	layer.queue_free()
	ctx.log("done, %d failed" % _fails)
