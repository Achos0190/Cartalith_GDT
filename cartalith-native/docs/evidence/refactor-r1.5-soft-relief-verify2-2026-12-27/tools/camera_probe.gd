extends "res://_view3d_quadtree_probe.gd"
## Verifier 2's camera probe: the parent's set-up, with leg D replaced. Records the camera over dollies, a fast zoom, an orbit,
## pans to the map's edge, at places where a pivot lower than before could hurt.

func _leg_d() -> void:
	var img: Image = _q()._ref_img
	var sea: float = _q()._sea
	var W := img.get_width()
	var H := img.get_height()
	var H_ := PackedFloat32Array()
	H_.resize(W * H)
	var hi := 0.0
	for y in H:
		for x in W:
			H_[y * W + x] = img.get_pixel(x, y).r
			hi = maxf(hi, H_[y * W + x])
	var cellv := func(p: Vector2i) -> Vector2: return Vector2(p.x / float(W - 1) * (_grid.x - 1), p.y / float(H - 1) * (_grid.y - 1))
	var steep := Vector2i.ZERO
	var bs := -1.0
	var valley := Vector2i.ZERO
	var bv := -1.0
	var seaw := Vector2i.ZERO
	var bw := -1.0
	for y in range(8, H - 8, 2):
		for x in range(8, W - 8, 2):
			var h: float = H_[y * W + x]
			var g := Vector2(H_[y * W + x + 3] - H_[y * W + x - 3], H_[(y + 3) * W + x] - H_[(y - 3) * W + x]).length()
			if g > bs:
				bs = g
				steep = Vector2i(x, y)
			var around := 0.0
			for d in [[6, 0], [-6, 0], [0, 6], [0, -6], [4, 4], [-4, 4], [4, -4], [-4, -4]]:
				around = maxf(around, H_[(y + d[1]) * W + x + d[0]])
			if h > sea and around - h > bv:
				bv = around - h
				valley = Vector2i(x, y)
			if h < sea and around - sea > bw:
				bw = around - sea
				seaw = Vector2i(x, y)
	var c: View3DCamera = v.camera_state()
	var cm: float = c.cell_m
	var spots := {
		"summit": _highest_cell(), "steepest": cellv.call(steep), "steeplow": _steep_low_cell(),
		"valley": cellv.call(valley), "sea": cellv.call(seaw),
		"edge_e": Vector2(_grid.x, _grid.y * 0.5), "corner": Vector2(_grid.x, _grid.y)}
	print("SPOTS ", spots, " cell_m ", cm, " world ", c.world_w_m, " nodes end at ", (_grid.x - 1) * cm, " min_dist ", c.min_dist())
	for name in spots:
		for pitch in [5.0, 25.0, 45.0]:
			for yaw in [0.0, 90.0, 200.0]:
				await _dolly(name, spots[name], pitch, yaw)
	for name in ["summit", "steepest", "valley"]:
		await _jump(name, spots[name])
		await _orbit(name, spots[name])
	await _edge_pan(_grid.y * 0.5)
	await _edge_pan(_q_row_of_edge_max())

func _q_row_of_edge_max() -> float:
	var img: Image = _q()._ref_img
	var best := -1.0
	var at := 0
	for y in img.get_height():
		var h := img.get_pixel(img.get_width() - 1, y).r
		if h > best:
			best = h
			at = y
	return at / float(img.get_height() - 1) * (_grid.y - 1)

## {hag: camera over the drawn surface under it (NAN: not drawn there), seen: first hit of the ray to the pivot / dist}
func _state() -> Dictionary:
	var c: View3DCamera = v.camera_state()
	var p := c.position()
	v._quad_picker()
	var under: float = v.picker_height(p[0], p[2])
	if is_nan(under):
		var ps := _point_surface(p[0], p[2])
		under = ps if ps > -INF else NAN
	var o: Array = v.drawn_cam()
	var d := Vector3(c.pivot_x - o[0], c.pivot_y - o[1], c.pivot_z - o[2])
	var L := d.length()
	var seen := NAN
	if v._picker != null and L > 1.0:
		var h: Dictionary = v._picker.pick(o, d / L)
		if not h.is_empty():
			seen = float(h["t"]) / L
	var drawn: float = v.picker_height(c.pivot_x, c.pivot_z)
	return {"hag": (float(p[1]) - under) if not is_nan(under) else NAN, "seen": seen, "off": c.pivot_y - drawn if not is_nan(drawn) else NAN,
		"py": c.pivot_y, "pitch": rad_to_deg(c.pitch), "dist": c.dist}

