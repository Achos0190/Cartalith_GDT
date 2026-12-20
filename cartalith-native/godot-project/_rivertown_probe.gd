extends Node
## RR-T1 (Ruling FE item 4, `RIVER_REALISM_SCOPE.md`): the town's river is the curve the map draws, checked in the
## real shell against the real drawn rivers (`get_rivers`' `render_points`, the geometry the strokes rasterize).
##
##   Godot_v4.7.2-stable_win64_console.exe --path . --resolution 1600x1000 _rivertown_probe.tscn -- --out <dir> [--seed N] [--gw N --gh N: grid, default 384 x 288; the merged-run bind of OUTSTANDING 2(c) acts from about 1 100 cells across] [--mutate off] [--quick: measure only, no frames] [--bank-sites-off: the whole run with `civ.bank_sites` off, a state the app never runs (see check 6)] [--streams: frames of the two largest stream towns only, the RR-T2 frames] [--vp WxH --density D --force-touch: the phone form; the shell reads --density and --force-touch from these user args itself, the probe's SubViewport takes the size]
##
## **Windowed, never `--headless`**, from a project copy with its own `config/name` and a wiped user dir. **Copy the main
## tree's untracked `*.import` files (and its `.godot`) into the copy**: without `fonts/*.ttf.import` the City Viewer's
## look script does not compile and its frames come out near-empty (dark, pins only) while the other checks still pass;
## check 5's "City Viewer frame drew" fails that run. `RTOWN_DUMP=k1,k2` (environment) prints those towns' river
## polylines, off and on, for tracing a corner.
##
## What it protects (each check names itself, each pixel claim has a positive control):
##   1. THE SWITCH IS LIVE and ON in the app: `urban_river_smooth` changes the very next `urban_layouts()`.
##   2. ONE CURVE: over every river town, the layout river's vertices inside the box lie within `ON_OFFSET_BAR_M` (30 m) of the
##      drawn river for at least 85 % of towns with the switch on (restated from 90 % by Ruling JC, 2026-12-06: GF-9 `7b091d22` moved the terrain, 173 of 194), and the same measure with it off is far above that
##      (the control: the OFF layouts are the raw trace, hundreds of metres from the drawn curve).
##   3. SMOOTH: with it on, a town on the drawn curve is as smooth as the curve it follows: every corner of its river
##      sharper than `TURN_BAR_DEG` is the map curve's own corner (within `ON_OFFSET_BAR_M` of one), and the median
##      town's sharpest turn is no sharper than the map curve's own in the same boxes. A corner within `ON_OFFSET_BAR_M`
##      of where a drawn run ends is a join (past it the river is the town's own by design: the reach to its sea, Ruling
##      FK item 1, aimed at the nearest sea cell) and is counted apart. Control: with it off, the raw trace's corners are
##      not the map's. Until 2026-12-05 this bar read "the staircase is at least halved against off" and "the median
##      turn is under 30 deg": both compare the MAP curve with the raw trace, not the town with what it follows; the
##      map's quarter-cell spline has more corners over 30 deg than the D8 trace at 2 048 cells and its median sharpest
##      turn there is over 30 deg, so they failed on the map's own corners (at 384 cells 64 of the 77 on-state corners
##      were the map's; 4 more were two hairpins in the sea-reach splice, fixed the same day; the rest are towns that keep
##      the raw trace by design). Measured in `docs/evidence/river-probe-bars-2026-12-05/`.
##   4. NO WATER BUILDINGS and no collapse: buildings per town move by under 25 % in the median.
##   5. THE FRAMES: City Viewer and map frames for four river towns, off and on, at the opening frame and at x4, and a deep
##      map frame where the town plan is drawn over the map; the combined PNG is `<out>/combined.png`.
##   6. STREAM TOWNS (RR-T2, Ruling KY): the stream CLASS is read with `civ.bank_sites` off (a stream is then laid at
##      `STREAM_WIDTH_M`, 5 m, so the count `>= 2` is a real check). In the app's state (bank sites on) each stream town keeps
##      the map's drawn width: its laid river is at least that wide (Ruling KY b) and no building stands on that water.
##      Ruling KY (a) lets a stream drawn wide enough have a quay and a harbour, so the old "no stream town has a port" check
##      is gone from the app state (it asserted Ruling HE, which KY overrules where HM's floor applies); under
##      `--bank-sites-off` it stays, where it tests the width gate itself (`river_w < RIVER_MIN_W_M`), not the app.
##   Under `--bank-sites-off` SMOOTH's corner count is reported, not graded: see the note at that check.
## `--mutate off`: the "on" state is left off, so check 2 must FAIL (a probe that passes its own mutant is decoration).
## `--mutate ky`: the "on" state is laid with bank sites off, so check 6's drawn-width bar must FAIL.
## `--mutate phonecrop` (with `--force-touch`): the phone City Viewer frames are cropped in logical px, so the crop-width check must FAIL.
## `--mutate frame` (any run, `--quick` included): `_under_frame` reads the pre-LA interior (the map inset by the old frame's 10 cells), so the "no stream town stands under the plate frame" check must FAIL (seed 483920 at 384 cells: town #0 at (8, 49)).
## Result: `RESULT: PASS|FAIL (<n> failed) checks=<n>`; exit 0 pass, 1 fail, 2 bad argument or watchdog.

## Measured 2026-11-22: 204 of 220 towns lie within 30 m, 122 within 5 m; the 5-30 m tail is the layout nudging its river off the market (labelled judgement).
const ON_OFFSET_BAR_M := 30.0
## OUTSTANDING 2(c): the all-towns ONE CURVE bar. A labelled judgement, 85 %: at the default 384 cells (2 083 m a cell) the
## merged-run bind is inert by design (`PARENT_BIND_M`), origin/main reads 196 of 220 (89 %) and the towns beside the sea or
## a drawn lake keep the raw path on purpose; at `--gw 2048 --gh 1536` origin/main reads 195 of 202 and this change 200.
const ALL_TOWNS_BAR := 0.85
const TURN_BAR_DEG := 30.0
const TOWNS_FRAMED := 4

