extends Control
class_name ToolOverlay

## §4.5.1's two global-tool overlays: the Region select marquee and the
## Measure ruler path. `map_overlay.gd` draws world DATA (settlements, roads);
## this draws TOOL feedback -- geometry that exists only while a tool is
## armed and is never part of `get_settlements()`/`get_roads()`. Kept as a
## separate control rather than added to `map_overlay.gd` for exactly that
## reason: the two have nothing in common except sharing the same fit rect,
## which `overlay.displayed_rect()` (a small public wrapper added for this)
## already makes available without duplicating the letterbox math.
##
## `MOUSE_FILTER_IGNORE` always -- this control is drawn on top of `overlay`
## so tool feedback isn't hidden behind the terrain, but it must never steal
## a click from `overlay`'s own hit-testing (`map_clicked`/`map_dragged`,
## which this file's own data ultimately comes from, one layer up in `DccApp`).

var overlay: Control   ## `map_overlay.gd` instance -- for `displayed_rect()` only.
## Grid size in cells; every grid-to-screen conversion divides by these. While
## either is 0 (before [`set_grid`]) [`_draw`] draws nothing, so no divide by 0.
var _gw := 0
## Grid height in cells, set by `set_grid` and returned with `_gw` by `grid_cells`; 0 until then,
## in which case `_draw` draws nothing.
var _gh := 0

## The measure chain in grid-cell coordinates (not pixels). Set by
## [`set_measure_points`]; an empty array means no measurement is armed.
var measure_points: PackedVector2Array = []
## `design/Cartalith Measurement Toolbar.dc.html` state 3's Area tool draws
## the same point chain as a **closed ring** (`⏎ close · ⌥ subtract hole`),
## and its Radius tool draws a circle around the first point instead of a
## polyline. Both are a property of the armed measure MODE, not of a second
## set of geometry, so they are two flags on the one chain rather than two
## more `PackedVector2Array`s -- exactly the reasoning `path_preview`'s own
## "one primitive rather than one per domain" comment already applies.
var measure_closed := false
var measure_radius_cells := 0.0   ## `> 0` draws a circle at `measure_points[0]`.
## A/B end labels, drawn only when the mode wants them (Cross-section, which
## is the one measure mode whose two ends are referred to by name everywhere
## else on screen -- the strip's "SECTION A → B", the dock's SECTION LINE).
var measure_end_labels := false
var region_rect := Rect2()   ## Grid-cell coords; zero size means "none".
## True while the region marquee is being dragged (set by [`set_region`]); kept
## for callers and probes, [`_draw`] currently draws both states identically.
var region_dragging := false
## LLM-7: the Assistant's painted region, as round dabs `Vector3(cx, cy, radius)` in grid cells (the
## same numbers `WorldGen.region_describe` rasterises). Empty means none. Drawn as a translucent fill
## with a dashed-look outline per dab; the Assistant's own rectangle is drawn by [`set_region`].
var assist_dabs: Array = []

## §10's "brush ring for paint and sculpt" -- a hollow circle at the cursor,
## radius in grid cells so it scales correctly under zoom the same way the
## brush itself does. Any tool that paints/stamps calls `set_brush_cursor()`
## from its own `on_cursor_sampled` (every `Workspace` already gets this
## forwarded, see `app.gd`'s `_wire_selection`); nothing here knows which
## tool is asking.
var brush_visible := false
var brush_center := Vector2.ZERO   ## Grid coords.
## Brush ring radius in grid cells, set by `set_brush_cursor`; `_draw` draws the ring only when it
## is above 0.
var brush_radius_cells := 0.0
## SH-6: the inner (minimum-pressure) ring's radius in grid cells; 0 draws no inner ring, so every caller that does
## not pass one keeps today's single ring. Drawn only when smaller than the outer ring.
var brush_inner_cells := 0.0
## SH-6: `Time.get_ticks_msec()` at which a PEN-hover ring hides itself, or -1 for a ring that never expires (every
## mouse and every non-hover caller). Checked by `_process`, which runs only while this is set.
var _brush_expire_ms := -1

## Shared by every domain-specific click-chain tool that builds up a path
## before committing it -- Way/Route (§4.5.4, appended stop by stop via
## `way_append_point`/`route_append_stop`) and Sculpt's Freehand mode
## (§5.2, `sculpt_add_point`). One primitive rather than one per domain:
## none of these three know about each other, and whichever is armed is the
## only one that ever calls `set_path_preview` at a time (`app.gd`'s
## armed-tool exclusivity already guarantees that).
var path_preview: PackedVector2Array = []

