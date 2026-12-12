extends RefCounted
## The map look for a town plan (CITY_MAP_LOOK_SCOPE.md milestone CL-1, Ruling EW).
##
## **What this is.** The second of two town styles. `urban_layout_draw.gd` is the ONE shared entry point (the
## City Viewer, the map's town layer, the right-dock thumbnail and the 16K/32K export copy all call its
## `draw_layout`); when `UrbanLayoutDraw.look_is_map()` it hands the whole draw to `draw_layout` below, with the
## same arguments and the same contract, so no surface can show a different look from another. The shipped
## ink-and-parchment plan stays in that file, byte-identical, and is the default (Ruling EW Q2: keep both).
##
## **What it must never do.** It draws only what the engine's `urban_layouts()` dictionary holds (every polygon,
## street, ring, tree and field is the engine's, nothing is invented), it never reads the engine itself, and it
## never changes geometry: this is a render-only restyle (CL-0 proves the layout bytes are unchanged). The
## wall-hugs-the-town layout change of Ruling EW item 1 is a separate engine step and is NOT here.
##
## **What differs from the ink plan** (the milestone's four asks):
##   1. Ground from the terrain: `layout["ground_color"]` is the base map's own colour at the town
##      (`EngineBridge.settlement_ground_colour`); the fields, the dirt inside the wall and the tree canopies are
##      derived from it, so a grassland town, a desert one and a snowy one differ. A layout without the key gets
##      the neutral parchment `UrbanLayoutDraw.GROUND`, never a stand-in green.
##   2. The citadel is drawn as a fortification: curtain band with crenellations, round towers, a gate with
##      flanking gatehouse towers and a paved threshold, a paved court and a keep with turrets, all from the
##      layout's `citadel_*` geometry. It is not a pin.
##   3. Dark outlined roofs with ridge and slope lines; a stone wall band with outlined round towers and paved
##      gates; tan streets and plazas; outlined clumped trees; furrowed fields.
##   4. (CL-9) The harbour: deep water with a lighter shore band drawn inside the water's edge, wooden piers with
##      planks and a stone breakwater mole, from the layout's `harbour` key (`urban_bridge.rs`: `piers`, `mole`).
##   5. (CL-8) A title, "THE CITY OF <NAME>" (the word follows the settlement's kind), in a bundled serif display
##      face with a dark stroke at the top-left of the town. The City Viewer draws it itself (`draw_title`), clamped
##      inside its canvas so it stays on screen at every zoom; the map's town layer and the export draw it from
##      `draw_layout` when the town is wide enough on screen (`TITLE_MIN_BOX_PX`) to carry one.
##
## **Every colour below is a labelled judgement** read off the owner's reference image (a WorldAnvil city map,
## screenshot not stored: third-party art) and then checked against the scratch render
## `cartalith-native/docs/evidence/city-look-2026-11-13/example_before_after.png`. None is a measurement.
##
## **Fill guard.** Every polygon fill goes through `UrbanLayoutDraw._fill_ground_polygon` (which survives a
## triangulation failure at deep zoom: 42 failures at x64 once) or checks `Geometry2D.triangulate_polygon` first.

const BASE := preload("res://shell/urban_layout_draw.gd")

## Dirt and street tan of the reference. The terrain ground is mixed toward this to make the dirt inside the
## wall, so the paved and worn areas read as one family on every terrain.
const TAN := Color(0.80, 0.74, 0.55)
## How far the dirt inside the wall and inside blocks moves from the terrain toward `TAN`. Judgement: enough
## that a green meadow town has clearly tan streets and yards, little enough that a snowy ground still reads
## pale rather than becoming brown.
const DIRT_MIX := 0.62
## And the wall's whole interior, a shade less tan than the blocks so the built mass reads against it.
const INTERIOR_MIX := 0.38
## Street fill and its edge ("casing"), the reference's tan paving and its darker kerb.
const STREET := Color(0.84, 0.78, 0.60)
const STREET_EDGE := Color(0.55, 0.47, 0.30, 0.9)
## Plaza paving: paler than the street.
const PLAZA := Color(0.86, 0.81, 0.64)
const PLAZA_EDGE := Color(0.50, 0.43, 0.28)
## Roofs: dark brown with a lighter slope line each side of the ridge.
const ROOF := Color(0.27, 0.16, 0.10)
const ROOF_LIGHT := Color(0.52, 0.34, 0.24)
const ROOF_RIDGE := Color(0.72, 0.52, 0.36)
const INK := Color(0.10, 0.07, 0.05)
## Stone for the wall and the citadel: a light dressed stone, a dark outline, a tower fill and a keep stone.
const STONE := Color(0.58, 0.55, 0.50)
const STONE_DARK := Color(0.22, 0.20, 0.18)
const TOWER := Color(0.50, 0.47, 0.43)
const TOWER_TOP := Color(0.66, 0.63, 0.58)
const KEEP_STONE := Color(0.60, 0.56, 0.50)
const KEEP_ROOF := Color(0.42, 0.40, 0.38)
const PAVING := Color(0.78, 0.74, 0.64)
const COURT := Color(0.84, 0.80, 0.68)
## Trees: canopy, highlight and the dark rim that makes a clump read as drawn.
const CANOPY := Color(0.24, 0.48, 0.14)
const CANOPY_HI := Color(0.40, 0.62, 0.22)
const CANOPY_RIM := Color(0.08, 0.17, 0.06)
## How far a canopy is pulled toward the ground colour, so a tree on pale or dry ground is not a saturated
## green blob. Judgement.
const CANOPY_GROUND_MIX := 0.15
## Water: deep blue with a lighter shore and a sand line, the reference's sea.
const SEA := Color(0.06, 0.17, 0.36)
const SEA_SHORE := Color(0.20, 0.42, 0.55)
const SAND := Color(0.86, 0.80, 0.62)
## Harbour timber (CL-9): the pier deck, its darker plank joints and its dark outline. Judgement, read off the
## reference's pier: a warm mid brown deck with darker cross-planks.
const PIER_WOOD := Color(0.58, 0.41, 0.24)
const PIER_PLANK := Color(0.34, 0.22, 0.12)
const PIER_EDGE := Color(0.13, 0.08, 0.05)
## A pier deck's width and its plank pitch, in metres. Judgement: the engine's pier is a bare segment of 13 to 54 m
## (`water.rs`, `Pier`), and a real timber jetty is a few metres wide.
const PIER_WIDTH_M := 3.4
const PIER_PLANK_PITCH_M := 1.1
## The breakwater mole's width, in metres. Judgement.
const MOLE_WIDTH_M := 7.0
## The shallow-water band along a shore, in metres, and its floor and ceiling in screen pixels, so it stays a band
## and neither a hair nor a lake of its own at any zoom. Judgement, from the reference's sea.
const SHORE_BAND_M := 8.0
const SHORE_BAND_MIN_PX := 3.0
const SHORE_BAND_MAX_PX := 22.0
## The title (CL-8). Cream fill over a dark stroke: the pair is far above 4.5:1 and the stroke keeps it readable
## over grass, dirt and water alike (judgement, read off the reference's lettering).
const TITLE_FILL := Color(0.97, 0.93, 0.80)
const TITLE_STROKE := Color(0.09, 0.06, 0.04)
## The title's size range in pixels, its stroke range (the milestone's 6 to 10 px), and the share of the text's
## width it may take of the town's. The size is the largest of these that fits.
const TITLE_MIN_PX := 22.0
const TITLE_MAX_PX := 72.0
const TITLE_STROKE_MIN_PX := 6.0
const TITLE_STROKE_MAX_PX := 10.0
const TITLE_STROKE_PER_SIZE := 0.25
const TITLE_BOX_SIZE_SHARE := 0.040
const TITLE_FIT_SHARE := 0.80
## The map's town layer and the export draw a title only when the town is at least this many pixels wide: below it
## the lettering would be a smudge, or larger than the town. Judgement.
const TITLE_MIN_BOX_PX := 480.0
## Ruling JY item 3 (owner, 2026-12-12): the gap kept between a phone title and the screen's left and right edges, in screen px.
## 12 px is the strip's own side margin (`ToolStrip.EDGE_DP`), so the title and the chrome under it share one edge. Judgement.
const TITLE_VIEW_MARGIN_PX := 12.0
## `draw_multiline_string`'s break flags for a wrapped phone title: the default's mandatory and word breaks, plus ADAPTIVE, which
## breaks inside a word only when that one word is wider than the line, so a name wider than the screen still wraps. (Plain
## GRAPHEME_BOUND broke "...LVELRES" / "T" at the last letter that fitted: measured 2026-12-12.)
const TITLE_WRAP_FLAGS := TextServer.BREAK_MANDATORY | TextServer.BREAK_WORD_BOUND | TextServer.BREAK_ADAPTIVE
## The bundled title face: Cinzel (a variable-weight serif display face by the Cinzel Project Authors,
## SIL Open Font License 1.1). Source: https://github.com/google/fonts/tree/main/ofl/cinzel , licence text
## https://github.com/google/fonts/blob/main/ofl/cinzel/OFL.txt (also `fonts/Cinzel-OFL.txt`, verbatim), page
## https://fonts.google.com/specimen/Cinzel . Bundled, never the OS's, so it is the same on Android.
const TITLE_FONT_FILE := preload("res://fonts/Cinzel-Variable.ttf")
## Glyphs Cinzel lacks (it is Latin only) fall back to the shell's bold sans, so a name never draws a tofu box.
const TITLE_FALLBACK_FILE := preload("res://fonts/FiraSans-Bold.ttf")
## The weight axis value for the title (the variable font runs 400 to 900).
const TITLE_WEIGHT := 700
## Field wheat tone mixed toward the ground, and how far.
const FIELD_TONE := Color(0.62, 0.58, 0.30)
const FIELD_MIX := 0.48
## Rows drawn per field are capped: a field's furrows are a polygon clip per row, redone on every pan.
const FURROW_ROWS_MAX := 36
## Smallest furrow spacing in screen pixels.
const FURROW_STEP_MIN_PX := 4.0
## A field smaller than this many pixels across gets no furrows (they would be a haze).
const FURROW_MIN_FIELD_PX := 12.0
## A roof must be this many pixels across before it earns its slope lines (the ink plan's own
## `ROOF_DETAIL_MIN_PX` is 9; the extra lines need a little more room).
const SLOPE_MIN_PX := 12.0
## The wall band must be this many pixels wide before the crenel dashes on top of it are drawn.
const CRENEL_MIN_BAND_PX := 5.0