var _out := ""
var _seed := 483920
var _gw := 384
var _gh := 288
var _mutate := ""
var _quick := false
## RR-T2 (2026-12-19, `docs/evidence/rr-t2-stream-towns-2026-12-19/`): the stream count reads `river_w <= 5.5 m`, and
## with `civ.bank_sites` on (the app default) Ruling HM floors a stream at the map's drawn width plus 8 m, 92 to 320 m
## at 384 cells, so the count is 0 there whatever the rank. This leg turns bank sites off so the count measures the class.
var _bank_sites_off := false
## RR-T2 frames only: skip the four RR-T1 smoothing towns and frame the stream towns (`--streams`).
var _streams_only := false
## The phone form: `--vp WxH` is the SubViewport's size in px; `--density D` and `--force-touch` are read by the shell.
var _vp_size := Vector2i(1600, 1000)
var _phone_form := false
var _vp: SubViewport
var _app: Node
var _fails := 0
var _checks := 0

func _ok(cond: bool, what: String) -> void:
	_checks += 1
	print(("  PASS  %s" if cond else "  FAIL  %s") % what)
	if not cond:
		_fails += 1

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame

func _shot(rect: Rect2) -> Image:
	await RenderingServer.frame_post_draw
	var img: Image = _vp.get_texture().get_image()
	return img.get_region(Rect2i(rect))

func _distinct(img: Image) -> int:
	var seen := {}
	for y in range(0, img.get_height(), 3):
		for x in range(0, img.get_width(), 3):
			var c := img.get_pixel(x, y)
			seen[Vector3i(int(c.r * 15.0), int(c.g * 15.0), int(c.b * 15.0))] = true
	return seen.size()

func _seg_dist(p: Vector2, a: Vector2, b: Vector2) -> float:
	var d := b - a
	var l2 := d.length_squared()
	var t := 0.0 if l2 <= 0.0 else clampf((p - a).dot(d) / l2, 0.0, 1.0)
	return p.distance_to(a + d * t)

## Whether settlement `s` stands under the plate frame: the cell centre's place on the map is outside
## `MapOverlay._interior_rect`. Until Ruling LA (a) (owner, 2026-12-20) the frame was painted over the raster's outermost
## 10+ cells and the interior was the map inset by it, so seed 483920's town #0 at (8, 49) in 384 x 288 had no frame here;
## since LA (a) the frame is drawn outside the map and the interior is the whole map, so this must answer false for every
## town (a check now, not a skip). `--mutate frame` re-reads the pre-LA inset (`render.rs::border_width_cells` at 384
## cells: its 10-cell floor) to show the check can fail. Must never read the camera, so it holds at any zoom.
func _under_frame(s: Dictionary) -> bool:
	var ov = _app.viewport.overlay
	var rect: Rect2 = ov.displayed_rect()
	var at: Vector2 = rect.position + Vector2((float(s["x"]) + 0.5) / float(_gw), (float(s["y"]) + 0.5) / float(_gh)) * rect.size
	var interior: Rect2 = ov._interior_rect(rect)
	if _mutate == "frame":
		interior = rect.grow(-10.0 * rect.size.x / float(_gw))
	return not interior.has_point(at)

## Metres from each in-box vertex of `layout["river"]` to the nearest drawn river segment near the settlement;
## the per-town max, and the sharpest turn (degrees) over the in-box vertices.
func _measure(layout: Dictionary, s: Dictionary, runs: Array, gpm: float) -> Dictionary:
	var river: PackedVector2Array = layout.get("river", PackedVector2Array())
	var pin: Vector2 = layout.get("pin", layout.get("market", Vector2.ZERO))
	var wm := float(layout["wm"])
	var hm := float(layout["hm"])
	var centre := Vector2(float(s["x"]) + 0.5, float(s["y"]) + 0.5)
	var segs: Array = []
	var near_d := INF
	var near_drawn := false
	var near_run: Dictionary = {}
	for r in runs:
		var rp: PackedVector2Array = r["render_points"]
		var drawn: bool = r.has("widths") and not r.has("parallel_of")
		for i in range(rp.size() - 1):
			if rp[i].distance_to(centre) < 6.0 or rp[i + 1].distance_to(centre) < 6.0:
				segs.append([rp[i], rp[i + 1], drawn])
				var dd := _seg_dist(centre, rp[i], rp[i + 1])
				if dd < near_d:
					near_d = dd
					near_drawn = drawn
					near_run = r
	var inside: Array = []
	var worst := 0.0
	var worst_drawn := 0.0
	for v in river:
		if v.x < 0.0 or v.y < 0.0 or v.x > wm or v.y > hm:
			continue
		inside.append(v)
		var g := centre + (v - pin) * gpm
		var best := INF
		var best_drawn := INF
		for sg in segs:
			var dd := _seg_dist(g, sg[0], sg[1])
			best = minf(best, dd)
			if sg[2]:
				best_drawn = minf(best_drawn, dd)
		if best < INF:
			worst = maxf(worst, best / gpm)
		## OUTSTANDING 2(c): against the runs the map really draws only (a merged `parallel_of` run is not drawn).
		worst_drawn = maxf(worst_drawn, (best_drawn if best_drawn < INF else 1.0e6) / gpm)
	## The map curve's own corners inside the box (local metres): every drawn run's vertex near the settlement whose turn is
	## over `TURN_BAR_DEG`. The town's river follows this curve (RR-T1), so it cannot be smoother than it; a layout corner
	## within `ON_OFFSET_BAR_M` of one of these is the map's corner, not the layout's.
	var map_corners: Array = []
	var map_turn := 0.0
	var map_bends: Array = []
	var map_count := 0
	## Where a drawn run ends near the town (local metres): past it the town's river is its own by design (Ruling FK
	## item 1's reach to its sea, `river_to_sea`, aimed at the nearest sea cell; or the trunk it joins).
	var map_ends: Array = []
	for r in runs:
		if not (r.has("widths") and not r.has("parallel_of")):
			continue
		var rp: PackedVector2Array = r["render_points"]
		## A drawn run can carry no points (measured at 2 048 cells, seed 483920).
		if rp.size() < 2:
			continue
		for e in [rp[0], rp[rp.size() - 1]]:
			if e.distance_to(centre) < 6.0:
				map_ends.append(pin + (e - centre) / gpm)
		for i in range(1, rp.size() - 1):
			if rp[i].distance_to(centre) >= 6.0:
				continue
			var lv := pin + (rp[i] - centre) / gpm
			if lv.x < 0.0 or lv.y < 0.0 or lv.x > wm or lv.y > hm:
				continue
			var ma: Vector2 = rp[i] - rp[i - 1]
			var mb: Vector2 = rp[i + 1] - rp[i]
			if ma.length() / gpm < 0.5 or mb.length() / gpm < 0.5:
				continue
			var mt := rad_to_deg(absf(ma.angle_to(mb)))
			map_turn = maxf(map_turn, mt)
			if mt > 20.0:
				map_bends.append([lv, mt])
			## 1 degree under the bar for the match: the map's points are 32-bit and the layout's 64-bit metres, so the
			## same corner reads 29.97 on the map and 30.0x in the town (seed 483920 #97 at 2 048 cells, measured).
			if mt > TURN_BAR_DEG - 1.0:
				map_corners.append(lv)
			if mt > TURN_BAR_DEG:
				map_count += 1
	## The layout's turns, over the WHOLE polyline (a vertex counts where it stands inside the box): the river leaving the
	## box and coming back is not a corner (reading only the in-box vertices joined the exit to the re-entry).
	var turn := 0.0
	var stairs := 0
	var own_stairs := 0
	var joins := 0
	for i in range(1, river.size() - 1):
		var v: Vector2 = river[i]
		if v.x < 0.0 or v.y < 0.0 or v.x > wm or v.y > hm:
			continue
		var a: Vector2 = river[i] - river[i - 1]
		var b: Vector2 = river[i + 1] - river[i]
		if a.length() < 0.5 or b.length() < 0.5:
			continue
		var t := rad_to_deg(absf(a.angle_to(b)))
		turn = maxf(turn, t)
		if t > TURN_BAR_DEG:
			stairs += 1
			var mapped := false
			for c in map_corners:
				if v.distance_to(c) <= ON_OFFSET_BAR_M:
					mapped = true
					break
			var at_end := false
			for e in map_ends:
				if v.distance_to(e) <= ON_OFFSET_BAR_M:
					at_end = true
					break
			## Measured 2026-12-05: seed 640402 #81 at 384 cells turns 45.7 deg where the drawn run ends at the
			## town and the reach to its sea starts; a join, not a staircase.
			if not mapped and at_end:
				joins += 1
			elif not mapped:
				own_stairs += 1
	return {"near_run": near_run, "near_drawn": near_drawn, "near_d": near_d, "offset": worst, "offset_drawn": worst_drawn, "turn": turn, "stairs": stairs, "own_stairs": own_stairs, "joins": joins, "map_turn": map_turn, "map_stairs": map_count, "map_bends": map_bends, "n": inside.size(), "segs": segs.size()}

