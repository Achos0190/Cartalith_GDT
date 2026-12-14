extends RefCounted
## No `class_name`, deliberately: `view3d.gd` preloads this file (3D-1's reason, `view3d.gd`).

## **3D-5's ray-terrain picker for the Basic tier** (`3D_VIEWPORT_SCOPE.md` §3.10; the leftover "Basic-tier picking,
## `View3D.pick_note()`", built 2026-12-13).
##
## What it does: answers where a ray meets the surface Basic draws (`view3d_terrain.gd`: one 257 x 257 patch over the
## near window and the same patch over the whole world as a sunk, holed backdrop). The surface is evaluated on the CPU
## **exactly as `view3d_terrain.gdshader`'s `vertex()` draws it**, from the very uniforms the GPU was given (read back
## off the two materials, so the two cannot drift): per patch vertex the relief texture sampled at its mip `h_lod`
## (trilinear: two mip levels of the same `Image` the texture was made from, each bilinear with clamp-to-edge), turned
## into metres, minus the backdrop's `sink_m`; in the window's rim, eased to the backdrop's unsunk relief by
## `smoothstep(0, rim, edge distance)`. Between vertices the plane's own triangles, read off the mesh's index array.
## The window is drawn over its whole patch; the backdrop only outside its `hole` (the shader discards inside it), so
## the first hit is the nearer of the two, as the depth test picks.
##
## How: each surface is one box (footprint x its height range) cut by the ray, marched in steps of half a vertex
## spacing in ground distance, and the first step from above to on-or-below is bisected (20 halvings), as
## `view3d_pick.gd` does for the quadtree. Vertex heights are cached per placed pose (`View3DTerrain.pose_serial`).
##
## What it must never do: read the GPU or call the engine (it reads `View3DTerrain`'s CPU images and its materials'
## uniforms only); answer a point where the ray meets no drawn surface (`{}`, never the world's centre); count the
## backdrop inside its hole, where nothing of it is drawn.

## As `view3d_pick.gd`: halvings after a bracket, and the march step in vertex spacings (labelled judgements there).
const BISECT_STEPS := 20
const STEP_VERTICES := 0.5

var _t: Object = null
var _serial := -1
## Per surface ("win", "back"): {img_levels: Array of [w, h, PackedFloat32Array], ...uniforms, heights cache}.
var _s := {}
## True when the plane's quads are split along the (i+1, j)-(i, j+1) diagonal, false along (i, j)-(i+1, j+1); read off
## the mesh's index array once.
var _anti := true

## `terrain` is a `view3d_terrain.gd` instance (its `_win`, `_back`, materials, `_mesh` and `last_cam` are read).
func _init(terrain: Object) -> void:
	_t = terrain
	_anti = _read_diagonal(terrain._mesh)

## Which diagonal the plane's quads are split along: the first triangle's three corners either hold both ends of the
## (0,0)-(1,1) diagonal (then it is that one) or not (the other).
static func _read_diagonal(mesh: Mesh) -> bool:
	var arr: Array = mesh.get_mesh_arrays()
	var v: PackedVector3Array = arr[Mesh.ARRAY_VERTEX]
	var idx: PackedInt32Array = arr[Mesh.ARRAY_INDEX]
	var tri := [v[idx[0]], v[idx[1]], v[idx[2]]]
	var lo := Vector2(minf(minf(tri[0].x, tri[1].x), tri[2].x), minf(minf(tri[0].z, tri[1].z), tri[2].z))
	var hi := Vector2(maxf(maxf(tri[0].x, tri[1].x), tri[2].x), maxf(maxf(tri[0].z, tri[1].z), tri[2].z))
	var has_lo := false
	var has_hi := false
	for p in tri:
		has_lo = has_lo or (is_equal_approx(p.x, lo.x) and is_equal_approx(p.z, lo.y))
		has_hi = has_hi or (is_equal_approx(p.x, hi.x) and is_equal_approx(p.z, hi.y))
	return not (has_lo and has_hi)