## The town's ground colour: the layout's own `ground_color` when the bridge supplied one, else the neutral
## parchment. Never a stand-in green (Ruling EW item 1).
static func ground_of(layout: Dictionary) -> Color:
	var g: Variant = layout.get("ground_color", null)
	return g if g is Color else BASE.GROUND


## The dirt colour for `ground` (see `DIRT_MIX`).
static func dirt_of(ground: Color) -> Color:
	return ground.lerp(TAN, DIRT_MIX)


## Fills `rect` with the town's ground and mottles it with deterministic darker blotches so a large flat
## area does not read as a flat swatch. The blotch seed is a constant, so the same rect gives the same pixels
## on every call and on every surface. Used by the City Viewer and the thumbnail; the map's town layer has the
## map under it and calls neither.
static func draw_ground(ci: CanvasItem, rect: Rect2, layout: Dictionary) -> void:
	var g := ground_of(layout)
	ci.draw_rect(rect, g)
	var rng := RandomNumberGenerator.new()
	rng.seed = 7
	var n := clampi(int(rect.size.x * rect.size.y / 6000.0), 12, 260)
	var dark := g.darkened(0.25)
	for i in n:
		var c := rect.position + Vector2(rng.randf() * rect.size.x, rng.randf() * rect.size.y)
		ci.draw_circle(c, rng.randf_range(10.0, 34.0), Color(dark.r, dark.g, dark.b, 0.10))


## The same contract as `UrbanLayoutDraw.draw_layout` (read its doc comment for `to_screen`, `m_scale`,
## `px_floor`, `detail` and `draw_water`): draws the whole town in the map look. Draws nothing at
## `alpha <= 0`. Never mutates `layout`.
static func draw_layout(ci: CanvasItem, layout: Dictionary, to_screen: Callable,
		m_scale: float, px_floor: float, alpha: float, show_route_ends: bool,
		detail: float = 1.0, draw_water: bool = true, with_title: bool = true) -> void:
	if alpha <= 0.0:
		return
	var ground := ground_of(layout)
	var tint := func(c: Color) -> Color:
		return Color(c.r, c.g, c.b, c.a * alpha)
	var project := func(poly: PackedVector2Array) -> PackedVector2Array:
		var out := PackedVector2Array()
		for p in poly:
			out.append(to_screen.call(p))
		return out

	# Ground first: the fields, then the water over them, then the built-up ground.
	_draw_farmland(ci, layout, project, m_scale, px_floor, alpha, detail, ground)
	if draw_water:
		_draw_water(ci, layout, project, m_scale, px_floor, tint)
	_draw_town_ground(ci, layout, project, tint, ground)
	if detail >= 1.0:
		BASE._draw_fences(ci, layout, project, m_scale, px_floor, alpha)
	_draw_streets(ci, layout, project, m_scale, px_floor, tint)

	# The wall: the stone band for a curtain; the ink plan's own palisade, ditch and bastioned strokes
	# otherwise (those three have no reference-image counterpart to restyle toward).
	var style := String(layout.get("wall_style", "curtain"))
	if style == "curtain":
		_draw_curtain(ci, layout, project, to_screen, m_scale, px_floor, alpha, detail)
	else:
		BASE._draw_wall(ci, layout, project, to_screen, m_scale, px_floor, alpha)

	_draw_trees(ci, layout, to_screen, m_scale, px_floor, alpha, detail, ground)
	_draw_roofs(ci, layout, to_screen, m_scale, px_floor, alpha, detail)
	BASE._draw_worship(ci, layout, project, to_screen, m_scale, px_floor, alpha, detail)
	_draw_citadel(ci, layout, project, to_screen, m_scale, px_floor, alpha, detail)
	if draw_water:
		# The mask paints `tint.call(WATER)`; this tint ignores its argument and answers the look's own sea.
		BASE._draw_water_mask(ci, layout, project, func(_c: Color) -> Color:
			return Color(SEA.r, SEA.g, SEA.b, alpha))
		# The mask repaints flat deep water over the real shore, so the shallow band goes back on top of it.
		_draw_shore_band(ci, layout, project, m_scale, px_floor, tint)
	# CL-9: the engine's piers and mole, over the water and under the props (the bollards stand on the pier roots).
	_draw_harbour(ci, layout, project, m_scale, px_floor, tint)
	# Props after the water mask, as in the ink plan: the crane and bollards belong on the water.
	BASE._draw_details(ci, layout, to_screen, m_scale, px_floor, alpha, detail, false)

	var plaza: PackedVector2Array = layout.get("plaza", PackedVector2Array())
	if plaza.size() > 2:
		var pp: PackedVector2Array = project.call(plaza)
		pp.append(pp[0])
		ci.draw_polyline(pp, tint.call(PLAZA_EDGE), maxf(px_floor, 1.2 * m_scale), true)
	for m in layout.get("markets", []):
		var mp: PackedVector2Array = m
		if mp.size() < 3:
			continue
		var mpts: PackedVector2Array = project.call(mp)
		BASE._fill_ground_polygon(ci, mpts, tint.call(PLAZA))
		mpts.append(mpts[0])
		ci.draw_polyline(mpts, tint.call(PLAZA_EDGE), maxf(px_floor, 1.0 * m_scale), true)
	if show_route_ends:
		for p in layout.get("route_ends", PackedVector2Array()):
			ci.draw_circle(to_screen.call(p), maxf(px_floor * 1.5, 4.0 * m_scale), tint.call(BASE.ROUTE_END))
	_draw_fountain(ci, layout, to_screen, m_scale, px_floor, tint)
	if with_title:
		_draw_map_title(ci, layout, to_screen, alpha)


