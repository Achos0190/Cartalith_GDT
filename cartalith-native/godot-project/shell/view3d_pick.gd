extends RefCounted
## No `class_name`, deliberately: `view3d.gd` preloads this file, so it works in a tree whose `.godot` class cache
## predates 3D-5 (3D-1's reason, `view3d.gd`).

## **3D-5's ray-terrain picker for the quadtree tiers** (`3D_VIEWPORT_SCOPE.md` §3.10; milestone 3D-5, bar B8).
##
## What it does: answers "where does this ray meet the surface that is on screen", in map metres. The surface is
## evaluated on the CPU **exactly as `view3d_quadtree.gdshader`'s `vertex()` draws it**: per patch vertex, the level
## `L_3d` from the camera distance (`level_at`), the level `j = round(L)` clamped to the node and two above it, the
## two tile heights mixed by `smoothstep(L - j + 0.5)`, then `metres()`; and between vertices the patch's own triangles
## (`View3DQuadtree.make_patch`: `a, a+1, a+n` and `a+1, a+n+1, a+n`). A pick therefore lands on the drawn surface, not
## on the raw field, so a ridge drawn from a coarse parent tile is picked where it is drawn. The camera pose is the one
## the frame on screen was written with (`View3DQuadtree.last_cam`), never a later input's.
##
## How: the drawn nodes' boxes (footprint x the metres of their own and two parents' height range, which every drawn
## vertex lies inside, being a convex mix of those tiles) are cut by the ray and walked front to back; inside a node
## the ray is marched in steps of half a vertex spacing in ground distance, and the first step that goes from above the
## surface to on or below it is bisected (20 halvings, far below 0.1 cell, the scope's bar). Vertex heights are cached
## per camera pose (`pose_serial`): a drag of picks at one pose evaluates each vertex once.
##
## What it must never do:
## - treat a **skirt** (§3.5) as surface: it hangs below the surface only to hide gaps. A ray that meets one enters the
##   node's box through its side, under the surface, and hits at the node's edge, where the skirt is drawn;
## - read the GPU (a whole-frame readback stalls under Compatibility, §3.10) or call the engine: it reads only the
##   quadtree's CPU copies (`_tiles[...]["geo"]`, the level-0 relief `_ref_pyr`, the boost `_boost_pyr`);
## - answer a plausible point when it has none: no drawn node on the ray is `{}`, never the world's centre.
##
## Known limit (labelled, measured by `tools/view3d_pick_drive.gd`): a ray that enters and leaves a single vertex
## spike inside one half-spacing step is missed; the surface is piecewise linear over a vertex grid, so this needs a
## ray tangent to a one-vertex peak.

## Bisection halvings once a step has bracketed the surface: the step is at most half a vertex spacing, so 20 halvings
## leave under a millionth of it (the scope asks for 0.1 cell).
const BISECT_STEPS := 20
## The march's step as a fraction of one vertex spacing in ground distance (labelled judgement: half, so a ray crosses
## at most a few triangles per step and each triangle's linear piece changes sign at most once).
const STEP_VERTICES := 0.5

var _q: Object = null
var _serial := -1
## Vertex heights by node: Vector3i -> PackedFloat64Array(n * n), NAN where not yet evaluated.
var _heights := {}
## Per drawn node: [key, x0, z0, width, depth, y_lo, y_hi], rebuilt per pose.
var _boxes: Array = []

## `quadtree` is a `view3d_quadtree.gd` instance (its `drawn`, `_tiles`, `last_cam` and friends are read).
func _init(quadtree: Object) -> void:
	_q = quadtree

## Drops the caches when the quadtree wrote a new pose or world since the last call.
func _sync() -> void:
	if _serial == int(_q.pose_serial) and not _boxes.is_empty():
		return
	_serial = int(_q.pose_serial)
	_heights = {}
	_boxes = []
	for key in _q.drawn:
		var f: Vector4 = _q._foot(key)
		var r: Vector2 = _q._range(key)
		## The box reaches down by the node's skirt (`update()`'s own figure), so a ray that meets the skirt, which the
		## GPU draws, enters the box below the surface and hits at the node's edge, as the pixel shows it.
		var skirt: float = _q.SKIRT_WIDTH_FRACTION * maxf(f.z, f.w) + _q.metres(r.y) - _q.metres(r.x)
		_boxes.append([key, f.x, f.y, f.z, f.w, _q.metres(r.x) - maxf(skirt, 1.0), _q.metres(r.y)])

## `ray`: origin `o` (x, y, z metres, world) and unit direction `d`. Returns `{t, x, y, z}` (metres along the ray and the
## surface point), or `{}` when the ray meets no drawn node.
func pick(o: Array, d: Vector3) -> Dictionary:
	if _q == null or _q.drawn.is_empty() or _q.last_f_px <= 0.0:
		return {}
	_sync()
	var cands: Array = []
	for b in _boxes:
		var span := _slab(o, d, b)
		if span.x <= span.y:
			cands.append([span.x, span.y, b])
	cands.sort_custom(func(a, c): return a[0] < c[0])
	var best := {}
	for c in cands:
		if not best.is_empty() and float(c[0]) > float(best["t"]):
			break
		var h := _march(o, d, c[2], float(c[0]), float(c[1]))
		if not h.is_empty() and (best.is_empty() or float(h["t"]) < float(best["t"])):
			best = h
	return best