## CP-5 / the map-width notice's **Show marks** (`COLOUR_PAINT_SCOPE.md` §17 Q5): every colour-paint mark's outline,
## one `PackedVector2Array` of grid-cell coordinates per mark (a stroke's centre line, an area's closed ring), drawn
## as thin lines under the path preview. Presentation only: this node stores what `colour_paint_tool.gd` hands it and
## never reads the engine; an empty array draws nothing. Shown once and cleared by its owner, never left on.
var mark_outlines: Array = []

## FX-08c: the place a row of the waiting list stands for, in grid cells, ringed; `Vector2.INF` draws nothing.
var place_ring := Vector2.INF
## What draws it: a layer of its own, so that the project's picture can be taken without it (`DccApp._capture_preview_png`).
var ring_layer := Control.new()

## ET-D5. The armed brush tool's symmetry, drawn as an axis / centre marker so the
## user sees where the mirror falls BEFORE drawing. Pure presentation: this node
## stores what it was told (`set_symmetry`) and the options the engine is given live
## in the tool's own seam (`world_workspace.gd::_paint_stroke_options` /
## `_sculpt_symmetry`, `infrastructure_workspace.gd::_way_drag_options`), so the
## marker can never change what a stroke does. `"none"` draws nothing.
## `symmetry_mode` is the engine's own name (`none`, `vertical`, `horizontal`, `dual`,
## `radial`), `symmetry_count` the radial copy count, `symmetry_centre` a `Vector2` in
## grid cells (the SAME space and meaning as the engine's `symmetry_center`) or `null`
## for "the engine's default, the grid's lattice centre", and `symmetry_angle` the
## mirror-axis rotation in radians (mirror modes only, as the engine says).
var symmetry_mode := "none"
## Radial copy count of the symmetry guide, default 4; `set_symmetry` stores `maxi(1, count)` and
## `_draw_symmetry` loops over it. Default 4 is the engine's `radial_count` default (mirrors
## `DccToolBar.RADIAL_DEFAULT`).
var symmetry_count := 4
## Symmetry centre as a `Vector2` in grid cells, or null for the engine's default lattice centre
## (see the comment above); `set_symmetry` keeps only a `Vector2`.
var symmetry_centre: Variant = null
## Mirror-axis rotation in radians, set by `set_symmetry`; `symmetry_axes` rotates the base axis by
## it.
var symmetry_angle := 0.0

## Shared by any tool with on-canvas drag handles beyond Region's own
## (hardcoded corner handles, drawn separately below) -- primarily the
## Label tool's resize/rotate/arc handles (`label_handles`'s three
## `HandleCircle`s, §4.5.5). Each entry is `{x, y, r}` in grid-cell coords,
## matching `handle_circle_dict`'s own shape exactly so a caller can pass
## `bridge.label_handles(...)` values through with no reshaping.
var handles: Array = []