## Fields outside the town: a flat fill mixed from the ground, and (at `detail >= 1`) furrow rows along each
## field's longest edge, alternately dark and light, plus a faint outline. Furrows are one `draw_multiline` each
## for dark and light across the whole town, and capped per field (`FURROW_ROWS_MAX`) because every row is a
## polygon clip redone on every pan.
static func _draw_farmland(ci: CanvasItem, layout: Dictionary, project: Callable, m_scale: float,
		px_floor: float, alpha: float, detail: float, ground: Color) -> void:
	var farm: Array = layout.get("farmland", [])
	if farm.is_empty():
		return
	var pasture: PackedByteArray = layout.get("farmland_pasture", PackedByteArray())
	var base_field := ground.lerp(FIELD_TONE, FIELD_MIX)
	var pasture_field := ground.lerp(Color(0.40, 0.52, 0.26), FIELD_MIX)
	var dark_lines := PackedVector2Array()
	var light_lines := PackedVector2Array()
	var edges := PackedVector2Array()
	for i in farm.size():
		var f: PackedVector2Array = farm[i]
		if f.size() < 3:
			continue
		var fp: PackedVector2Array = project.call(f)
		var is_pasture: bool = i < pasture.size() and pasture[i] != 0
		var c: Color = pasture_field if is_pasture else base_field
		BASE._fill_ground_polygon(ci, fp, Color(c.r, c.g, c.b, alpha))
		if detail < 1.0:
			continue
		for k in fp.size():
			edges.append(fp[k])
			edges.append(fp[(k + 1) % fp.size()])
		if is_pasture:
			continue
		_furrows(fp, m_scale, dark_lines, light_lines)
	if not edges.is_empty():
		ci.draw_multiline(edges, Color(INK.r, INK.g, INK.b, 0.35 * alpha), maxf(px_floor * 0.7, 0.5 * m_scale))
	var fw := maxf(px_floor * 1.1, 0.5 * m_scale * 2.0)
	if not dark_lines.is_empty():
		var d := base_field.darkened(0.45)
		ci.draw_multiline(dark_lines, Color(d.r, d.g, d.b, 0.85 * alpha), fw)
	if not light_lines.is_empty():
		var l := base_field.lightened(0.22)
		ci.draw_multiline(light_lines, Color(l.r, l.g, l.b, 0.8 * alpha), fw)


## Appends one field's furrow segments (screen space) to `dark` and `light`. Rows run along the longest edge,
## spaced `max(FURROW_STEP_MIN_PX, 3 m)` apart or wider so at most `FURROW_ROWS_MAX` fit, clipped to the polygon.
static func _furrows(fp: PackedVector2Array, m_scale: float, dark: PackedVector2Array,
		light: PackedVector2Array) -> void:
	var best := 0.0
	var dir := Vector2.RIGHT
	var lo_p := fp[0]
	var hi_p := fp[0]
	for k in fp.size():
		var e := fp[(k + 1) % fp.size()] - fp[k]
		if e.length() > best:
			best = e.length()
			dir = e.normalized()
		lo_p = Vector2(minf(lo_p.x, fp[k].x), minf(lo_p.y, fp[k].y))
		hi_p = Vector2(maxf(hi_p.x, fp[k].x), maxf(hi_p.y, fp[k].y))
	var diag := (hi_p - lo_p).length()
	if diag < FURROW_MIN_FIELD_PX:
		return
	var nrm := Vector2(-dir.y, dir.x)
	var lo := INF
	var hi := -INF
	for p in fp:
		lo = minf(lo, p.dot(nrm))
		hi = maxf(hi, p.dot(nrm))
	var step := maxf(maxf(FURROW_STEP_MIN_PX, 3.0 * m_scale), (hi - lo) / float(FURROW_ROWS_MAX))
	var t := lo + step * 0.5
	var alt := false
	while t < hi:
		var a := nrm * t - dir * diag * 2.0
		var b := nrm * t + dir * diag * 2.0
		for seg in Geometry2D.intersect_polyline_with_polygon(PackedVector2Array([a, b]), fp):
			var sp: PackedVector2Array = seg
			if sp.size() < 2:
				continue
			(light if alt else dark).append(sp[0])
			(light if alt else dark).append(sp[sp.size() - 1])
		alt = not alt
		t += step


## The site's water: deep blue over a lighter shore band and a sand line. `water_poly` is a body; a coastal site
## has none, so the river centreline is stroked instead (the ink plan's own rule). Only when `draw_water`: on the
## map the base map already paints the water underneath.
static func _draw_water(ci: CanvasItem, layout: Dictionary, project: Callable, m_scale: float,
		px_floor: float, tint: Callable) -> void:
	## Ruling JH item 2: where the layout carries the map's drawn river, that is the river (`water` is then empty).
	BASE.SHORE.draw_drawn_river(ci, layout, project, m_scale, px_floor, tint.call(SEA))
	var water: PackedVector2Array = BASE.SHORE.smooth_water_poly(layout)  # drawing only; see `urban_shore.gd`
	if water.size() >= 3:
		var wp: PackedVector2Array = project.call(water)
		var wl := wp.duplicate()
		wl.append(wl[0])
		ci.draw_polyline(wl, tint.call(SEA_SHORE), maxf(px_floor * 8.0, 7.0 * m_scale), true)
		ci.draw_polyline(wl, tint.call(SAND), maxf(px_floor * 3.0, 2.5 * m_scale), true)
		BASE._fill_ground_polygon(ci, wp, tint.call(SEA))
	var river: PackedVector2Array = BASE.SHORE.smooth_river(layout)  # drawing only; see `urban_shore.gd`
	if water.size() < 3 and river.size() >= 2:
		ci.draw_polyline(project.call(river), tint.call(SEA),
			maxf(px_floor * 3.0, float(layout.get("river_w", 20.0)) * m_scale), true)


## The shallow band along the water's edge, on the WATER side (CL-9): the water polygon's outline pulled half a band
## inward and stroked one band wide, in the lighter shore tone. Drawn after the water mask, which repaints flat deep
## water over the layout and would otherwise hide the band. This part only where `water_poly` is a body (the mask's shore is below); a river-only site
## has none and keeps its single stroke. The inset is a `Geometry2D.offset_polygon` in screen space, so the band is
## a constant number of pixels at every zoom (`SHORE_BAND_MIN_PX` to `SHORE_BAND_MAX_PX`); it may return no polygon
## (a body thinner than the band) or several, and either is drawn as it comes. Never draws on land, never changes
## the layout.
##
## The smoothed sea and lake shore of `water_mask_runs` (a bay or lake town, whose `water_poly` is empty) gets the same
## band (2026-12-07; the City Viewer row, now in `archive/OUTSTANDING_DONE_LOG.md`): `urban_shore.gd::mask_band_lines`, inset half a band in
## local metres and cut open along the town box's edge, stroked one band wide. The mask itself is filled flat by
## `_draw_water_mask` just before this, so the band lies on top of it.
static func _draw_shore_band(ci: CanvasItem, layout: Dictionary, project: Callable, m_scale: float,
		px_floor: float, tint: Callable) -> void:
	var band := clampf(SHORE_BAND_M * m_scale, SHORE_BAND_MIN_PX * px_floor, SHORE_BAND_MAX_PX * px_floor)
	if m_scale > 0.0:
		for line in BASE.SHORE.mask_band_lines(layout, BASE.mask_release(layout), band * 0.5 / m_scale):
			ci.draw_polyline(project.call(line), tint.call(SEA_SHORE), band, true)
	var water: PackedVector2Array = BASE.SHORE.smooth_water_poly(layout)  # drawing only; see `urban_shore.gd`
	if water.size() < 3:
		return
	var wp: PackedVector2Array = project.call(water)
	for inner in Geometry2D.offset_polygon(wp, -band * 0.5, Geometry2D.JOIN_ROUND):
		var ring: PackedVector2Array = inner
		if ring.size() < 3:
			continue
		var closed := ring.duplicate()
		closed.append(closed[0])
		ci.draw_polyline(closed, tint.call(SEA_SHORE), band, true)


