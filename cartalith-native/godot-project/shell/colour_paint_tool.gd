extends RefCounted
## CARTO ▸ Colours ▸ **Paint colour** -- Ruling CN's non-destructive colour
## paint (`COLOUR_PAINT_SCOPE.md` CP-2) and its lava material (CP-1M, §18).
##
## What it does: arms the `colour_paint` map tool; a press-drag-release on the
## map is one stroke, sampled into a polyline in **map kilometres** (the
## engine's convention: origin at the map's top-left edge, `km = g * km_per_cell`
## for the overlay's edge-origin grid coordinates), simplified, and appended to
## the engine's layer as one mark. Material (flat colour or a glow material),
## colour, blend, radius in km, hardness, opacity and land-only are this
## object's brush state; hide and clear act on the layer.
##
## Paint layers (Ruling CS, owner 2026-10-19: default blend **Colour**, and
## *"use paint layers"*): the engine's document is a stack of named layers,
## composited bottom first before the light. The section lists them **top
## first** (as a paint program does), one row each -- show/hide, the name
## (press to make it the active layer, the one strokes go into), lock, move
## up, move down -- with New layer, Rename, Clear layer and Delete layer
## acting on the active one. Every layer edit is one step on this tool's undo
## stack (a whole document before the change), exactly like a stroke.
##
## Why it is its own object: the layer is presentation, not world data
## (`DCC_SHELL_SPEC.md` §4.5.2 keeps WORLD paint in WORLD), so it has its own
## undo stack -- undoing paint never undoes a look change or a sculpt, and the
## reverse (`COLOUR_PAINT_SCOPE.md` §8). A step is the whole document before
## the change (marks are small; §9 measures 5 000 x 40-point marks at 3.98 MB),
## and the stack drops its oldest steps first when it would outgrow what the
## app's undo budget has left (`undo_stats()`'s `budget_bytes - bytes`).
##
## What it must never do: call the engine while `bridge.generating` (every
## bridge call here is gated there and returns "nothing"); invent a scale (with
## no `km_per_cell` the tool says so and paints nothing); or leave a stroke open
## past a release, a tool change or a world change.

## The tool id `app.arm_tool` takes and the click/drag/release handlers key on.
const TOOL_ID := "colour_paint"

## The materials offered, in picker order. `colour` is the flat colour CP-1
## shipped; the others are `EmissiveMaterial` presets -- the same mechanism with
## a different ramp or heat. `heat`, `crack` (density) and `glow` (halo radius,
## km) are the preset's defaults; the sliders below move them per stroke.
## Labelled judgements, chosen on the 2026-10-18 lava frames
## (`cartalith-native/docs/evidence/colour-paint-lava-2026-10-18/`).
##
## `blend` is the material's own default blend, loaded when it is picked (the
## Blend row follows). The flat colour takes Ruling CS's **Colour**. The glow
## materials keep **Replace**, as shipped and as their frames were judged: the
## blend applies to the crust before the light, and a Colour-blended crust
## takes the ground's own lightness -- near-white crust on a snow cone, which
## is not lava. The ruling keeps lava's defaults "as shipped".
const MATERIALS := [
	{"key": "colour", "label": "Colour", "blend": "colour"},
	{"key": "lava", "label": "Lava", "blend": "replace", "ramp": "fire", "heat": 0.75, "crack": 0.5, "glow": 1.5, "crust": Color8(34, 33, 38)},
	{"key": "ember", "label": "Embers", "blend": "replace", "ramp": "fire", "heat": 0.35, "crack": 0.8, "glow": 0.8, "crust": Color8(40, 36, 34)},
	{"key": "ice", "label": "Ice glow", "blend": "replace", "ramp": "ice", "heat": 0.75, "crack": 0.5, "glow": 1.5, "crust": Color8(30, 36, 44)},
	{"key": "toxic", "label": "Toxic glow", "blend": "replace", "ramp": "toxic", "heat": 0.75, "crack": 0.5, "glow": 1.5, "crust": Color8(30, 36, 28)},
]

## Blend modes, in the engine's keys (`ColourBlend::key`). Colour first: the
## owner's default (Ruling CS, 2026-10-19, overriding the scope's measured
## Replace of §3). Replace stays one choice away for a red that must read red
## on snow (Colour there is pink).
const BLENDS := [
	{"key": "colour", "label": "Colour (tint)"},
	{"key": "replace", "label": "Replace"},
	{"key": "multiply", "label": "Multiply"},
]

## Swatches: `COLOUR_PAINT_SCOPE.md` §15's list, verbatim.
const SWATCHES := [
	["Lava red", Color8(200, 30, 18)], ["Ash grey", Color8(120, 118, 112)],
	["Sulphur", Color8(220, 200, 60)], ["Sea blue", Color8(40, 90, 150)],
	["Grass", Color8(86, 140, 58)], ["Sand", Color8(210, 180, 120)],
	["Ochre", Color8(225, 160, 110)], ["Snow", Color8(240, 240, 236)],
]

## A stroke sample is kept once it is this fraction of the brush radius from
## the last kept one. Labelled judgement: dense enough that a fast curve stays
## round, sparse enough that a long stroke stays far under the engine's 4 096
## points per mark.
const SPACING := 0.25
## The simplification tolerance (Ramer-Douglas-Peucker) as a fraction of the
## radius: a point closer than this to the chord is dropped. Labelled judgement:
## a tenth of the radius moves the stroke's edge by less than that.
const SIMPLIFY := 0.1
## The engine's per-mark point cap (`colour_paint::MAX_POINTS_PER_MARK`),
## restated: a stroke is resampled coarser rather than refused at this length.
const MAX_POINTS := 4096

var app: Node
var bridge: Node

## Brush state. `rgb` is the flat colour, or the crust for a material.
var material := "colour"
## MS-1 S4.4: the settings a class swap carries (`CartographyWorkspace.export_tool_state()`), the tool's own
## choices: the material and its colour, the blend, the brush and the heat parameters. Not the marks (the engine's)
## and not the active layer or the undo stacks (they belong to the document the engine holds).
const TOOL_STATE_KEYS := ["material", "rgb", "blend", "radius_km", "hardness", "opacity", "land_only", "heat",
	"crack", "glow_km", "heat_along", "fill_grow_km", "fill_land_only"]

## The tool's own choices (`TOOL_STATE_KEYS`) as a Dictionary, for a form change to carry across. Reads the live
## properties, so it can never go stale; it holds no marks, which belong to the engine.
func export_tool_state() -> Dictionary:
	var out := {}
	for k in TOOL_STATE_KEYS:
		out[k] = get(k)
	return out

## Writes back what `export_tool_state` returned. Keys absent from `bag` are left alone, never reset to a default, so an
## older or partial bag cannot overwrite a choice with a made-up value.
func import_tool_state(bag: Dictionary) -> void:
	for k in TOOL_STATE_KEYS:
		if bag.has(k):
			set(k, bag[k])