## Measure ruler, radius ring, point dots and brush ring colour: `DccTheme`'s
## accent as a literal copy (alpha .95 is judgement); update with the token.
const MEASURE_COLOR := Color(0.878, 0.639, 0.290, 0.95)   ## DccTheme accent.
## Screen-pixel radius of a measure-chain point marker (stroke chrome, so it is
## drawn in screen pixels and never scales with zoom). Judgement, by eye.
const MEASURE_POINT_RADIUS := 3.0
## Region marquee outline and wash: the same accent RGB as [`MEASURE_COLOR`]
## (`DccTheme` accent) at 85% / 10% alpha. Alphas are judgement; the RGB must
## track the accent token if that token changes (it is a literal copy).
const REGION_COLOR := Color(0.878, 0.639, 0.290, 0.85)
## Region marquee interior wash (10% alpha, judgement).
const REGION_FILL := Color(0.878, 0.639, 0.290, 0.10)
## Dash length in screen pixels for the region outline. Judgement, by eye.
const REGION_DASH := 6.0
## Distinct from `MEASURE_COLOR` (a query tool's ruler) -- this is a
## construction preview, an in-progress edit, so it reads as "not committed
## yet" rather than "read-only measurement."
const PATH_PREVIEW_COLOR := Color(0.427, 0.788, 0.667, 0.9)   ## teal
## The mark outlines of Show marks (`mark_outlines`): amber, the colour the notice that offered them is drawn in
## (`DccTheme` `warn`), with a little transparency so the map stays readable under a crowd of them. A labelled judgement.
const MARK_OUTLINE_COLOR := Color(0.878, 0.659, 0.251, 0.85)
## Screen-pixel radius of a path-preview vertex dot; slightly smaller than a
## measure dot so a committed ruler outranks an in-progress path. Judgement.
const PATH_PREVIEW_POINT_RADIUS := 2.6
## Radius of `place_ring`, screen px (dp on a phone): round a settlement's pin, not on it. A judgement.
const PLACE_RING_R := 14.0
## Fill of the on-canvas drag handles.
const HANDLE_COLOR := Color(0.549, 0.816, 1.0, 0.95)   ## `#8fd0ff`, matches the reference's own rotate-handle blue
## Near-black ring around a handle so it reads on both light and dark terrain.
## Judgement, not sourced.
const HANDLE_OUTLINE := Color(0.031, 0.024, 0.016, 0.8)
## ET-D5 symmetry marker ink: the handle blue (`HANDLE_COLOR`'s RGB, `#8fd0ff`) at 85 %
## (alpha is a labelled judgement) -- a third hue, so it reads against the accent
## ruler/brush ring and the teal path preview it can sit under. A literal copy: update
## it with `HANDLE_COLOR`.
const SYMMETRY_COLOR := Color(0.549, 0.816, 1.0, 0.85)
## Screen-pixel dash and width of a symmetry axis, and the radius of the centre ring and
## the length of a radial spoke. Stroke chrome, so screen pixels (never scaled by zoom);
## all four are judgement, by eye.
const SYMMETRY_DASH := 8.0
## Stroke width in screen pixels of a symmetry axis (the centre ring uses it plus 0.4); one of the
## four values the comment above calls judgement by eye.
const SYMMETRY_WIDTH := 1.4
## Radius in screen pixels of the centre ring drawn by `_draw_symmetry`; judgement by eye, per the
## comment above.
const SYMMETRY_CENTRE_R := 6.0
## Length in screen pixels of a radial spoke drawn by `_draw_symmetry`; judgement by eye, per the
## comment above.
const SYMMETRY_SPOKE_LEN := 34.0

## ── Rasterising at screen resolution, not control resolution ────────────────
##
## `ViewportHost` parents this control under `_camera` and scales that camera,
## exactly as it does `map_overlay.gd` -- and Godot does not re-run a
## `CanvasItem`'s draw commands when an ancestor's scale changes, it rescales
## the geometry those commands already produced. So a `draw_polyline` width, a
## `draw_circle` radius, a `draw_dashed_line` dash and a `draw_string`
## `font_size`, all written here in THIS control's local pixels, are magnified
## along with their rasterisation: measured live at 1600x1000, the 1.6 px
## measure ruler rendered **2 px at zoom 1 and 16 px at zoom 6**, and the
## 11 px `A` end-label's bounding box went from 17x18 px to 69x74 px at zoom 4
## -- an 11 px glyph bitmap stretched over four times its size, which is
## precisely the blur the owner reported against `map_overlay.gd` on
## 2026-08-24 (`GUI_GAP_REGISTER.md` §30 / MR-01).
##
## The fix is that file's, verbatim, because the defect is that file's: inside
## `_crisp_begin()`/`_crisp_end()` a `1/zoom` `draw_set_transform` is in force,
## so every coordinate passed to a draw call is a **screen** pixel and every
## size is left alone. `_crisp_begin()` returns the `k` that converts this
## control's local pixels into screen pixels; every position multiplies by it,
## and so does every radius that is a real distance on the map (the brush ring,
## the Radius reading's circle) -- those must keep scaling with zoom, only
## their *stroke* must not.
##
## Unlike `map_overlay.gd`, this is applied to the whole `_draw()` rather than
## to the text and linear layers alone: this control has one transform to enter
## and every primitive it emits is tool chrome, which is screen furniture by
## definition -- a 3 px ruler dot has no business being 24 px across because
## the map underneath it was magnified.
var _camera_zoom := 1.0