## The harbour the engine built (CL-9, Ruling EW, `CITY_MAP_LOOK_SCOPE.md` Q9): `layout["harbour"]` is a dictionary
## with `piers` (two points a pier: its root on the water edge, then its tip out in the water) and, on an open
## coast only, `mole` (the breakwater's four-point polyline). Piers are a dark-edged timber deck with a cross-plank
## every `PIER_PLANK_PITCH_M` (coarser when the planks would be closer than two pixels, and none when the deck is
## under three pixels wide), the mole a dark-edged stone band. A layout with no `harbour` key (a landlocked town,
## or one the engine refused a harbour) draws nothing. Never invents a pier: every point is the engine's.
static func _draw_harbour(ci: CanvasItem, layout: Dictionary, project: Callable, m_scale: float,
		px_floor: float, tint: Callable) -> void:
	var h: Variant = layout.get("harbour", null)
	if not (h is Dictionary):
		return
	var hd: Dictionary = h
	var mole: PackedVector2Array = hd.get("mole", PackedVector2Array())
	if mole.size() >= 2:
		var mp: PackedVector2Array = project.call(mole)
		var mw := maxf(px_floor * 3.0, MOLE_WIDTH_M * m_scale)
		ci.draw_polyline(mp, tint.call(STONE_DARK), mw + maxf(px_floor * 1.6, 0.18 * mw), true)
		ci.draw_polyline(mp, tint.call(STONE), mw, true)
	var piers: PackedVector2Array = hd.get("piers", PackedVector2Array())
	var deck := maxf(px_floor * 2.2, PIER_WIDTH_M * m_scale)
	var edge := maxf(px_floor * 1.3, 0.16 * deck)
	var pitch := maxf(PIER_PLANK_PITCH_M * m_scale, 2.2 * px_floor)
	var pp: PackedVector2Array = project.call(piers)
	var i := 0
	while i + 1 < pp.size():
		var a: Vector2 = pp[i]
		var b: Vector2 = pp[i + 1]
		i += 2
		var len := a.distance_to(b)
		if len <= 0.0:
			continue
		ci.draw_line(a, b, tint.call(PIER_EDGE), deck + 2.0 * edge, true)
		ci.draw_line(a, b, tint.call(PIER_WOOD), deck, true)
		if deck < 3.0 * px_floor:
			continue
		# Cross-planks: one short stroke across the deck every `pitch`, all in one multiline.
		var u := (b - a) / len
		var nv := Vector2(-u.y, u.x) * (deck * 0.5)
		var planks := PackedVector2Array()
		var t := pitch * 0.5
		while t < len:
			var c := a + u * t
			planks.append(c - nv)
			planks.append(c + nv)
			t += pitch
		ci.draw_multiline(planks, tint.call(PIER_PLANK), maxf(px_floor * 0.8, 0.12 * pitch))


## The title text of a layout (CL-8): "THE <CITY|TOWN|VILLAGE|HAMLET> OF <NAME>" in capitals, the word following the
## settlement's kind (`place_kind`, set with `place_name` by `EngineBridge.urban_layouts` from the settlement
## itself). `""` when the layout carries no name, so a layout without one draws no title and nothing is invented;
## a kind with no word (unknown) gives the name alone.
static func title_text(layout: Dictionary) -> String:
	var nm := String(layout.get("place_name", "")).strip_edges()
	if nm == "":
		return ""
	var word := ""
	match String(layout.get("place_kind", "")):
		"metropolis", "capital", "city":
			word = "CITY"
		"town":
			word = "TOWN"
		"village":
			word = "VILLAGE"
		"hamlet":
			word = "HAMLET"
	return (nm if word == "" else "THE %s OF %s" % [word, nm]).to_upper()


static var _title_font_cached: Font = null

## The title face: Cinzel at weight `TITLE_WEIGHT`, with the bold sans behind it for any glyph it lacks.
static func title_font() -> Font:
	if _title_font_cached == null:
		var fv := FontVariation.new()
		fv.base_font = TITLE_FONT_FILE
		fv.variation_opentype = {TextServerManager.get_primary_interface().name_to_tag("wght"): TITLE_WEIGHT}
		fv.fallbacks = [TITLE_FALLBACK_FILE]
		_title_font_cached = fv
	return _title_font_cached


## The pixel stroke for a title of `size` px: a quarter of the size, within the milestone's 6 to 10 px.
static func title_stroke_px(size: float) -> float:
	return clampf(size * TITLE_STROKE_PER_SIZE, TITLE_STROKE_MIN_PX, TITLE_STROKE_MAX_PX)


## The largest size up to `want` at which `text` is no wider than `max_w` pixels, or `0.0` when even
## `TITLE_MIN_PX` would not fit. Pure arithmetic over the font's measure.
static func title_fit_size(text: String, want: float, max_w: float) -> float:
	var f := title_font()
	var w := f.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, int(want)).x
	if w <= max_w:
		return want
	var fitted := floorf(want * max_w / maxf(w, 1.0))
	return fitted if fitted >= TITLE_MIN_PX else 0.0


## Draws `text` with its top-left at `top_left`: the dark stroke first, then the cream fill. Returns the rectangle
## it covered (the stroke included), so a caller can place something beside it or assert on it.
## `k` (default 1.0) is the scale of `ci`'s local space over screen px (the map's camera zoom, see `map_title_place`): `size` is
## screen px, `top_left` and the returned rect are local, and the text is drawn through a `1 / k` transform about `top_left`.
## `wrap_w` (screen px, default 0.0 = one line) wraps the text at that width (Ruling JY item 3: a phone title wider than the screen).
static func _draw_title_at(ci: CanvasItem, text: String, top_left: Vector2, size: float, alpha: float, k: float = 1.0,
		glow := false, wrap_w := 0.0) -> Rect2:
	var f := title_font()
	var stroke := title_stroke_px(size)
	var isz := int(size)
	var origin := top_left
	if not is_equal_approx(k, 1.0):
		ci.draw_set_transform(top_left, 0.0, Vector2(1.0 / k, 1.0 / k))
		origin = Vector2.ZERO
	var base := origin + Vector2(stroke * 0.5, f.get_ascent(isz) + stroke * 0.5)
	var dims := title_dims(text, size, wrap_w)
	if glow:   ## Ruling JK item 2: the selected name's glow, behind its stroke (`_draw_map_title` passes it).
		DccTheme.draw_label_glow(ci, f, base, text, isz, int(stroke))
	var stroke_col := Color(TITLE_STROKE.r, TITLE_STROKE.g, TITLE_STROKE.b, alpha)
	var fill_col := Color(TITLE_FILL.r, TITLE_FILL.g, TITLE_FILL.b, alpha)
	if wrap_w > 0.0:
		ci.draw_multiline_string_outline(f, base, text, HORIZONTAL_ALIGNMENT_LEFT, wrap_w, isz, -1, int(stroke), stroke_col, TITLE_WRAP_FLAGS)
		ci.draw_multiline_string(f, base, text, HORIZONTAL_ALIGNMENT_LEFT, wrap_w, isz, -1, fill_col, TITLE_WRAP_FLAGS)
	else:
		ci.draw_string_outline(f, base, text, HORIZONTAL_ALIGNMENT_LEFT, -1, isz, int(stroke), stroke_col)
		ci.draw_string(f, base, text, HORIZONTAL_ALIGNMENT_LEFT, -1, isz, fill_col)
	if not is_equal_approx(k, 1.0):
		ci.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
	return Rect2(top_left, dims / k)