var rgb := Color8(200, 30, 18)
## Ruling CS: Colour is the default blend (the flat material's own default).
var blend := "colour"
var radius_km := 1.0
var hardness := 0.8
var opacity := 1.0
var land_only := true
var heat := 0.75
var crack := 0.5
var glow_km := 1.5
var heat_along := 0.0
## CP-5: the fill helper's two persistent settings (`colour_fill.gd`): the grow stroke's radius in km along the
## outline (`0` = none), and whether a fill leaves water alone. Land only is OFF by default for a fill, unlike a
## stroke: the scope's own case is a crater that holds a lake (`COLOUR_PAINT_SCOPE.md` §13), which a fill that spared
## water would leave unpainted. The level and the cap are per click and live in `colour_fill.gd`.
var fill_grow_km := 1.5
var fill_land_only := false

## CP-5: the fill helper (`colour_fill.gd`) and the map-width notice with Scale with the map
## (`colour_paint_notice.gd`). Both are created by `setup()`; both are no-ops until then, so a probe that builds the
## tool by hand without `setup` still gets a working brush.
const ColourFill := preload("res://shell/colour_fill.gd")
const ColourNotice := preload("res://shell/colour_paint_notice.gd")
var fill
var notice

## The stroke being drawn, in km, and its grid-cell copy for the preview line.
var _pts_km: Array = []
var _pts_grid := PackedVector2Array()
var _open := false
## Ruling EQ item 1: the pen pressure each kept point carried, parallel to `_pts_km`, as the remapped 0..1 float a pen
## reported or `null` where none was (a mouse, a finger, the press event, or the Pressure controls choice off). Never a
## guessed number: a `null` stays `null` until `_strengths_for` back-fills it from a real neighbour, or the stroke
## stores no strength at all.
var _pts_pressure: Array = []
## `map_stroke_sample`'s latest payload `{gx, gy, pressure}`, cached for the `map_dragged` that follows it in the same
## motion event (`viewport_host.gd` emits the sample first). Empty = none pending.
var _pending_sample: Dictionary = {}

## Undo/redo: whole documents ("" = no layer), newest last, with labels.
var _undo: Array = []
var _redo: Array = []
## LLM-5: how many steps `_push_undo` has ever pushed; each entry carries its
## own value as `"n"` and keeps it as it moves between `_undo` and `_redo`, so
## an undo group (`shell/undo_group.gd`) can name its own steps after any
## number of undos and redos. Never reset, so a serial is never reused.
var serial := 0

## The section's live widgets, for `_refresh_ui`.
var _status: Label
var _undo_btn: Button
var _redo_btn: Button
var _hide_btn: CheckBox
var _mat_rows: Array = []
var _colour_row: Control
var _pick: ColorPickerButton
var _blend_ob: OptionButton
## The Radius slider's parts (`DccWidgets.slider`'s dictionary), so the phone strip's Size stepper can move the
## slider's thumb and readout with it (`set_radius`), the one brush radius in two places.
var _radius_slider: Dictionary = {}
## The Opacity row's parts (`DccWidgets.slider()`), kept so `set_opacity` (the tablet edge slider, `edge_sliders.gd`)
## moves the dock's thumb and readout with the value: one opacity in two places, as `_radius_slider` is for the radius.
var _opacity_slider: Dictionary = {}

## The active paint layer, as the engine's index (0 = bottom): where strokes
## go and what Rename / Clear layer / Delete layer act on. Clamped on every
## refresh, so an undo that removes a layer never leaves it pointing past the
## end. With no layers it is 0, which starts the default "Paint 1".
var active_layer := 0
## The layers list's rows box (rebuilt by `_rebuild_layers`) and the
## active-layer action buttons (disabled with a reason when they cannot act).
var _layers_box: VBoxContainer
var _layer_actions: Dictionary = {}

## Wires the three map handlers once. `app` must be the DccApp (it owns the tool
## dispatch: `register_tool_*_handler`).
func setup(app_: Node, bridge_: Node) -> void:
	app = app_
	bridge = bridge_
	fill = ColourFill.new(self)
	notice = ColourNotice.new(self)
	if app != null and app.has_method("register_tool_click_handler"):
		app.register_tool_click_handler(TOOL_ID, _on_press)
		app.register_tool_drag_handler(TOOL_ID, _on_drag)
		app.register_tool_release_handler(TOOL_ID, _on_release)
		## CP-5: the fill tool is a tap tool (`DccApp.tool_kind`): a click seeds the outline, Esc discards it.
		app.register_tool_click_handler(ColourFill.TOOL_ID, fill.on_click)
		app.register_tool_escape_handler(ColourFill.TOOL_ID, fill.on_escape)
	if app != null and app.has_signal("tool_armed"):
		app.tool_armed.connect(func(id: String):
			if id != TOOL_ID:
				_cancel_stroke()
			if id != ColourFill.TOOL_ID:
				fill.cancel())

## Kilometres per grid cell, or a negative number when the world has none (no
## binding, generating, no map width). Never a guessed scale.
func km_per_cell() -> float:
	var info: Dictionary = bridge.colour_paint_info() if bridge != null else {}
	return float(info.get("km_per_cell", -1.0)) if info.has("km_per_cell") else -1.0

# -- The section -----------------------------------------------------------------