## **Observed, not pushed.** `map_overlay.gd` learns the zoom from two
## `set_camera_zoom()` calls `ViewportHost` makes in `_zoom_at()` and
## `reset_view()`; this control reads it off the camera itself. The parent
## *is* `ViewportHost._camera`, and its `scale.x` *is* `_zoom` -- one source,
## and no third call site for a future fourth zoom path (a pinch gesture, a
## "zoom to selection") to forget.
##
## The compare has to happen every frame rather than on a notification.
## `set_notify_transform(true)` was the first attempt and does not work here:
## Godot sends `NOTIFICATION_TRANSFORM_CHANGED` for a `Control`'s own
## transform, and an ancestor's `scale` change does not propagate it to
## children -- measured, the ruler went straight back to 16 px at zoom 6. What
## remains is one float compare per frame against a value that changes a few
## times a second at most, which is cheaper than the redraw it guards.
func _process(_delta: float) -> void:
	_expire_brush_ring()
	var p := get_parent() as Control
	if p == null or is_equal_approx(p.scale.x, _camera_zoom):
		return
	_camera_zoom = p.scale.x
	queue_redraw()

## Enters the screen-pixel drawing space (see the section above): applies a
## `1/zoom` draw transform and returns `k`, the factor that converts local
## pixels to screen pixels. Must be paired with [`_crisp_end`] on every path out
## of [`_draw`], or later draws on this item stay scaled. `k` is floored at
## 0.001 so a zero scale can never divide by zero.
func _crisp_begin() -> float:
	var k := maxf(_camera_zoom, 0.001)
	draw_set_transform(Vector2.ZERO, 0.0, Vector2(1.0 / k, 1.0 / k))
	return k

## Restores the identity draw transform after [`_crisp_begin`].
func _crisp_end() -> void:
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)

## Makes the control click-transparent, redraws on resize and seeds the zoom
## from the parent camera so the first frame is already crisp.
func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	resized.connect(func(): queue_redraw())
	ring_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ring_layer.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)   # without a size nothing of it was on the screen after a zoom
	ring_layer.draw.connect(_draw_place_ring)
	add_child(ring_layer)
	draw.connect(ring_layer.queue_redraw)   # zoom, size and grid are this node's: whatever draws it anew moves the ring
	var p := get_parent() as Control
	if p != null:
		_camera_zoom = p.scale.x

## Sets the grid dimensions the overlay's cell coordinates refer to. Must be
## called after each generation or resize of the map; nothing draws before it.
func set_grid(gw: int, gh: int) -> void:
	_gw = gw
	_gh = gh
	queue_redraw()

## The grid size this overlay was last given (`(0, 0)` before the first `set_grid`).
## Read-only; ET-D5's symmetry-centre pick clamps onto it.
func grid_cells() -> Vector2i:
	return Vector2i(_gw, _gh)

## Replaces the measure chain (grid-cell coordinates) and redraws.
func set_measure_points(points: PackedVector2Array) -> void:
	measure_points = points
	queue_redraw()

## The armed measure mode's own presentation, set once when the mode changes
## (`global_tools.gd`'s `_apply_measure_mode`) rather than on every click.
func set_measure_style(closed: bool, radius_cells: float = 0.0, end_labels: bool = false) -> void:
	measure_closed = closed
	measure_radius_cells = radius_cells
	measure_end_labels = end_labels
	queue_redraw()

## Sets the region marquee, in grid-cell coordinates; a zero-size `rect` clears
## it. `dragging` is recorded in `region_dragging` only.
func set_region(rect: Rect2, dragging: bool = false) -> void:
	region_rect = rect
	region_dragging = dragging
	queue_redraw()

## LLM-7: sets the Assistant's painted region (see [`assist_dabs`]); an empty array clears it.
func set_assist_region(dabs: Array) -> void:
	assist_dabs = dabs
	queue_redraw()

## Shows or hides the brush ring at grid position `(gx, gy)` with the given
## radius in grid cells. Cheap to call every cursor sample; a non-positive
## radius draws nothing.
## SH-6: `inner_cells` is the minimum-pressure radius (0 = none) and `expire_ms` the lifetime of a pen-hover ring
## (0 = never expires, today's behaviour). Both default off, so every existing caller is byte-for-byte unchanged.
func set_brush_cursor(visible_: bool, gx: float = 0.0, gy: float = 0.0, radius_cells: float = 0.0,
		inner_cells: float = 0.0, expire_ms: int = 0) -> void:
	brush_visible = visible_
	brush_center = Vector2(gx, gy)
	brush_radius_cells = radius_cells
	brush_inner_cells = inner_cells
	_brush_expire_ms = Time.get_ticks_msec() + expire_ms if (visible_ and expire_ms > 0) else -1
	queue_redraw()