## The screen-px size a title drawn by [method _draw_title_at] covers, stroke included: one line (`wrap_w` 0.0) or wrapped at `wrap_w`.
## The one measure the draw, the returned rect and `map_title_place` share, so a wrapped title's box is what is on screen.
static func title_dims(text: String, size: float, wrap_w := 0.0) -> Vector2:
	var f := title_font()
	var isz := int(size)
	var stroke := title_stroke_px(size)
	if wrap_w > 0.0:
		return f.get_multiline_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, wrap_w, isz, -1, TITLE_WRAP_FLAGS) + Vector2(stroke, stroke)
	return Vector2(f.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, isz).x + stroke, f.get_height(isz) + stroke)


## The City Viewer's title (CL-8): the layout's title at the top-left of `town_rect` (the town's box in canvas
## pixels), moved as far as needed to lie wholly inside `canvas_rect`, so it stays on screen at every zoom and pan
## and never falls off an edge. Sized from the canvas width (`size_px` is the caller's choice; the viewer passes a
## share of its canvas), and shrunk to fit the canvas width. Returns the rectangle drawn, or an empty `Rect2`
## when the layout has no title or nothing fits. Draws nothing in the ink look (the caller checks
## `UrbanLayoutDraw.look_is_map()`).
static func draw_title(ci: CanvasItem, layout: Dictionary, town_rect: Rect2, canvas_rect: Rect2,
		size_px: float, alpha: float = 1.0) -> Rect2:
	var text := title_text(layout)
	if text == "":
		return Rect2()
	var size := title_fit_size(text, clampf(size_px, TITLE_MIN_PX, TITLE_MAX_PX), canvas_rect.size.x - 24.0)
	if size <= 0.0:
		return Rect2()
	var f := title_font()
	var stroke := title_stroke_px(size)
	var w := f.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, int(size)).x + stroke
	var h := f.get_height(int(size)) + stroke
	var pos := town_rect.position + Vector2(8.0, 8.0)
	pos.x = clampf(pos.x, canvas_rect.position.x + 8.0, maxf(canvas_rect.position.x + 8.0, canvas_rect.end.x - w - 8.0))
	pos.y = clampf(pos.y, canvas_rect.position.y + 8.0, maxf(canvas_rect.position.y + 8.0, canvas_rect.end.y - h - 8.0))
	return _draw_title_at(ci, text, pos, size, alpha)


## The map's and the export's title (CL-8): placed at the top-left of the town's box on the plan itself (it pans
## and scales with the town), sized from the town's width on screen, and drawn only when that width is at least
## `TITLE_MIN_BOX_PX`. The "town" is the wall circuit's bounding box (else the buildings', else the site box), the
## City Viewer's own fit box without its padding, taken through `to_screen` so a rotated layout (the map rotates
## every town by its terrain orientation) still has its title upright at the screen-space top-left corner of the
## town. Never draws without a `place_name`. `layout["title_glow"]` (set by `MapOverlay._town_title_layout` while the Label tool
## holds the settlement's name, Ruling JK item 2) draws the selection glow behind it.
static func _draw_map_title(ci: CanvasItem, layout: Dictionary, to_screen: Callable, alpha: float) -> void:
	var place := map_title_place(layout, to_screen)
	if not place.is_empty():
		_draw_title_at(ci, String(place["text"]), place["top_left"], float(place["size"]), alpha, float(place["k"]),
			bool(layout.get("title_glow", false)), float(place["wrap_w"]))


## Where [method _draw_map_title] puts the title and how big, as `{text, size, top_left, rect}` (`rect` is the stroke-inclusive
## box [method _draw_title_at] returns), or `{}` when no title is drawn (no name, a town narrower than `TITLE_MIN_BOX_PX` on
## screen, or no size that fits). One function for the draw and for the Label tool's pick (`MapOverlay.town_title_key_at`), so what
## is hit is exactly what is on screen. Pure.
##
## Ruling IN item 4 (owner, 2026-11-30: the Ruling IF leftover, the town plan's title "movable and resizable by the Label tool like
## other names"): two optional keys of `layout`, set by `MapOverlay._town_title_layout` from the settlement's name row, in
## `to_screen`'s own space. `title_center`: the user moved the name, so the title's box is centred there (a moved name is drawn
## centred where it was put, the convention of a generated label's drag). `title_px`: the user set a size, used as given, with
## none of the default's `TITLE_MIN_PX`/`TITLE_MAX_PX` clamps and no fit to the town's width (the user's size is theirs, as a
## resized pin name is). Without them, the title sits at the town box's top-left at the width-derived size, as before.
##
## **Screen pixels under a scaled canvas (found 2026-11-30, Ruling IN item 4).** The map draws its town layer in its own local
## space, which the camera scales by the zoom `k`; `to_screen` answers local units, so the gate, the size range and the offsets
## here, all authored in screen px, were compared with LOCAL px and the title never drew on the live map (a town's box measured 5
## local px against `TITLE_MIN_BOX_PX` 480 at x64 on a 100 km world). `layout["title_k"]` (default 1.0: the City Viewer, the
## export copy and the ink look, where local is screen) is that zoom: the box width is judged `* k`, sizes are screen px, the text
## is drawn through a `1 / k` transform and the returned `rect` is in local units like every other box the overlay hit-tests.
static func map_title_place(layout: Dictionary, to_screen: Callable) -> Dictionary:
	var text := title_text(layout)
	if text == "":
		return {}
	var box := _town_box(layout)
	var lo := Vector2(INF, INF)
	var hi := Vector2(-INF, -INF)
	for corner in [box.position, Vector2(box.end.x, box.position.y), Vector2(box.position.x, box.end.y), box.end]:
		var q: Vector2 = to_screen.call(corner)
		lo = lo.min(q)
		hi = hi.max(q)
	var k := maxf(float(layout.get("title_k", 1.0)), 0.001)
	if (hi.x - lo.x) * k < TITLE_MIN_BOX_PX:
		return {}
	## Ruling JY item 3 (owner, 2026-12-12): `title_view_x` (`Vector2(left, right)` in `to_screen`'s own space, set only on the phone by
	## `MapOverlay._town_title_layout`) is the span of the screen the title may use. The town's box must be 480 px wide before a
	## title draws, wider than a 393 px phone, so the box's left corner is off screen and a 512 px title started at x = -231. With
	## the key the default-sized title is fitted to the screen's width (scaled down to `TITLE_MIN_PX`, then wrapped at its words
	## below that) and slid into the screen's span, but never past the town's far edge. Without it nothing changes.
	var view_w := 0.0
	var view_x := Vector2.ZERO
	if layout.has("title_view_x"):
		view_x = layout["title_view_x"]
		view_w = (view_x.y - view_x.x) * k - 2.0 * TITLE_VIEW_MARGIN_PX - TITLE_STROKE_MAX_PX
	var size: float
	var wrap_w := 0.0
	if layout.has("title_px"):
		size = maxf(1.0, float(layout["title_px"]))
	else:
		var fit_w := (hi.x - lo.x) * k * TITLE_FIT_SHARE
		if view_w > 0.0:
			fit_w = minf(fit_w, view_w)
		size = title_fit_size(text, clampf((hi.x - lo.x) * k * TITLE_BOX_SIZE_SHARE, TITLE_MIN_PX, TITLE_MAX_PX), fit_w)
		if size <= 0.0:
			if view_w <= 0.0:
				return {}
			size = TITLE_MIN_PX   ## even the smallest single line is wider than the screen: it wraps below
	## A line wider than the screen wraps there: the smallest default size above, and a size the user chose (`title_px`), which is
	## theirs and is not scaled.
	if view_w > 0.0 and wrap_w == 0.0 and title_dims(text, size).x - title_stroke_px(size) > view_w:
		wrap_w = view_w
	var dims := title_dims(text, size, wrap_w) / k
	var top_left := lo + Vector2(6.0, 6.0) / k
	if layout.has("title_center"):
		top_left = Vector2(layout["title_center"]) - dims / 2.0
	elif view_w > 0.0:
		var m := TITLE_VIEW_MARGIN_PX / k
		var x := minf(maxf(top_left.x, view_x.x + m), view_x.y - m - dims.x)
		top_left.x = minf(x, maxf(top_left.x, hi.x - 6.0 / k - dims.x))   ## on screen first, and never past the town's own far edge
	return {"text": text, "size": size, "top_left": top_left, "rect": Rect2(top_left, dims), "k": k, "wrap_w": wrap_w}