## Builds the Paint colour section into `parent` (the CARTO ▸ Colours body).
## Without the binding it says so in one note and builds nothing else.
func build_into(parent: Control) -> void:
	var body := DccWidgets.section(parent, "Paint colour")
	if bridge == null or not bridge.colour_paint_api:
		DccWidgets.note(body, "Colour paint is not available in this version of Cartalith, so the tool cannot paint.")
		return
	## The map-width notice heads the section (`COLOUR_PAINT_SCOPE.md` §17 Q5): paint's home on every form, the dock
	## and the phone's CARTO sheet alike; hidden (zero height) until a regenerate changes the width under paint.
	notice.build_into(body)
	var arm := DccWidgets.action(body, "Paint on the map", func(): app.arm_tool(TOOL_ID), true)
	DccWidgets.as_command(arm, "paint_on_map")
	arm.tooltip_text = "Arms the colour brush: press and drag on the map to paint one stroke. Paint is presentation only -- it never changes the world."
	## Material first and prominent: the owner's lava case is a material, not a colour.
	var mats: Array = []
	for m in MATERIALS:
		mats.append(String(m["label"]))
	DccWidgets.choice(body, "Material", mats, _material_index(), func(i: int): _set_material(i),
		"Colour paints a flat colour. Lava, Embers, Ice glow and Toxic glow paint a self-lit surface: a dark crust broken by glowing cracks, hottest inside, with a soft halo; the light and shadows never darken the glow.")
	## A flow, not a box: nine swatches at the touch floor do not fit a dock's
	## width in one row (`MISTAKES.md`: a row that cannot shrink widens every
	## ancestor), so they wrap. Touch takes the 44 px target on both axes.
	var touch := DccTheme.is_touch()
	var sw := 44.0 if touch else 22.0
	_colour_row = HFlowContainer.new()
	(_colour_row as HFlowContainer).add_theme_constant_override("h_separation", 6)
	(_colour_row as HFlowContainer).add_theme_constant_override("v_separation", 6)
	body.add_child(_colour_row)
	_pick = ColorPickerButton.new()
	_pick.edit_alpha = false
	_pick.color = rgb
	_pick.custom_minimum_size = Vector2(44, 44 if touch else 28)
	_pick.tooltip_text = "The colour painted (for a glow material: the cooled crust's colour)."
	_pick.color_changed.connect(func(c: Color): rgb = c)
	DccWidgets.confirmable_color(_pick, func(c: Color): rgb = c)
	_colour_row.add_child(_pick)
	for s in SWATCHES:
		var b := Button.new()
		b.custom_minimum_size = Vector2(sw, sw)
		b.tooltip_text = String(s[0])
		var sb := StyleBoxFlat.new()
		sb.bg_color = s[1]
		for st in ["normal", "hover", "pressed", "focus"]:
			b.add_theme_stylebox_override(st, sb)
		var c: Color = s[1]
		b.pressed.connect(func():
			rgb = c
			_pick.color = c)
		_colour_row.add_child(b)
	var bl: Array = []
	for b2 in BLENDS:
		bl.append(String(b2["label"]))
	_blend_ob = DccWidgets.choice(body, "Blend", bl, _blend_index(), func(i: int): blend = String(BLENDS[i]["key"]),
		"Colour (the default): the colour's hue at the ground's own lightness -- keeps texture and relief; cannot make snow deep red. Replace: the colour itself, shaded by the relief. Multiply: a stain that only darkens. Picking a material loads its own default (glow materials use Replace).")
	_radius_slider = DccWidgets.slider(body, "Radius", 0.05, 25.0, 0.05, radius_km, "km", func(v: float):
		radius_km = v
		_refresh_ui(),
		"Brush radius in map kilometres: the same ground at every zoom and in the export.")
	DccWidgets.slider(body, "Hardness", 0.0, 1.0, 0.05, hardness, "", func(v: float): hardness = v,
		"1 is a crisp edge; 0 fades from the centre line out.")
	_opacity_slider = DccWidgets.slider(body, "Opacity", 0.0, 1.0, 0.05, opacity, "", func(v: float): opacity = v)
	DccWidgets.toggle(body, "Land only", land_only, func(v: bool): land_only = v,
		"On: sea and lakes under the stroke keep their colour. Off: water is painted too (a crater lake inside a painted crater).")
	## Ruling EQ item 1 (after EM item 3): the colour row offers strength / off, strength by default. Strength is stored
	## per point on the mark (`ColourMark::strength`); a mouse or finger reports none and paints at the full opacity.
	DccToolBar.build_pressure_control(body, app, "colour")
	_mat_rows = []
	_mat_rows.append(DccWidgets.slider(body, "Heat", 0.0, 1.0, 0.05, heat, "", func(v: float): heat = v,
		"How much of the surface is open and hot: 0 a cooled crust with faint seams, 1 a molten, white-hot lake."))
	_mat_rows.append(DccWidgets.slider(body, "Crack density", 0.0, 1.0, 0.05, crack, "", func(v: float): crack = v,
		"Plate size: coarse plates (2 km) to fine (0.25 km). Finer cracks keep appearing as you zoom in."))
	_mat_rows.append(DccWidgets.slider(body, "Glow radius", 0.0, 10.0, 0.1, glow_km, "km", func(v: float): glow_km = v,
		"How far the glow spills onto the ground around the stroke."))
	_mat_rows.append(DccWidgets.slider(body, "Cool along stroke", 0.0, 1.0, 0.05, heat_along, "", func(v: float): heat_along = v,
		"How much a stroke cools from where it starts to where it ends: a flow cooling away from its vent."))
	## CP-5: the fill helper's block (tool button, level / cap / grow, Commit, Discard); absent without the binding.
	fill.build_into(body)
	if bridge.colour_paint_layers_api:
		_build_layers(body)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	body.add_child(row)
	_undo_btn = DccWidgets.action(row, "Undo", undo)
	_redo_btn = DccWidgets.action(row, "Redo", redo)
	_hide_btn = DccWidgets.toggle(body, "Hide colour paint", false, func(v: bool): set_hidden(v),
		"Hides every mark without deleting any. Undoable.")
	DccWidgets.as_command(_hide_btn, "hide_colour_paint", "Hide colour paint")
	var clr := DccWidgets.action(body, "Clear colour paint", clear)
	DccWidgets.as_command(clr, "clear_colour_paint")
	clr.tooltip_text = "Removes every mark in every layer, and the layers. Undoable."
	_status = DccWidgets.note(body, "")
	_refresh_ui()

## The brush ring at the cursor while the tool is armed: the radius in grid
## cells, from the same `km_per_cell` the stroke uses. Called by the CARTO
## workspace's `on_cursor_sampled`.
func on_cursor_sampled(gx: float, gy: float, valid: bool) -> void:
	if app == null or app.viewport == null or app.viewport.tool_overlay == null or app.armed_tool != TOOL_ID:
		return
	var kpc := km_per_cell()
	app.viewport.tool_overlay.set_brush_cursor(valid and kpc > 0.0, gx, gy, radius_km / kpc if kpc > 0.0 else 0.0)

## Index of the current `material` in `MATERIALS`; 0 (the flat colour) when the key is unknown, so a stale saved name
## falls back to the default material and not to an out-of-range row.
func _material_index() -> int:
	for i in MATERIALS.size():
		if String(MATERIALS[i]["key"]) == material:
			return i
	return 0

## Index of the current `blend` in `BLENDS`; 0 when the key is unknown. The Blend row reads this so it and `blend` never
## disagree.
func _blend_index() -> int:
	for i in BLENDS.size():
		if String(BLENDS[i]["key"]) == blend:
			return i
	return 0

## Picks material `i`: it loads its own default blend (the Blend row follows,
## so the two views of `blend` never disagree), and a glow preset its heat,
## density, halo and crust.
func _set_material(i: int) -> void:
	var m: Dictionary = MATERIALS[clampi(i, 0, MATERIALS.size() - 1)]
	material = String(m["key"])
	blend = String(m.get("blend", blend))
	if _blend_ob != null and is_instance_valid(_blend_ob):
		_blend_ob.select(_blend_index())
	if m.has("heat"):
		heat = float(m["heat"])
		crack = float(m["crack"])
		glow_km = float(m["glow"])
		rgb = m["crust"]
		if _pick != null and is_instance_valid(_pick):
			_pick.color = rgb
	_refresh_ui()

