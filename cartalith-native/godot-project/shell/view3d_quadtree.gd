extends Node3D
## No `class_name`, deliberately: `view3d.gd` preloads this file (3D-1's reason).

## **3D-3's terrain: the Standard and Full tiers' quadtree**
## (`3D_VIEWPORT_SCOPE.md` §5, milestone 3D-3; §3.2, §3.3, §3.5, §3.12, §3.13).
##
## What it draws: the pyramid's own tiles as a CDLOD quadtree. A node is a
## pyramid tile `(z, col, row)`; every drawn node is one instance of one shared
## `N x N` patch in ONE `MultiMesh` (one draw call), N from the gate's
## workload table (`View3DGate.WORKLOADS`: 33 phone, 65 desktop Standard, 129
## Full). Each node's tile colour, relief and vertex grid come from the LOD
## worker (`WorldGen.view3d_request_tile` / `view3d_take_ready`, §3.13: "requests
## go to `lod_worker`"), so a level change never synthesises on this thread.
##
## How a node is chosen (§3.3, §3.13): from the root down, a node is skipped
## when its box (footprint x the relief range of its own and its two parents'
## tiles) is outside the camera's frustum; it is split when the largest `L_3d`
## anywhere in it reaches `z + 0.5` (CDLOD's range condition, with EF-9's
## boost bounded by the boost field's maximum over the node) and all four
## children are resident; otherwise it is drawn, and its missing children are
## asked for. Children are asked for already when `L_3d` comes within
## `PREFETCH_LEVELS` of the split (§3.13 step 2). The resident children of a
## node that will split are kept; prefetched ones give way to them, and a
## still view asks for nothing once settled (2026-12-15). A node is never drawn
## without its tile, and its parent and grandparent tiles are resident by
## construction (they are on its path from the root): that is LOD-D3's parent
## fallback, carried to 3D.
##
## The light (3D-4, §3.4): the drape is the 2D tile, already shaded by the
## look's sun, so it is drawn as is while the 3D sun is the map's; a LIGHT
## azimuth set in 3D relights it (`set_light_az`, the shader's header says how).
##
## Zoom gains detail at every level (Ruling CI item 1): `L_3d` rises as the
## camera comes down, so nodes split level by level down to the deepest level
## the engine and the quality tier allow (`view3d_world()`'s `max_level`, the
## two caps 2D applies).
##
## Memory (§3.12): one `Texture2DArray` of colour tiles, one of vertex grids
## and (3D-4) one of shading heights for the light's normals (RF, as large as
## the colour tile's mip 0: 256 KiB a layer at 256²) and one of the 2D water
## classes (R8, 64 KiB a layer),
## `View3DGate.layers_for(...)` layers each, allocated once per `bind`; a tile out of use for
## `PARK_FRAMES` is the first evicted, and a tile in use this frame (every
## drawn node and its ancestors) never is.
##
## What it must never do:
## - change anything 2D draws: it reads tiles through the 3D-only worker queue
##   and writes no world state;
## - call the engine while a generate holds `WorldGen` (`readable`);
## - draw a node whose tile is not resident, or evict a tile a drawn node reads.

const QShader := preload("res://shell/view3d_quadtree.gdshader")
const View3DGate := preload("res://shell/view3d_gate.gd")

## How far below a split `L_3d` asks for the children already (§3.13 step 2,
## §8.5's `PREFETCH_LEVELS`), in levels.
const PREFETCH_LEVELS := 0.25
## Frames a tile may sit unused before it is the first evicted (§3.13 step 3's
## park time). A labelled judgement: about two seconds at 60 Hz.
const PARK_FRAMES := 120
## Finished tiles uploaded per frame, at most, and the upload time after which
## no further one is started this frame (labelled judgements: one tile's
## mipmaps and two layer uploads cost about a millisecond here).
const TAKE_PER_FRAME := 4
## Frames after which a tile asked for and never landed is forgotten, so it can
## be asked again and stops holding room (the worker drops a job silently when
## the engine refuses a tile or the generation moved). A labelled judgement:
## about five seconds at 60 Hz, far beyond one tile's synthesis here.
const ASK_EXPIRE_FRAMES := 300
const UPLOAD_BUDGET_MS := 4.0
## Skirt depth, as a fraction of the node's ground width, added to the node's
## own relief range (labelled judgement: §3.5 sizes the skirt by the node's
## relief bound; the width term keeps a fin on flat ground).
const SKIRT_WIDTH_FRACTION := 0.02
## The drape's mip bias (shader `drape_bias`). A labelled judgement: a tile is
## drawn between 0.71 and 1.41 screen px per texel inside its band, so an
## unbiased trilinear lookup would blur the half where it is minified; -0.5
## keeps top-down at mip 0, as 2D's unmipped sprites draw.
const DRAPE_BIAS := -0.5
## §2.5 detail's bounds on the patch's vertices per side (labelled judgements): 129 is the largest patch the gate has
## timed (Full's, `View3DGate.WORKLOADS`), so Ultra never asks a device for a workload no tier was measured at; 17 keeps
## at least 16 steps a node, so a coarse patch still bends over a tile's relief.
const DETAIL_MAX_VERTS := 129
const DETAIL_MIN_VERTS := 17

var _wg: Object = null
var _readable := Callable()
## The tier's workload key in `View3DGate.WORKLOADS`.
var _tier_key := "standard_desktop"
var _n := 65
var _cap_nodes := 512
var _cap_layers := 256

## The world, from `view3d_world()` ({} until a snapshot is live).
var _world := {}
var _gw := 0
var _gh := 0
var _cell_m := 0.0
var _sea := 0.42
var _peak := 4000.0
var _max_level := 0
var _exag := 1.0
## Tile dimensions, from the first tile (every tile of one world has them).
var _tw := 0
var _th := 0
## B7 (2026-12-15): the shading heights' border on each side of the core, in pixels (`TileRelief::shade_pad`, read off the
## `shade` image as `(its width - the colour tile's) / 2`). 0 only before the first tile.
var _sp := 0

