extends RefCounted
## Shared by the 3D probes (`_view3d_quadtree_probe.gd`, `_view3d_terrain_probe.gd`, `_view3d_probe.gd`): where the shell
## leaves the map uncovered, and when 2D has stopped changing. On the landscape phone the 3D view spans the window under
## the rail, the 3D card and the sheet, so a crop or a finger at "the middle" meets the card, not the map (three red legs,
## 2026-12-15). It reads the node tree only, by a rule of its own (any visible leaf control or panel counts, opaque or
## not), never through `view3d.gd::_cover_rects`, which is code under test.

## Lattice step of `clear_rect`, canvas px, and the margin kept from any chrome (shadows, smoothed edges).
const STEP := 8
const MARGIN := 6.0

## Rectangles (canvas px) of everything the shell draws over the map host `vp` now, the 3D card included.
static func chrome_rects(app: Node, vp: Control) -> Array[Rect2]:
	var out: Array[Rect2] = []
	_walk(app, vp, vp.get_global_rect(), out)
	return out

static func _walk(n: Node, vp: Control, host: Rect2, out: Array[Rect2]) -> void:
	if n is Window and n != n.get_tree().root:
		return
	if n is CanvasItem and not (n as CanvasItem).visible:
		return
	if n == vp.get("_camera") or n is SubViewportContainer or n is SubViewport:
		return
	if n is Control and n != vp and not n.is_ancestor_of(vp):
		var kids := n.get_children().any(func(c): return c is Control and (c as Control).visible)
		var r := (n as Control).get_global_rect().intersection(host)
		if (n is Panel or n is PanelContainer or not kids) and r.has_area() and r.get_area() < host.get_area() * 0.9:
			var sb: StyleBox = (n as Control).get_theme_stylebox("panel") if n is Panel or n is PanelContainer else null
			out.append(r.grow(MARGIN + (float((sb as StyleBoxFlat).shadow_size) if sb is StyleBoxFlat else 0.0)))
			if n is Panel or n is PanelContainer:
				return
	for c in n.get_children():
		_walk(c, vp, host, out)

## The largest rectangle (canvas px) of the map host that none of `chrome` touches. Zero-sized when there is none.
static func clear_rect(vp: Control, chrome: Array[Rect2]) -> Rect2:
	var host := vp.get_global_rect()
	var w := int(host.size.x) / STEP
	var h := int(host.size.y) / STEP
	var up := PackedInt32Array()
	up.resize(w)
	var best := Rect2()
	for y in h:
		for x in w:
			var cell := Rect2(host.position + Vector2(x, y) * STEP, Vector2(STEP, STEP))
			up[x] = 0 if chrome.any(func(r): return r.intersects(cell)) else up[x] + 1
		for x in w:
			var lo := up[x]
			for x1 in range(x, w):
				lo = mini(lo, up[x1])
				if lo == 0:
					break
				var r := Rect2(host.position + Vector2(x, y + 1 - lo) * STEP, Vector2(x1 - x + 1, lo) * STEP)
				if r.get_area() > best.get_area():
					best = r
	return best

## Waits until 2D's deep-zoom tiles have landed and its frame has been the same for half a second: a 2D capture compared
## with a later one must not be taken while the map is still filling in or a hint is up. False if it never settled.
static func settle_2d(probe: Node, vp: Node, limit_s := 60.0) -> bool:
	var t0 := Time.get_ticks_msec()
	var last := PackedByteArray()
	var same := 0
	while Time.get_ticks_msec() - t0 < limit_s * 1000.0:
		await probe.get_tree().create_timer(0.1).timeout
		await RenderingServer.frame_post_draw
		var d := probe.get_viewport().get_texture().get_image().get_data()
		same = same + 1 if d == last and vp.lod_pending() == 0 else 0
		last = d
		if same >= 5:
			return true
	print("2D did not settle in %.0f s (pending %d)" % [limit_s, vp.lod_pending()])
	return false

## Waits until no first-run coach mark is on screen (the phone shows three in turn, 3.6 s each), so a 2D capture is of
## the map, not of a hint that happened to be up for one of two compared frames.
static func wait_no_coach(probe: Node, app: Node, limit_s := 30.0) -> void:
	var marks: Array = load("res://shell/dcc_shell.gd").get_script_constant_map().get("_COACH_MARKS", [])
	var texts: Array = marks.map(func(m): return String(m.get("text", "")))
	var t0 := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t0 < limit_s * 1000.0:
		if not app.find_children("*", "Label", true, false).any(func(l): return l.is_visible_in_tree() and texts.has(l.text)):
			return
		await probe.get_tree().create_timer(0.25).timeout
	print("a coach mark was still up after %.0f s" % limit_s)