## SH-6: hides a pen-hover ring `expire_ms` after the last hover sample; called every frame by `_process`, and a
## no-op unless an expiry is pending. It must never hide a ring while a button is held: a stroke's own motion keeps
## refreshing it, but a pen pressed and still for 150 ms is mid-stroke, and blinking the cursor off then would be a bug.
func _expire_brush_ring() -> void:
	if _brush_expire_ms < 0 or Time.get_ticks_msec() < _brush_expire_ms:
		return
	if Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT) or Input.is_mouse_button_pressed(MOUSE_BUTTON_RIGHT):
		_brush_expire_ms = Time.get_ticks_msec() + StylusInput.HOVER_RING_MS
		return
	_brush_expire_ms = -1
	brush_visible = false
	queue_redraw()

## Replaces the shared in-progress path (grid-cell coordinates) and redraws; an
## empty array clears it. Only the one armed click-chain tool may call this.
func set_path_preview(points: PackedVector2Array) -> void:
	path_preview = points
	queue_redraw()

## Rings the point `at` (grid cells), or nothing with `Vector2.INF`. Its owner is `RightDock._choose_waiting`.
func set_place_ring(at: Vector2) -> void:
	place_ring = at
	queue_redraw()

## Replaces the Show marks outlines (an `Array` of `PackedVector2Array`s in grid cells); `[]` clears them.
func set_mark_outlines(outlines: Array) -> void:
	mark_outlines = outlines
	queue_redraw()

## ET-D5. Sets the symmetry marker and redraws. `mode` is the engine's symmetry name
## (an unknown name is stored as `"none"`, drawing nothing, rather than guessed at);
## `count` the radial copy count; `centre` a `Vector2` in grid cells or `null` (the grid
## centre, where the engine puts it when the key is absent); `angle` radians. Must
## never be called with anything the tool has not actually been given, and never talks
## to the engine.
func set_symmetry(mode: String, count: int, centre: Variant, angle: float) -> void:
	symmetry_mode = mode if ["vertical", "horizontal", "dual", "radial"].has(mode) else "none"
	symmetry_count = maxi(1, count)
	symmetry_centre = centre if centre is Vector2 else null
	symmetry_angle = angle
	queue_redraw()

## ET-D5. The marker's centre in grid cells: the stored centre, else the lattice centre
## `((gw-1)/2, (gh-1)/2)` that the engine itself uses when `symmetry_center` is absent
## (`WorldGen::sculpt_begin_stroke_with`'s doc). Read-only; also what a probe compares
## the drawn marker against.
func symmetry_centre_cells() -> Vector2:
	if symmetry_centre is Vector2:
		return symmetry_centre
	return Vector2(float(_gw - 1) * 0.5, float(_gh - 1) * 0.5)

## ET-D5. The unit direction (grid space) of each drawn mirror axis for the current
## mode and angle: the vertical mirror's axis is the grid's y direction rotated by
## `symmetry_angle`, the horizontal mirror's the x direction rotated the same way,
## `dual` has both, `radial` and `none` have none (radial's spokes are not axes).
## Read-only; the probe checks real mirrored strokes against these.
func symmetry_axes() -> Array:
	var out: Array = []
	if symmetry_mode == "vertical" or symmetry_mode == "dual":
		out.append(Vector2(0.0, 1.0).rotated(symmetry_angle))
	if symmetry_mode == "horizontal" or symmetry_mode == "dual":
		out.append(Vector2(1.0, 0.0).rotated(symmetry_angle))
	return out