## Resident tiles: Vector3i(z, c, r) -> {layer, geo: PackedFloat32Array,
## gmin, gmax, used}.
var _tiles := {}
var _free_layers: Array[int] = []
var _geo_arr: Texture2DArray = null
var _col_arr: Texture2DArray = null
## 3D-4: each tile's shading heights (RF: the heights its colour was lit from), for the relight's normals (shader `hgt`).
## Since 2026-12-15 (B7) each layer is the colour tile plus `_sp` pixels of the neighbouring ground on every side, so the
## meso normal at a tile edge reads both sides of the edge as the 2D tile's light did.
var _hgt_arr: Texture2DArray = null
## 3D-4: each tile's 2D water classes (R8: 0 land, 1 sea, 2 lake), so the relight never shades water (shader `wtr`).
var _wtr_arr: Texture2DArray = null
## 3D-4's light. The map's sun (the look's `sun_az_deg` / `sun_alt_deg`, read
## with the world in `_ensure_world()`; `_map_sun_known` false until then) and
## the 3D sun's azimuth when the user set one (`_light_set`); unset, the 3D sun
## is the map's and the drape is drawn unrelit.
var _map_sun_known := false
var _map_az := 0.0
var _map_alt := 0.0
var _light_set := false
var _light_az := 0.0
## Whether the world draws with the Painter rig (`WorldGen.get_npr()["multi_sun"]`), read with the map's sun; the
## relight models it when on (the shader's `light_of`).
var _multi_sun := false
## §2.5's 3D *detail* (`DccSettings.view3d_detail`): 0 Standard, 1 High (the tier's own patch), 2 Ultra. Applied in
## `bind`, which picks the patch's vertices per side from it (`detail_verts`).
var _detail := 1
## Tiles asked of the worker and not yet landed.
var _asked := {}
## The level-0 relief (the distance's height reference) and its min/max
## pyramid: level m holds, per block of 2^m texels, [min, max].
var _ref_img: Image = null
var _ref_pyr: Array = []
## EF-9.4's boost: on, its texture, its max pyramid and the entry px-per-cell.
var _boost_on := false
var _boost_tex: Texture2D = null
var _boost_n := 0
var _boost_key := ""
var _boost_pyr: Array = []
var _ppc_entry := 0.0

var _mm: MultiMesh
var _mmi: MultiMeshInstance3D
var _mat: ShaderMaterial
var _buf := PackedFloat32Array()
var _frame := 0

## The last selection, for the card, the clamp and the probe: drawn node keys
## (Vector3i -> true), how many, and the levels they span.
var drawn := {}
var drawn_count := 0
## 3D-5: the camera pose the last `_write()` drew with, which is the pose of the frame on screen: the camera's world
## position in metres (x east, y up, z south), the focal length in physical px, and the top-down px per cell (0 in
## perspective). `pose_serial` counts the writes, so `view3d_pick.gd` knows when its cached vertex heights are
## stale. The picker evaluates the drawn surface at THIS pose, never at a camera input that arrived after the frame.
var last_cam: Array = [0.0, 0.0, 0.0]
var last_f_px := 0.0
var last_ortho_ppc := 0.0
var pose_serial := 0
var level_min := -1
var level_max := -1
## Tiles uploaded so far, and the last frame's selection time in ms.
var tiles_uploaded := 0
var last_select_ms := 0.0
## Why no terrain is drawn, when none is ("" while it is drawn).
var reason := "no world yet"
## The node-level debug view (§5): 0 off, 1 tint by level, 2 level index,
## 3 skirt fragments in pure green (the probe's skirt-share measure).
var debug_levels := 0

## Creates the shader material and the one `MultiMesh` instance that draws every node in a single call, with shadows off.
## The instance gets a huge custom AABB because the terrain is displaced in the shader and the camera stays at the
## origin, so Godot's own culling would hide it wrongly; culling is this script's job (§3.13). No mesh is set here:
## `bind` sets it for the tier.
func _ready() -> void:
	_mat = ShaderMaterial.new()
	_mat.shader = QShader
	_mm = MultiMesh.new()
	_mm.transform_format = MultiMesh.TRANSFORM_3D
	_mm.use_custom_data = true
	_mmi = MultiMeshInstance3D.new()
	_mmi.multimesh = _mm
	_mmi.material_override = _mat
	_mmi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	## Displacement happens in the shader and the camera stays at the origin;
	## a box this large keeps Godot from culling the MultiMesh. The nodes are
	## culled by this script (§3.13).
	_mmi.custom_aabb = AABB(Vector3(-1e9, -1e6, -1e9), Vector3(2e9, 2e6, 2e9))
	_mmi.visible = false
	add_child(_mmi)

## Binds the engine for the tier `tier_key` (a `View3DGate.WORKLOADS` key
## other than "basic") with `layers` tile layers (`View3DGate.layers_for`).
func bind(wg: Object, readable: Callable, tier_key: String, detail: int, layers: int) -> void:
	_wg = wg
	_readable = readable
	if tier_key != _tier_key or detail != _detail or layers != _cap_layers or _mm.mesh == null:
		_tier_key = tier_key
		_detail = detail
		_n = detail_verts(int(View3DGate.WORKLOADS[tier_key]["n"]), detail)
		_cap_nodes = int(View3DGate.WORKLOADS[tier_key]["instances"])
		_cap_layers = layers
		_mm.instance_count = 0
		_mm.mesh = make_patch(_n)
		_mm.instance_count = _cap_nodes
		_buf.resize(_cap_nodes * 16)
		_geo_arr = null
		_col_arr = null
		_hgt_arr = null
		_wtr_arr = null
	clear("waiting for the first tile")

## Forgets every tile (a new world, a look change, a re-entry), so nothing of
## an old picture is drawn over a new one. The arrays are kept and re-filled.
func clear(why: String) -> void:
	_tiles = {}
	_asked = {}
	_world = {}
	_gw = 0
	_gh = 0
	_cell_m = 0.0
	_ref_img = null
	_ref_pyr = []
	_boost_key = ""
	_boost_pyr = []
	_map_sun_known = false
	_free_layers.clear()
	for i in _cap_layers:
		_free_layers.append(i)
	drawn = {}
	drawn_count = 0
	level_min = -1
	level_max = -1
	reason = why
	if _mmi != null:
		_mmi.visible = false
		_mm.visible_instance_count = 0