func _drawn_count(rs: Array) -> Array:
	var d := 0
	var bad := 0
	for r in rs:
		if r.has("widths") and not r.has("parallel_of"):
			d += 1
		elif r.has("widths") and r.has("parallel_of"):
			bad += 1
	return [d, bad]

func _quays(l: Dictionary) -> int:
	var q = (l.get("streets", {}) as Dictionary).get("quay", PackedVector2Array())
	return (q as PackedVector2Array).size()

## The map's drawn width in metres of run `r` at its render point nearest `centre` (grid coordinates); NAN where the run
## has no `widths` (never a plausible 0: a caller must test `is_nan`, since an absent width is not a 0 m river).
func _drawn_w_m(r: Dictionary, centre: Vector2, gpm: float) -> float:
	var rp: PackedVector2Array = r.get("render_points", PackedVector2Array())
	var w: PackedFloat32Array = r.get("widths", PackedFloat32Array())
	if rp.is_empty() or w.size() != rp.size():
		return NAN
	var bi := 0
	var bd := INF
	for i in rp.size():
		var d := rp[i].distance_to(centre)
		if d < bd:
			bd = d
			bi = i
	return float(w[bi]) / gpm

## Buildings of `layout` with a vertex inside a stroke the map draws near the town (Ruling KY b: no house on drawn water).
## Returns `[buildings with such a vertex, deepest vertex in metres inside a stroke (0 when none is)]`. Read against every
## drawn run's own segment and the width the map draws THERE (interpolated along the segment, grid cells over `gpm`), not the
## town's single laid `river_w`: where the map draws the river wider than the channel the town stamps the stretch as water
## (`UmWater::strokes`, Ruling HN), so a house can stand nearer the centreline than half the widest width and still be dry.
## `centre` is the town's cell centre in grid cells, `pin` its local-metre origin (the frame `_measure` maps with).
func _wet_buildings(layout: Dictionary, centre: Vector2, pin: Vector2, runs: Array, gpm: float) -> Array:
	var segs: Array = []
	for r in runs:
		if not (r.has("widths") and not r.has("parallel_of")):
			continue
		var rp: PackedVector2Array = r["render_points"]
		var w: PackedFloat32Array = r["widths"]
		if w.size() != rp.size():
			continue
		for i in range(rp.size() - 1):
			if rp[i].distance_to(centre) < 8.0 or rp[i + 1].distance_to(centre) < 8.0:
				segs.append([rp[i], rp[i + 1], float(w[i]), float(w[i + 1])])
	var wet := 0
	var deepest := 0.0
	for poly in (layout.get("buildings", []) as Array):
		var hit := false
		for v in (poly as PackedVector2Array):
			var g := centre + (v - pin) * gpm
			for sg in segs:
				var d: Vector2 = sg[1] - sg[0]
				var l2 := d.length_squared()
				var t := 0.0 if l2 <= 0.0 else clampf((g - sg[0]).dot(d) / l2, 0.0, 1.0)
				var inside_m: float = lerpf(float(sg[2]), float(sg[3]), t) / gpm * 0.5 - g.distance_to(sg[0] + d * t) / gpm
				## 1 m: a labelled judgement, the map's points are 32-bit and the layout's 64-bit metres.
				if inside_m > 1.0:
					hit = true
					deepest = maxf(deepest, inside_m)
		wet += 1 if hit else 0
	return [wet, deepest]

func _median(v: Array) -> float:
	if v.is_empty():
		return NAN
	var s := v.duplicate()
	s.sort()
	return float(s[s.size() / 2])