## Re-reads the layer and brings the status line, the material rows and the
## undo/redo buttons up to date.
func _refresh_ui() -> void:
	var glow := material != "colour"
	for r in _mat_rows:
		var row = (r as Dictionary).get("row")
		if row is Control and is_instance_valid(row):
			(row as Control).visible = glow
	if _undo_btn != null and is_instance_valid(_undo_btn):
		_undo_btn.disabled = _undo.is_empty()
	if _redo_btn != null and is_instance_valid(_redo_btn):
		_redo_btn.disabled = _redo.is_empty()
	if notice != null:
		notice.refresh()
	if fill != null:
		fill.refresh_ui()
	if _status == null or not is_instance_valid(_status):
		return
	var info: Dictionary = bridge.colour_paint_info()
	if info.is_empty():
		_status.text = "Colour paint: not available while the world is generating." if bridge.generating else "Colour paint: not available in this version of Cartalith."
		return
	if not info.has("km_per_cell"):
		_status.text = "This world has no map width, so paint (stored in kilometres) cannot be placed."
		return
	var n := int(info.get("marks", 0))
	## The brush's size on this map: kilometres are fixed, so the readout says
	## how many grid cells (and, at the current zoom, screen pixels) that is.
	var kpc := float(info["km_per_cell"])
	var cells := radius_km / kpc
	var px_txt := ""
	## Screen px per cell = the overlay's unzoomed px per cell x the camera zoom.
	if app != null and app.viewport != null and app.viewport.has_method("label_px_per_cell") and app.viewport.has_method("zoom"):
		var ppc: float = float(app.viewport.label_px_per_cell()) * float(app.viewport.zoom())
		if ppc > 0.0:
			px_txt = ", %d px at this zoom" % int(round(cells * ppc))
	var nl := int(info.get("layers", 0))
	var in_layers := " in %d layers" % nl if nl > 1 else ""
	_status.text = "%d mark%s%s%s. Brush %.2f km = %.1f cells%s." % [n, "" if n == 1 else "s", in_layers, " (hidden)" if not bool(info.get("visible", true)) and n > 0 else "", radius_km, cells, px_txt]
	if _hide_btn != null and is_instance_valid(_hide_btn):
		_hide_btn.set_pressed_no_signal(not bool(info.get("visible", true)))
	_rebuild_layers()

# -- Stroke capture ----------------------------------------------------------------

func _on_press(gx: float, gy: float) -> void:
	_cancel_stroke()
	var kpc := km_per_cell()
	if kpc <= 0.0:
		if app != null and app.has_method("set_status"):
			app.set_status("hint", "Not done: colour paint needs a world with a map width.", "warn")
		return
	_open = true
	_connect_stroke_sample()
	_pending_sample = {}
	_pts_km = [Vector2(gx * kpc, gy * kpc)]
	_pts_grid = PackedVector2Array([Vector2(gx, gy)])
	## A press event carries no pressure (`world_workspace.gd::_paint_click`): `null`, never a default.
	_pts_pressure = [null]
	_preview()

## Adds a point to the open stroke, in map kilometres. Ignored with no stroke open or no map width; a point nearer than
## `radius_km * SPACING` to the last is dropped, which bounds the stroke below the engine's per-mark point cap. It takes
## the cached pen pressure for the point even when the point is dropped, so a sample never leaks into the next one.
func _on_drag(gx: float, gy: float) -> void:
	if not _open:
		return
	var kpc := km_per_cell()
	if kpc <= 0.0:
		return
	var p := Vector2(gx * kpc, gy * kpc)
	## Consumed whether or not the point is kept, so a cached sample never leaks into the next one.
	var pressure: Variant = _take_pressure(gx, gy)
	if p.distance_to(_pts_km[_pts_km.size() - 1]) < radius_km * SPACING:
		return
	_pts_km.append(p)
	_pts_grid.append(Vector2(gx, gy))
	_pts_pressure.append(pressure)
	_preview()

## Subscribes once to the viewport's `map_stroke_sample` (idempotent; a no-op without the viewport or the signal).
func _connect_stroke_sample() -> void:
	var vp = app.viewport if app != null else null
	if vp == null or not vp.has_signal("map_stroke_sample"):
		return
	if not vp.is_connected("map_stroke_sample", _on_stroke_sample):
		vp.connect("map_stroke_sample", _on_stroke_sample)

## Caches the viewport's latest pointer sample (grid position and pressure) for `_on_drag` to take. Only stores; it never
## paints, so an event that arrives with no drag open does nothing.
func _on_stroke_sample(gx: float, gy: float, pressure: Variant, _tx: Variant, _ty: Variant, _is_pen: bool) -> void:
	_pending_sample = {"gx": gx, "gy": gy, "pressure": pressure}

## The remapped pen pressure of the motion event at (`gx`, `gy`), or `null`. `null` when the Pressure controls choice
## for colour paint is not "strength", when the cached sample is for another position (none arrived), and for a mouse
## or a finger (`map_stroke_sample` passes `null` unless a pen) -- never a default of 1.0 or 0.0, because absent
## pressure means the stroke goes on at its own opacity by control flow in the engine. Remapped through the user's
## curve and comfortable maximum exactly as `world_workspace.gd::_apply_pen_pressure` does. Consumes the sample.
func _take_pressure(gx: float, gy: float) -> Variant:
	var ps := _pending_sample
	_pending_sample = {}
	if DccSettings.pressure_control("colour") != "strength":
		return null
	if ps.is_empty() or not is_equal_approx(float(ps["gx"]), gx) or not is_equal_approx(float(ps["gy"]), gy):
		return null
	var raw: Variant = ps["pressure"]
	if not (raw is float):
		return null
	return StylusInput.remap_pressure(float(raw), float(StylusInput.PRESSURE_CURVES[DccSettings.pen_pressure_curve()]),
		DccSettings.pen_pressure_max())

## The per-point strengths of a stroke whose kept points carry `pressures` (floats or `null`), or `[]` when no point
## carried any (a mouse or finger stroke: the mark then stores no strength). A `null` between or before real readings
## (the press point, a point whose event had none) takes the nearest earlier reading, else the first later one -- a
## real reading of the same pen stroke, not an invented number.
static func _strengths_for(pressures: Array) -> Array:
	var first := -1
	for i in pressures.size():
		if pressures[i] != null:
			first = i
			break
	if first < 0:
		return []
	var out: Array = []
	var last: float = float(pressures[first])
	for v in pressures:
		if v != null:
			last = float(v)
		out.append(last)
	return out

## Ends the stroke: adds the final point when the release is valid, simplifies the polyline (tolerance `radius_km *
## SIMPLIFY`), and commits it as one mark and one undo step through `commit_line`. A pressure value is kept per kept
## point, back-filled from the sampled points first.
func _on_release(gx: float, gy: float, valid: bool) -> void:
	if not _open:
		return
	if valid:
		_on_drag(gx, gy)
	var keep := _simplify_keep(_pts_km, radius_km * SIMPLIFY)
	## Back-filled over EVERY sampled point first, so the press point takes the first real reading of the stroke and
	## not whichever reading the simplification happened to keep; then the kept points pick their values.
	var all_strengths := _strengths_for(_pts_pressure)
	var pts: Array = []
	var strengths: Array = []
	for i in keep:
		pts.append(_pts_km[i])
		if not all_strengths.is_empty():
			strengths.append(all_strengths[i])
	_cancel_stroke()
	commit_line(pts, strengths)