## The town's box in model metres: the wall ring's bounding box, else the buildings', else the whole site box.
static func _town_box(layout: Dictionary) -> Rect2:
	var lo := Vector2(INF, INF)
	var hi := Vector2(-INF, -INF)
	for p in layout.get("wall_ring", PackedVector2Array()):
		lo = lo.min(p)
		hi = hi.max(p)
	if not (hi.x > lo.x and hi.y > lo.y):
		for b: PackedVector2Array in layout.get("buildings", []) as Array:
			for p in b:
				lo = lo.min(p)
				hi = hi.max(p)
	if not (hi.x > lo.x and hi.y > lo.y):
		return Rect2(Vector2.ZERO, Vector2(float(layout.get("wm", 1700.0)), float(layout.get("hm", 1250.0))))
	return Rect2(lo, hi - lo)


## Dirt and paving inside the town: the wall ring's whole interior in the lighter interior tone, then every
## block in the dirt tone (so the built mass reads against the open interior), the plaza block paler. Both follow
## the layout: an unwalled town has blocks only.
static func _draw_town_ground(ci: CanvasItem, layout: Dictionary, project: Callable, tint: Callable,
		ground: Color) -> void:
	var ring: PackedVector2Array = layout.get("wall_ring", PackedVector2Array())
	if ring.size() >= 3:
		BASE._fill_ground_polygon(ci, project.call(ring), tint.call(ground.lerp(TAN, INTERIOR_MIX)))
	var dirt := dirt_of(ground)
	var blocks: Array = layout.get("blocks", [])
	var plaza_flags: PackedByteArray = layout.get("block_plaza", PackedByteArray())
	for i in blocks.size():
		var blk: PackedVector2Array = blocks[i]
		if blk.size() < 3:
			continue
		var is_plaza: bool = i < plaza_flags.size() and plaza_flags[i] != 0
		BASE._fill_ground_polygon(ci, project.call(blk), tint.call(PLAZA if is_plaza else dirt))


## Streets: a darker kerb pass then the tan fill, every class, the ink plan's own class order so a primary sits
## on top. Widths are the real carriageway widths widened a quarter (the reference draws its lanes broad), floored
## so a hamlet's lanes stay visible.
static func _draw_streets(ci: CanvasItem, layout: Dictionary, project: Callable, m_scale: float,
		px_floor: float, tint: Callable) -> void:
	var streets: Dictionary = layout.get("streets", {})
	for pass_case in [true, false]:
		for cls in BASE.DRAW_ORDER:
			var segs: PackedVector2Array = streets.get(cls, PackedVector2Array())
			if segs.size() < 2:
				continue
			var w := maxf(px_floor * 1.6, float(BASE.W_FILL.get(cls, 3.0)) * 1.25 * m_scale)
			if pass_case:
				ci.draw_multiline(project.call(segs), tint.call(STREET_EDGE),
					w + clampf(2.0 * m_scale, px_floor, 4.0 * px_floor))
			else:
				ci.draw_multiline(project.call(segs), tint.call(STREET), w)


## The curtain wall in the map look: a dark-outlined stone band round the closed ring, spurs, a light crenel dash
## along its top when the band is wide enough, a round outlined tower at every ring vertex, and each land gate as a
## paved threshold set across the wall. Water gates are not drawn (the bridge omits them; see the ink plan's
## `_draw_wall` for why).
static func _draw_curtain(ci: CanvasItem, layout: Dictionary, project: Callable, to_screen: Callable,
		m_scale: float, px_floor: float, alpha: float, detail: float) -> void:
	var ring: PackedVector2Array = layout.get("wall_ring", PackedVector2Array())
	if ring.size() < 3:
		return
	var band := maxf(px_floor * 2.4, float(BASE.WALL_W["curtain"]) * 1.2 * m_scale)
	var outline := clampf(1.3 * m_scale, px_floor * 1.2, band)
	var rp: PackedVector2Array = project.call(ring)
	rp.append(rp[0])
	var spurs: PackedVector2Array = project.call(layout.get("wall_spurs", PackedVector2Array()))
	ci.draw_polyline(rp, Color(STONE_DARK.r, STONE_DARK.g, STONE_DARK.b, alpha), band + outline * 2.0, true)
	if spurs.size() >= 2:
		ci.draw_multiline(spurs, Color(STONE_DARK.r, STONE_DARK.g, STONE_DARK.b, alpha), band + outline * 2.0)
	ci.draw_polyline(rp, Color(STONE.r, STONE.g, STONE.b, alpha), band, true)
	if spurs.size() >= 2:
		ci.draw_multiline(spurs, Color(STONE.r, STONE.g, STONE.b, alpha), band)
	if detail >= 1.0 and band >= CRENEL_MIN_BAND_PX:
		_crenel_dashes(ci, rp, band, Color(TOWER_TOP.r, TOWER_TOP.g, TOWER_TOP.b, alpha * 0.9))

	var tr := maxf(px_floor * 1.8, float(BASE.WALL_TOWER_R_M) * 1.25 * m_scale)
	for v in ring:
		_round_tower(ci, to_screen.call(v), tr, px_floor, alpha)

	var gates: PackedVector2Array = layout.get("wall_gates", PackedVector2Array())
	var hl := maxf(px_floor * 4.0, 6.0 * m_scale)
	var hd := maxf(px_floor * 3.0, 4.0 * m_scale)
	for g in gates:
		var t := _tangent_at(ring, g)
		var gs: Vector2 = to_screen.call(g)
		# `t` is a model-space direction; the screen direction of the same edge is the difference of two
		# projected points, which stays right whatever rotation `to_screen` carries.
		var ts: Vector2 = (to_screen.call(g + t) as Vector2) - gs
		var ts_n := ts.normalized() if ts.length() > 0.0001 else Vector2.RIGHT
		var ns := Vector2(-ts_n.y, ts_n.x)
		var quad := PackedVector2Array([gs - ts_n * hl - ns * hd, gs + ts_n * hl - ns * hd,
			gs + ts_n * hl + ns * hd, gs - ts_n * hl + ns * hd])
		BASE._fill_ground_polygon(ci, quad, Color(PAVING.r, PAVING.g, PAVING.b, alpha))
		quad.append(quad[0])
		## 1.2 SCREEN pixels, as `px_floor * 1.2`: the literal `maxf(px_floor, 1.2)` was 1.2 LOCAL units, which the map's
		## camera scales to 1.2 x zoom pixels (45 at the town layer's first zoom, 180 at x4), so every gate drew a dark
		## band the size of the town (2026-11-17, the town layer's "dark teardrop smudge"). The City Viewer passes
		## `px_floor` 1.0, where this is the old 1.2.
		ci.draw_polyline(quad, Color(STONE_DARK.r, STONE_DARK.g, STONE_DARK.b, alpha), px_floor * 1.2, true)