## Sets the vertical exaggeration and passes it to the shader at once. The CPU-side height reads (`metres`) use the same
## value, so what is picked is what is drawn.
func set_exaggeration(x: float) -> void:
	_exag = x
	_mat.set_shader_parameter("exag", _exag)

## The vertical exaggeration last set.
func exaggeration() -> float:
	return _exag

## The `View3DGate.WORKLOADS` key this quadtree was bound for ("" before `bind`).
func tier_key() -> String:
	return _tier_key

## The detail `bind` last applied (0 Standard, 1 High, 2 Ultra).
func detail() -> int:
	return _detail

## **§2.5's 3D detail**, the reference's `#v3dDetail` (Standard / High / Ultra, High selected: "raises mesh smoothness
## (heavier)"): the patch's vertices per side for a tier whose own patch is `tier_n` (`View3DGate.WORKLOADS`). High is
## the tier's own patch, the one the gate timed; Standard halves the vertex step's count (a quarter of the vertices);
## Ultra doubles it (four times the vertices), capped at `DETAIL_MAX_VERTS`. The patch keeps `2^k + 1` vertices a side,
## so a coarser patch's vertices sit on a finer one's. Never below `DETAIL_MIN_VERTS`.
static func detail_verts(tier_n: int, detail: int) -> int:
	var steps := tier_n - 1
	if detail <= 0:
		steps /= 2
	elif detail >= 2:
		steps *= 2
	return clampi(steps + 1, DETAIL_MIN_VERTS, DETAIL_MAX_VERTS)

## Vertices per side of the shared patch (N), set by the tier in `bind`.
func patch_verts() -> int:
	return _n

## How many nodes can be drawn at once (the tier's instance capacity).
func node_cap() -> int:
	return _cap_nodes

## How many tile layers (texture-array slices) the quadtree was bound with.
func layer_cap() -> int:
	return _cap_layers

## How many tiles are resident now (arrived from the worker and not freed).
func resident() -> int:
	return _tiles.size()

## True once a world has been learnt (a grid, a metres-per-cell and a reference image). Before that nothing can be
## selected or picked; callers must not treat the zero grid as a real size.
func world_known() -> bool:
	return _gw > 0 and _cell_m > 0.0 and _ref_img != null

## The world grid size in cells as (width, height); (0, 0) until a world is known.
func grid() -> Vector2i:
	return Vector2i(_gw, _gh)

## Metres per grid cell of the known world; 0.0 until a world is known, never a default size.
func cell_m() -> float:
	return _cell_m

## The deepest pyramid level the world supports.
func max_level() -> int:
	return _max_level

## EF-9.4's boost, as the 2D view runs it (`ViewportHost._ef9_enabled()` and
## the 2D LOD entry's px per cell, `view_for_3d()`): the boost field's texture
## comes from the engine, and `ppc_entry` is the 2D view's own entry gate, so
## `L_3d` adds exactly 2D's boost (§3.3).
func set_boost(on: bool, ppc_entry: float) -> void:
	_boost_on = on
	_ppc_entry = ppc_entry

## One N x N unit patch on [0, 1]^2 in x/z (§3.2) plus a skirt (§3.5): every
## border vertex again with y = -1, joined to the border by a strip of quads.
static func make_patch(n: int) -> ArrayMesh:
	var verts := PackedVector3Array()
	for j in n:
		for i in n:
			verts.append(Vector3(float(i) / (n - 1), 0.0, float(j) / (n - 1)))
	var idx := PackedInt32Array()
	for j in n - 1:
		for i in n - 1:
			var a := j * n + i
			idx.append_array(PackedInt32Array([a, a + 1, a + n, a + 1, a + n + 1, a + n]))
	## The border, walked once around, as surface vertex indices.
	var ring: Array[int] = []
	for i in n - 1:
		ring.append(i)
	for j in n - 1:
		ring.append(j * n + n - 1)
	for i in range(n - 1, 0, -1):
		ring.append((n - 1) * n + i)
	for j in range(n - 1, 0, -1):
		ring.append(j * n)
	var base := verts.size()
	for v in ring:
		verts.append(Vector3(verts[v].x, -1.0, verts[v].z))
	var m := ring.size()
	for q in m:
		var a: int = ring[q]
		var b: int = ring[(q + 1) % m]
		var sa := base + q
		var sb := base + (q + 1) % m
		idx.append_array(PackedInt32Array([a, b, sa, b, sb, sa]))
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = verts
	arr[Mesh.ARRAY_INDEX] = idx
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	return mesh

## Triangles per patch: the surface's and the skirt's (the probe pins it).
static func patch_triangles(n: int) -> int:
	return 2 * (n - 1) * (n - 1) + 2 * 4 * (n - 1)

## True when the engine can serve tiles to this quadtree: an engine object, a live readable-gate callable that answers
## true, and the engine's `view3d_request_tile`. Asks the gate each time, because the world can become unreadable (a
## generation) between frames.
func _can_read() -> bool:
	return _wg != null and _readable.is_valid() and bool(_readable.call()) and _wg.has_method("view3d_request_tile")

## Normalised height -> drawn metres, the shader's `metres()`.
func metres(h: float) -> float:
	return maxf((h - _sea) / maxf(1.0 - _sea, 1e-6) * _peak, 0.0) * _exag

# -- the world, the root and the pyramids --------------------------------------

func _ensure_world() -> bool:
	if not _world.is_empty():
		return true
	if not _can_read():
		reason = "the app is busy" if _wg != null else "no world"
		if _wg != null and not _wg.has_method("view3d_request_tile"):
			reason = "not available in this version of the app"
		return false
	## The tile context is built on a worker (LOD-D6); 2 means "building".
	var st: int = _wg.lod_prepare()
	if st == 0:
		reason = "this world cannot be drawn in more detail"
		return false
	if st == 2:
		reason = "preparing tiles"
		return false
	var w: Dictionary = _wg.view3d_world()
	if w.is_empty():
		reason = "preparing tiles"
		return false
	_world = w
	_gw = int(w["gw"])
	_gh = int(w["gh"])
	_cell_m = float(w["cell_m"])
	_sea = float(w["sea_level"])
	_peak = float(w["peak_m"])
	_max_level = int(w["max_level"])
	_mat.set_shader_parameter("sea_level", _sea)
	_mat.set_shader_parameter("peak_m", _peak)
	_mat.set_shader_parameter("exag", _exag)
	_mat.set_shader_parameter("cell_m", _cell_m)
	_mat.set_shader_parameter("gw", float(_gw))
	_mat.set_shader_parameter("grid_n", float(_n))
	_mat.set_shader_parameter("drape_bias", DRAPE_BIAS)
	_mat.set_shader_parameter("world_m", Vector2((_gw - 1) * _cell_m, (_gh - 1) * _cell_m))
	_read_map_light()
	return true