## Appends one stroke (km points) with the current brush as one undo step. `strengths` (Ruling EQ item 1) is one 0..1
## value per point, or `[]` for a stroke with none (the mark then stores no `strength` key). Public so a probe can paint
## without synthesising pointer events.
func commit_line(points_km: Array, strengths: Array = []) -> bool:
	if points_km.is_empty() or bridge == null or bridge.generating:
		return false
	if not strengths.is_empty() and strengths.size() != points_km.size():
		strengths = []
	while points_km.size() > MAX_POINTS:
		var thin: Array = []
		var thin_s: Array = []
		for i in range(0, points_km.size(), 2):
			thin.append(points_km[i])
			if not strengths.is_empty():
				thin_s.append(strengths[i])
		points_km = thin
		strengths = thin_s
	var pts: Array = []
	for p in points_km:
		var v: Vector2 = p
		pts.append([snappedf(v.x, 0.001), snappedf(v.y, 0.001)])
	var mark := brush_mark({"kind": "line", "points_km": pts, "radius_km": radius_km}, hardness, land_only)
	if not strengths.is_empty():
		var st: Array = []
		for v in strengths:
			st.append(snappedf(clampf(float(v), 0.0, 1.0), 0.001))
		mark["strength"] = st
	var before: String = bridge.colour_paint_document()
	## Into the active paint layer (Ruling CS); a binary without layers takes
	## the stroke on top as CP-2 did.
	var r: Dictionary = bridge.colour_paint_layer_edit("colour_paint_add_mark_to", [_clamped_active(), JSON.stringify(mark)]) \
		if bridge.colour_paint_layers_api else bridge.colour_paint_add_mark(JSON.stringify(mark))
	if not bool(r.get("ok", false)):
		if app != null and app.has_method("set_status"):
			app.set_status("hint", "Not painted: %s" % String(r.get("error", "the engine refused the stroke")), "warn")
		return false
	_push_undo(before, "Paint stroke" if material == "colour" else "%s stroke" % String(MATERIALS[_material_index()]["label"]))
	## A new stroke while the map-width notice is pending accepts the new width for the paint (`notice.accept`).
	if notice != null:
		notice.accept()
	_after_edit()
	return true

## One mark in the engine's JSON shape (`ColourMark`) for `shape` (a `{kind: line | area, ...}` dictionary) with the
## current brush: colour, opacity, blend and, for a glow material, its emissive block. `hard` and `land` are the two
## values a caller may differ on (the fill helper's marks are hard-edged and take their own Land only). Never carries
## `strength`: that is a stroke's per-point pen reading, which the caller adds.
func brush_mark(shape: Dictionary, hard: float, land: bool) -> Dictionary:
	var mark := {
		"shape": shape,
		"rgb": [rgb.r8, rgb.g8, rgb.b8],
		"opacity": opacity,
		"hardness": hard,
		"blend": blend,
		"land_only": land,
	}
	if material != "colour":
		var m: Dictionary = MATERIALS[_material_index()]
		mark["emissive"] = {"ramp": String(m["ramp"]), "heat": heat, "crack_density": crack, "glow_radius_km": glow_km, "heat_along": heat_along}
	return mark

## Appends `marks` (engine JSON, each from `brush_mark`) to the active layer as ONE undo step labelled `label`. All or
## nothing: if the engine refuses any mark, the document is put back as it was and nothing is pushed. Returns whether
## it was applied; on a refusal the status line says why. The fill helper's area and its grow stroke go through here.
func commit_marks(marks: Array, label: String) -> bool:
	if marks.is_empty() or bridge == null or bridge.generating:
		return false
	var before: String = bridge.colour_paint_document()
	for m in marks:
		var r: Dictionary = bridge.colour_paint_layer_edit("colour_paint_add_mark_to", [_clamped_active(), JSON.stringify(m)]) \
			if bridge.colour_paint_layers_api else bridge.colour_paint_add_mark(JSON.stringify(m))
		if not bool(r.get("ok", false)):
			if before != "" or marks.find(m) > 0:
				bridge.colour_paint_set_document(before)
			if app != null and app.has_method("set_status"):
				app.set_status("hint", "Not painted: %s" % String(r.get("error", "the engine refused the mark")), "warn")
			return false
	_push_undo(before, label)
	if notice != null:
		notice.accept()
	_after_edit()
	return true

## The mark opacity, set from outside the dock slider (the tablet edge slider, `MAP_CONTEXT_SCOPE.md` s.7.3): clamped
## to the dock slider's own 0..1 range and snapped to its 0.05 step, the dock's thumb and readout moved with it. It is
## the colour tool's "strength": the per-point pen strength (`ColourMark::strength`) scales this same opacity.
func set_opacity(v: float) -> void:
	opacity = clampf(snappedf(v, 0.05), 0.0, 1.0)
	if not _opacity_slider.is_empty() and is_instance_valid(_opacity_slider["slider"]):
		(_opacity_slider["slider"] as HSlider).set_value_no_signal(opacity)
		(_opacity_slider["readout"] as Label).text = (_opacity_slider["format"] as Callable).call(opacity)

## The brush radius, set from outside the slider (the phone strip's Size stepper): clamped to the slider's own range,
## the slider's thumb and readout moved with it, and the status line (the readout in cells and pixels) redrawn.
func set_radius(km: float) -> void:
	radius_km = clampf(snappedf(km, 0.01), 0.05, 25.0)
	if not _radius_slider.is_empty() and is_instance_valid(_radius_slider["slider"]):
		(_radius_slider["slider"] as HSlider).set_value_no_signal(radius_km)
		(_radius_slider["readout"] as Label).text = (_radius_slider["format"] as Callable).call(radius_km)
	_refresh_ui()

## The armed tool's `"tool"`-section context rows (`context_broker.gd`'s contract: `{id, label, section, enabled,
## param: {value: Callable -> String, step: Callable(dir)}}`), which the phone's tool strip draws as `-` value `+`
## chips and the card draws as steppers. This is CP-4's thumb path (`COLOUR_PAINT_SCOPE.md` §14): the brush
## size, colour, material, blend and Land only reachable from the map with the dock sheet down, one tap each, none of
## them a pinch (two fingers belong to the map's own pan and zoom; Ruling EC and `MOBILE_SHELL_PROPOSAL.md` §2.5).
## `[]` for any tool but the two this object owns, and while the engine is busy.
func tool_rows(armed: String) -> Array:
	if bridge == null or bridge.generating or not bridge.colour_paint_api:
		return []
	if armed == ColourFill.TOOL_ID:
		return fill.tool_rows()
	if armed != TOOL_ID:
		return []
	return [
		{"id": "carto.cp_size", "label": "Size", "section": "tool", "enabled": true, "param": {
			"value": func() -> String: return "%.2f km" % radius_km,
			"step": func(dir: int) -> void: set_radius(radius_km * pow(SIZE_STEP, float(dir)))}},
		{"id": "carto.cp_colour", "label": "Colour", "section": "tool", "enabled": true, "param": {
			"value": func() -> String: return _swatch_name(),
			"step": func(dir: int) -> void: _step_swatch(dir)}},
		{"id": "carto.cp_material", "label": "Material", "section": "tool", "enabled": true, "param": {
			"value": func() -> String: return String(MATERIALS[_material_index()]["label"]),
			"step": func(dir: int) -> void: _set_material(posmod(_material_index() + dir, MATERIALS.size()))}},
		{"id": "carto.cp_blend", "label": "Blend", "section": "tool", "enabled": true, "param": {
			"value": func() -> String: return String(BLENDS[_blend_index()]["label"]).get_slice(" ", 0),
			"step": func(dir: int) -> void: _step_blend(dir)}},
		{"id": "carto.cp_land", "label": "Land only", "section": "tool", "enabled": true, "param": {
			"value": func() -> String: return "on" if land_only else "off",
			"step": func(_dir: int) -> void: land_only = not land_only}},
	]