## An `Image` with mipmaps as its levels' float arrays, `[w, h, data]` each (Godot halves each side, never below 1).
static func _levels(img: Image) -> Array:
	var out: Array = []
	var data := img.get_data()
	var w := img.get_width()
	var h := img.get_height()
	for i in img.get_mipmap_count() + 1:
		var off := img.get_mipmap_offset(i)
		out.append([w, h, data.slice(off, off + w * h * 4).to_float32_array()])
		w = maxi(1, w >> 1)
		h = maxi(1, h >> 1)
	return out

## `textureLod` with trilinear filtering and clamp-to-edge at uv `uv` and level `lod`.
static func _sample(lv: Array, uv: Vector2, lod: float) -> float:
	var top := lv.size() - 1
	lod = clampf(lod, 0.0, float(top))
	var l0 := int(floor(lod))
	var l1 := mini(l0 + 1, top)
	var a := _bilinear(lv[l0], uv)
	return a if l1 == l0 else lerpf(a, _bilinear(lv[l1], uv), lod - float(l0))

static func _bilinear(l: Array, uv: Vector2) -> float:
	var w: int = l[0]
	var h: int = l[1]
	var g: PackedFloat32Array = l[2]
	var x := uv.x * float(w) - 0.5
	var y := uv.y * float(h) - 0.5
	var x0 := floori(x)
	var y0 := floori(y)
	var fx := x - float(x0)
	var fy := y - float(y0)
	var xa := clampi(x0, 0, w - 1)
	var xb := clampi(x0 + 1, 0, w - 1)
	var ya := clampi(y0, 0, h - 1)
	var yb := clampi(y0 + 1, 0, h - 1)
	return lerpf(lerpf(g[ya * w + xa], g[ya * w + xb], fx), lerpf(g[yb * w + xa], g[yb * w + xb], fx), fy)

## A uniform's value as the shader sees it: the material's own if it was ever set, else the shader's declared default.
## `get_shader_parameter` returns null for a uniform never set (the window's `sink_m` is one), and `float(null)` stopped
## the picker (measured 2026-12-13, the drive's leg BB).
static func _param(mat: ShaderMaterial, name: String) -> Variant:
	var v = mat.get_shader_parameter(name)
	return v if v != null else RenderingServer.shader_get_parameter_default(mat.shader.get_rid(), name)

## Rebuilds the surfaces when the terrain placed a new pose or swapped a window since the last call.
func _sync() -> void:
	if _serial == int(_t.pose_serial) and not _s.is_empty():
		return
	_serial = int(_t.pose_serial)
	var old := _s
	_s = {}
	var cm: float = _t.cell_m()
	for name in ["back", "win"]:
		var f: Dictionary = _t._back if name == "back" else _t._win
		if f.is_empty():
			continue
		var mat: ShaderMaterial = _t._back_mat if name == "back" else _t._win_mat
		var img: Image = f["himg"]
		## Mip levels are made once per image; a pose change only clears the vertex cache.
		var same: bool = old.has(name) and old[name]["img"] == img
		var lv: Array = old[name]["lv"] if same else _levels(img)
		var e := {"img": img, "lv": lv, "x0": float(f["x0"]) * cm, "z0": float(f["y0"]) * cm,
			"w": float(f["w"]) * cm, "d": float(f["h"]) * cm,
			"hx": _param(mat, "h_xform"), "lod": float(_param(mat, "h_lod")),
			"sink": float(_param(mat, "sink_m")), "rim": float(_param(mat, "rim")),
			"hole": _param(mat, "hole"), "heights": {}}
		if name == "win":
			e["fx"] = _param(mat, "hf_xform")
			e["flod"] = float(_param(mat, "hf_lod"))
		## The box's height range: every drawn vertex is a mix of the two reliefs' values in metres, so it lies inside
		## their combined [min, max] (minus the sink below).
		## Each image's own range is scanned once (a window's relief is about a million texels).
		var r: Vector2 = old[name]["own"] if same else _range(lv[0][2])
		e["own"] = r
		if name == "win" and _s.has("back"):
			var rb: Vector2 = _s["back"]["own"]
			r = Vector2(minf(r.x, rb.x), maxf(r.y, rb.y))
		e["ylo"] = _t.metres(r.x) - float(e["sink"]) - 1.0
		e["yhi"] = _t.metres(r.y) + 1.0
		_s[name] = e