func _dolly(name: String, cell: Vector2, pitch: float, yaw: float) -> void:
	_aim(cell, _fit_span / 4.0, pitch, yaw)
	await _settle()
	var c: View3DCamera = v.camera_state()
	var want := c.dist
	var prev := _state()
	var below := 0
	var minh := INF
	var hidden := 0
	var n := 0
	var mpy := 0.0
	var mpy_rel := 0.0
	var refused := 0
	while n < 150 and want > c.min_dist() * 1.0001:
		n += 1
		want = maxf(want / 1.05, c.min_dist())
		var before := c.dist
		c.zoom(1.05)
		await _frames(3)
		var s := _state()
		if not is_nan(s.hag):
			minh = minf(minh, s.hag)
			if s.hag < 0.0:
				below += 1
		if not is_nan(s.seen) and s.seen < 0.9:
			hidden += 1
		mpy = maxf(mpy, absf(s.py - prev.py))
		mpy_rel = maxf(mpy_rel, absf(s.py - prev.py) / s.dist)
		if s.dist > before * 1.0001:
			refused += 1
		prev = s
	await _settle()
	var e := _state()
	print("DOLLY %s pitch %.0f yaw %.0f | end pitch %.1f dist %.0f (min %.0f) | steps %d refused %d | below ground %d, lowest %.0f m | aim hidden %d, end seen %.2f | max aim step %.0f m (%.3f of dist) | end aim over drawn %.0f m" % [
		name, pitch, yaw, e.pitch, e.dist, c.min_dist(), n, refused, below, minh, hidden, e.seen, mpy, mpy_rel, e.off])

## Fit to closest in one step, tiles still arriving.
func _jump(name: String, cell: Vector2) -> void:
	for pitch in [8.0, 35.0]:
		_aim(cell, _fit_span, pitch)
		await _settle()
		var c: View3DCamera = v.camera_state()
		c.dist = c.min_dist()
		var prev := c.pivot_y
		var total := 0.0
		var step := 0.0
		var below := 0
		var minh := INF
		var moves := 0
		var last_move := -1
		for i in 240:
			await _frames(1)
			var s := _state()
			var d := absf(s.py - prev)
			if i > 0:
				step = maxf(step, d)
				total += d
				if d > 1.0:
					moves += 1
					last_move = i
			prev = s.py
			if not is_nan(s.hag):
				minh = minf(minh, s.hag)
				if s.hag < 0.0:
					below += 1
		var e := _state()
		print("JUMP %s pitch %.0f | end pitch %.1f dist %.0f | aim moves >1 m after frame 1: %d (last frame %d), max %.0f m, sum %.0f m | frames below ground %d lowest %.0f m | end seen %.2f, aim over drawn %.0f m" % [
			name, pitch, e.pitch, e.dist, moves, last_move, step, total, below, minh, e.seen, e.off])

func _orbit(name: String, cell: Vector2) -> void:
	for pitch in [8.0, 30.0]:
		_aim(cell, _fit_span / 40.0, pitch)
		await _settle()
		var c: View3DCamera = v.camera_state()
		var prev := _state()
		var below := 0
		var minh := INF
		var mpy := 0.0
		var hidden := 0
		var mp := 0.0
		for i in 120:
			c.orbit(deg_to_rad(3.0), 0.0)
			await _frames(3)
			var s := _state()
			mpy = maxf(mpy, absf(s.py - prev.py))
			mp = maxf(mp, absf(s.pitch - prev.pitch))
			if not is_nan(s.hag):
				minh = minf(minh, s.hag)
				if s.hag < 0.0:
					below += 1
			if not is_nan(s.seen) and s.seen < 0.9:
				hidden += 1
			prev = s
		var e := _state()
		print("ORBIT %s pitch %.0f | end pitch %.1f dist %.0f | below ground %d, lowest %.0f m | aim hidden %d of 120 | max aim step %.0f m, max pitch step %.1f deg" % [
			name, pitch, e.pitch, e.dist, below, minh, hidden, mpy, mp])

## Pan the aim east to the world's edge and back, in steps of a tenth of a cell near the edge.
func _edge_pan(row: float) -> void:
	_aim(Vector2(_grid.x - 6.0, row), _fit_span / 40.0, 30.0)
	await _settle()
	var c: View3DCamera = v.camera_state()
	var prev := _state()
	var mpy := 0.0
	var at := 0.0
	for i in range(1, 61):
		c.pivot_x = (_grid.x - 6.0 + i * 0.1) * c.cell_m
		await _frames(3)
		var s := _state()
		var d := absf(s.py - prev.py)
		if d > mpy:
			mpy = d
			at = c.pivot_x / c.cell_m
		prev = s
	print("EDGE row %.0f | max aim step %.0f m at x = %.1f cells (nodes end at %d) | end aim %.0f m, pitch %.1f dist %.0f, drawn under aim %s" % [
		row, mpy, at, _grid.x - 1, prev.py, prev.pitch, prev.dist, str(v.picker_height(c.pivot_x, c.pivot_z))])