## The Size stepper's ratio per press: x1.25 (or its inverse). Labelled judgement: 12 presses span the slider's
## 0.05..25 km range (500x is 25 presses at 1.25), few enough for a thumb and fine enough to land on a radius.
const SIZE_STEP := 1.25

## The swatch the brush colour equals, by name, or `"custom"` (a colour from the picker or a material's crust).
func _swatch_name() -> String:
	var i := _swatch_index()
	return String(SWATCHES[i][0]) if i >= 0 else "custom"

## Index of the swatch whose colour equals the brush colour (compared as hex without alpha), or -1 for a custom colour.
## -1 is a real "none" and is never used as an index.
func _swatch_index() -> int:
	for i in SWATCHES.size():
		if (SWATCHES[i][1] as Color).to_html(false) == rgb.to_html(false):
			return i
	return -1

## Steps the brush colour through `SWATCHES` (`dir` +1 / -1), from the first or last when it is a custom colour.
func _step_swatch(dir: int) -> void:
	var i := _swatch_index()
	var n := SWATCHES.size()
	i = (0 if dir > 0 else n - 1) if i < 0 else posmod(i + dir, n)
	rgb = SWATCHES[i][1]
	if _pick != null and is_instance_valid(_pick):
		_pick.color = rgb

## Steps the blend (`dir` +1 / -1) and moves the Blend row with it.
func _step_blend(dir: int) -> void:
	blend = String(BLENDS[posmod(_blend_index() + dir, BLENDS.size())]["key"])
	if _blend_ob != null and is_instance_valid(_blend_ob):
		_blend_ob.select(_blend_index())

## Shows the open stroke as a path preview on the map's tool overlay. Does nothing without the app, the viewport or the
## overlay (a probe scene); it draws only, and the engine is untouched until `commit_line`.
func _preview() -> void:
	if app == null or app.viewport == null or app.viewport.tool_overlay == null:
		return
	app.viewport.tool_overlay.set_path_preview(_pts_grid)

## Ends any open stroke without painting it (tool change, world change).
func _cancel_stroke() -> void:
	_open = false
	_pts_km = []
	_pts_pressure = []
	_pending_sample = {}
	_pts_grid = PackedVector2Array()
	if app != null and app.viewport != null and app.viewport.tool_overlay != null:
		app.viewport.tool_overlay.set_path_preview(PackedVector2Array())

## Ramer-Douglas-Peucker on km points; keeps the ends.
static func _simplify(pts: Array, tol: float) -> Array:
	var out := []
	for i in _simplify_keep(pts, tol):
		out.append(pts[i])
	return out

## The same simplification as the INDICES kept, ascending, so a caller can carry per-point data (pen pressure) along.
static func _simplify_keep(pts: Array, tol: float) -> Array:
	if pts.size() < 3:
		return range(pts.size())
	var keep := []
	keep.resize(pts.size())
	keep.fill(false)
	keep[0] = true
	keep[pts.size() - 1] = true
	var stack := [[0, pts.size() - 1]]
	while not stack.is_empty():
		var seg: Array = stack.pop_back()
		var a: int = seg[0]
		var b: int = seg[1]
		var pa: Vector2 = pts[a]
		var pb: Vector2 = pts[b]
		var best := -1.0
		var bi := -1
		for i in range(a + 1, b):
			var d := Geometry2D.get_closest_point_to_segment(pts[i], pa, pb).distance_to(pts[i])
			if d > best:
				best = d
				bi = i
		if bi >= 0 and best > tol:
			keep[bi] = true
			stack.append([a, bi])
			stack.append([bi, b])
	var out := []
	for i in pts.size():
		if keep[i]:
			out.append(i)
	return out

# -- Paint layers (Ruling CS) ------------------------------------------------------

## The tap target on this form factor, both axes: 44 px on touch (`MISTAKES.md`:
## a control a rebuild creates escapes the fitters, so it is floored here, at
## the call site, on width AND height), 28 px with a pointer.
static func _tap() -> float:
	return 44.0 if DccTheme.is_touch() else 28.0

## The layers, bottom first, as the engine lists them (`[]` with none).
func layers() -> Array:
	return bridge.colour_paint_layers() if bridge != null else []

## `active_layer` clamped into the current layers (0 with none).
func _clamped_active() -> int:
	return clampi(active_layer, 0, maxi(layers().size() - 1, 0))

## Builds the PAINT LAYERS block into `body`: a heading, the rows box (filled by
## `_rebuild_layers`) and the actions on the active layer, which wrap rather than
## widen the dock (`MISTAKES.md`: a row that cannot shrink widens every ancestor).
func _build_layers(body: Control) -> void:
	body.add_child(DccTheme.label("PAINT LAYERS", "text_dim", DccTheme.FS_SMALL))
	_layers_box = VBoxContainer.new()
	_layers_box.add_theme_constant_override("separation", 4)
	body.add_child(_layers_box)
	var acts := HFlowContainer.new()
	acts.add_theme_constant_override("h_separation", 6)
	acts.add_theme_constant_override("v_separation", 6)
	body.add_child(acts)
	_layer_actions = {}
	for spec in [
		["new", "New layer", func(): add_layer(""), "Adds an empty layer above the others and makes it the active one. Undoable."],
		["rename", "Rename…", func(): _prompt_rename(), "Renames the active layer."],
		["clear", "Clear layer", func(): clear_layer(_clamped_active()), "Removes every mark on the active layer and keeps the layer. Undoable."],
		["delete", "Delete layer", func(): delete_layer(_clamped_active()), "Removes the active layer and its marks. Undoable."],
	]:
		var b := DccWidgets.action(acts, String(spec[1]), spec[2])
		b.tooltip_text = String(spec[3])
		b.custom_minimum_size = Vector2(maxf(b.custom_minimum_size.x, _tap()), maxf(b.custom_minimum_size.y, _tap()))
		_layer_actions[spec[0]] = b
		if spec[0] == "new":
			DccWidgets.as_command(b, "new_colour_layer", "New colour layer")
	_rebuild_layers()