static func _range(g: PackedFloat32Array) -> Vector2:
	var lo := INF
	var hi := -INF
	for v in g:
		lo = minf(lo, v)
		hi = maxf(hi, v)
	return Vector2(lo, hi)

## Vertex (i, j) of surface `e` in metres above the datum: the shader's `vertex()`.
func _vertex(name: String, e: Dictionary, i: int, j: int) -> float:
	var hc: Dictionary = e["heights"]
	var k := j * 1000 + i
	if hc.has(k):
		return hc[k]
	var n: int = _t.PATCH_VERTS
	var p := Vector2(float(i) / float(n - 1), float(j) / float(n - 1))
	var hx: Vector4 = e["hx"]
	var y: float = _t.metres(_sample(e["lv"], p * Vector2(hx.x, hx.y) + Vector2(hx.z, hx.w), float(e["lod"]))) - float(e["sink"])
	if name == "win" and float(e["rim"]) > 0.0 and _s.has("back"):
		var dd := Vector2(minf(p.x, 1.0 - p.x), minf(p.y, 1.0 - p.y))
		var ee := smoothstep(0.0, float(e["rim"]), minf(dd.x, dd.y))
		var fx: Vector4 = e["fx"]
		var yf: float = _t.metres(_sample(_s["back"]["lv"], p * Vector2(fx.x, fx.y) + Vector2(fx.z, fx.w), float(e["flod"])))
		y = lerpf(yf, y, ee)
	hc[k] = y
	return y

## The drawn surface of `e` at (`x`, `z`) metres, through the plane's triangle there.
func _surface(name: String, e: Dictionary, x: float, z: float) -> float:
	var n: int = _t.PATCH_VERTS
	var u := clampf((x - float(e["x0"])) / float(e["w"]), 0.0, 1.0) * float(n - 1)
	var v := clampf((z - float(e["z0"])) / float(e["d"]), 0.0, 1.0) * float(n - 1)
	var i := mini(int(u), n - 2)
	var j := mini(int(v), n - 2)
	var fu := u - float(i)
	var fv := v - float(j)
	if _anti:
		if fu + fv <= 1.0:
			var h00 := _vertex(name, e, i, j)
			return h00 + fu * (_vertex(name, e, i + 1, j) - h00) + fv * (_vertex(name, e, i, j + 1) - h00)
		var h11 := _vertex(name, e, i + 1, j + 1)
		return h11 + (1.0 - fu) * (_vertex(name, e, i, j + 1) - h11) + (1.0 - fv) * (_vertex(name, e, i + 1, j) - h11)
	if fu >= fv:
		var a := _vertex(name, e, i, j)
		var b := _vertex(name, e, i + 1, j)
		var c := _vertex(name, e, i + 1, j + 1)
		return a + fu * (b - a) + fv * (c - b)
	var a2 := _vertex(name, e, i, j)
	var c2 := _vertex(name, e, i + 1, j + 1)
	var d2 := _vertex(name, e, i, j + 1)
	return a2 + fv * (d2 - a2) + fu * (c2 - d2)

## Whether (`x`, `z`) is inside the backdrop's discarded hole (patch coordinates, `hole.x <= hole.z` when there is one).
func _in_hole(e: Dictionary, x: float, z: float) -> bool:
	var h: Vector4 = e["hole"]
	if h.x > h.z:
		return false
	var px := (x - float(e["x0"])) / float(e["w"])
	var pz := (z - float(e["z0"])) / float(e["d"])
	return px > h.x and px < h.z and pz > h.y and pz < h.w