## ET-D5. Draws the symmetry marker inside `_draw`'s crisp space: each axis as a dashed
## line clipped to the plate (`intersect_polyline_with_polygon` keeps the part INSIDE;
## `clip_polyline_with_polygon` is a difference and returns the part outside, which an
## earlier draft of this function used and drew nothing with), then the centre ring, then (radial) `symmetry_count`
## short spokes. `rect` is the overlay's displayed rect (unscaled) and `k` is
## `_crisp_begin()`'s factor. Draws nothing for `"none"`; never reads the engine.
func _draw_symmetry(rect: Rect2, k: float) -> void:
	var centre_px := _grid_to_screen(symmetry_centre_cells(), rect, k)
	var plate := Rect2(rect.position * k, rect.size * k)
	var plate_poly := PackedVector2Array([plate.position, plate.position + Vector2(plate.size.x, 0.0),
		plate.end, plate.position + Vector2(0.0, plate.size.y)])
	var reach := plate.size.length()
	for axis in symmetry_axes():
		var a: Vector2 = centre_px - (axis as Vector2) * reach
		var b: Vector2 = centre_px + (axis as Vector2) * reach
		for seg in Geometry2D.intersect_polyline_with_polygon(PackedVector2Array([a, b]), plate_poly):
			var s: PackedVector2Array = seg
			if s.size() >= 2:
				draw_dashed_line(s[0], s[s.size() - 1], SYMMETRY_COLOR, SYMMETRY_WIDTH, SYMMETRY_DASH)
	if symmetry_mode == "radial":
		for i in symmetry_count:
			var ang := TAU * float(i) / float(symmetry_count)
			draw_line(centre_px, centre_px + Vector2.RIGHT.rotated(ang) * SYMMETRY_SPOKE_LEN,
				SYMMETRY_COLOR, SYMMETRY_WIDTH, true)
	draw_arc(centre_px, SYMMETRY_CENTRE_R, 0.0, TAU, 24, SYMMETRY_COLOR, SYMMETRY_WIDTH + 0.4, true)
	draw_circle(centre_px, 1.8, SYMMETRY_COLOR, true, -1.0, true)

## `raw` is an `Array` of `{x, y, r}` dicts (grid-cell coords) -- exactly
## `handle_circle_dict`'s shape, so `[bridge.label_handles(...).resize,
## ...rotate, ...arc]` (each a single dict, not the wrapping dict itself)
## can be passed straight through. An entry that is an empty `Dictionary`
## (a `None` handle, e.g. `label_handles` on a `size_mode == "fixed"` label
## which has no resize handle) is silently skipped, not drawn as a
## zero-radius circle.
func set_handles(raw: Array) -> void:
	handles = raw
	queue_redraw()

## `ring_layer`'s drawing, in screen pixels as `_draw`'s (`_crisp_begin`).
func _draw_place_ring() -> void:
	if place_ring == Vector2.INF or _gw <= 0 or _gh <= 0 or overlay == null:
		return
	var k := maxf(_camera_zoom, 0.001)
	ring_layer.draw_set_transform(Vector2.ZERO, 0.0, Vector2(1.0 / k, 1.0 / k))
	draw_ring(ring_layer, _grid_to_screen(place_ring, overlay.displayed_rect(), k), PLACE_RING_R * (DccTheme.phone_scale() if DccTheme.is_phone() else 1.0))

## Draws `place_ring`'s ring on `on`, at `at` with radius `r`, px: this map's, and the 3D view's (`View3DScene._draw_marks`).
static func draw_ring(on: CanvasItem, at: Vector2, r: float) -> void:
	on.draw_arc(at, r, 0, TAU, 48, HANDLE_OUTLINE, r * 0.4, true)
	on.draw_arc(at, r, 0, TAU, 48, MEASURE_COLOR, r * 0.2, true)

## `k` is `_crisp_begin()`'s return: local pixels -> screen pixels. Folded in
## here rather than at every call site so no caller can forget it.
func _grid_to_screen(p: Vector2, rect: Rect2, k: float = 1.0) -> Vector2:
	return (rect.position + Vector2(p.x / _gw, p.y / _gh) * rect.size) * k