## Re-reads the layers and redraws the rows, **top layer first**: show/hide,
## the name (pressed = active; press to make it active), lock, up, down. Each
## button is floored to `_tap()` on both axes. Also brings the action buttons'
## disabled state and its reason up to date.
func _rebuild_layers() -> void:
	if _layers_box == null or not is_instance_valid(_layers_box):
		return
	for c in _layers_box.get_children():
		_layers_box.remove_child(c)
		c.queue_free()
	var ls := layers()
	var n := ls.size()
	active_layer = _clamped_active()
	var t := _tap()
	if n == 0:
		DccWidgets.note(_layers_box, "No layers yet. The first stroke starts “Paint 1”; New layer adds one above it.")
	for k in n:
		var i := n - 1 - k
		var l: Dictionary = ls[i]
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 4)
		row.set_meta("paint_layer", i)
		_layers_box.add_child(row)
		var vis := bool(l.get("visible", true))
		var locked := bool(l.get("locked", false))
		var eye := _layer_button(row, "●" if vis else "○", t,
			"Shown: press to hide this layer (its marks stay)." if vis else "Hidden: press to show this layer.")
		eye.pressed.connect(func(): set_layer_visible(i, not vis))
		var name_b := _layer_button(row, "%s  · %d" % [String(l.get("name", "")), int(l.get("marks", 0))], t,
			"The active layer: new strokes go here." if i == active_layer else "Press to make this the active layer (where strokes go).")
		name_b.toggle_mode = true
		name_b.button_pressed = i == active_layer
		name_b.clip_text = true
		name_b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		name_b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		name_b.custom_minimum_size.x = maxf(60.0, t)
		if not vis:
			name_b.modulate.a = 0.55
		name_b.pressed.connect(func(): select_layer(i))
		## LOCK / LOCKED in Plex Mono rather than a glyph, as the seed lock does
		## (`new_world_dialog.gd::_build_seed_lock`). The word carries the state
		## for a reader with no sight of the dimming. (Corrected 2026-10-19: this
		## said `DccIcons.SYMBOLS["locked"]` was an emoji the fonts do not draw,
		## "measured here: it rendered as ǵ12". The ǵ12 was the entry's own
		## escape, `"\U0001F512"`, which GDScript 4 reads as U+01F5 + "12";
		## fixed in `dcc_icons.gd`. The glyph is not in Plex Mono and draws only
		## through the system-font fallback, so the word stays.)
		var lock := _layer_button(row, "LOCKED" if locked else "LOCK", t,
			"Locked: its marks cannot be painted on, cleared or deleted. Press to unlock." if locked else "Unlocked. Press to lock this layer's marks.")
		lock.add_theme_font_override("font", DccTheme.mono(1, true))
		lock.add_theme_font_size_override("font_size", DccTheme.FS_MICRO)
		lock.custom_minimum_size.x = maxf(t, 52.0)
		lock.modulate.a = 1.0 if locked else 0.5
		lock.pressed.connect(func(): set_layer_locked(i, not locked))
		var up := _layer_button(row, "▲", t, "Move this layer up (drawn over the layer above it).")
		up.disabled = i == n - 1
		up.pressed.connect(func(): move_layer(i, i + 1))
		var dn := _layer_button(row, "▼", t, "Move this layer down (drawn under the layer below it).")
		dn.disabled = i == 0
		dn.pressed.connect(func(): move_layer(i, i - 1))
	var act: Dictionary = ls[active_layer] if n > 0 else {}
	var act_locked := bool(act.get("locked", false))
	if _layer_actions.has("rename"):
		(_layer_actions["rename"] as Button).disabled = n == 0
		(_layer_actions["rename"] as Button).tooltip_text = "Renames the active layer." if n > 0 else "No layer to rename yet."
	for key in ["clear", "delete"]:
		if not _layer_actions.has(key):
			continue
		var b: Button = _layer_actions[key]
		b.disabled = n == 0 or act_locked or (key == "clear" and int(act.get("marks", 0)) == 0)
		if n == 0:
			b.tooltip_text = "No layer yet."
		elif act_locked:
			b.tooltip_text = "The active layer “%s” is locked." % String(act.get("name", ""))
		elif key == "clear" and int(act.get("marks", 0)) == 0:
			b.tooltip_text = "The active layer has no marks."
		else:
			b.tooltip_text = "Removes every mark on the active layer and keeps the layer. Undoable." if key == "clear" else "Removes the active layer and its marks. Undoable."

## One square layer-row button, floored to `t` on both axes.
func _layer_button(row: Control, text: String, t: float, tip: String) -> Button:
	var b := Button.new()
	b.text = text
	b.focus_mode = Control.FOCUS_NONE
	b.tooltip_text = tip
	b.custom_minimum_size = Vector2(t, t)
	## The density's prose size, as `DccWidgets.choice()` sets it: a bare
	## `Button` keeps the theme's pointer size, which the phone frame of
	## 2026-10-19 showed as unreadably small names and glyphs in 44 px rows.
	b.add_theme_font_size_override("font_size", DccTheme.role_px("fs_prose") if DccTheme.is_tablet() else DccTheme.FS_SMALL)
	row.add_child(b)
	return b

## Opens the rename prompt for the active layer and renames it through `rename_layer` on confirm. It does nothing when
## there are no layers or no app.
func _prompt_rename() -> void:
	var ls := layers()
	if ls.is_empty() or app == null:
		return
	var i := _clamped_active()
	DccWidgets.prompt(app, "Rename paint layer", "Name:", String((ls[i] as Dictionary).get("name", "")), "Rename",
		func(typed: String): rename_layer(i, typed))

## Makes layer `i` the active one (no engine edit, so no undo step).
func select_layer(i: int) -> void:
	active_layer = i
	_rebuild_layers()

## One layer edit as one undo step: the document before it is pushed only when
## the engine accepted the edit; a refusal changes nothing and says why.
## Returns the engine's reply (`{}` without the binding or while generating).
func _layer_op(op: String, args: Array, label: String) -> Dictionary:
	if bridge == null or bridge.generating:
		return {}
	var before: String = bridge.colour_paint_document()
	var r: Dictionary = bridge.colour_paint_layer_edit(op, args)
	if not bool(r.get("ok", false)):
		if app != null and app.has_method("set_status") and r.has("error"):
			app.set_status("hint", "Not done: %s" % String(r["error"]), "warn")
		return r
	_push_undo(before, label)
	_after_edit()
	return r

## Adds a layer on top (`""` = the next free "Paint N") and makes it active.
func add_layer(name_: String) -> bool:
	var r := _layer_op("colour_paint_layer_add", [name_], "New layer")
	if bool(r.get("ok", false)):
		active_layer = int(r.get("layer", active_layer))
		_rebuild_layers()
		return true
	return false

## Renames layer `i` as one undo step. Returns whether the engine accepted it.
func rename_layer(i: int, name_: String) -> bool:
	return bool(_layer_op("colour_paint_layer_rename", [i, name_], "Rename layer").get("ok", false))

## Moves layer `from` to `to`; the active layer stays the same layer.
func move_layer(from: int, to: int) -> bool:
	var a := _clamped_active()
	if not bool(_layer_op("colour_paint_layer_move", [from, to], "Move layer").get("ok", false)):
		return false
	if a == from:
		active_layer = to
	elif from < a and a <= to:
		active_layer = a - 1
	elif to <= a and a < from:
		active_layer = a + 1
	_rebuild_layers()
	return true