## `o` (x, y, z metres, world) and unit `d`: `{t, x, y, z}` of the first drawn surface on the ray, or `{}`.
func pick(o: Array, d: Vector3) -> Dictionary:
	if _t == null or _t._back.is_empty():
		return {}
	_sync()
	var best := {}
	for name in _s:
		var h := _march(name, _s[name], o, d)
		if not h.is_empty() and (best.is_empty() or float(h["t"]) < float(best["t"])):
			best = h
	return best

## The drawn surface's height at (`x`, `z`) metres: the window where it covers the point, else the backdrop outside its
## hole; NAN off the world.
func height_at(x: float, z: float) -> float:
	_sync()
	for name in ["win", "back"]:
		if not _s.has(name):
			continue
		var e: Dictionary = _s[name]
		if x < float(e["x0"]) or x > float(e["x0"]) + float(e["w"]) or z < float(e["z0"]) or z > float(e["z0"]) + float(e["d"]):
			continue
		if name == "back" and _in_hole(e, x, z):
			continue
		return _surface(name, e, x, z)
	return NAN

func _march(name: String, e: Dictionary, o: Array, d: Vector3) -> Dictionary:
	## The box: footprint x [ylo, yhi].
	var lo := [float(e["x0"]), float(e["ylo"]), float(e["z0"])]
	var hi := [float(e["x0"]) + float(e["w"]), float(e["yhi"]), float(e["z0"]) + float(e["d"])]
	var dv := [d.x, d.y, d.z]
	var t0 := 0.0
	var t1 := INF
	for a in 3:
		if absf(dv[a]) < 1e-12:
			if float(o[a]) < lo[a] or float(o[a]) > hi[a]:
				return {}
			continue
		var ta: float = (lo[a] - float(o[a])) / dv[a]
		var tb: float = (hi[a] - float(o[a])) / dv[a]
		t0 = maxf(t0, minf(ta, tb))
		t1 = minf(t1, maxf(ta, tb))
	if t0 > t1:
		return {}
	var n: int = _t.PATCH_VERTS
	var spacing := minf(float(e["w"]), float(e["d"])) / float(n - 1)
	var hs := sqrt(d.x * d.x + d.z * d.z)
	var step := t1 - t0
	if hs > 1e-9:
		step = minf(STEP_VERTICES * spacing / hs, step)
	step = maxf(step, 1e-6)
	var t := t0
	var g := _gap(name, e, o, d, t)
	if g <= 0.0 and not is_nan(g):
		return _at(o, d, t)
	while t < t1:
		var tn := minf(t + step, t1)
		var gn := _gap(name, e, o, d, tn)
		if not is_nan(gn) and gn <= 0.0:
			var a := t
			var b := tn
			for _i in BISECT_STEPS:
				var mid := 0.5 * (a + b)
				var gm := _gap(name, e, o, d, mid)
				if not is_nan(gm) and gm <= 0.0:
					b = mid
				else:
					a = mid
			return _at(o, d, b)
		t = tn
	return {}

## Ray height minus surface height at `t`; NAN inside the backdrop's hole (nothing of it is drawn there).
func _gap(name: String, e: Dictionary, o: Array, d: Vector3, t: float) -> float:
	var x := float(o[0]) + d.x * t
	var z := float(o[2]) + d.z * t
	if name == "back" and _in_hole(e, x, z):
		return NAN
	return (float(o[1]) + d.y * t) - _surface(name, e, x, z)

func _at(o: Array, d: Vector3, t: float) -> Dictionary:
	return {"t": t, "x": float(o[0]) + d.x * t, "y": float(o[1]) + d.y * t, "z": float(o[2]) + d.z * t}