## Draws all tool chrome in this order: region marquee, brush ring, measure
## chain (ring / radius circle / polyline, then A/B labels, then point dots),
## symmetry marker (ET-D5), path preview, handles. Everything runs inside the `_crisp_begin()` pair, so
## widths and sizes are screen pixels while positions and map distances are
## scaled by `k`. Draws nothing without a grid or an `overlay`.
func _draw() -> void:
	if _gw <= 0 or _gh <= 0 or overlay == null:
		return
	## `overlay` is deliberately typed `Control` (matching every other file
	## that holds this dynamically-scripted node -- `viewport_host.gd` does
	## the same for the same reason), so GDScript's static analysis can't
	## prove `displayed_rect()` exists on it; plain `var` (no `:=`) sidesteps
	## that the same way `.set_civ_data()`/etc. calls elsewhere already do.
	var rect = overlay.displayed_rect()
	if rect.size.x <= 0.0:
		return

	## Every coordinate below this line is a SCREEN pixel; every width, dash,
	## font size and marker radius is left in screen pixels by not being
	## multiplied at all. See `_crisp_begin()`'s own doc comment above.
	var k := _crisp_begin()
	## The one factor that turns a distance in grid cells into screen pixels --
	## the fit scale and the camera zoom together. Used by the two radii that
	## are real distances on the map (the brush ring, the Radius reading).
	var cell_px: float = (rect.size.x / float(_gw)) * k

	if region_rect.size.x > 0.0 and region_rect.size.y > 0.0:
		var a := _grid_to_screen(region_rect.position, rect, k)
		var b := _grid_to_screen(region_rect.position + region_rect.size, rect, k)
		var screen_rect := Rect2(a, b - a).abs()
		draw_rect(screen_rect, REGION_FILL, true)
		_draw_dashed_rect(screen_rect, REGION_COLOR, 1.4, REGION_DASH)
		## Corner handles, per §4.5.1's own right-dock description ("handles
		## resize it") -- drawn even though resize-by-drag isn't wired yet,
		## so the affordance reads correctly once it is.
		for corner in [screen_rect.position, screen_rect.position + Vector2(screen_rect.size.x, 0),
				screen_rect.position + screen_rect.size, screen_rect.position + Vector2(0, screen_rect.size.y)]:
			draw_rect(Rect2(corner - Vector2(3, 3), Vector2(6, 6)), REGION_COLOR, true)

	## LLM-7: the Assistant's painted region. Each dab is a filled disc at the same translucency as the
	## marquee (where dabs overlap the fill is slightly stronger); the outline is drawn per dab (the union's true edge
	## is the engine's mask, which the Assistant's status line counts).
	for d in assist_dabs:
		var dv := d as Vector3
		var dc := _grid_to_screen(Vector2(dv.x, dv.y), rect, k)
		draw_circle(dc, dv.z * cell_px, REGION_FILL, true, -1.0, true)
	for d in assist_dabs:
		var dv := d as Vector3
		var dc := _grid_to_screen(Vector2(dv.x, dv.y), rect, k)
		draw_arc(dc, dv.z * cell_px, 0, TAU, 40, REGION_COLOR, 1.2, true)

	if brush_visible and brush_radius_cells > 0.0:
		var center_screen := _grid_to_screen(brush_center, rect, k)
		## Radius scales by the SAME fit factor the rest of this control
		## already uses (`rect.size.x / _gw`), not a fixed pixel size --
		## a brush is a real distance on the map, so it has to shrink/grow
		## with zoom exactly like the terrain under it does. `cell_px` carries
		## the camera zoom as well, since inside `_crisp_begin()` the transform
		## no longer supplies it.
		var px_radius: float = brush_radius_cells * cell_px
		draw_arc(center_screen, px_radius, 0, TAU, 48, MEASURE_COLOR, 1.2, true)
		if brush_inner_cells > 0.0 and brush_inner_cells < brush_radius_cells:
			## SH-6: the minimum-pressure edge, dimmer and thinner, so the gap between the rings reads as the span a
			## press will sweep. Scaled by `cell_px` like the outer ring: both are real map distances.
			draw_arc(center_screen, brush_inner_cells * cell_px, 0, TAU, 40, Color(MEASURE_COLOR, 0.5), 1.0, true)

	if measure_points.size() > 0:
		var screen_pts := PackedVector2Array()
		for p in measure_points:
			screen_pts.append(_grid_to_screen(p, rect, k))
		if measure_radius_cells > 0.0:
			## Radius mode: the ring the reading describes, plus the spoke
			## that was actually dragged, so the number in the dock has a
			## visible cause.
			var r_px: float = measure_radius_cells * cell_px
			draw_arc(screen_pts[0], r_px, 0, TAU, 64, MEASURE_COLOR, 1.4, true)
			if screen_pts.size() > 1:
				draw_line(screen_pts[0], screen_pts[1], MEASURE_COLOR, 1.0, true)
		elif measure_closed and screen_pts.size() > 2:
			## `draw_colored_polygon` refuses a self-intersecting ring on some
			## drivers, and a measuring ring is allowed to bow-tie mid-draw --
			## so the fill is a plain closed outline plus nothing, not a
			## tessellated face.
			var ring := screen_pts.duplicate()
			ring.append(screen_pts[0])
			draw_polyline(ring, MEASURE_COLOR, 1.6, true)
		elif screen_pts.size() > 1:
			draw_polyline(screen_pts, MEASURE_COLOR, 1.6, true)
		if measure_end_labels and screen_pts.size() > 0:
			var font := DccTheme.mono(1, true)
			draw_string(font, screen_pts[0] + Vector2(6, -6), "A",
				HORIZONTAL_ALIGNMENT_LEFT, -1, 11, MEASURE_COLOR)
			if screen_pts.size() > 1:
				draw_string(font, screen_pts[screen_pts.size() - 1] + Vector2(6, -6), "B",
					HORIZONTAL_ALIGNMENT_LEFT, -1, 11, MEASURE_COLOR)
		## `antialiased` (`draw_circle`'s trailing positional arg) defaults to
		## `false` in Godot 4 -- same jagged-edge-at-zoom fidelity issue
		## `map_overlay.gd`'s settlement pins had (see that file's own
		## antialiasing comment), fixed here for these point/handle markers
		## too since they're the same kind of on-canvas circle.
		for sp in screen_pts:
			draw_circle(sp, MEASURE_POINT_RADIUS, MEASURE_COLOR, true, -1.0, true)
			draw_circle(sp, MEASURE_POINT_RADIUS, Color(0, 0, 0, 0.6), false, 1.0, true)

	## ET-D5: under the path preview, so a stroke being drawn reads on top of the
	## axis it is mirrored about.
	if symmetry_mode != "none":
		_draw_symmetry(rect, k)

	for ol in mark_outlines:
		var pts: PackedVector2Array = ol
		var os := PackedVector2Array()
		for p in pts:
			os.append(_grid_to_screen(p, rect, k))
		if os.size() > 1:
			draw_polyline(os, MARK_OUTLINE_COLOR, 1.4, true)
		elif os.size() == 1:
			draw_circle(os[0], 3.0, MARK_OUTLINE_COLOR, true, -1.0, true)

	if path_preview.size() > 0:
		var pp_screen := PackedVector2Array()
		for p in path_preview:
			pp_screen.append(_grid_to_screen(p, rect, k))
		if pp_screen.size() > 1:
			draw_polyline(pp_screen, PATH_PREVIEW_COLOR, 1.8, true)
		for sp in pp_screen:
			draw_circle(sp, PATH_PREVIEW_POINT_RADIUS, PATH_PREVIEW_COLOR, true, -1.0, true)

	## **`r` is in grid cells, not pixels.** Both producers build it in the same
	## space as `x`/`y`: `label_bridge::handle_circles` offsets it from
	## `LabelBox.px/py` (grid coords), and `icon_bridge::icon_handle` from
	## `IconBox.px/py`. Both floor it at `4.0` — four *cells* — and both are
	## hit-tested at that radius against a grid-space cursor
	## (`labels::label_hit_test`, `IconEditor::hit_test`). This file used to
	## pass it to `draw_circle` untouched, i.e. as four *pixels*, so the drawn
	## handle and the region you could actually grab were different sizes and
	## diverged further the more the map was zoomed. `cell_px` is the same
	## conversion the brush ring above uses, and it makes the circle you see
	## exactly the circle that answers the click.
	for h in handles:
		var hd: Dictionary = h
		if hd.is_empty():
			continue
		var hp := _grid_to_screen(Vector2(hd["x"], hd["y"]), rect, k)
		var hr: float = maxf(4.0, float(hd["r"]) * cell_px)
		draw_circle(hp, hr, HANDLE_COLOR, true, -1.0, true)
		draw_arc(hp, hr, 0, TAU, 16, HANDLE_OUTLINE, 1.0, true)

	_crisp_end()

## Outlines `r` with `draw_dashed_line` on its four sides (Godot has no dashed
## rect primitive). `width` and `dash` are in the current draw space, i.e.
## screen pixels inside [`_draw`]; dashes restart at each corner.
func _draw_dashed_rect(r: Rect2, color: Color, width: float, dash: float) -> void:
	var corners := [r.position, r.position + Vector2(r.size.x, 0), r.position + r.size, r.position + Vector2(0, r.size.y)]
	for i in 4:
		draw_dashed_line(corners[i], corners[(i + 1) % 4], color, width, dash)