## Shows or hides layer `i` as one undo step. Returns whether the engine accepted it.
func set_layer_visible(i: int, v: bool) -> bool:
	return bool(_layer_op("colour_paint_layer_set_visible", [i, v], "Layer shown" if v else "Layer hidden").get("ok", false))

## Locks or unlocks layer `i` (a locked layer takes no new strokes) as one undo step. Returns whether the engine accepted
## it.
func set_layer_locked(i: int, v: bool) -> bool:
	return bool(_layer_op("colour_paint_layer_set_locked", [i, v], "Layer locked" if v else "Layer unlocked").get("ok", false))

## Deletes layer `i`; the active layer stays the same layer where it survives.
func delete_layer(i: int) -> bool:
	var a := _clamped_active()
	if not bool(_layer_op("colour_paint_layer_delete", [i], "Delete layer").get("ok", false)):
		return false
	if a > i:
		active_layer = a - 1
	_rebuild_layers()
	return true

## Removes every mark on layer `i`, keeping the layer, as one undo step. Returns whether the engine accepted it.
func clear_layer(i: int) -> bool:
	return bool(_layer_op("colour_paint_layer_clear", [i], "Clear layer").get("ok", false))

# -- Layer actions and undo --------------------------------------------------------

func set_hidden(hidden: bool) -> void:
	var before: String = bridge.colour_paint_document()
	if bridge.colour_paint_set_visible(not hidden):
		_push_undo(before, "Colour paint hidden" if hidden else "Colour paint shown")
		_after_edit()

## Removes the whole colour-paint document (every layer). The document before it is pushed on the undo stack only when
## the engine accepted the clear; with no document there is nothing to clear and nothing is pushed.
func clear() -> void:
	var before: String = bridge.colour_paint_document()
	if before == "":
		return
	var r: Dictionary = bridge.colour_paint_set_document("")
	if bool(r.get("ok", false)):
		_push_undo(before, "Clear colour paint")
		_after_edit()

## This tool's own Undo button. **Refuses a step that belongs to an LLM-5 undo
## group** (`"group"` on the entry): taking it alone would half-undo a change
## the user applied as one, so the status line points at Edit > Undo, which
## undoes the whole group. An ungrouped step is undone exactly as before.
func undo() -> void:
	if _refuse_grouped(_undo, "Undo"):
		return
	_step(_undo, _redo)

## This tool's own Redo button; the mirror of `undo()`, same group refusal.
func redo() -> void:
	if _refuse_grouped(_redo, "Redo"):
		return
	_step(_redo, _undo)

## LLM-5: `true` (and a status line) when the step `from` would take next is
## part of an undo group. The group's own label names it, read from the app's
## `undo_groups`; with no app (a bare probe) the refusal still holds.
func _refuse_grouped(from: Array, what: String) -> bool:
	if from.is_empty() or not (from.back() as Dictionary).has("group"):
		return false
	if app != null and app.has_method("set_status"):
		var label := "a grouped change"
		if "undo_groups" in app and app.undo_groups != null:
			label = app.undo_groups.label_of(int((from.back() as Dictionary)["group"]))
		app.set_status("hint", "Not done: this paint step is part of \"%s\". Use Edit > %s, which takes the whole change." % [label, what], "warn")
	return true

## LLM-5: one step for an undo group (`shell/undo_group.gd`), bypassing the
## refusal above because the group is the caller taking its own step. Returns
## whether the document was restored.
func step_for_group(undo_side: bool) -> bool:
	return _step(_undo, _redo) if undo_side else _step(_redo, _undo)

## Moves one step from `from` to `to`: the current document goes onto `to`, the
## stored one is restored. The entry's serial (`"n"`) and group tag (`"group"`)
## travel with it (LLM-5). Returns whether anything moved: `false` for an empty
## stack, a running generate, or a document the engine refused (the entry is
## then put back where it was).
func _step(from: Array, to: Array) -> bool:
	if from.is_empty() or bridge == null or bridge.generating:
		return false
	var entry: Dictionary = from.pop_back()
	var now: String = bridge.colour_paint_document()
	var r: Dictionary = bridge.colour_paint_set_document(String(entry["doc"]))
	if not bool(r.get("ok", false)):
		from.append(entry)
		return false
	var moved := {"doc": now, "label": entry["label"]}
	for k in ["n", "group"]:
		if entry.has(k):
			moved[k] = entry[k]
	## Scale with the map's step carries the map width the paint is "at" (`colour_paint_notice.gd`): stepping over
	## it swaps that width with the current one, so undo brings the notice back and redo takes it away again.
	if notice != null:
		notice.on_step(entry, moved)
	to.append(moved)
	_after_edit()
	return true

## Whether this tool's own undo stack has a step; the Undo button reads it for its enabled state.
func can_undo() -> bool:
	return not _undo.is_empty()

## Whether this tool's own redo stack has a step; the Redo button reads it for its enabled state.
func can_redo() -> bool:
	return not _redo.is_empty()

## Records the document as it was before an edit and clears the redo stack. It then trims the oldest steps so this stack
## stays inside what is left of the app's shared undo budget (the 64 MiB and 100-step fallbacks are used only when the
## bridge cannot report its own) and never below one step.
func _push_undo(doc: String, label: String) -> void:
	serial += 1
	_undo.append({"doc": doc, "label": label, "n": serial})
	_redo.clear()
	## The app's undo budget, shared: the engine's stack uses `bytes` of
	## `budget_bytes`; this stack drops its oldest steps to stay inside what is
	## left (never below one step), and never holds more steps than the engine's.
	var st: Dictionary = bridge.undo_stats() if bridge.has_method("undo_stats") else {}
	var room := int(st.get("budget_bytes", 64 << 20)) - int(st.get("bytes", 0))
	var max_steps := int(st.get("max_steps", 100))
	var total := 0
	for e in _undo:
		total += String((e as Dictionary)["doc"]).length()
	while _undo.size() > 1 and (total > room or _undo.size() > max_steps):
		total -= String((_undo[0] as Dictionary)["doc"]).length()
		_undo.pop_front()

## World changed (a regenerate or a load): the engine's layer may be another
## one, so this stack no longer describes it.
func on_world_changed() -> void:
	_cancel_stroke()
	if fill != null:
		fill.cancel()
	_undo.clear()
	_redo.clear()
	## A reopened project's strokes go onto its top layer, as a new one's do.
	active_layer = maxi(layers().size() - 1, 0)
	## The map-width notice: decides whether this was a regenerate that changed the width under paint it kept, or
	## a different document (an opened project) whose paint is at home on the world it came with.
	if notice != null:
		notice.on_world_changed()
	_refresh_ui()

## Refreshes everything that shows paint after an engine edit: the map, the map-width notice and the tool's panel. Each
## is skipped when it does not exist (a probe scene).
func _after_edit() -> void:
	if app != null and app.viewport != null:
		app.viewport.refresh()
	if notice != null:
		notice.on_edit()
	_refresh_ui()