## Direction (unit, model space) of the ring edge nearest `p`, for orienting a gate across its wall. Falls back
## to +X on a degenerate ring.
static func _tangent_at(ring: PackedVector2Array, p: Vector2) -> Vector2:
	var best := INF
	var out := Vector2.RIGHT
	for k in ring.size():
		var a := ring[k]
		var b := ring[(k + 1) % ring.size()]
		var d := p.distance_squared_to(Geometry2D.get_closest_point_to_segment(p, a, b))
		if d < best and a.distance_squared_to(b) > 0.0001:
			best = d
			out = (b - a).normalized()
	return out


## One round tower: dark rim, stone body and a lighter roof cap. `r` is the body radius in screen units.
static func _round_tower(ci: CanvasItem, c: Vector2, r: float, px_floor: float, alpha: float) -> void:
	var rim := clampf(r * 0.28, px_floor, r)
	ci.draw_circle(c, r + rim, Color(STONE_DARK.r, STONE_DARK.g, STONE_DARK.b, alpha))
	ci.draw_circle(c, r, Color(TOWER.r, TOWER.g, TOWER.b, alpha))
	ci.draw_circle(c + Vector2(-r * 0.12, -r * 0.14), r * 0.55, Color(TOWER_TOP.r, TOWER_TOP.g, TOWER_TOP.b, alpha))


## Light dashes along the top of a wall band (`pts` is its screen polyline), the crenellation read. One
## `draw_multiline` for the whole ring: a dash per `2 x band` of length.
static func _crenel_dashes(ci: CanvasItem, pts: PackedVector2Array, band: float, col: Color) -> void:
	var seg := PackedVector2Array()
	var dash := band * 0.9
	for k in pts.size() - 1:
		var a := pts[k]
		var b := pts[k + 1]
		var d := b - a
		var len := d.length()
		if len < 0.5:
			continue
		var u := d / len
		var t := dash * 0.5
		while t + dash < len:
			seg.append(a + u * t)
			seg.append(a + u * (t + dash))
			t += dash * 2.0
	if not seg.is_empty():
		ci.draw_multiline(seg, col, maxf(1.0, band * 0.34))


## Trees under the roofs, as outlined clumps: shadow, dark rim, canopy, highlight. Rims first then bodies so
## overlapping crowns merge into one outline. Below `detail` 1 (map zoom) only the canopy disc is drawn, floored
## to a pixel, so a wooded hinterland still shows its greenery without per-tree passes.
static func _draw_trees(ci: CanvasItem, layout: Dictionary, to_screen: Callable, m_scale: float,
		px_floor: float, alpha: float, detail: float, ground: Color) -> void:
	var kinds: PackedStringArray = layout.get("detail_kind", PackedStringArray())
	var geoms: Array = layout.get("detail_geom", [])
	var radii: PackedFloat32Array = layout.get("detail_r", PackedFloat32Array())
	var flags: PackedByteArray = layout.get("detail_flags", PackedByteArray())
	var tc := PackedVector2Array()
	var tr := PackedFloat32Array()
	for n in mini(kinds.size(), geoms.size()):
		if kinds[n] != "tree" or (geoms[n] as PackedVector2Array).is_empty():
			continue
		var fl: int = flags[n] if n < flags.size() else 0
		var rr: float = radii[n] if (fl & 1) != 0 and n < radii.size() else 2.0
		tc.append(to_screen.call((geoms[n] as PackedVector2Array)[0]))
		tr.append(maxf(px_floor * 1.0, rr * m_scale * 1.3))
	if tc.is_empty():
		return
	var body := CANOPY.lerp(ground, CANOPY_GROUND_MIX)
	var hi := CANOPY_HI.lerp(ground, CANOPY_GROUND_MIX)
	var fine := detail >= 1.0
	if fine:
		for n in tc.size():
			ci.draw_circle(tc[n] + Vector2(0.45, 0.65) * tr[n], tr[n] + px_floor, Color(0, 0, 0, 0.25 * alpha))
		for n in tc.size():
			ci.draw_circle(tc[n], tr[n] + maxf(px_floor, tr[n] * 0.22), Color(CANOPY_RIM.r, CANOPY_RIM.g, CANOPY_RIM.b, alpha))
	for n in tc.size():
		ci.draw_circle(tc[n], tr[n], Color(body.r, body.g, body.b, alpha))
		if fine:
			ci.draw_circle(tc[n] + Vector2(-0.25, -0.3) * tr[n], tr[n] * 0.55, Color(hi.r, hi.g, hi.b, alpha))


## One dark-brown outlined roof per building footprint, with a drop shadow, a ridge line and a pair of lighter
## slope lines each side of it. The treatment is chosen from the MEASURED size of a sampled footprint (the same
## rule as the ink plan's `_draw_roofs`, for the same reason: a roof smaller than its own outline turns a dense
## town into a black mass), so `detail` only caps it. A footprint whose screen quad the triangulator refuses is
## skipped, the ink plan's own sub-pixel guard.
static func _draw_roofs(ci: CanvasItem, layout: Dictionary, to_screen: Callable, m_scale: float,
		px_floor: float, alpha: float, detail: float) -> void:
	var buildings: Array = layout.get("buildings", [])
	if buildings.is_empty():
		return
	var tones: PackedFloat32Array = layout.get("building_tone", PackedFloat32Array())
	var quads: Array[PackedVector2Array] = []
	quads.resize(buildings.size())
	for i in buildings.size():
		var b: PackedVector2Array = buildings[i]
		var q := PackedVector2Array()
		if b.size() >= 3:
			for p in b:
				q.append(to_screen.call(p))
			if Geometry2D.triangulate_polygon(q).is_empty():
				q = PackedVector2Array()
		quads[i] = q
	var sizes := PackedFloat32Array()
	var step: int = maxi(1, quads.size() / BASE.ROOF_SAMPLE)
	for i in range(0, quads.size(), step):
		var q: PackedVector2Array = quads[i]
		if q.size() < 3:
			continue
		var r := Rect2(q[0], Vector2.ZERO)
		for p in q:
			r = r.expand(p)
		sizes.append(maxf(r.size.x, r.size.y))
	if sizes.is_empty():
		return
	sizes.sort()
	var lot_px: float = sizes[sizes.size() / 2]
	var want_ink := detail >= 1.0 and lot_px >= BASE.ROOF_INK_MIN_PX
	var want_detail := detail >= 1.0 and lot_px >= BASE.ROOF_DETAIL_MIN_PX

	if want_detail:
		var soff := Vector2(1.4, 1.9) * m_scale
		for q in quads:
			if q.size() < 3:
				continue
			var s := PackedVector2Array()
			for p in q:
				s.append(p + soff)
			ci.draw_colored_polygon(s, Color(0, 0, 0, 0.32 * alpha))
	for i in quads.size():
		var q: PackedVector2Array = quads[i]
		if q.size() < 3:
			continue
		var tone: float = tones[i] if i < tones.size() else 0.5
		var c := ROOF.lerp(ROOF_LIGHT, clampf(tone - 0.35, 0.0, 0.3))
		ci.draw_colored_polygon(q, Color(c.r, c.g, c.b, alpha))
	if not want_ink:
		return
	var edges := PackedVector2Array()
	for q in quads:
		var n := q.size()
		if n < 3:
			continue
		for k in n:
			edges.append(q[k])
			edges.append(q[(k + 1) % n])
	ci.draw_multiline(edges, Color(INK.r, INK.g, INK.b, alpha),
		clampf(0.5 * m_scale, px_floor, maxf(px_floor, lot_px / 3.0)))
	if not want_detail:
		return
	var ridge: PackedVector2Array = layout.get("building_ridge", PackedVector2Array())
	if ridge.size() < 2:
		return
	var rl := PackedVector2Array()
	var slopes := PackedVector2Array()
	var off1 := clampf(1.2 * m_scale, px_floor, lot_px * 0.18)
	var with_slopes := lot_px >= SLOPE_MIN_PX
	for k in range(0, ridge.size() - 1, 2):
		var a: Vector2 = to_screen.call(ridge[k])
		var b: Vector2 = to_screen.call(ridge[k + 1])
		rl.append(a)
		rl.append(b)
		var d := b - a
		if with_slopes and d.length() > 1.0:
			var nrm := Vector2(-d.y, d.x).normalized()
			for o in [-2.0, -1.0, 1.0, 2.0]:
				slopes.append(a + nrm * off1 * o)
				slopes.append(b + nrm * off1 * o)
	if not slopes.is_empty():
		ci.draw_multiline(slopes, Color(ROOF_LIGHT.r, ROOF_LIGHT.g, ROOF_LIGHT.b, 0.7 * alpha), maxf(px_floor, 1.0))
	ci.draw_multiline(rl, Color(ROOF_RIDGE.r, ROOF_RIDGE.g, ROOF_RIDGE.b, alpha), clampf(0.7 * m_scale, px_floor, 2.0 * px_floor))