# -- 3D-4: the light -------------------------------------------------------------

## The look's tunables the 2D tile's light reads (`render.rs::land_color` and the tile renderer): the relight needs
## every one, so a missing one leaves it off.
const LIGHT_KEYS := ["sun_az_deg", "sun_alt_deg", "exag", "relief_ambient", "relief_gain", "land_relief_contrast",
	"detail_macro_weight", "detail_meso_weight", "detail_micro_weight", "detail_scale_strength", "tile_meso_match"]

## Reads the look's sun and light curve from the engine (`WorldGen.get_appearance`, the values the 2D tiles were
## shaded with) and passes them to the shader. A key the engine does not report leaves the sun unknown, and the
## relight then stays off: the drape is the 2D picture, never relit against a guessed sun.
func _read_map_light() -> void:
	_map_sun_known = false
	if _wg == null or not _wg.has_method("get_appearance"):
		_apply_light()
		return
	var a: Dictionary = _wg.get_appearance()
	for k in LIGHT_KEYS:
		if not a.has(k):
			_apply_light()
			return
	## The Painter rig (`npr.multi_sun`) changes the light curve the relight must model (the shader's `light_of`), so
	## an engine that cannot say whether it is on leaves the relight off too, as a missing look key does.
	if not _wg.has_method("get_npr") or not (_wg.get_npr() as Dictionary).has("multi_sun"):
		_apply_light()
		return
	_multi_sun = bool(_wg.get_npr()["multi_sun"])
	_map_az = float(a["sun_az_deg"])
	_map_alt = float(a["sun_alt_deg"])
	_map_sun_known = true
	_mat.set_shader_parameter("shade_ex", float(a["exag"]))
	_mat.set_shader_parameter("meso_match", float(a["tile_meso_match"]))
	_mat.set_shader_parameter("l_amb", float(a["relief_ambient"]))
	_mat.set_shader_parameter("l_gain", float(a["relief_gain"]))
	_mat.set_shader_parameter("l_contrast", float(a["land_relief_contrast"]))
	_mat.set_shader_parameter("band_w", Vector3(float(a["detail_macro_weight"]), float(a["detail_meso_weight"]), float(a["detail_micro_weight"])))
	_mat.set_shader_parameter("band_scale_k", float(a["detail_scale_strength"]))
	_apply_light()

## Whether the tiles hold the hillshade as the shader models it: the layer visible, at full opacity, multiplied. False
## when the engine cannot say, or for any other arrangement of the stack: the drape then stays the 2D picture.
func _hillshade_drawn() -> bool:
	if _wg == null or not _wg.has_method("get_layer_stack"):
		return false
	for row: Dictionary in _wg.get_layer_stack():
		if String(row.get("id", "")) == "hillshade":
			return bool(row.get("visible", false)) and float(row.get("opacity", 0.0)) >= 1.0 and String(row.get("blend", "")) == "Multiply"
	return false

## A unit sun vector in the 2D tile's frame (x east, y south, z up) for an azimuth and elevation in degrees:
## `render_biome_tile_rgba_water`'s `(cos alt sin az, -cos alt cos az, sin alt)`.
static func sun_vector(az_deg: float, alt_deg: float) -> Vector3:
	var az := deg_to_rad(az_deg)
	var alt := deg_to_rad(alt_deg)
	return Vector3(cos(alt) * sin(az), -cos(alt) * cos(az), sin(alt))

## Sets the 3D sun's azimuth (degrees, wrapped to 0..360), the LIGHT row's value. The elevation stays the map's.
func set_light_az(az: float) -> void:
	_light_set = true
	_light_az = fposmod(az, 360.0)
	_apply_light()

## Back to the map's own sun: the drape is the 2D picture, unrelit.
func follow_map_light() -> void:
	_light_set = false
	_apply_light()

## The 3D sun's azimuth now: the one set, else the map's. Meaningful only once `map_sun_known()`.
func light_az() -> float:
	return _light_az if _light_set else _map_az

## Whether the look's sun has been read (a world is known and the engine reported it).
func map_sun_known() -> bool:
	return _map_sun_known

## The look's own sun azimuth, the LIGHT row's "map" value. Meaningful only once `map_sun_known()`.
func map_sun_az() -> float:
	return _map_az

## Whether the drape is being relit (a 3D sun that is not the map's). False draws the 2D tiles, their snow through the
## shader's snow shoulder.
func relit() -> bool:
	return _map_sun_known and _light_set and absf(angle_difference(deg_to_rad(_light_az), deg_to_rad(_map_az))) > 1e-4

## Passes both suns and the relight switch to the shader.
func _apply_light() -> void:
	if _mat == null:
		return
	## The shader's snow shoulder undoes the 2D light's clip, so it needs that light known and in the tile.
	_mat.set_shader_parameter("snow_shoulder", 1.0 if _map_sun_known and _hillshade_drawn() else 0.0)
	var on := relit()
	_mat.set_shader_parameter("relight", 1.0 if on else 0.0)
	if _map_sun_known:
		_mat.set_shader_parameter("sun_map", sun_vector(_map_az, _map_alt))
		_mat.set_shader_parameter("sun_3d", sun_vector(light_az(), _map_alt))
		## The Painter rig's two lights per sun: `multi_sun_from_normal`'s fixed 45 and 35 degree altitudes, the second a
		## quarter turn round. Its own altitudes, never the look's `sun_alt_deg` (that function's doc says why).
		_mat.set_shader_parameter("multi_sun", 1.0 if _multi_sun else 0.0)
		_mat.set_shader_parameter("ms_map_a", sun_vector(_map_az, 45.0))
		_mat.set_shader_parameter("ms_map_b", sun_vector(_map_az + 90.0, 35.0))
		_mat.set_shader_parameter("ms_3d_a", sun_vector(light_az(), 45.0))
		_mat.set_shader_parameter("ms_3d_b", sun_vector(light_az() + 90.0, 35.0))

