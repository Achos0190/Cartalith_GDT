extends "res://_e2v_cam.gd"
## Verifier 2: does a quick zoom or a jump to another place change the user's pitch and distance? Real wheel events over the 3D view.

func _leg_d() -> void:
	var img: Image = _q()._ref_img
	var sea: float = _q()._sea
	var W := img.get_width()
	var H := img.get_height()
	var cellv := func(p: Vector2i) -> Vector2: return Vector2(p.x / float(W - 1) * (_grid.x - 1), p.y / float(H - 1) * (_grid.y - 1))
	## Deepest valley, steepest ground, the summit, and four places picked blind: every land sample of a fixed lattice.
	var valley := Vector2i.ZERO
	var bv := -1.0
	var steep := Vector2i.ZERO
	var bs := -1.0
	for y in range(8, H - 8, 2):
		for x in range(8, W - 8, 2):
			var h := img.get_pixel(x, y).r
			var g := Vector2(img.get_pixel(x + 3, y).r - img.get_pixel(x - 3, y).r, img.get_pixel(x, y + 3).r - img.get_pixel(x, y - 3).r).length()
			if g > bs:
				bs = g
				steep = Vector2i(x, y)
			var around := 0.0
			for d in [[6, 0], [-6, 0], [0, 6], [0, -6], [4, 4], [-4, 4], [4, -4], [-4, -4]]:
				around = maxf(around, img.get_pixel(x + d[0], y + d[1]).r)
			if h > sea and around - h > bv:
				bv = around - h
				valley = Vector2i(x, y)
	var spots := {"valley": cellv.call(valley), "steepest": cellv.call(steep), "summit": _highest_cell()}
	var rng := RandomNumberGenerator.new()
	rng.seed = 7
	var n := 0
	while n < 6:
		var p := Vector2i(rng.randi_range(8, W - 9), rng.randi_range(8, H - 9))
		if img.get_pixel(p.x, p.y).r > sea + 0.03:
			spots["land%d" % n] = cellv.call(p)
			n += 1
	var c: View3DCamera = v.camera_state()
	var centre: Vector2 = v.get_global_rect().get_center() * get_viewport().get_final_transform().x.x
	for name in spots:
		for pitch in [35.0, 55.0]:
			for every in [1, 8]:
				_aim(spots[name], _fit_span, pitch)
				await _settle()
				var notches := 0
				while notches < 80 and c.dist > c.min_dist() * 1.0001:
					_mouse(centre, MOUSE_BUTTON_WHEEL_UP, true)
					_mouse(centre, MOUSE_BUTTON_WHEEL_UP, false)
					notches += 1
					await _frames(every)
				await _settle()
				print("WHEEL %s pitch %.0f, a notch each %d frames | notches %d | end pitch %.1f dist %.0f (min %.0f)" % [name, pitch, every, notches, rad_to_deg(c.pitch), c.dist, c.min_dist()])
	## A jump to a place while zoomed in, the way "show on map" does it (`View3D.move_view_to`).
	var names: Array = spots.keys()
	for pitch in [35.0, 55.0]:
		for i in names.size():
			var from: String = names[(i + 1) % names.size()]
			var to: String = names[i]
			_aim(spots[from], _fit_span / 60.0, pitch)
			await _settle()
			var p0 := rad_to_deg(c.pitch)
			var d0 := c.dist
			for k in 3:
				v.move_view_to(spots[to] + Vector2(0.5, 0.5), v.size * 0.5)
				await _frames(2)
			await _settle()
			print("GOTO %s -> %s pitch %.0f | before pitch %.1f dist %.0f | after pitch %.1f dist %.0f" % [from, to, pitch, p0, d0, rad_to_deg(c.pitch), c.dist])