## The drawn surface's height in metres at (`x`, `z`), or NAN when no drawn node covers the point (outside the frame's
## view or the world). The marks the measure tool draws use it to sit on the surface.
func height_at(x: float, z: float) -> float:
	_sync()
	for b in _boxes:
		var key: Vector3i = b[0]
		if x >= float(b[1]) and x <= float(b[1]) + float(b[3]) and z >= float(b[2]) and z <= float(b[2]) + float(b[4]):
			return _surface(key, b, x, z)
	return NAN

## The ray's parameter interval inside a node's box, as (t_in, t_out) with t_in >= 0; t_in > t_out when it misses.
func _slab(o: Array, d: Vector3, b: Array) -> Vector2:
	var t0 := 0.0
	var t1 := INF
	var lo := [float(b[1]), float(b[5]), float(b[2])]
	var hi := [float(b[1]) + float(b[3]), float(b[6]), float(b[2]) + float(b[4])]
	var dv := [d.x, d.y, d.z]
	for a in 3:
		if absf(dv[a]) < 1e-12:
			if float(o[a]) < lo[a] or float(o[a]) > hi[a]:
				return Vector2(1.0, 0.0)
			continue
		var ta: float = (lo[a] - float(o[a])) / dv[a]
		var tb: float = (hi[a] - float(o[a])) / dv[a]
		t0 = maxf(t0, minf(ta, tb))
		t1 = minf(t1, maxf(ta, tb))
	return Vector2(t0, t1)

## Marches one node's segment [t0, t1]. A ray already on or under the surface at t0 hits there (it entered through the
## node's side: the world's edge, which the skirt hangs from).
func _march(o: Array, d: Vector3, b: Array, t0: float, t1: float) -> Dictionary:
	var key: Vector3i = b[0]
	var n: int = _q._n
	var spacing := minf(float(b[3]), float(b[4])) / float(n - 1)
	var hspeed := sqrt(d.x * d.x + d.z * d.z)
	var step := t1 - t0
	if hspeed > 1e-9:
		step = minf(STEP_VERTICES * spacing / hspeed, step)
	step = maxf(step, 1e-6)
	var t := t0
	var g := _gap(o, d, b, key, t)
	if g <= 0.0:
		return _at(o, d, t)
	while t < t1:
		var tn := minf(t + step, t1)
		var gn := _gap(o, d, b, key, tn)
		if gn <= 0.0:
			var lo := t
			var hi := tn
			for _i in BISECT_STEPS:
				var mid := 0.5 * (lo + hi)
				if _gap(o, d, b, key, mid) <= 0.0:
					hi = mid
				else:
					lo = mid
			return _at(o, d, hi)
		t = tn
	return {}

func _at(o: Array, d: Vector3, t: float) -> Dictionary:
	return {"t": t, "x": float(o[0]) + d.x * t, "y": float(o[1]) + d.y * t, "z": float(o[2]) + d.z * t}

## The ray's height minus the surface's at parameter `t`: positive above, zero or negative on or under.
func _gap(o: Array, d: Vector3, b: Array, key: Vector3i, t: float) -> float:
	var x := float(o[0]) + d.x * t
	var z := float(o[2]) + d.z * t
	return (float(o[1]) + d.y * t) - _surface(key, b, x, z)

## The drawn surface at (`x`, `z`) inside node `key`: the patch's triangle there, its three vertices' shader heights.
func _surface(key: Vector3i, b: Array, x: float, z: float) -> float:
	var n: int = _q._n
	var u := clampf((x - float(b[1])) / float(b[3]), 0.0, 1.0) * float(n - 1)
	var v := clampf((z - float(b[2])) / float(b[4]), 0.0, 1.0) * float(n - 1)
	var i := mini(int(u), n - 2)
	var j := mini(int(v), n - 2)
	var fu := u - float(i)
	var fv := v - float(j)
	if fu + fv <= 1.0:
		var h00 := _vertex(key, i, j)
		return h00 + fu * (_vertex(key, i + 1, j) - h00) + fv * (_vertex(key, i, j + 1) - h00)
	var h11 := _vertex(key, i + 1, j + 1)
	return h11 + (1.0 - fu) * (_vertex(key, i, j + 1) - h11) + (1.0 - fv) * (_vertex(key, i + 1, j) - h11)