## A min/max pyramid over a `w x h` float grid: level 0 is [v, v] per texel,
## level m+1 the min and max of 2 x 2 blocks of level m (edges clamped). Used
## for the boost field's maximum and the relief reference's range over a node.
static func build_pyramid(data: PackedFloat32Array, w: int, h: int) -> Array:
	var lv: Array = [{"w": w, "h": h, "lo": data, "hi": data}]
	while w > 1 or h > 1:
		var prev: Dictionary = lv[-1]
		var nw := maxi(1, (w + 1) / 2)
		var nh := maxi(1, (h + 1) / 2)
		var lo := PackedFloat32Array()
		var hi := PackedFloat32Array()
		lo.resize(nw * nh)
		hi.resize(nw * nh)
		var plo: PackedFloat32Array = prev["lo"]
		var phi: PackedFloat32Array = prev["hi"]
		for y in nh:
			var y0 := mini(2 * y, h - 1)
			var y1 := mini(2 * y + 1, h - 1)
			for x in nw:
				var x0 := mini(2 * x, w - 1)
				var x1 := mini(2 * x + 1, w - 1)
				lo[y * nw + x] = minf(minf(plo[y0 * w + x0], plo[y0 * w + x1]), minf(plo[y1 * w + x0], plo[y1 * w + x1]))
				hi[y * nw + x] = maxf(maxf(phi[y0 * w + x0], phi[y0 * w + x1]), maxf(phi[y1 * w + x0], phi[y1 * w + x1]))
		lv.append({"w": nw, "h": nh, "lo": lo, "hi": hi})
		w = nw
		h = nh
	return lv

## [min, max] of a pyramid over the texel rectangle [x0, x1] x [y0, y1]
## (inclusive, clamped): read at the level where the rectangle spans at most
## two blocks a side, so a query costs at most nine reads.
static func pyramid_range(pyr: Array, x0: int, y0: int, x1: int, y1: int) -> Vector2:
	if pyr.is_empty():
		return Vector2(0.0, 0.0)
	var w0: int = pyr[0]["w"]
	var h0: int = pyr[0]["h"]
	x0 = clampi(x0, 0, w0 - 1)
	x1 = clampi(x1, x0, w0 - 1)
	y0 = clampi(y0, 0, h0 - 1)
	y1 = clampi(y1, y0, h0 - 1)
	var span := maxi(x1 - x0, y1 - y0) + 1
	var m := 0
	while (1 << (m + 1)) <= span and m + 1 < pyr.size():
		m += 1
	var l: Dictionary = pyr[m]
	var lw: int = l["w"]
	var lh: int = l["h"]
	var lo: PackedFloat32Array = l["lo"]
	var hi: PackedFloat32Array = l["hi"]
	var r := Vector2(INF, -INF)
	for y in range(mini(y0 >> m, lh - 1), mini(y1 >> m, lh - 1) + 1):
		for x in range(mini(x0 >> m, lw - 1), mini(x1 >> m, lw - 1) + 1):
			r.x = minf(r.x, lo[y * lw + x])
			r.y = maxf(r.y, hi[y * lw + x])
	return r

## The boost field's texture and max pyramid, rebuilt when its key moves.
func _sync_boost(bridge: Object) -> void:
	if not _boost_on or bridge == null or not bridge.has_method("lod_ef9_boost"):
		_mat.set_shader_parameter("boost_on", 0.0)
		return
	var info: Dictionary = bridge.lod_ef9_boost()
	if info.is_empty() or bool(info.get("pending", false)) or not bool(info.get("any", false)):
		_mat.set_shader_parameter("boost_on", 0.0)
		return
	var key := String(info.get("key", ""))
	if key != _boost_key or _boost_tex == null:
		_boost_tex = bridge.lod_ef9_boost_texture()
		_boost_n = int(info.get("n", 0))
		_boost_key = key
		_boost_pyr = []
		if _boost_tex != null and _boost_n > 0:
			var img := _boost_tex.get_image()
			if img != null:
				_boost_pyr = build_pyramid(img.get_data().to_float32_array(), img.get_width(), img.get_height())
	var ok := _boost_tex != null and _boost_n > 0 and not _boost_pyr.is_empty() and _ppc_entry > 0.0
	_mat.set_shader_parameter("boost_on", 1.0 if ok else 0.0)
	_mat.set_shader_parameter("boost_tex", _boost_tex)
	_mat.set_shader_parameter("boost_n", _boost_n)
	_mat.set_shader_parameter("ppc_entry", _ppc_entry)

## True when the EF-9.4 boost is on, its pyramid has arrived and the 2D entry gate is positive, so `L_3d` may add the
## boost. Any one missing means no boost, never a guessed one.
func _boost_live() -> bool:
	return _boost_on and not _boost_pyr.is_empty() and _ppc_entry > 0.0

## Allocates the four layer arrays at the tier's capacity, once per tile size
## (kept across `clear()`, so re-entering 3D does not reallocate them).
func _ensure_arrays(cw: int, ch: int, sp: int) -> void:
	if _col_arr != null and _tw == cw and _th == ch and _sp == sp:
		return
	_tw = cw
	_th = ch
	_sp = sp
	var c := Image.create_empty(cw, ch, true, Image.FORMAT_RGBA8)
	var g := Image.create_empty(_n, _n, false, Image.FORMAT_RF)
	var h := Image.create_empty(cw + 2 * sp, ch + 2 * sp, false, Image.FORMAT_RF)
	var wt := Image.create_empty(cw, ch, false, Image.FORMAT_R8)
	var cs: Array[Image] = []
	var gs: Array[Image] = []
	var hs: Array[Image] = []
	var ws: Array[Image] = []
	for i in _cap_layers:
		cs.append(c)
		gs.append(g)
		hs.append(h)
		ws.append(wt)
	_col_arr = Texture2DArray.new()
	_col_arr.create_from_images(cs)
	_geo_arr = Texture2DArray.new()
	_geo_arr.create_from_images(gs)
	_hgt_arr = Texture2DArray.new()
	_hgt_arr.create_from_images(hs)
	_wtr_arr = Texture2DArray.new()
	_wtr_arr.create_from_images(ws)
	_mat.set_shader_parameter("wtr", _wtr_arr)
	_mat.set_shader_parameter("col", _col_arr)
	_mat.set_shader_parameter("geo", _geo_arr)
	_mat.set_shader_parameter("hgt", _hgt_arr)
	_mat.set_shader_parameter("col_px", Vector2(cw, ch))
	_mat.set_shader_parameter("hgt_pad", float(sp))