func _ready() -> void:
	get_tree().create_timer(1500.0).timeout.connect(func() -> void:
		push_error("rivertown probe watchdog")
		get_tree().quit(2))
	if DisplayServer.get_name() == "headless":
		push_error("_rivertown_probe must be windowed")
		get_tree().quit(2)
		return
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		match args[i]:
			"--out": _out = args[i + 1]
			"--seed": _seed = int(args[i + 1])
			"--gw": _gw = int(args[i + 1])
			"--gh": _gh = int(args[i + 1])
			"--mutate": _mutate = args[i + 1]
			"--quick": _quick = true; i -= 1
			"--bank-sites-off": _bank_sites_off = true; i -= 1
			"--streams": _streams_only = true; i -= 1
			"--force-touch": _phone_form = true; i -= 1
			"--density": pass
			"--vp":
				var wh: PackedStringArray = args[i + 1].split("x")
				_vp_size = Vector2i(int(wh[0]), int(wh[1]))
			_:
				push_error("unknown argument " + args[i])
				get_tree().quit(2)
				return
		i += 2
	if _out == "":
		push_error("--out <dir> is required")
		get_tree().quit(2)
		return
	DirAccess.make_dir_recursive_absolute(_out)
	_vp = SubViewport.new()
	_vp.size = _vp_size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	_app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(_app)
	await get_tree().create_timer(1.0).timeout
	var bridge = _app.bridge
	if _bank_sites_off:
		## Read back, not assumed: a setter that ignores the name would make this leg vacuous (MISTAKES, "Set a setting by its string name").
		_ok(bridge.param_set("civ.bank_sites", false), "--bank-sites-off: civ.bank_sites written")
	bridge.generate({"seed": _seed, "width_km": 800.0, "grid_w": _gw, "grid_h": _gh, "archetype": "", "villages": true})
	while bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	if _app.open_project_dialog:
		_app.open_project_dialog.hide()
	await _frames(6)

	print("\n== 1. the switch is live ==")
	_ok(not bridge.param_info("urban_river_smooth").is_empty(), "urban_river_smooth is a registered parameter")
	_ok(bool(bridge.param_get("urban_river_smooth")), "urban_river_smooth is ON in the app's parameters (a new world)")
	var places: Array = bridge.settlements()
	var runs: Array = bridge.rivers(1)
	_ok(runs.size() > 0, "the world has drawn rivers (%d)" % runs.size())
	var gs: Vector2i = bridge.grid_size()
	var gpm := float(gs.x) / 800000.0
	## RR-T2: how many strokes the map draws with the switch on and off, and that no parallel duplicate came back.
	var drawn_on := _drawn_count(runs)
	bridge.param_set("urban_river_smooth", false)
	var drawn_off := _drawn_count(bridge.rivers(1))
	bridge.param_set("urban_river_smooth", true)
	print("  drawn strokes (widths, not parallel_of): off %d, on %d (new %d); runs with parallel_of AND widths: off %d, on %d" % [drawn_off[0], drawn_on[0], drawn_on[0] - drawn_off[0], drawn_off[1], drawn_on[1]])
	_ok(drawn_on[1] == drawn_off[1] and drawn_on[1] == 0, "NO PARALLEL DOUBLES: no parallel_of run carries a width, on or off (%d, %d)" % [drawn_off[1], drawn_on[1]])
	_ok(drawn_on[0] >= drawn_off[0], "the switch only adds strokes (%d -> %d)" % [drawn_off[0], drawn_on[0]])
	var qmax := 0.0
	for r0 in runs:
		qmax = maxf(qmax, float(r0.get("discharge", 0.0)))
	var on_state := _mutate != "off"

	print("\n== 2-4. one curve, smooth, nothing lost (every river town) ==")
	## RR-T2 (Ruling HE / KY): the stream CLASS, read with bank sites off, where a stream is laid at `STREAM_WIDTH_M` (5 m;
	## with bank sites on Ruling HM floors it at the map's drawn width and no laid width tells it from a river). 5.5 m is half a
	## metre over 5, under any river's 12 m floor (`RIVER_MIN_W_M`). Then bank sites go back to the app's state (on).
	var stream_ks := {}
	bridge.param_set("civ.bank_sites", false)
	_ok(not bool(bridge.param_get("civ.bank_sites")), "stream class: civ.bank_sites is off for the class pass (read back)")
	var places_pre: Array = bridge.settlements()
	_ok(places_pre.size() == places.size(), "stream class: the settlement list is the same with bank sites off (%d, %d)" % [places_pre.size(), places.size()])
	for k in places.size():
		var pl: Array = bridge.urban_layouts(PackedInt32Array([k]))
		if pl.is_empty():
			continue
		var pk := String(pl[0].get("site_kind", ""))
		if (pk == "river" or pk == "riverthrough") and bool(pl[0].get("uses_real_water", false)) and (pl[0].get("river", PackedVector2Array()) as PackedVector2Array).size() >= 2 and pl[0].has("river_w") and float(pl[0]["river_w"]) <= 5.5:  # absent width is not "narrow" (MISTAKES: never read "no value" as a plausible value; verifier 2026-12-20)
			stream_ks[k] = true
	var bank_on := not _bank_sites_off and _mutate != "ky"
	bridge.param_set("civ.bank_sites", bank_on)
	_ok(bool(bridge.param_get("civ.bank_sites")) == bank_on, "civ.bank_sites is %s for the town rows (read back)" % ("on" if bank_on else "off"))
	var rows: Array = []
	var stream_rows: Array = []
	for k in places.size():
		bridge.param_set("urban_river_smooth", false)
		var off_l: Array = bridge.urban_layouts(PackedInt32Array([k]))
		bridge.param_set("urban_river_smooth", on_state)
		var on_l: Array = bridge.urban_layouts(PackedInt32Array([k]))
		if off_l.is_empty() or on_l.is_empty():
			continue
		var a: Dictionary = off_l[0]
		var b: Dictionary = on_l[0]
		var st := String(a.get("site_kind", ""))
		if (st != "river" and st != "riverthrough") or not bool(a.get("uses_real_water", false)):
			continue
		if (a.get("river", PackedVector2Array()) as PackedVector2Array).size() < 2:
			continue
		var ma := _measure(a, places[k], runs, gpm)
		var mb := _measure(b, places[k], runs, gpm)
		if int(ma["segs"]) == 0:
			continue
		if rows.size() < 12 or OS.get_environment("RTOWN_LIST") != "":
			print("  town #%d (%d,%d) nearest run drawn=%s at %.2f cells: offset off %.1f on %.1f m | turn off %.1f on %.1f | river vertices in box off %d on %d | corners off %d on %d, not the map's on %d; map corners %d, map turn %.1f | river[0] off %s on %s" % [k, int(places[k]["x"]), int(places[k]["y"]), ma["near_drawn"], float(ma["near_d"]), float(ma["offset"]), float(mb["offset"]), float(ma["turn"]), float(mb["turn"]), int(ma["n"]), int(mb["n"]), int(ma["stairs"]), int(mb["stairs"]), int(mb["own_stairs"]), int(mb["map_stairs"]), float(mb["map_turn"]), (a["river"] as PackedVector2Array)[0], (b["river"] as PackedVector2Array)[0]])
		## A diagnostic, not a check: the raw polylines behind a corner the summary counts.
		if str(k) in OS.get_environment("RTOWN_DUMP").split(","):
			print("DUMP #%d wm %.1f hm %.1f pin %s keys %s" % [k, float(b["wm"]), float(b["hm"]), b.get("pin"), b.keys()])
			print("DUMP river_on %s" % [b["river"]])
			print("DUMP river_off %s" % [a["river"]])
			print("DUMP map bends over 20 deg (local m, deg) %s" % [mb["map_bends"]])
		if int(mb["own_stairs"]) > 0:
			print("  OWN CORNERS town #%d (%d,%d): %d layout corners over %.0f deg not on a map corner (switch on); nearest run drawn=%s, offset on %.1f m, max turn on %.1f, map turn %.1f" % [k, int(places[k]["x"]), int(places[k]["y"]), int(mb["own_stairs"]), TURN_BAR_DEG, mb["near_drawn"], float(mb["offset"]), float(mb["turn"]), float(mb["map_turn"])])
		if not bool(ma["near_drawn"]):
			## The owner's question (2026-11-22): why does the map not draw this town's river? Order, discharge against
			## the largest river's, and which gate dropped it (`widths` absent = no discharge reading on its own cells;
			## `parallel_of` = a run beside a heavier one).
			var nr: Dictionary = ma["near_run"]
			print("  UNDRAWN town #%d (%d,%d): run order %s own_order %s discharge %.2f (Q/Q_max %.5f) cells %s keys widths=%s parallel_of=%s" % [k, int(places[k]["x"]), int(places[k]["y"]), nr.get("order"), nr.get("own_order"), float(nr.get("discharge", 0.0)), float(nr.get("discharge", 0.0)) / maxf(1e-9, qmax), nr.get("cells"), nr.has("widths"), nr.get("parallel_of", "none")])
		var dm := NAN
		var wet := -1
		var deep := 0.0
		if stream_ks.has(k) and not (mb["near_run"] as Dictionary).is_empty():
			var ctr := Vector2(float(places[k]["x"]) + 0.5, float(places[k]["y"]) + 0.5)
			dm = _drawn_w_m(mb["near_run"], ctr, gpm)
			if not is_nan(dm):
				var wr := _wet_buildings(b, ctr, b.get("pin", b.get("market", Vector2.ZERO)), runs, gpm)
				wet = int(wr[0])
				deep = float(wr[1])
		stream_rows.append({"k": k, "wa": float(a.get("river_w", 0.0)), "wb": float(b.get("river_w", 0.0)), "qa": _quays(a), "qb": _quays(b), "ha": a.has("harbour"), "hb": b.has("harbour"), "dm": dm, "wet": wet, "deep": deep, "nb": (b.get("buildings", []) as Array).size()})
		rows.append({"k": k, "off": ma, "on": mb, "bo": (a.get("buildings", []) as Array).size(), "bn": (b.get("buildings", []) as Array).size()})
	## RR-T2 (Rulings HE and KY): the stream towns, by class (`stream_ks`), in the state this run laid them.
	var st := 0
	var quay_off := 0
	var quay_on := 0
	var harb_off := 0
	var harb_on := 0
	var w_on: Array = []
	var d_on: Array = []
	var at5 := 0
	var narrower := 0
	var no_dm := 0
	var wet_total := 0
	var wet_towns: Array = []
	var bld_total := 0
	for r in stream_rows:
		if not stream_ks.has(r["k"]):
			continue
		st += 1
		quay_off += 1 if int(r["qa"]) > 0 else 0
		quay_on += 1 if int(r["qb"]) > 0 else 0
		harb_off += 1 if r["ha"] else 0
		harb_on += 1 if r["hb"] else 0
		w_on.append(float(r["wb"]))
		## Ruling HE's width. 5.5 m as the class pass reads it.
		at5 += 1 if float(r["wb"]) <= 5.5 else 0
		if is_nan(float(r["dm"])):
			no_dm += 1
			continue
		d_on.append(float(r["dm"]))
		bld_total += int(r["nb"])
		## Where the town's channel is narrower than the nearest drawn width, the rest is stamped as water (Ruling HN), so this is
		## a statistic, not a bar: the bar is the buildings below.
		narrower += 1 if float(r["wb"]) < float(r["dm"]) - 1.0 else 0
		if int(r["wet"]) > 0:
			wet_total += int(r["wet"])
			wet_towns.append("#%d %d of %d, deepest %.0f m" % [int(r["k"]), int(r["wet"]), int(r["nb"]), float(r["deep"])])
	print("  STREAM TOWNS (the class, read with bank sites off): %d of %d river towns; in this run's state (bank sites %s): quay street off %d, on %d; harbour off %d, on %d; laid width median %.1f m, the map's drawn width there median %.1f m (%d with no drawn width); laid at 5 m: %d; channel narrower than the drawn width (the rest stamped as water): %d; buildings with a vertex inside a drawn stroke: %d of %d" % [st, stream_rows.size(), "off" if _bank_sites_off or _mutate == "ky" else "on", quay_off, quay_on, harb_off, harb_on, _median(w_on), _median(d_on), no_dm, at5, narrower, wet_total, bld_total])
	if not wet_towns.is_empty():
		print("  BUILDINGS ON DRAWN WATER: %s" % [wet_towns])
	## Was `if st < 2: print NOTE`, which could not fail: a world with no stream town read green. Two is a labelled floor (the
	## measured counts are 47 and 60 at 384 cells, seeds 483920 and 912345).
	_ok(st >= 2, "STREAM CLASS: at least two stream towns were found (%d), so the checks below are not vacuous" % st)
	if _bank_sites_off:
		## Not the app (the app has bank sites on): the width gate itself. Ruling HE's no-port rule holds at 5 m, and the
		## control is that the same towns had a quay with the switch off.
		_ok(quay_on == 0 and harb_on == 0, "WIDTH GATE: a stream laid at 5 m has no quay street and no harbour (%d, %d)" % [quay_on, harb_on])
		_ok(quay_off > 0, "control: with the switch off some of the same towns had a quay street (%d)" % quay_off)
	else:
		## Ruling KY (b): the drawn width is kept, so HE's 5 m is never laid and no house stands in a drawn stroke; (a): the
		## port gates stay on width, so these towns have ports.
		_ok(st >= 2 and at5 == 0, "KY (b): no stream town is laid at Ruling HE's 5 m (%d of %d)" % [at5, st])
		_ok(d_on.size() >= 2 and wet_total == 0, "KY (b): no building of a stream town has a vertex inside a drawn stroke (%d of %d, %d towns measured)" % [wet_total, bld_total, d_on.size()])
		_ok(quay_on + harb_on > 0, "KY (a): stream towns drawn wide enough have their ports (quay %d, harbour %d)" % [quay_on, harb_on])
	var undrawn := 0
	for r in rows:
		undrawn += 0 if bool(r["off"]["near_drawn"]) else 1
	print("  %d river towns measured, %d of them beside a river the map does not draw (no channel width, or a parallel run)" % [rows.size(), undrawn])
	_ok(rows.size() >= 10, "at least ten river towns measured (silently empty is a failure)")
	var off_off: Array = []
	var on_off: Array = []
	var off_turn: Array = []
	var on_turn: Array = []
	var stairs_off := 0
	var stairs_on := 0
	var own_off := 0
	var own_on := 0
	var own_on_curve := 0
	var joins_on := 0
	var map_stairs := 0
	var map_turn: Array = []
	var kept: Array = []
	var near := 0
	var drawn_rows := 0
	var near_all := 0
	for r in rows:
		near_all += 1 if float(r["on"]["offset_drawn"]) <= ON_OFFSET_BAR_M else 0
		off_off.append(float(r["off"]["offset"]))
		on_off.append(float(r["on"]["offset"]))
		off_turn.append(float(r["off"]["turn"]))
		on_turn.append(float(r["on"]["turn"]))
		stairs_off += int(r["off"]["stairs"])
		stairs_on += int(r["on"]["stairs"])
		own_off += int(r["off"]["own_stairs"])
		own_on += int(r["on"]["own_stairs"])
		joins_on += int(r["on"]["joins"])
		## Only towns on the drawn curve: a town the map draws no water for, or one that keeps the raw path beside the sea or
		## a drawn lake (`um_water_ctx_box_smooth`), follows the raw trace by design and is check 2's (ONE CURVE all towns).
		if float(r["on"]["offset"]) <= ON_OFFSET_BAR_M:
			own_on_curve += int(r["on"]["own_stairs"])
		map_stairs += int(r["on"]["map_stairs"])
		map_turn.append(float(r["on"]["map_turn"]))
		if bool(r["off"]["near_drawn"]):
			drawn_rows += 1
			near += 1 if float(r["on"]["offset"]) <= ON_OFFSET_BAR_M else 0
		kept.append(absf(float(r["bn"]) - float(r["bo"])) / maxf(1.0, float(r["bo"])))
	print("  offset to the drawn river, per-town max (m): median off %.1f, on %.1f; towns on the curve (<= %.0f m): %d of %d" % [_median(off_off), _median(on_off), ON_OFFSET_BAR_M, near, rows.size()])
	print("  sharpest turn: median off %.1f, on %.1f deg; staircase vertices over %.0f deg: off %d, on %d" % [_median(off_turn), _median(on_turn), TURN_BAR_DEG, stairs_off, stairs_on])
	print("  the MAP curve's own: sharpest turn median %.1f deg, corners over %.0f deg in the boxes %d; layout corners not on a map corner: off %d, on %d (%d of them in towns on the curve); corners where a drawn run ends (a reach to the sea, a trunk joined), on %d" % [_median(map_turn), TURN_BAR_DEG, map_stairs, own_off, own_on, own_on_curve, joins_on])
	print("  buildings moved by (median share): %.3f" % _median(kept))
	_ok(float(near) >= 0.85 * float(drawn_rows), "ONE CURVE: at least 85%% (Ruling JC) of the towns beside a DRAWN river have it within %.0f m of the drawn river with the switch on (%d of %d; the others sit on a run the map merged into a heavier one)" % [ON_OFFSET_BAR_M, near, drawn_rows])
	## OUTSTANDING 2(c), the edited bar: the towns on a merged `parallel_of` run now bind to the parent's drawn run, so the
	## bar reads every river town against the runs the map draws, not only those beside a drawn one.
	print("  ALL river towns within %.0f m of a DRAWN run with the switch on: %d of %d" % [ON_OFFSET_BAR_M, near_all, rows.size()])
	_ok(float(near_all) >= ALL_TOWNS_BAR * float(rows.size()), "ONE CURVE (all towns): at least %.0f%% of ALL river towns, merged-run towns included, have the river within %.0f m of a drawn run with the switch on (%d of %d)" % [ALL_TOWNS_BAR * 100.0, ON_OFFSET_BAR_M, near_all, rows.size()])
	_ok(_median(off_off) > 50.0, "control: with it off the median town's river is over 50 m from the drawn river (%.1f m)" % _median(off_off))
	if _bank_sites_off:
		## Not graded here (RR-T2, 2026-12-19): `--bank-sites-off` is a state the app never runs, and it fails this bar with 2
		## corners (seed 483920 at 384 cells, towns #128 and #176). Read with RTOWN_DUMP: each is the MAP's own corner (layout
		## turn 45.0 and 43.7 deg against the map's 45.0 and 43.7 at the box centre), laid at (850, 625) m, 30.0 m from the
		## map's vertex at (879, 633), a hair past the 30 m match radius (`ON_OFFSET_BAR_M`) that decides "the map's own".
		## Traced 2026-12-20 (read at the symbols, `cartalith-urban/src/generate.rs`, `generate`): the corner IS at the box
		## centre (850, 625) m in both dumps, which is where the settlement's cell and the map's vertex are. With the river
		## laid 5 m wide the centre is water (`site.is_water(mc)`), so the reference's channel nudge (`ring`, first radius 30 m,
		## first angle 1/24 turn: 30 cos 15 = 28.98, 30 sin 15 = 7.76 = the pin's offset) moves the market, and `Town::pin`,
		## which is the market when no rule set it, follows. The layout's river stays in the box frame, this probe maps
		## layout points through `pin`, so the corner reads 30.0 m from the map's. Not a staircase and not a displaced corner:
		## a registration offset that exists only when the settlement cell is inside the laid channel, i.e. with bank sites off.
		## The count is still printed; the bar is graded in the app's state, where it passes.
		print("  SMOOTH corner bar NOT GRADED under --bank-sites-off (a state the app never runs); corners not on a map corner: %d on the curve, %d in all" % [own_on_curve, own_on])
	else:
		_ok(own_on_curve == 0, "SMOOTH: no town on the drawn curve has a corner over %.0f deg that is not the map curve's own (%d; all towns %d)" % [TURN_BAR_DEG, own_on_curve, own_on])
	## 1 degree: a labelled judgement, the per-town maxima are read over the same boxes, so equal curves read equal.
	_ok(_median(on_turn) <= _median(map_turn) + 1.0, "SMOOTH: the median town's sharpest turn is no sharper than the map curve's own (%.1f, map %.1f deg)" % [_median(on_turn), _median(map_turn)])
	_ok(own_off > 0, "control: with it off the raw trace has corners the map curve does not (%d)" % own_off)
	_ok(_median(kept) < 0.25, "nothing collapses: buildings move by under 25%% in the median (%.3f)" % _median(kept))

	## Ruling LA (a): no stream town is under the plate frame any more (see `_under_frame`); one that is, is a failure, not
	## a skip. Graded before the `--quick` return (Plate frame follow-ups item 3, 2026-12-20), so `--quick --mutate frame`
	## reds too: it used to run only on the frame legs.
	var under_frame: Array = []
	for sr in stream_rows:
		if stream_ks.has(sr["k"]) and int(sr["nb"]) >= 60 and _under_frame(places[int(sr["k"])]):
			under_frame.append(int(sr["k"]))
	_ok(under_frame.is_empty(), "no stream town with 60 or more buildings stands under the plate frame (Ruling LA (a)): %s" % [under_frame])

	if _quick:
		bridge.param_set("urban_river_smooth", true)
		_finish()
		return
	print("\n== 5. the frames ==")
	## Four towns: the biggest by buildings among those whose river visibly changed (an off turn of 40 deg or more).
	var cand: Array = []
	for r in rows:
		if float(r["off"]["turn"]) >= 40.0 and float(r["off"]["offset"]) > 100.0 and int(r["bo"]) >= 150:
			cand.append(r)
	cand.sort_custom(func(x, y): return int(x["bo"]) > int(y["bo"]))
	if not _streams_only:
		_ok(cand.size() >= TOWNS_FRAMED, "at least %d river towns with a visibly bent raw river to frame (%d)" % [TOWNS_FRAMED, cand.size()])
	var cols := ["cv_off_z1", "cv_on_z1", "cv_off_z4", "cv_on_z4", "map_x1", "map_x4", "map_off_deep", "map_on_deep"]
	var sheet: Dictionary = {}
	var frame_towns: Array = []
	for ci in mini(0 if _streams_only else TOWNS_FRAMED, cand.size()):
		frame_towns.append([int(cand[ci]["k"]), int(cand[ci]["bo"])])
	## Two stream towns as well (RR-T2): by class (`stream_ks`), the largest by buildings that has a quay street (the frame
	## RR-T2 asks for is a stream town with its quay), else the largest.
	var scand: Array = []
	for sr in stream_rows:
		if stream_ks.has(sr["k"]) and int(sr["nb"]) >= 60:
			scand.append(sr)
	scand.sort_custom(func(x, y): return [mini(int(x["qb"]), 1), int(x["nb"])] > [mini(int(y["qb"]), 1), int(y["nb"])])
	for sr in scand.slice(0, 2):
		frame_towns.append([int(sr["k"]), int(sr["nb"])])
	_ok(scand.size() >= 2, "at least two stream towns with 60 or more buildings to frame (%d)" % scand.size())
	print("  stream towns framed: %s" % [scand.slice(0, 2).map(func(x): return "#%d quay %d laid %.0f m drawn %.0f m" % [int(x["k"]), int(x["qb"]), float(x["wb"]), float(x["dm"])])])
	for ft in frame_towns:
		var k: int = int(ft[0])
		var s: Dictionary = places[k]
		print("  town #%d (%d, %d), %d buildings" % [k, int(s["x"]), int(s["y"]), int(ft[1])])
		_ok(not _under_frame(s), "town #%d stands inside the plate interior, so its map frames can show it (RR-T2 map-edge framing)" % k)
		var cvs := {}
		for state in ["off", "on"]:
			bridge.param_set("urban_river_smooth", on_state if state == "on" else false)
			_app.viewport.forget_all_urban_layouts()
			_app.open_city_viewer(k)
			await _frames(12)
			var cv = _app.city_viewer_window
			## A shell whose scripts failed to load has no viewer: fail now, not at the watchdog 25 minutes on.
			if cv == null:
				_ok(false, "the City Viewer window exists (a shell script failed to load: see SCRIPT ERROR above)")
				_finish()
				return
			## The phone's viewer is its own full-screen sheet (`DccWidgets.phone_window`): its size is not ours to set.
			if not _phone_form:
				cv.size = Vector2i(1560, 960)
				cv.position = Vector2i(20, 20)
			await _frames(8)
			cv._look_picker.select(0)
			cv._look_picker.item_selected.emit(0)
			await _frames(3)
			var focus: Vector2 = cv._layout.get("market", Vector2.ZERO)
			for z in [1.0, 4.0]:
				cv._reset_view()
				await _frames(2)
				cv._zoom = z
				var box: Rect2 = cv._fit_box()
				var sz: Vector2 = cv._canvas.size
				var fit: float = minf((sz.x - 32.0) / maxf(1.0, box.size.x), (sz.y - 32.0) / maxf(1.0, box.size.y))
				var vs: float = fit * z
				if z > 1.0:
					cv._pan = sz * 0.5 - focus * vs - ((sz - box.size * vs) * 0.5 - box.position * vs)
				else:
					cv._pan = Vector2.ZERO
				cv._canvas.queue_redraw()
				await _frames(4)
				var rect := Rect2(cv._canvas.get_global_transform_with_canvas().origin + Vector2(cv.position), cv._canvas.size)
				## The phone sheet is laid out in logical px (`visible`, 412 wide at --vp 1080x2340) and the SubViewport is `--vp` px:
				## a crop in logical px reads a corner of the sheet, a 412 x 330 patch of header (RR-T2, 2026-12-20: 32 to 65 colours
				## on frames that show a full plan). Scale by the sheet's own ratio. 1.0 off the phone form (desktop frames unchanged).
				if _phone_form:
					var k_px: float = 1.0 if _mutate == "phonecrop" else float(_vp.size.x) / cv._canvas.get_viewport().get_visible_rect().size.x
					rect = Rect2(rect.position * k_px, rect.size * k_px)
				var im := await _shot(rect)
				im.save_png(_out.path_join("town%d_cv_%s_z%d.png" % [k, state, int(z)]))
				if _phone_form:
					(await _shot(Rect2(Vector2.ZERO, Vector2(_vp.size)))).save_png(_out.path_join("town%d_cv_%s_z%d_full.png" % [k, state, int(z)]))
				## 2026-12-05, measured on this count (15 levels a channel, every third pixel): the 2026-11-29 frames of a
				## viewer whose look script failed to load (a dark plate with its pins) read 13 to 39 colours; drawn town
				## plans read 107 to 187. 80 sits between them.
				## The phone form's bar is 50: measured 2026-12-20 on correctly cropped phone frames of full plans and of a hamlet at
				## x4 (65 to 69 colours, flat ground and few roofs); the dark-plate figure above is the desktop's. The crop itself is
				## checked by its width (`--mutate phonecrop` reads the logical crop and must fail both).
				_ok(_distinct(im) > (50 if _phone_form else 80), "town #%d City Viewer frame (%s, x%d) drew a town plan (%d colours)" % [k, state, int(z), _distinct(im)])
				_ok(not _phone_form or im.get_width() * 10 >= _vp.size.x * 9, "town #%d phone City Viewer crop spans the sheet (%d of %d px wide)" % [k, im.get_width(), _vp.size.x])
				cvs["%s_z%d" % [state, int(z)]] = im
			cv.hide()
			await _frames(4)
			## The map: opening frame and x4 (identical off and on: the map draws no town plan there), then deep.
			var host = _app.viewport
			var vrect: Rect2 = host.get_global_rect()
			if state == "off":
				host.reset_view()
				await _frames(6)
				host.move_view_to(float(s["x"]), float(s["y"]))
				await _frames(6)
				var m1 := await _shot(vrect)
				m1.save_png(_out.path_join("town%d_map_x1.png" % k))
				cvs["map_x1"] = m1
				host.reset_view()
				await _frames(4)
				host._zoom_at(host.size * 0.5, 4.0)
				host.move_view_to(float(s["x"]), float(s["y"]))
				await _frames(8)
				cvs["map_x4"] = await _shot(vrect)
				cvs["map_x4"].save_png(_out.path_join("town%d_map_x4.png" % k))
			host.reset_view()
			await _frames(4)
			var steps := 0
			while steps < 90 and host.overlay._urban_layout_alpha(host.overlay.displayed_rect()) < 0.99:
				host.zoom_step(1.35)
				host.move_view_to(float(s["x"]), float(s["y"]))
				steps += 1
			host.move_view_to(float(s["x"]), float(s["y"]))
			await _frames(40)
			var md := await _shot(vrect)
			md.save_png(_out.path_join("town%d_map_%s_deep.png" % [k, state]))
			cvs["map_%s_deep" % state] = md
			_ok(_distinct(md) > 30, "town #%d deep map (%s) drew (%d colours, %d zoom steps)" % [k, state, _distinct(md), steps])
		var d_cv := 0
		var a1: Image = cvs["off_z1"]
		var b1: Image = cvs["on_z1"]
		for y in range(0, mini(a1.get_height(), b1.get_height()), 4):
			for x in range(0, mini(a1.get_width(), b1.get_width()), 4):
				if absf(a1.get_pixel(x, y).r - b1.get_pixel(x, y).r) + absf(a1.get_pixel(x, y).g - b1.get_pixel(x, y).g) + absf(a1.get_pixel(x, y).b - b1.get_pixel(x, y).b) > 0.03:
					d_cv += 1
		_ok(d_cv > 50, "town #%d: the City Viewer frames differ off to on (%d sampled pixels; control)" % [k, d_cv])
		sheet[k] = cvs
	## The combined sheet: a row per town, eight columns, each cell 400 px wide.
	var cw := 400
	var rows_n := sheet.size()
	if rows_n > 0:
		var cell_h := 250
		var out_img := Image.create(cw * cols.size(), cell_h * rows_n, false, Image.FORMAT_RGBA8)
		out_img.fill(Color.WHITE)
		var ri := 0
		for k in sheet.keys():
			var cvs: Dictionary = sheet[k]
			for ci in cols.size():
				var key: String = cols[ci]
				var src = cvs.get(key.substr(3) if key.begins_with("cv_") else key)
				if src == null:
					continue
				var im: Image = src.duplicate()
				var sc := minf(float(cw) / float(im.get_width()), float(cell_h) / float(im.get_height()))
				im.resize(int(im.get_width() * sc), int(im.get_height() * sc), Image.INTERPOLATE_LANCZOS)
				out_img.blit_rect(im, Rect2i(0, 0, im.get_width(), im.get_height()), Vector2i(ci * cw, ri * cell_h))
			ri += 1
		out_img.save_png(_out.path_join("combined.png"))
	bridge.param_set("urban_river_smooth", true)
	_finish()

func _finish() -> void:
	print("RESULT: %s (%d failed) checks=%d" % ["PASS" if _fails == 0 else "FAIL", _fails, _checks])
	get_tree().quit(0 if _fails == 0 else 1)