## Vertex (`i`, `j`) of node `key`: `view3d_quadtree.gdshader::vertex()` on the CPU, in metres above the datum (the
## shader's is camera-relative; the camera's height cancels against the ray's).
func _vertex(key: Vector3i, i: int, j: int) -> float:
	var n: int = _q._n
	var arr: PackedFloat64Array
	if _heights.has(key):
		arr = _heights[key]
	else:
		arr = PackedFloat64Array()
		arr.resize(n * n)
		arr.fill(NAN)
		_heights[key] = arr
	var cached := arr[j * n + i]
	if not is_nan(cached):
		return cached
	var f: Vector4 = _q._foot(key)
	var pu := float(i) / float(n - 1)
	var pv := float(j) / float(n - 1)
	var x := f.x + f.z * pu
	var z := f.y + f.w * pv
	var cam: Array = _q.last_cam
	var gw: float = float(_q._gw)
	var cell: float = _q._cell_m
	var ix := x / (float(_q._gw - 1) * cell)
	var iz := z / (float(_q._gh - 1) * cell)
	## `level_at`: the distance's height is the level-0 relief's, not the drawn surface's.
	var yr: float = _q.metres(_sample_ref(ix, iz)) - float(cam[1])
	var ppc: float = _q.last_ortho_ppc
	if ppc <= 0.0:
		var rx: float = x - float(cam[0])
		var rz: float = z - float(cam[2])
		ppc = cell * _q.last_f_px / maxf(cell, sqrt(rx * rx + yr * yr + rz * rz))
	var lam := log(maxf(1.0, gw * maxf(0.01, ppc) / 256.0)) / log(2.0)
	if _q._boost_live() and _q._boost_n > 0:
		lam += smoothstep(0.0, 1.0, log(ppc / _q._ppc_entry) / log(2.0)) * clampf(_sample_boost(ix, iz), 0.0, 1.0)
	var k: int = key.x
	var have := mini(k, 2)
	var jl := clampf(floorf(lam + 0.5), float(maxi(k - have, 0)), float(k))
	var m := k - int(jl)
	var w := smoothstep(0.0, 1.0, lam - jl + 0.5)
	var hj := _geo(key, pu, pv, m)
	var hp := _geo(key, pu, pv, m + 1) if (jl > 0.0 and m < have) else hj
	var y: float = _q.metres(hp * (1.0 - w) + hj * w)
	arr[j * n + i] = y
	return y

## The tile `m` levels above `key`, sampled at the node's patch coordinate (`u`, `v`): the shader's `geo_at` (`up()` and
## the bilinear `geo` lookup, texel (i, j) at patch vertex (i, j)).
func _geo(key: Vector3i, u: float, v: float, m: int) -> float:
	if m >= 1:
		u = (u + float(key.y & 1)) * 0.5
		v = (v + float(key.z & 1)) * 0.5
	if m >= 2:
		u = (u + float((key.y >> 1) & 1)) * 0.5
		v = (v + float((key.z >> 1) & 1)) * 0.5
	var g: PackedFloat32Array = _q._tiles[Vector3i(key.x - m, key.y >> m, key.z >> m)]["geo"]
	var n: int = _q._n
	return _bilinear(g, n, n, u * float(n - 1), v * float(n - 1))

## Bilinear read at texel coordinates (`x`, `y`), clamped to the grid, like a `filter_linear` sampler.
static func _bilinear(g: PackedFloat32Array, w: int, h: int, x: float, y: float) -> float:
	x = clampf(x, 0.0, float(w - 1))
	y = clampf(y, 0.0, float(h - 1))
	var x0 := mini(int(x), w - 1)
	var y0 := mini(int(y), h - 1)
	var x1 := mini(x0 + 1, w - 1)
	var y1 := mini(y0 + 1, h - 1)
	var fx := x - float(x0)
	var fy := y - float(y0)
	var a := lerpf(g[y0 * w + x0], g[y0 * w + x1], fx)
	var c := lerpf(g[y1 * w + x0], g[y1 * w + x1], fx)
	return lerpf(a, c, fy)

## The level-0 relief at index-space (`ix`, `iz`) in [0, 1]: the shader's `texture(ref_h, ...)`.
func _sample_ref(ix: float, iz: float) -> float:
	var l0: Dictionary = _q._ref_pyr[0]
	var w: int = l0["w"]
	var h: int = l0["h"]
	return _bilinear(l0["lo"], w, h, clampf(ix, 0.0, 1.0) * float(w - 1), clampf(iz, 0.0, 1.0) * float(h - 1))

## The EF-9.4 boost at index-space (`ix`, `iz`): the shader's `boost_at` (texel centres at p = u * n - 0.5).
func _sample_boost(ix: float, iz: float) -> float:
	var l0: Dictionary = _q._boost_pyr[0]
	var w: int = l0["w"]
	var h: int = l0["h"]
	var g: PackedFloat32Array = l0["lo"]
	var n: int = _q._boost_n
	var px := ix * float(n) - 0.5
	var pz := iz * float(n) - 0.5
	var x0 := floori(px)
	var z0 := floori(pz)
	var fx := px - float(x0)
	var fz := pz - float(z0)
	var xa := clampi(x0, 0, w - 1)
	var xb := clampi(x0 + 1, 0, w - 1)
	var za := clampi(z0, 0, h - 1)
	var zb := clampi(z0 + 1, 0, h - 1)
	return lerpf(lerpf(g[za * w + xa], g[za * w + xb], fx), lerpf(g[zb * w + xa], g[zb * w + xb], fx), fz)