# -- streaming -------------------------------------------------------------------

## Uploads finished tiles within the frame's budget.
func _drain() -> bool:
	var t0 := Time.get_ticks_usec()
	var got := false
	var ready: Array = _wg.view3d_take_ready(TAKE_PER_FRAME)
	for d in ready:
		var key := Vector3i(int(d["z"]), int(d["col"]), int(d["row"]))
		_asked.erase(key)
		if int(d["grid"]) != _n or _tiles.has(key):
			continue
		var rgba: Image = d["rgba"]
		## Every tile of one world has one size; a different size is only
		## legitimate while nothing is resident (a new world), when the arrays
		## are reallocated for it.
		var shade: Image = d["shade"]
		var sp := (shade.get_width() - rgba.get_width()) / 2
		## The shading border must be the same on both axes and the same for every tile of the world, or the layer
		## cannot hold it: such a tile is not drawn, never drawn with a misread border.
		if sp < 0 or shade.get_height() != rgba.get_height() + 2 * sp:
			reason = "tile %s shade is %d x %d for a %d x %d tile" % [key, shade.get_width(), shade.get_height(), rgba.get_width(), rgba.get_height()]
			continue
		if not _tiles.is_empty() and (rgba.get_width() != _tw or rgba.get_height() != _th or sp != _sp):
			reason = "tile %s is %d x %d (border %d), not %d x %d (border %d)" % [key, rgba.get_width(), rgba.get_height(), sp, _tw, _th, _sp]
			continue
		_ensure_arrays(rgba.get_width(), rgba.get_height(), sp)
		var layer := _alloc_layer()
		if layer < 0:
			continue
		rgba.generate_mipmaps()
		_col_arr.update_layer(rgba, layer)
		var geo: Image = d["geo"]
		_geo_arr.update_layer(geo, layer)
		## The heights the colour was lit from (`shade`), not the flattened geometry heights: the relight's normals.
		_hgt_arr.update_layer(shade, layer)
		_wtr_arr.update_layer(d["water"], layer)
		_tiles[key] = {"layer": layer, "geo": geo.get_data().to_float32_array(),
			"gmin": float(d["geo_min"]), "gmax": float(d["geo_max"]), "used": _frame}
		tiles_uploaded += 1
		got = true
		if key == Vector3i.ZERO:
			_set_ref(d["height"])
			## 3D-4: the root's tile pixels per grid cell, `tile_shade_exag`'s `(w - 1) / bounds_w` at level 0.
			_mat.set_shader_parameter("px_per_cell0", float(rgba.get_width() - 1) / maxf(float(d["tb_w"]), 1e-9))
		if (Time.get_ticks_usec() - t0) / 1000.0 > UPLOAD_BUDGET_MS:
			break
	return got

## The root's full relief becomes the distance reference (shader `ref_h`).
func _set_ref(img: Image) -> void:
	_ref_img = img
	_ref_pyr = build_pyramid(img.get_data().to_float32_array(), img.get_width(), img.get_height())
	_mat.set_shader_parameter("ref_h", ImageTexture.create_from_image(img))
	_mat.set_shader_parameter("ref_px", Vector2(img.get_width(), img.get_height()))

## A free layer, or the least recently used tile's when none is free (the
## oldest first, so a tile parked `PARK_FRAMES` goes before one parked a
## moment). Tiles read this frame or the last (every drawn node and its
## ancestors: the drain runs before this frame's selection) are never taken,
## nor the root. -1 when nothing may be taken (the tile is dropped and asked
## again later).
func _alloc_layer() -> int:
	if not _free_layers.is_empty():
		return _free_layers.pop_back()
	var victim = null
	var oldest := _frame - 1
	for k in _tiles:
		if k == Vector3i.ZERO:
			continue
		var u: int = _tiles[k]["used"]
		if u < oldest:
			oldest = u
			victim = k
	if victim == null:
		return -1
	var layer: int = _tiles[victim]["layer"]
	_tiles.erase(victim)
	return layer

## Requests tile `key` (level, col, row) from the LOD worker unless it is already resident or already asked. Returns
## false only when the worker refused the request, so the caller can retry on a later frame; true
## means "have it or asked for it". Records the frame asked.
func _ask(key: Vector3i) -> bool:
	if _tiles.has(key) or _asked.has(key):
		return true
	if not _wg.view3d_request_tile(key.x, key.y, key.z, _n):
		return false
	_asked[key] = _frame
	return true

# -- selection -------------------------------------------------------------------

## The node's footprint in metres: [x0, z0, width, depth].
func _foot(key: Vector3i) -> Vector4:
	var n := float(1 << key.x)
	var sx := (_gw - 1) * _cell_m / n
	var sz := (_gh - 1) * _cell_m / n
	return Vector4(key.y * sx, key.z * sz, sx, sz)

## The relief range a node draws from: its own tile's and its two parents'.
func _range(key: Vector3i) -> Vector2:
	var r := Vector2(INF, -INF)
	var k := key
	for i in 3:
		if _tiles.has(k):
			r.x = minf(r.x, float(_tiles[k]["gmin"]))
			r.y = maxf(r.y, float(_tiles[k]["gmax"]))
		if k.x == 0:
			break
		k = Vector3i(k.x - 1, k.y >> 1, k.z >> 1)
	return r

## [min, max] of a pyramid over a node's footprint, with one texel of margin
## for the bilinear lookups that read it.
func _node_pyr(pyr: Array, key: Vector3i) -> Vector2:
	if pyr.is_empty():
		return Vector2.ZERO
	var w0: int = pyr[0]["w"]
	var h0: int = pyr[0]["h"]
	var n := float(1 << key.x)
	return pyramid_range(pyr, int(floor(key.y / n * (w0 - 1))) - 1, int(floor(key.z / n * (h0 - 1))) - 1,
		int(ceil((key.y + 1) / n * (w0 - 1))) + 1, int(ceil((key.z + 1) / n * (h0 - 1))) + 1)

