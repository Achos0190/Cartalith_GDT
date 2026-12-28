extends "res://_e2v_cam.gd"
## Verifier 2: entering 3D from a zoomed 2D view (the real path: set_3d), then the camera's pitch and distance.

func _leg_d() -> void:
	var img: Image = _q()._ref_img
	var sea: float = _q()._sea
	var W := img.get_width()
	var H := img.get_height()
	var cellv := func(p: Vector2i) -> Vector2: return Vector2(p.x / float(W - 1) * (_grid.x - 1), p.y / float(H - 1) * (_grid.y - 1))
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
	while n < 9:
		var p := Vector2i(rng.randi_range(8, W - 9), rng.randi_range(8, H - 9))
		if img.get_pixel(p.x, p.y).r > sea + 0.03:
			spots["land%d" % n] = cellv.call(p)
			n += 1
	var c: View3DCamera = v.camera_state()
	for zoom in [16.0, 64.0, 512.0]:
		for name in spots:
			vp.set_3d(false)
			vp.overlay.visible = false
			await _set_2d(spots[name] + Vector2(0.5, 0.5), zoom)
			var px := float(vp.view_for_3d()["px_per_cell"])
			vp.set_3d(true)
			await _await_placed()
			await _frames(60)
			await _settle()
			print("ENTER %s zoom %.0f (%.0f px/cell) | pitch %.1f dist %.0f (min %.0f) ortho %s | hag %.0f m" % [name, zoom, px, rad_to_deg(c.pitch), c.dist, c.min_dist(), c.ortho, v.last_hag])