## The citadel as a walled fortification (Ruling EW item 1; the layout's `citadel_*` keys,
## `cartalith_urban::Citadel`). Drawn, in order:
##   * the paved court (`citadel_court`, else the whole enclosure) over the town beneath;
##   * the curtain: a dark-outlined stone band round the four corners with a gap at `citadel_gate`, crenel dashes
##     along its top;
##   * the keep (`citadel_keep`): dark-outlined stone with a lighter inset roof and a turret at each corner;
##   * the gate: a paved threshold across the gap, with a small gatehouse tower either side;
##   * every `citadel_towers` point as a round outlined tower of `citadel_tower_r` (the four corners AND each place
##     the enclosure meets the town circuit).
## A town without a citadel carries no `citadel_wall`, so nothing is drawn. Radii and widths are in metres times
## `m_scale` with pixel floors, so it reads at every zoom: at map zoom (`detail < 1`) the court, band, keep and
## towers draw without the dashes and turrets.
static func _draw_citadel(ci: CanvasItem, layout: Dictionary, project: Callable, to_screen: Callable,
		m_scale: float, px_floor: float, alpha: float, detail: float) -> void:
	var wall: PackedVector2Array = layout.get("citadel_wall", PackedVector2Array())
	if wall.size() != 4:
		return
	var court: PackedVector2Array = layout.get("citadel_court", PackedVector2Array())
	BASE._fill_ground_polygon(ci, project.call(court if court.size() >= 3 else wall),
		Color(COURT.r, COURT.g, COURT.b, alpha))
	# The enclosure's own footprint, under the court, so a court smaller than the wall leaves a stone apron.
	var gate: Vector2 = layout.get("citadel_gate", wall[0].lerp(wall[1], 0.5))
	var half_gap: Vector2 = (wall[1] - wall[0]).normalized() * (BASE.CITADEL_GATE_GAP_M * 0.5)
	var path := PackedVector2Array([gate + half_gap, wall[1], wall[2], wall[3], wall[0], gate - half_gap])
	var band := maxf(px_floor * 2.8, float(BASE.WALL_W["curtain"]) * 1.4 * m_scale)
	var outline := clampf(1.4 * m_scale, px_floor * 1.2, band)
	var sp: PackedVector2Array = project.call(path)
	ci.draw_polyline(sp, Color(STONE_DARK.r, STONE_DARK.g, STONE_DARK.b, alpha), band + outline * 2.0, true)
	ci.draw_polyline(sp, Color(STONE.r, STONE.g, STONE.b, alpha), band, true)
	if detail >= 1.0 and band >= CRENEL_MIN_BAND_PX:
		_crenel_dashes(ci, sp, band, Color(TOWER_TOP.r, TOWER_TOP.g, TOWER_TOP.b, alpha * 0.9))

	var keep: PackedVector2Array = layout.get("citadel_keep", PackedVector2Array())
	if keep.size() >= 3:
		var kp: PackedVector2Array = project.call(keep)
		BASE._fill_ground_polygon(ci, kp, Color(KEEP_STONE.r, KEEP_STONE.g, KEEP_STONE.b, alpha))
		# The lighter roof, inset: the offset can return nothing for a sliver, which just skips it.
		var inset := Geometry2D.offset_polygon(kp, -maxf(px_floor * 1.5, 3.0 * m_scale))
		if not inset.is_empty():
			BASE._fill_ground_polygon(ci, inset[0], Color(KEEP_ROOF.r, KEEP_ROOF.g, KEEP_ROOF.b, alpha))
		var ko := kp.duplicate()
		ko.append(ko[0])
		ci.draw_polyline(ko, Color(STONE_DARK.r, STONE_DARK.g, STONE_DARK.b, alpha),
			maxf(px_floor * 1.3, 1.4 * m_scale), true)
		if detail >= 1.0:
			var kt := maxf(px_floor * 1.6, 2.4 * m_scale)
			for p in kp:
				_round_tower(ci, p, kt, px_floor, alpha)

	var tr := maxf(px_floor * 2.0, float(layout.get("citadel_tower_r", 6.0)) * m_scale)
	for p in layout.get("citadel_towers", PackedVector2Array()):
		_round_tower(ci, to_screen.call(p), tr, px_floor, alpha)

	# The gate: a paved threshold across the gap and a small gatehouse tower on each side of it.
	var gs: Vector2 = to_screen.call(gate)
	var ga: Vector2 = to_screen.call(gate + half_gap) - gs
	var gl := ga.length()
	if gl > 0.001:
		var u := ga / gl
		var nv := Vector2(-u.y, u.x)
		var hd := band * 0.6
		var quad := PackedVector2Array([gs - u * gl - nv * hd, gs + u * gl - nv * hd,
			gs + u * gl + nv * hd, gs - u * gl + nv * hd])
		BASE._fill_ground_polygon(ci, quad, Color(PAVING.r, PAVING.g, PAVING.b, alpha))
		var gt := maxf(px_floor * 1.6, tr * 0.7)
		_round_tower(ci, gs + u * gl, gt, px_floor, alpha)
		_round_tower(ci, gs - u * gl, gt, px_floor, alpha)


## The market fountain: a stone ring round blue water at the market anchor, the reference's civic centre mark.
## Always drawn (the ink plan draws a ring there too), sized from metres with a floor.
static func _draw_fountain(ci: CanvasItem, layout: Dictionary, to_screen: Callable, m_scale: float,
		px_floor: float, tint: Callable) -> void:
	var m: Vector2 = to_screen.call(layout.get("market", Vector2.ZERO))
	var r := maxf(px_floor * 2.4, 4.5 * m_scale)
	ci.draw_circle(m, r + maxf(px_floor, r * 0.18), tint.call(STONE_DARK))
	ci.draw_circle(m, r, tint.call(Color(0.70, 0.67, 0.61)))
	ci.draw_circle(m, r * 0.72, tint.call(Color(0.20, 0.50, 0.85)))
	ci.draw_circle(m, r * 0.28, tint.call(Color(0.85, 0.93, 1.0)))