## The largest `L_3d` anywhere in a node (an upper bound of the shader's): the
## level at the node's nearest point to the camera, with the distance's height
## taken over the reference relief's range, plus the boost's maximum there.
func node_level_bound(key: Vector3i, cam: Array, f_px: float, ortho_ppc: float) -> float:
	var ppc := ortho_ppc
	if ppc <= 0.0:
		var f := _foot(key)
		var rr := _node_pyr(_ref_pyr, key)
		var dx: float = maxf(maxf(f.x - float(cam[0]), float(cam[0]) - (f.x + f.z)), 0.0)
		var dz: float = maxf(maxf(f.y - float(cam[2]), float(cam[2]) - (f.y + f.w)), 0.0)
		var ylo := metres(rr.x) - float(cam[1])
		var yhi := metres(rr.y) - float(cam[1])
		var dy := maxf(maxf(ylo, -yhi), 0.0)
		ppc = _cell_m * f_px / maxf(_cell_m, sqrt(dx * dx + dy * dy + dz * dz))
	var lam := log(maxf(1.0, _gw * maxf(0.01, ppc) / 256.0)) / log(2.0)
	if _boost_live():
		var g := smoothstep(0.0, 1.0, log(ppc / _ppc_entry) / log(2.0))
		lam += g * clampf(_node_pyr(_boost_pyr, key).y, 0.0, 1.0)
	return lam

## Whether a node's box is outside the frustum (`planes` from
## `Camera3D.get_frustum()`, whose normals point out): the box corner furthest
## against a plane's normal is still in front of it.
static func outside(planes: Array, lo: Vector3, hi: Vector3) -> bool:
	for pl in planes:
		var p: Plane = pl
		var c := Vector3(lo.x if p.normal.x > 0.0 else hi.x, lo.y if p.normal.y > 0.0 else hi.y, lo.z if p.normal.z > 0.0 else hi.z)
		if p.distance_to(c) > 0.0:
			return true
	return false

## **The per-frame step.** `cam` is `View3DCamera.position()`, `planes` the
## camera's frustum in camera-relative space, `f_px` the focal length in
## physical px and `ortho_ppc` the top-down px per cell (0 in perspective).
## Uploads landed tiles, selects the nodes, asks for the missing ones and
## writes the instance buffer. True when anything drawn changed.
func update(cam: Array, planes: Array, f_px: float, ortho_ppc: float, bridge: Object) -> bool:
	_frame += 1
	if not _ensure_world():
		return false
	var changed := _drain()
	for k in _asked.keys():
		if _frame - int(_asked[k]) > ASK_EXPIRE_FRAMES:
			_asked.erase(k)
	if not _tiles.has(Vector3i.ZERO) or _ref_img == null:
		_ask(Vector3i.ZERO)
		reason = "waiting for the first tile"
		return changed
	_sync_boost(bridge)
	var t0 := Time.get_ticks_usec()
	var out: Array = []
	var want: Array = []
	## Resident prefetched kids (see the kid loop): room for a split's kid, never for another prefetch.
	var pre_res := 0
	var queue: Array = [Vector3i.ZERO]
	var head := 0
	while head < queue.size():
		var key: Vector3i = queue[head]
		head += 1
		_tiles[key]["used"] = _frame
		var f := _foot(key)
		var r := _range(key)
		var skirt := SKIRT_WIDTH_FRACTION * maxf(f.z, f.w) + metres(r.y) - metres(r.x)
		var lo := Vector3(f.x - float(cam[0]), metres(r.x) - skirt - float(cam[1]), f.y - float(cam[2]))
		var hi := Vector3(f.x + f.z - float(cam[0]), metres(r.y) - float(cam[1]), f.y + f.w - float(cam[2]))
		if outside(planes, lo, hi):
			continue
		var lmax := node_level_bound(key, cam, f_px, ortho_ppc)
		var split := key.x < _max_level and lmax >= key.x + 0.5
		var pre := key.x < _max_level and lmax >= key.x + 0.5 - PREFETCH_LEVELS
		var kids: Array = []
		if pre:
			for j in 2:
				for i in 2:
					kids.append(Vector3i(key.x + 1, key.y * 2 + i, key.z * 2 + j))
		var all_in := not kids.is_empty()
		## Whether this node may split once its four kids are resident (the two budgets below).
		var split_ok := split and queue.size() - head + out.size() + 4 <= _cap_nodes and queue.size() + 4 <= _cap_layers
		for kk in kids:
			if not _tiles.has(kk):
				all_in = false
				want.append([key.x + 1, lmax, kk, split_ok])
			elif split_ok:
				## A resident kid of a node that will split when its siblings land is kept like a visited node.
				## Left unmarked (before 2026-12-15) it was the LRU victim of its own sibling's landing, asked for
				## again, and a still view re-synthesised tiles without end: about 5 000 tiles a minute at x16
				## oblique, and every `_settle` of `_view3d_light_probe.gd` ran to its 60 s limit
				## (`cartalith-native/docs/evidence/probe-health-2026-12-15/README.md`).
				_tiles[kk]["used"] = _frame
			else:
				## A prefetched kid (its node is within `PREFETCH_LEVELS` of a split, or may not split for the
				## budgets): evictable, but after every tile no longer wanted, and never by another prefetch.
				_tiles[kk]["used"] = maxi(int(_tiles[kk]["used"]), _frame - 2)
				pre_res += 1
		## Two budgets bound a split: the drawn nodes (the tier's instance
		## row) and the resident tiles, because every node visited (each drawn
		## node and all its ancestors) must hold a layer. A first cut bounded
		## only the drawn nodes (512) against 256 layers; at x64 oblique the
		## wanted set outgrew the cache and tiles were synthesised, evicted and
		## asked for again without end (`_view3d_quadtree_probe.gd` leg F,
		## 2026-11-13: 3 222 CPU-seconds in five minutes).
		if split_ok and all_in:
			queue.append_array(kids)
		else:
			out.append([key, skirt])
	## Coarse first, then the most wanted: missing tiles nearest a split first.
	## Only as many as there is room for: free layers plus the tiles not read
	## this frame (every visited node was marked used above), less those
	## already asked for. Asking beyond that only evicts what the next frame
	## asks for again.
	want.sort_custom(func(a, b): return a[0] < b[0] or (a[0] == b[0] and float(a[1]) > float(b[1])))
	## The kept tiles (every visited node and every resident kid of a node that will split) are not room. A kid that
	## completes a split may take a prefetched kid's layer; a prefetch may only take a free layer or one no longer
	## wanted (`room_pre`), so prefetches cannot evict one another in a loop.
	var kept := 0
	for k in _tiles:
		if int(_tiles[k]["used"]) == _frame:
			kept += 1
	var room := _free_layers.size() + (_tiles.size() - kept) - _asked.size()
	var room_pre := room - pre_res
	for w in want:
		if room <= 0:
			break
		if not bool(w[3]) and room_pre <= 0:
			continue
		if not _ask(w[2]):
			break
		room -= 1
		room_pre -= 1
	var moved := _write(out, cam, f_px, ortho_ppc)
	last_select_ms = (Time.get_ticks_usec() - t0) / 1000.0
	reason = ""
	return changed or moved

## Writes the instance buffer: per node a camera-relative transform (footprint
## minus camera in 64-bit floats, §3.11; the basis's y scale is the skirt
## depth) and custom data (own, parent and grandparent layers, -1 where there
## is none, and the level with the node's child-position bits). True when the
## drawn set changed (count or levels), which is when the card re-reads it.
func _write(out: Array, cam: Array, f_px: float, ortho_ppc: float) -> bool:
	var sig := [drawn_count, level_min, level_max]
	drawn = {}
	level_min = -1
	level_max = -1
	var i := 0
	for e in out:
		var key: Vector3i = e[0]
		var f := _foot(key)
		var b := i * 16
		_buf[b + 0] = f.z
		_buf[b + 1] = 0.0
		_buf[b + 2] = 0.0
		_buf[b + 3] = f.x - float(cam[0])
		_buf[b + 4] = 0.0
		_buf[b + 5] = maxf(float(e[1]), 1.0)
		_buf[b + 6] = 0.0
		_buf[b + 7] = 0.0
		_buf[b + 8] = 0.0
		_buf[b + 9] = 0.0
		_buf[b + 10] = f.w
		_buf[b + 11] = f.y - float(cam[2])
		var l1 := -1.0
		var l2 := -1.0
		if key.x >= 1:
			l1 = float(_tiles[Vector3i(key.x - 1, key.y >> 1, key.z >> 1)]["layer"])
		if key.x >= 2:
			l2 = float(_tiles[Vector3i(key.x - 2, key.y >> 2, key.z >> 2)]["layer"])
		var bits := (key.y & 1) + 2 * (key.z & 1) + 4 * ((key.y >> 1) & 1) + 8 * ((key.z >> 1) & 1)
		_buf[b + 12] = float(_tiles[key]["layer"])
		_buf[b + 13] = l1
		_buf[b + 14] = l2
		_buf[b + 15] = float(key.x + 16 * bits)
		drawn[key] = true
		level_min = key.x if level_min < 0 else mini(level_min, key.x)
		level_max = maxi(level_max, key.x)
		i += 1
	drawn_count = i
	_mm.buffer = _buf
	_mm.visible_instance_count = i
	_mmi.visible = i > 0
	var n0 := float(_gw - 1) * _cell_m
	var m0 := float(_gh - 1) * _cell_m
	_mat.set_shader_parameter("cam_idx", Vector2(float(cam[0]) / n0, float(cam[2]) / m0))
	_mat.set_shader_parameter("cam_y", float(cam[1]))
	_mat.set_shader_parameter("f_px", f_px)
	_mat.set_shader_parameter("ortho_ppc", ortho_ppc)
	_mat.set_shader_parameter("debug_levels", debug_levels)
	last_cam = [float(cam[0]), float(cam[1]), float(cam[2])]
	last_f_px = f_px
	last_ortho_ppc = ortho_ppc
	pose_serial += 1
	return sig != [drawn_count, level_min, level_max]

## **An upper bound of the drawn surface's height near `(x_m, z_m)`**, metres (bar B4; the camera asks it only where no
## drawn node covers the point, `View3D._ground_at`): the deepest drawn node over the point
## draws a mix of its own and its two parents' vertex grids, so the bound is
## the highest vertex of those three grids within two vertex steps of it. Where no drawn node covers the point
## (outside the view), the deepest resident tile chain answers instead.
func surface_bound(x_m: float, z_m: float) -> float:
	if not world_known() or not _tiles.has(Vector3i.ZERO):
		return 0.0
	var sx := x_m / ((_gw - 1) * _cell_m)
	var sz := z_m / ((_gh - 1) * _cell_m)
	var key := Vector3i.ZERO
	while key.x < _max_level and not drawn.has(key):
		var n := 1 << (key.x + 1)
		var kk := Vector3i(key.x + 1, clampi(int(floor(sx * n)), 0, n - 1), clampi(int(floor(sz * n)), 0, n - 1))
		if not _tiles.has(kk):
			break
		key = kk
	var best := 0.0
	var k := key
	for i in 3:
		if _tiles.has(k):
			best = maxf(best, _grid_max(k, sx, sz))
		if k.x == 0:
			break
		k = Vector3i(k.x - 1, k.y >> 1, k.z >> 1)
	return metres(best)

## The highest normalised height in tile `key`'s vertex grid within two vertices of the point (`sx`, `sz`) in world
## fractions, so a ray test over a node sees the peak near it rather than one sample. The window is clamped to the grid.
## Needs the tile resident.
func _grid_max(key: Vector3i, sx: float, sz: float) -> float:
	var n := float(1 << key.x)
	var g: PackedFloat32Array = _tiles[key]["geo"]
	var u := (sx * n - key.y) * (_n - 1)
	var v := (sz * n - key.z) * (_n - 1)
	var best := -INF
	for j in range(clampi(int(floor(v)) - 2, 0, _n - 1), clampi(int(ceil(v)) + 2, 0, _n - 1) + 1):
		for i in range(clampi(int(floor(u)) - 2, 0, _n - 1), clampi(int(ceil(u)) + 2, 0, _n - 1) + 1):
			best = maxf(best, g[j * _n + i])
	return best
