extends Workspace
class_name CartographyWorkspace

## CARTO domain (§7 + §4.5.5): layer list, layer properties, colour ramp, stop
## editor, and the Icon/Label manual annotation tools.
##
## Presentation only. No control here may alter heightmap, climate, hydrology,
## biome classification, settlements, routes or seed, and none marks a
## generation stage stale -- which is why nothing in this file touches
## `bridge.mark_dirty()`. Icons and labels are the one exception §7's own
## prohibition allows (`DCC_SHELL_SPEC.md` §4.5.5): "cartographic annotation
## ... adds nothing to and takes nothing from the world model."
##
## §7 specifies three panes and a ten-row layer stack with three children under
## Terrain. Those three children -- Terrain, Colour relief, Hillshade -- are a
## real stack as of 2026-09-03 (`render::LayerStack`, CA-03/CA-04): visibility,
## opacity, blend mode and order, drawn by `render_workspace.gd`'s
## `_build_layer_stack()` into this file's own Layers category. §7's remaining
## rows are still whole overlays with a visibility switch each and no slot in
## the raster to order against; `_build_layer_gaps()` states that split.
##
## **Two of those three carry controls at the shipped default, not three**
## (2026-09-06). `TerrainAppearance::ramp_strength` shipped at `0.0` (0.3 since Ruling IC) and
## `LayerStack::composite` skips Colour relief while its ramp contributes
## nothing, so that row folds to its name and its state -- in this dock's stack
## and in `right_dock.gd`'s appended Layers section, which reads the same engine
## value. Raising the **Colour relief** slider under Terrain appearance restores
## the full row in both. See `render_workspace.gd`'s `_relief_is_dark`.
##
## §4.5.5's Icon and Label tools (`UNIFIED_TOOL_PLAN.md` milestone F) are wired
## here in full: `icon_bridge.rs`/`label_bridge.rs` are bound and tested, and
## `map_overlay.gd`'s `set_manual_icons`/`set_labels` already render whatever
## `icon_list()`/`label_list()` return. CARTO has no dedicated right-dock
## context (`DCC_SHELL_SPEC.md` §6), so both tools' full property forms live
## in this dock's own "Annotation" category instead, and the tool options bar
## (`app.set_tool_options`) carries only the fast, frequently-changed subset
## the spec's own table names -- the two overlap by design, matching how the
## reference itself gives Label both a toolbar row and a fuller side panel.
##
## **Domain merge (2026-08-20, owner instruction: "And render into carto").**
## This dock now also carries the former RENDER domain's one subject
## (terrain appearance groups), via `_render` below -- a real
## `RenderWorkspace` instance, unmodified in what it does. This
## directly resolves the CA-01/RN-01 ambiguity `GUI_GAP_REGISTER.md` §8.6
## flagged: CARTO and RENDER were both proposing to own the same future
## `set_appearance()`-shaped `#[func]`; merging the domains removes the split.
##
## **v3 (2026-08-24, `design/Cartalith Menu Structure v3.dc.html`).** This dock
## was three L2 categories (Layers · Layer properties · Annotation) followed by
## RENDER's flat run of L3 sections. v3 names ten categories for CARTO and
## re-parents the same controls into them:
##
## | v3 category | Where its content came from |
## |---|---|
## | Map style | RENDER's Map style presets + Map view + Painter styles |
## | Terrain appearance | RENDER's Colour relief ramp + relief/sheet/materials/atmosphere |
## | Colours | RENDER's Colour grade + Grade field influence |
## | Layers | this file's Visible layers + Settlements-by-class + the gap notes |
## | Roads & routes | this file's Ways-by-type filter, out of Layers |
## | Labels | this file's Annotation ▸ label panel |
## | Assets & landmarks | this file's Annotation ▸ icon panel |
## | Political display | the provinces/territory rows, out of Visible layers |
## | Visibility / zoom | the analysis-field overlays (the Layers popover) |
## | Map presets | RENDER's Saved looks + Still owed |
##
## "Layer properties" is gone as a category: v3 folds per-layer opacity/blend/
## zoom into LAYERS' own rows, which is where they now are. When v3 landed it
## was one honest note about a capability that did not exist; the capability
## exists for the raster's three categories as of 2026-09-03, so LAYERS carries
## the rows themselves and the note beneath them is now about what is left.
## Nothing was rewritten -- every builder below is the one that was already
## here, called with a different parent.

## The layers the shell can actually toggle, in §7's own draw order:
## topmost first, matching how the layer list reads.
##
## Each entry's `on` is design documentation, not live state -- the checkboxes
## built below are seeded from the engine (`app.viewport.layer_visible()`),
## never from this field directly (`_layer_checks`'s own doc comment). It
## earns its keep by being asserted rather than left to drift silently:
## `_verify_layers_probe.gd` builds the same `LIVE_LAYERS` checkboxes this
## file does (10 as of the Conflict row, Ruling AW; was 9) and fails if any
## of them disagrees with the engine's own default at launch (`godot
## --headless --script _verify_layers_probe.gd`; ALL PASS as of 2026-09-03,
## re-run 2026-09-21 with the new row). Re-run it after moving a default
## here, in `map_overlay.gd`'s `_show_*`/`_landmark*_visible` field
## initializers, or in `viewport_host.gd`'s `territory_view`/`province_view`
## initial `.visible` -- whichever side moves, the probe is what says whether
## the other still agrees.
const LIVE_LAYERS: Array = [
	{"id": "settlements", "label": "Settlements", "on": true},
	{"id": "roads", "label": "Ways & routes", "on": true},
	{"id": "sea_routes", "label": "Sea routes", "on": true},
	## The reference's `civUrbanLayoutsChk`. **On by default here, where the
	## reference's own checkbox is off** — `map_overlay.gd`'s "Urban layouts"
	## block owns that divergence and its reasoning. In short: the reveal band
	## (the reference's own 24 km → 10 km span crossfade) means nothing is
	## generated or drawn until you deliberately zoom to town scale, so the
	## toggle is not carrying a cost the band does not already carry — and off
	## by default, on a row only reachable from this rail dock, is why the
	## layer went unseen.
	{"id": "urban_layouts", "label": "Town layouts (deep zoom)", "on": true},
	## Generated landmarks (`LANDMARK_GENERATION_SCOPE.md`). A layer row rather
	## than a control in the CIVIL panel that generates them, for the same
	## reason Settlements is one: this category answers "what is drawn", and the
	## domain that produces a thing is not the one that decides whether it is
	## visible. On by default — a pass the user deliberately ran should show its
	## result without a second step — and drawing nothing until one has run,
	## which is exactly how Sea routes behaves before any exist.
	{"id": "landmarks", "label": "Landmarks", "on": true},
	## The landmark funnel's rejected candidates (`LARGE_ITEM_RULINGS.md`'s
	## Landmark-funnel ruling, second half). **Off by default**, unlike the row
	## above it and for the opposite reason: a placement is the output of a pass
	## the user ran, while a rejection answers "why fewer than I asked for" --
	## a question they have to ask. A default run at 2048x1311 rejects 547 281
	## candidates and lists the best-scoring 3 216 of them, which is a real
	## diagnostic and would be pure noise arriving unasked on every world.
	{"id": "landmark_rejects", "label": "Landmark rejects (diagnostic)", "on": false},
	## Ruling AW (`LARGE_ITEM_RULINGS.md`, 2026-09-24): "Territory over time
	## and siege lines drawn in their own Conflict layer under Carto". The
	## siege lines, fronts and changed-hands cells of every conflict active in
	## the Timeline cursor's year (`MILITARY_MANPOWER_SCOPE.md` §5; drawn by
	## `map_overlay.gd::_draw_campaign`). **On by default**, for the Landmarks
	## row's reason: a conflict is something the user deliberately authored,
	## and the layer draws nothing until one is active in the cursor's year.
	{"id": "conflict", "label": "Conflict", "on": true},
	## **Rivers have no row any more** (owner finding F23, 2026-11-21): they always draw, solid, so there is nothing to
	## switch. `viewport_host.gd::set_layer_visible("rivers")` still answers and ignores an off.
	## Ruling HV: the coastline, traced from the drawn water edge. Off by default like the Political rows; it is not one.
	{"id": "coast", "label": "Coastline", "on": false},
	{"id": "provinces", "label": "Political — provinces", "on": false},
	{"id": "territory", "label": "Political — territory", "on": false},
]

## Which of `LIVE_LAYERS` v3 moves out of Layers and into its own **Political
## display** category. Named by id rather than by index so adding a layer above
## them cannot silently re-home one.
const POLITICAL_LAYERS: Array = ["provinces", "territory"]

## §4.5.5's Icon family/variant vocabulary -- mirrors
## `cartalith-assets/src/slots.rs`'s `PACK_SETTLEMENT_SLOTS`/`PACK_ICON_SLOTS`/
## `PACK_POI_SLOTS` exactly (frozen, order load-bearing: `icon_bridge::
## resolve_variant` indexes a family's own list positionally, by `variant`,
## so reordering this array would silently arm the wrong slot). "Custom" is
## excluded -- `IconEditor::arm` cannot address it through this numeric API
## (`icon_bridge.rs`'s own doc comment: its vocabulary is open, two levels
## deep, and not expressible as one index).
const ICON_FAMILIES: Array = [
	{"key": "settlement", "label": "Settlement", "slots": [
		"hamlet", "village", "town", "city", "capital",
		"monastery", "fortress", "university", "industrial"]},
	{"key": "feature", "label": "Feature", "slots": [
		"mountain", "hill", "tree_conifer", "tree_broadleaf", "tree_rainforest",
		"tree_savanna", "tree_wetland", "shrub", "cactus", "boulder"]},
	{"key": "poi", "label": "Pin icons", "slots": [   ## Ruling IU item 7: not "Pins", the tool and the Custom pin set
		"ruin", "landmark", "mountain_peak", "named_forest",
		"battlefield", "shrine", "cave", "other"]},
]

## The per-class settlement filter (`#explSettlementFilterList`) and the
## by-way-type road filter (`#explShowRoads`'s own sub-list) the reference's
## layer popover carries. Both are real here: `get_settlements()` emits a
## `kind` on every row and `get_roads()` a `way_type`, so the filter is a
## draw-time test in `map_overlay.gd`, not a missing engine capability.
##
## `SETTLEMENT_KINDS` is the engine's own six tiers in metropolis-first
## order (`civ_tools_bridge::kind_from_str`). `metropolis` joined it on
## 2026-08-20 with the port of `_civSelectMetropolises`, closing
## `GUI_GAP_REGISTER.md` CV-04. `WAY_TYPES` is the reference's own
## `CIV_WAY_TYPES` (reference line 14743) minus its `sea-lane` row: sea lanes
## are drawn from `_sea_routes`, which already has its own top-level layer row
## above, so listing them here would give one thing two switches that disagree.
##
## **The two generated trunk tiers were missing until 2026-08-24.** This list
## held only `road`/`track`/`ancient` -- `infra_tools_bridge::parse_way_type`'s
## *manual* vocabulary -- but the switches drive `map_overlay.gd`'s filter on
## `get_roads()`' `way_type`, and the generated network classifies by
## `cartalith_civ::WayType`, whose two busiest tiers are `highway` and
## `regional`. Measured on a real 384x288 world: 13 highways and 17 regional
## roads against 4 roads and 1 track, so "Roads" off hid 4 of 35 ways and the
## other 30 could not be hidden at all. The reference lists all five and has
## since `CIV_WAY_TYPES` existed.
const SETTLEMENT_KINDS: Array = ["metropolis", "capital", "city", "town", "village", "hamlet"]
## The five way-type switches shown under Layers, as `{key, label}` rows. `key`
## is the `way_type` string `get_roads()` emits (`cartalith_civ::WayType`), which
## `map_overlay.gd` tests at draw time. Order is the reference's `CIV_WAY_TYPES`,
## trunk tier first. Never add a `sea-lane` row: it has its own layer switch.
const WAY_TYPES: Array = [
	{"key": "highway", "label": "Trade highways"},
	{"key": "regional", "label": "Regional roads"},
	{"key": "road", "label": "Roads"},
	{"key": "track", "label": "Tracks"},
	{"key": "ancient", "label": "Ancient routes"},
]

const ICON_SCALE_MIN := 0.2   ## `cartalith_assets::manual::ICON_SCALE_MIN`.
const ICON_SCALE_MAX := 4.0   ## `cartalith_assets::manual::ICON_SCALE_MAX`.
const LABEL_SIZE_MIN := 8.0   ## `cartalith_civ::labels::LABEL_SIZE_MIN`.
const LABEL_SIZE_MAX := 48.0  ## `cartalith_civ::labels::LABEL_SIZE_MAX`.

## The density brush's two ranges -- `icon_bridge.rs`'s `ICON_BRUSH_R_MIN`/
## `_MAX` and `ICON_BRUSH_DENSITY_MIN`/`_MAX`, which are the reference's own
## `#carIconBrushR` (`min="2" max="60"`) and `#carIconBrushD` (`min="5"
## max="200"`, divided by 100 by its own listener) slider attributes. The
## engine clamps to exactly these, so a slider that could ask for more would
## only ever show a number the map did not use.
const ICON_BRUSH_R_MIN := 2.0
## Density brush radius slider maximum (cells), 60: the reference's `#carIconBrushR` `max` per the block above; the engine clamps to the same.
const ICON_BRUSH_R_MAX := 60.0
## Density brush density slider minimum, 0.05: the reference's `#carIconBrushD` `min="5"` divided by 100, per the block above.
const ICON_BRUSH_DENSITY_MIN := 0.05
## Density brush density slider maximum, 2.0: the reference's `max="200"` divided by 100, per the block above.
const ICON_BRUSH_DENSITY_MAX := 2.0

## What an in-progress canvas drag on the Label tool is doing -- set on
## `map_clicked` (a handle grab or a hit on an existing label's box), read on
## every subsequent `map_dragged` sample, cleared on `map_released`. `RESIZE`/
## `ROTATE`/`ARC` mirror the three handles `label_handles()` returns.
enum DragMode { NONE, MOVE, RESIZE, ROTATE, ARC }

## The Icon tool's own drag state -- `IconDragMode`'s one-handle mirror of
## `DragMode` above (`GUI_GAP_REGISTER.md` CA-05: `icon_handles()` returns
## exactly one circle, `"resize"`, since a manually-placed icon has no
## rotate/arc field at all -- `icon_bridge.rs`'s own doc comment). `MOVE`
## (2026-11-29, the touch-grab row): a plain press on an icon selects it and
## starts a move-drag through `EngineBridge.icon_move` (the context card's
## Move row's binding), so a drag carries it and a press with no travel only
## selects. While MOVE is set, `_icon_drag_cx`/`_cy` hold the grab offset, not
## a centre.
enum IconDragMode { NONE, RESIZE, MOVE }

# -- Icon tool state (UI-side only -- the engine holds the authoritative armed
# selection via `icon_arm`; this is just what the tool options row shows and
# re-arms from on every change). --------------------------------------------
var _icon_family_idx := 0
## Variant index within the selected icon family, passed to `bridge.icon_arm`; reset to 0 when the family changes.
var _icon_variant_idx := 0
## Armed icon scale, passed to `bridge.icon_arm`; the Scale slider spans `ICON_SCALE_MIN`..`ICON_SCALE_MAX`.
var _icon_scale := 1.0
## Armed icon rotation in degrees, passed to `bridge.icon_arm`; the slider spans -180 to 180.
var _icon_rotation := 0.0
## Armed icon jitter, passed to `bridge.icon_arm`; the slider spans 0 to 1.
var _icon_jitter := 0.0
## CM-3 residual: `{}` for the ordinary `ICON_FAMILIES`-indexed path;
## `{"slot":.., "set":..}` once the ring's Icon▸ Custom entry has armed a
## `ManualIconFamily::Custom` icon -- `_arm_icon_from_ui()` checks this first
## on every re-arm (a tool re-armed, a regenerate, a slider nudge) so a
## Custom arm survives exactly as long as a family/variant one already does,
## rather than being silently clobbered by the next `tool_armed` signal's
## own `_arm_icon_from_ui()` call (`_on_any_tool_armed`'s "icon" branch).
var _icon_custom_armed := {}

# -- Density brush (`icon_bridge/brush.rs`, `UNIFIED_TOOL_PLAN.md` milestone
# E's last open half). The reference's own `_carIconBrush={on,r,density,
# painting}` split across the two sides it belongs on: the three settings live
# in the engine (`icon_brush_set`/`icon_brush`), and `painting` -- pointer
# state -- lives here, where the pointer is.
#
# Defaults mirror `IconBrush::default()` / the reference's own slider `value`
# attributes (line 1656-1657: r=12, density 60/100), so an untouched row and an
# untouched engine agree before the first `icon_brush_set` -- the same
# discipline `_paint_brush` and the settlement-class filter already follow. --
var _icon_brush_on := false
## Density brush radius in cells; default 12 mirrors the reference per the block above, and it is sent with `bridge.icon_brush_set`.
var _icon_brush_r := 12.0
## Density brush density; default 0.6 mirrors the reference's 60/100 per the block above, sent with `bridge.icon_brush_set`.
var _icon_brush_density := 0.6
## Live only between `map_clicked` and `map_released` on a brush stroke.
var _icon_brush_painting := false
## The Icon panel's list host; created in the panel build, cleared and refilled by `_rebuild_icon_panel()`, null-guarded.
var _icon_list_body: VBoxContainer
## `DCC_SHELL_SPEC.md` §4.5.5 asks for both list panels "with counts and
## Clear-all". The count was never drawn and the button was live at zero, so
## the one control in each panel that acts on the whole list invited a press
## that could not do anything -- `GUI_GAP_REGISTER.md` **CA-20**. Held here so
## `_rebuild_icon_panel()`/`_rebuild_label_panel()`, which already run on every
## place, delete, clear and world change, own its state.
var _icon_clear_btn: Button

# -- Icon tool resize-handle drag state (CA-05) -- mirrors the Label tool's
# `_label_drag_*` fields one handle down; see `IconDragMode`'s own doc
# comment. --------------------------------------------------------------
var _icon_drag_mode := IconDragMode.NONE
## Index of the icon being resized or moved, `-1` when none; set on grab, cleared by `_on_any_tool_armed` and `_on_world_changed`.
var _icon_drag_index := -1
## RESIZE: grid-space centre x of the dragged icon (`icon.x + 0.5`), captured at drag start and passed to `bridge.icon_resize`.
## MOVE: the grab offset in x (press point minus `icon.x`).
var _icon_drag_cx := 0.0
## RESIZE: grid-space centre y of the dragged icon (`icon.y + 0.5`), captured at drag start. MOVE: the grab offset in y.
var _icon_drag_cy := 0.0
## Distance from the grab point to the icon centre at drag start, floored at 1.0 cell (no source found for the floor at this line) so a resize ratio never divides by ~0.
var _icon_drag_start_dist := 0.0

# -- Label tool state ---------------------------------------------------------
var _label_drag_mode := DragMode.NONE
## Index of the label being dragged, `-1` when none; set in `_on_label_click`, cleared by `_on_any_tool_armed` and `_on_world_changed`.
var _label_drag_index := -1
## F3/F4: the generated label (its engine key) selected for editing, `""` for none. Mutually exclusive with a
## hand-placed selection; `_auto_drag` is true while the pointer is dragging it.
var _auto_sel := "":
	set(v):
		_auto_sel = v
		_push_label_sel(app != null and String(app.armed_tool) == "label")
var _auto_drag := false

## Ruling JK item 2: tells the map which labels glow (`MapOverlay.set_selected_labels`): while the Label tool is armed, the
## generated name it holds (`_auto_sel`), else every hand-placed label in the engine's selection (`"hand:<i>"`); none while
## another tool is armed. Pushed when `_auto_sel` or the armed tool changes and from `_update_label_handles_overlay`, which
## every hand-label selection change reaches. Never selects or edits a label.
func _push_label_sel(armed: bool) -> void:
	if app == null or app.viewport == null or app.viewport.overlay == null:
		return
	var keys := PackedStringArray()
	if armed and _auto_sel != "":
		keys.append(_auto_sel)
	elif armed:
		for i in bridge.label_get_selection():
			keys.append("hand:%d" % i)
	app.viewport.overlay.set_selected_labels(keys)

## Edit ▸ Deselect (`DccApp.clear_selection`, which calls every workspace's `on_deselect`): drops the generated name the
## Label tool holds, and pushes the map's glow again once the app has cleared the hand-placed selection too (deferred: it
## clears that after this call), so no label glows after a Deselect (Ruling JK item 2). True when it cleared a name.
func on_deselect() -> bool:
	var had := _auto_sel != ""
	if had:
		_auto_sel = ""
		_auto_drag = false
		_rebuild_label_panel()
	_push_label_sel.call_deferred(String(app.armed_tool) == "label")
	return had
var _label_drag_cx := 0.0   ## Grid-space label centre, `lb.x + 0.5` -- see
	## `_begin_label_handle_drag()`'s own comment for why the +0.5 matters.
var _label_drag_cy := 0.0
## Resize drags: distance from the grab point to the label centre at drag start, floored at 1.0 cell (no source found at this line), used as the resize reference distance.
var _label_drag_start_dist := 0.0
## Resize drags: the label's `size` at drag start (default 16.0 if unreadable).
var _label_drag_start_size := 0.0
## Arc drags: the label's `angle` at drag start (default 0.0).
var _label_drag_grab_angle := 0.0
## Arc drags: which side of the label the grabbed handle is on, from `_label_side_from_handles(index)`.
var _label_drag_side := 0.0
## The Label panel's list host; created in the panel build, cleared and refilled by `_rebuild_label_panel()`, null-guarded.
var _label_list_body: VBoxContainer
## The Label panel's per-label editor host; created beside `_label_list_body` and its children are cleared on each rebuild.
var _label_edit_body: VBoxContainer
## See `_icon_clear_btn` -- **CA-20**, the same finding one panel down.
var _label_clear_btn: Button
## `GUI_GAP_REGISTER.md` **RF-05** -- see `_refresh_trade_load_row()`.
var _trade_load_toggle: CheckBox

## `LIVE_LAYERS` id -> the CheckBox both the "Visible layers" and "Political
## layers" loops build for it. Each is seeded from the engine's own
## `app.viewport.layer_visible(id)` at build time -- not from `LIVE_LAYERS`'s
## own `on` field, which the two loops never read; `on` is design
## documentation the engine agrees with today, checked by
## `_verify_layers_probe.gd` (see that field's own doc comment), not the
## value actually wired into the toggle. `_sync_layers()` is the read-back
## half, added for the identical defect
## `render_workspace.gd::_sync_color_space()` fixed: built once at launch, a
## checkbox never re-read the visibility a second writer --
## `civilization_workspace.gd`'s landmark-funnel "Show rejected" chip, calling
## `set_layer_visible()` directly -- could change out from under it.
var _layer_checks: Dictionary = {}

## The former RENDER domain, nested into this dock -- see this file's own
## class doc and `RenderWorkspace`'s own class doc for the mechanism.
var _render: RenderWorkspace

## Ruling CN's colour-paint tool (`COLOUR_PAINT_SCOPE.md` CP-2): the brush,
## its own undo stack and the CARTO ▸ Colours ▸ Paint colour section. Created
## in `_build`; presentation only, like every other control in this dock.
const ColourPaintTool := preload("res://shell/colour_paint_tool.gd")
## Ruling FD: the pin palette the Pins tool shows in the right dock (`build_pin_palette`).
const PinPaletteScript := preload("res://shell/pin_palette.gd")
const PinMarkerScript := preload("res://shell/pin_marker.gd")
## The landmark filter body shared with the Layers popover; see `_build_landmark_filter`.
const LandmarkFilterPanel := preload("res://shell/landmark_filter_panel.gd")
## The live tool (see `ColourPaintTool`); `null` until `_build` runs.
var colour_paint
## MS-1 S4.4: the fields a class swap carries (`Workspace.export_tool_state()`): the icon brush's radius and
## density. The colour-paint tool's own settings ride in the same bag under `colour_paint` (`export_tool_state()`
## and `_build()` below); its marks and undo are the engine's and survive on their own.
func tool_state_keys() -> Array:
	return ["_icon_brush_r", "_icon_brush_density"]

## The settings a class swap carries: the base class's, plus the colour paint tool's own choices when it exists. It holds
## no marks (the engine's).
func export_tool_state() -> Dictionary:
	var out := super.export_tool_state()
	if is_instance_valid(colour_paint):
		out["colour_paint"] = colour_paint.export_tool_state()
	return out

## `DccApp` forwards every map cursor sample here (`_wire_selection`); the
## colour brush draws its ring from it while armed.
func on_cursor_sampled(gx: float, gy: float, valid: bool) -> void:
	if colour_paint != null:
		colour_paint.on_cursor_sampled(gx, gy, valid)

## `DccApp` forwards a world change here: the colour-paint undo stack describes
## the layer of the world just replaced, so it is dropped.
func on_world_changed() -> void:
	if colour_paint != null:
		colour_paint.on_world_changed()


## Builds the CARTO dock: the Icon/Label tool block, the nested RENDER panel
## (`_render`, set up first because the Style/Relief/Colours categories draw
## into it), Ruling L's seven categories in tree order, then the signal wiring
## that keeps the dock in step with the world (generation, load, sculpt commit,
## layer visibility changes from elsewhere). Called once by the workspace base
## class; every builder here is called with a different parent, never duplicated.
func _build() -> void:
	_render = RenderWorkspace.new()
	_render._nested = true

	DccWidgets.tools_block(self, app, app.tool_group, [
		{"id": "icon", "glyph": "tool_icon", "label": "Icon (I)"},
		{"id": "label", "glyph": "tool_label", "label": "Label (L)"},
		## Ruling EW item 4 (CL-11): user-placed points of interest. CARTO beside Label and Icon, the other two hand-placed
		## marks that share the annotation undo ledger and the Context card's Move / Rename / Delete / Note rows.
		## IA-5 (Ruling IK): the P key, checked free on 2026-11-30 like CIVIL's C. IA-6 (P-12): named Pins, as everywhere a
		## user reads it; "Point of interest" and "POI" stay search aliases (`command_index.gd::EXTRAS`).
		{"id": "poi", "glyph": "tool_poi", "label": "Pins (P)"},
	])

	## Added and set up *before* the categories, because those categories are
	## what it draws into now: `_render.setup()` runs its own `_build()`, which
	## returns immediately while `_nested`, leaving this node holding RENDER's
	## state (ramp, preset chips, appearance rows, the water-anim layer) and
	## drawing nothing of its own. See `RenderWorkspace._host`.
	add_child(_render)
	_render.setup(app, bridge)

	## Ruling L's seven CARTO categories, in the tree's order
	## (`design/owner-references-2026-09-12/left_rail_tree_resorted.md` L249-341;
	## `LARGE_ITEM_RULINGS.md` Ruling L). Ten became seven: Map style absorbed Map
	## presets and became **Style**, Terrain appearance became **Relief & light**
	## and gained the Map view block, the style halves of Roads & routes and
	## Political display became **Feature style**, and everything with a
	## visibility switch -- including Visibility / zoom's one button -- became
	## **Layers**, which is the grouping rule the owner wrote for this tab:
	## *"every visibility toggle lives in Layers"*.
	##
	## Nothing new is built here. Every builder below is the one that was already
	## in this file or in `render_workspace.gd`, called with a different parent --
	## the same property v3's own migration had, and the reason a control census
	## (`_cartocensus_probe.gd`) can diff the two sides row for row.

	## 1 -- STYLE (default-open; absorbs Map presets)
	_render.build_style_into(
		DccWidgets.category(self, "Style", categories, true))

	## 2 -- RELIEF & LIGHT (was Terrain appearance; Colour relief → Colours)
	_render.build_relief_into(
		DccWidgets.category(self, "Relief & light", categories))

	## 3 -- COLOURS (gains Colour relief and the biome pair). Ruling CN's Paint
	## colour section (`colour_paint_tool.gd`, CP-2) is appended last, after
	## colour management: it is the one control here that draws on the map
	## rather than restyling it, so it closes the category.
	var colours_body := DccWidgets.category(self, "Colours", categories)
	_render.build_colours_into(colours_body)
	colour_paint = ColourPaintTool.new()
	colour_paint.setup(app, bridge)
	## MS-1 S4.4: the user's settings from before a class swap, put in before the section draws its controls.
	colour_paint.import_tool_state(_tool_state_in.get("colour_paint", {}))
	colour_paint.build_into(colours_body)

	## 4 -- FEATURE STYLE: the style halves of the two categories that used to
	## carry both their visibility rows and their styling rows. The visibility
	## rows are under Layers now; these are what is left.
	_build_feature_style(DccWidgets.category(self, "Feature style", categories))

	## 5 -- LAYERS
	##
	## **CA-09's footer tabs -- Blocks / Verticality -- are deliberately not
	## built, and this is the record of why** (`GUI_GAP_REGISTER.md` §7.16,
	## `DCC_CONTROL_INDEX.md`'s "uncertain" row, `DCC_SHELL_SPEC.md` §755
	## "Footer tabs Blocks / Verticality"). The search half of CA-09 shipped
	## with this pass, in `layers_popover.gd`. The tabs did not.
	##
	## Three readings were considered. **Both names are dead**, because each
	## describes something this shell already does under a better name, and a
	## footer tab would be a *third* place to reach controls that already have
	## two:
	##
	## - **Verticality = vertical exaggeration.** That is `exag`, and it is a
	##   live slider today: `render_workspace.gd`'s `APPEARANCE_VIEW` puts it
	##   in CARTO ▸ Relief & light ▸ § Map view, tooltipped "Vertical
	##   exaggeration of the relief the hillshade is computed from. The
	##   reference's own Relief slider", beside the two sun angles. Backed by
	##   `render.rs`'s `TerrainAppearance::exag`. A tab holding one existing
	##   slider is not a tab.
	## - **Blocks = a 2.5D block diagram**, the usual companion to
	##   "Verticality". This port renders 2D; there is no such view to switch
	##   to, and inventing a tab for one would advertise a mode that does not
	##   exist. Note the word is *already taken* in this shell, meaning
	##   something else: `city_viewer_window.gd` shows a town layout's block
	##   count as "Blocks". Two unrelated Blocks in one shell is its own
	##   defect.
	## - **Blocks = tiles, or a style bundle.** Both are built and named:
	##   tiling is Preferences ▸ Tiles & LOD (`dcc_settings.gd` §2.5) and style
	##   bundles are `render_workspace.gd`'s `STYLE_PRESETS`, drawn in Style.
	##
	## So nothing is added here. If the owner meant something the three
	## readings miss, it costs one sentence to say so -- which is what §7.16
	## recommended, and the reason this is a note and not a control.
	##
	## The order inside it is the tree's: the whole-overlay switches, the
	## settlement-class expander, the way-type switches (◄ Roads & routes), the
	## political switches (◄ Political display), the terrain raster's own stack,
	## the one button onto the analysis-field picker (◄ Visibility / zoom), and
	## the gap notes last.
	var cat := DccWidgets.category(self, "Layers", categories)
	var body := DccWidgets.section(cat, "Visible layers")
	for layer in LIVE_LAYERS:
		if POLITICAL_LAYERS.has(String(layer.id)):
			continue   ## their own section below, kept apart as the tree draws them.
		## Landmarks is the one row whose choice persists (owner, 2026-10-19 --
		## `ViewportHost.set_landmarks_shown_by_user`); the rest write as before.
		var write := (func(on: bool): app.viewport.set_landmarks_shown_by_user(on)) \
			if String(layer.id) == "landmarks" \
			else (func(on: bool): app.viewport.set_layer_visible(layer.id, on))
		_layer_checks[layer.id] = DccWidgets.toggle(body, layer.label,
			app.viewport.layer_visible(layer.id), write)
	DccWidgets.note(body,
		"Each row above is a whole overlay with nothing inside it to order. "
		+ "The terrain raster's own three categories are the stack below.")
	_build_settlement_class_filter(cat)
	_build_landmark_filter(cat)
	_build_way_type_filter(cat)
	_build_political_layers(cat)
	## §7's layer list, for the part of it that is a *stack* -- Terrain, Colour
	## relief and Hillshade, with visibility, opacity, blend mode and order.
	## `render_workspace.gd` owns it beside the ramp and the tunables (it is
	## `TerrainAppearance` state); this is where §7 draws it.
	_render.build_layer_stack_into(cat)
	_build_data_overlays(cat)
	_build_layer_gaps(cat)

	## 6 -- LABELS. The rail's `labels` node lands here (`RAIL_NODES`).
	##
	## Two panels, in the order the design draws them: the ENV prototype's
	## per-class typography block first (`ENV:698`-`721`; now bound to the
	## engine's own class table -- see `_build_label_classes()`), then this
	## shell's own hand-placed region-label list, which is live.
	var labels_cat := DccWidgets.category(self, "Labels", categories)
	## Ruling JK (`LABEL_MANAGER_SCOPE.md` 4.6, Q1): the Label manager's door from the tool, beside Records ▸ Label manager….
	var lm_btn := DccWidgets.action(labels_cat, "Label manager…", func() -> void: app.open_label_manager())
	lm_btn.tooltip_text = "Every label on the map in one list, by type or faction: find, locate, edit, hide, reset or delete."
	_build_label_classes(labels_cat)
	_build_label_panel(labels_cat)
	## F4 (owner findings 2026-11-21: "not able to drag labels around when in this mode"): labels can only be dragged by the
	## Label tool, and opening this category left whatever tool was armed (Inspect), so nothing moved. Opening Labels is
	## asking to work on labels, so it arms the Label tool; the category's own toggle runs first, so the body state is current.
	for c in categories:
		if String(c["title"]) == "Labels":
			(c["button"] as Button).pressed.connect(func() -> void:
				if (c["body"] as Control).visible:
					app.arm_tool("label"))

	## 7 -- ICONS (was Assets & landmarks). The rail's `icons` node lands here.
	##
	## Same shape: the prototype's automatic-placement block (`ENV:731`-`755`),
	## then the live list of icons the Icon tool has stamped.
	var icons_cat := DccWidgets.category(self, "Icons", categories)
	_build_icon_placement(icons_cat)
	_build_icon_panel(icons_cat)

	_register_tools()
	bridge.generation_finished.connect(func(ok: bool): if ok: _on_world_changed())
	bridge.world_loaded.connect(_on_world_changed)
	## LM-3 (Q4, one source): the class slots the Label manager writes (and an undo of one) show on these dials too.
	bridge.annotations_edited.connect(_reload_label_class_specs)
	## Ruling IF: a place renamed in the place editor moves its name row to a new key (`WorldGen.sync_pin_name`). The
	## list re-reads (the edited name shows its new text), and the form lets go of a selected key the rename retired
	## (`_build_auto_edit_form` clears `_auto_sel` for a key the engine no longer holds), so it never edits nothing.
	app.place_editor_window.place_changed.connect(_rebuild_label_panel)
	## Ruling AZ (`OUTSTANDING_WORK.md` "Make the need to run CARTO ▸ Generate
	## labels visible on screen"): `engine_bridge.gd`'s own forwarder-audit
	## comment names the gap this closes -- `sculpt_commit()` emits only
	## `sculpt_draft_changed`, never `generation_finished`/`world_loaded`, so
	## `_regenerate_labels()` was never re-run after a sculpt and the map kept
	## drawing labels placed against the pre-commit height field, with nothing
	## on screen saying so. That doc explicitly leaves the re-run unwired ("a UI
	## decision, not a binding decision"); this is that UI decision -- flag the
	## run stale rather than silently re-running it (a re-run here would be one
	## more hidden cost per brush stroke), and let `_refresh_label_gen_cue()`
	## say so where the labels are shown.
	bridge.sculpt_draft_changed.connect(func():
		_label_terrain_stale = true
		_refresh_label_gen_cue())
	## A layer flipped from OUTSIDE this dock -- the landmark funnel's "Show
	## rejected" chip (`civilization_workspace.gd::_lm_show_rejects()`) is the
	## one real caller today -- now reaches these checkboxes live rather than
	## only on the next world change. `_sync_layers()` already does the actual
	## read-back correctly (verified by `_verify_layers_probe.gd`); it used to
	## run only from `_on_world_changed()`. That was the gap: because
	## `app.gd::_register_workspaces()` builds every workspace eagerly at
	## launch, these checkboxes already exist before any click can happen, so a
	## build-time read cannot cover one and a click before the next regenerate
	## had nothing to trigger the sync.
	app.viewport.layer_visibility_changed.connect(func(_layer: String, _shown: bool): _sync_layers())

	## A world may already exist when this dock is first built -- CARTO is not
	## the workspace the app opens on, so `generation_finished` has usually
	## already fired by the time anyone comes here. Without this the class
	## counts would sit at `--` over a fully populated world until the user
	## happened to move a dial. Deferred because `_regenerate_labels()` ends by
	## refreshing the viewport's annotation layers, and nothing else in `_build()`
	## touches `app.viewport` before the tree is up.
	call_deferred("_regenerate_labels")


## The reference's own two sub-filters, wired live (see `SETTLEMENT_KINDS`'
## doc comment for why these are real rather than engine-blocked). Every row
## starts on, matching `map_overlay.gd`'s "empty hidden-set means show
## everything" default -- so an untouched panel and an untouched overlay
## agree before the first click, the same discipline `world_workspace.gd`'s
## `_paint_brush` mirror already follows.
func _build_settlement_class_filter(parent: Control) -> void:
	var kinds := category_expander(parent, "Settlements · by class", false)
	for kind in SETTLEMENT_KINDS:
		DccWidgets.toggle(kinds, String(kind).capitalize() + "s", true,
			func(on: bool): app.viewport.set_settlement_kind_visible(String(kind), on))
	DccWidgets.note(kinds,
		"A hidden class is not drawn but stays hoverable and clickable -- hiding "
		+ "a tier is a cartographic choice, not a reason to make a place "
		+ "unselectable. The master Settlements switch above still gates the "
		+ "whole layer.")


## The landmark filter (owner, 2026-10-19), as a collapsed expander beside
## Settlements · by class -- the same shape for the same job, one layer down.
## The body is `landmark_filter_panel.gd`, the one the map's Layers popover
## builds too, so the two surfaces share one implementation and one state
## (`ViewportHost`).
func _build_landmark_filter(parent: Control) -> void:
	var body := category_expander(parent, "Landmarks · by type", false)
	var panel: VBoxContainer = LandmarkFilterPanel.new()
	panel.name = "LandmarkFilter"
	body.add_child(panel)
	panel.setup(app.viewport, bridge)


## A category-level expander that shares a section's geometry: heading and rows
## at the § inset, 14 px in from the body's edge like the sections beside it.
##
## The CIVIL half of this same re-sort found the defect and wrote this helper
## (`civilization_workspace.gd::category_expander()`, commit 5f839d7, defect
## L2): `DccWidgets.group()` called with a *category* as its parent draws flush
## at x=0, a whole inset left of every `§` heading around it. CARTO has one such
## expander -- Settlements · by class -- and it had the defect before Ruling L
## touched it (measured at heading_x=0 against section_x=14 by
## `_cartocensus_probe.gd`'s "before" run). Copied rather than shared because
## the two files are owned by different lanes in this batch and a shared helper
## would have to land in `dcc_widgets.gd`, which neither owns.
static func category_expander(parent: Control, title: String, open: bool = true) -> VBoxContainer:
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 14)
	parent.add_child(pad)
	var col := VBoxContainer.new()
	pad.add_child(col)
	var body := DccWidgets.group(col, title, open)
	(body.get_parent() as MarginContainer).add_theme_constant_override("margin_left", 0)
	return body


## Ruling L CARTO ▸ LAYERS ▸ § Ways · by type (◄ Roads & routes,
## `left_rail_tree_resorted.md` L318). The per-type visibility switches, with
## the rest of the visibility switches -- the owner's own grouping rule for this
## tab. What used to sit beside them in Roads & routes was *styling*, and that
## is Feature style ▸ Ways now.
func _build_way_type_filter(parent: Control) -> void:
	var types := DccWidgets.section(parent, "Ways · by type")
	for t in WAY_TYPES:
		DccWidgets.toggle(types, String(t["label"]), true,
			func(on: bool): app.viewport.set_way_type_visible(String(t["key"]), on))
	DccWidgets.note(types,
		"Every land way type the map can draw: the generated network's four "
		+ "usage tiers plus hand-drawn ancient routes. "
		+ "Sea lanes are a whole-layer switch above rather than a sixth row here.")


## Ruling L CARTO ▸ LAYERS ▸ § Political layers (◄ Political display,
## `left_rail_tree_resorted.md` L319). The two political *switches* only: the
## tint slider, the reset and the two CIVIL jump buttons that used to sit with
## them are styling, and are Feature style ▸ Territories now.
func _build_political_layers(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Political layers")
	for layer in LIVE_LAYERS:
		if not POLITICAL_LAYERS.has(String(layer.id)):
			continue
		_layer_checks[layer.id] = DccWidgets.toggle(sec, layer.label,
			app.viewport.layer_visible(layer.id),
			func(on: bool): app.viewport.set_layer_visible(layer.id, on))
	DccWidgets.note(sec,
		"Territory is the per-cell claim map; provinces are its partition into "
		+ "named administrative units. Both are recomputed by Civilization ▸ "
		+ "Territories, never by anything in this dock. How heavily the claim is "
		+ "painted is Feature style ▸ Territories.")


## Ruling L CARTO ▸ LAYERS ▸ § Data overlays (◄ Visibility / zoom,
## `left_rail_tree_resorted.md` L321). The reference's own Analysis field, which
## this shell already has in full as the map canvas's Layers popover
## (`layers_popover.gd`, built from the engine's own `debug_layers()` table).
##
## A second copy of that list in this dock would be two pickers over one
## `set_debug_layer()`, and this shell has been bitten by exactly that shape
## before (the bake button, the recompute rows). So this is one button onto the
## one picker, not a reimplementation -- which is also why it is a row under
## Layers rather than a category of its own now.
func _build_data_overlays(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Data overlays")
	var groups := bridge.debug_layers()
	var n := 0
	for g in groups:
		n += (g as Dictionary).get("items", []).size()
	if n == 0:
		DccWidgets.note(sec,
			"No field views are available in this version of Cartalith.")
	else:
		DccWidgets.note(sec,
			("%d analysis fields across %d groups -- elevation, slope, aspect, "
			+ "curvature, flow accumulation, temperature, rainfall, wind, currents, "
			+ "soil, lithology, biome and political control, each with its own "
			+ "legend and a shared opacity. A view whose input this world lacks is "
			+ "greyed with its reason.") % [n, groups.size()])
	var open := DccWidgets.action(sec, "Data overlays…", func(): app.layers_popover.open(), true)
	DccWidgets.as_command(open, "data_overlays")
	open.tooltip_text = "The map canvas's Layers popover -- the one picker for every analysis field, anchored under the viewport's own Layers button. Hotkeys 1-8 select the first eight available views."


## Ruling L CARTO ▸ FEATURE STYLE (`left_rail_tree_resorted.md` L301-311): the
## style halves of the two categories that used to carry visibility and styling
## together. The switches went to Layers; these are what is left, plus the
## cross-links to the CIVIL categories that own the underlying geometry and
## identity.
##
## v3's rule for the political half still holds and is now the rule for the
## whole category: identity colour is CIVIL's, *how* it paints is CARTO's.
## Today the overlay owns both -- `map_overlay.gd` derives a faction's tint from
## its index and takes no style argument -- which is why nothing below offers a
## colour.
##
## **Geometry is not here, and that is the category's whole point**: v3's own
## footnote reads *"Geometry, class and cost belong to CIVIL ▸ Routes & Ways.
## Nothing here changes where a road runs."*
func _build_feature_style(parent: Control) -> void:
	## `GUI_GAP_REGISTER.md` **CA-16**, the reference's own two per-layer way
	## style controls (`#civWayScaleR` line 1485, `#wayOpacityR` line 1491).
	## Registered as unbacked on the reading that "map_overlay.gd draws every
	## way with one hardcoded width-and-colour pair per type" -- by then §36 had
	## already replaced that flat pair with the reference's five two-stroke
	## styles, and what was genuinely missing was the user multiplier those two
	## sliders are. Both are now the third term of the reference's own `rsc`
	## and its `globalAlpha`.
	var style := DccWidgets.section(parent, "Ways")
	DccWidgets.dock_slider(style, "Line width", 0.2, 2.5, 0.05,
		app.viewport.overlay.way_scale(), "×",
		func(v: float): app.viewport.overlay.set_way_scale(v),
		"state.viz.civWayScale -- the user multiplier on every way, sea lane, route and journey line width, and on every dash length with it. The per-type colour, casing and dash pattern underneath are the reference's own five styles and are not editable: they are what makes a track read as a track.")
	DccWidgets.dock_slider(style, "Opacity", 0.0, 1.0, 0.01,
		app.viewport.overlay.way_opacity(), "",
		func(v: float): app.viewport.overlay.set_way_opacity(v),
		"state.viz.wayOpacity -- one alpha multiplier over the whole way layer, on top of each stroke's own authored alpha. 0 is a hidden layer, which the Ways & routes switch under Layers already is.")
	DccWidgets.toggle(style, "Drop minor ways when zoomed out",
		app.viewport.overlay.way_lod(),
		func(on: bool): app.viewport.overlay.set_way_lod(on),
		"The original's per-type zoom ladder: tracks and ancient routes stop drawing below 0.7× zoom, where they are a 1 px scratch. Roads sit at 0.35× and this camera's floor is 0.4×, so they never drop; the two trunk tiers are always drawn.")

	## `GUI_GAP_REGISTER.md` **IN-13**'s map surface. Here and not in the
	## Layers popover: that popover is the one picker for *field rasters*
	## (`set_debug_layer`), and trade load is not a field -- it is a value on a
	## way, drawn by the way layer this section already owns. Two pickers over
	## one concept is the shape this shell keeps having to undo. Ruling L folds
	## it into § Ways rather than leaving it a section of its own: it is a third
	## way-drawing control beside width and opacity, which is what the tree
	## lists (L304).
	_trade_load_toggle = DccWidgets.toggle(style, "Thicken ways by carried volume",
		app.viewport.overlay.show_trade_load(),
		func(on: bool): app.viewport.overlay.set_show_trade_load(on),
		"Draws each way at up to 2.6x its normal width in proportion to the trade it carries, on its own colour -- width and not hue, because a way's colour is already its type. Relative to the busiest way on this world, since volume is a population sum and populations are not comparable between worlds.")
	## `GUI_GAP_REGISTER.md` **RF-05**. This category is built once, at launch,
	## against an engine with no world in it -- so the row was born disabled and
	## the match that makes it valid (CIVIL ▸ Economy ▸ Match trade flows, a
	## different workspace) had no way to say so. Driven from the overlay's own
	## `set_trade_load`, which is the single funnel both the match and the
	## world-change clear already pass through, so the row cannot disagree with
	## the data it draws in either direction.
	app.viewport.overlay.trade_load_changed.connect(_refresh_trade_load_row)
	_refresh_trade_load_row(app.viewport.overlay.has_trade_load())
	DccWidgets.note(style,
		"The numbers behind it -- which ways carry what, and which carry nothing -- "
		+ "are in Civilization ▸ Economy ▸ Way load.")
	DccWidgets.action(style, "Draw and edit ways → Civilization ▸ Routes & ways",
		func(): app.select_domain_category("civilization", "Routes & ways")).alignment = HORIZONTAL_ALIGNMENT_LEFT

	## `GUI_GAP_REGISTER.md` **CA-17**, the CARTO half of v3's split: CIVIL
	## owns *which* colour a faction is, this owns *how heavily* it is laid on.
	## The reference's own `#territoryOpacityR` (line 1490), which this port had
	## as a hardcoded 82/255 in `build_territory_texture`.
	var tint := DccWidgets.section(parent, "Territories")
	var op := DccWidgets.dock_slider(tint, "Fill opacity", 0.0, 1.0, 0.01,
		bridge.territory_opacity(), "",
		func(v: float):
			bridge.set_territory_opacity(v)
			app.viewport.territory_view.texture = bridge.territory_texture(),
		"state.viz.territoryOpacity. This port starts at %.2f rather than the reference's 0.51: there is a hillshade, a splat and a colour grade under this wash that the reference's flat biome fill does not have, and a heavier tint buries them." % bridge.territory_opacity_default())
	var reset := DccWidgets.text_button(tint, "Reset to %.2f" % bridge.territory_opacity_default(),
		func():
			bridge.set_territory_opacity(-1.0)
			## Drive the slider rather than rebuild the category: `value` fires
			## `value_changed`, which re-applies the same number and repaints,
			## so the control and the map cannot disagree about what Reset did.
			(op["slider"] as HSlider).value = bridge.territory_opacity_default())
	reset.tooltip_text = "Back to this port's own default fill opacity."
	## FH-1 (`FACTION_HUB_DESIGN.md` §4): the identity colour lives in the
	## Factions window's Identity tab, so this opens it there rather than
	## selecting the CIVIL ▸ Factions category (which only holds a button to the
	## same window). `-1` = no faction: it lands on the last-selected one, the
	## same faction the picker was last used on.
	var colour := DccWidgets.action(tint, "Faction identity colours → Factions ▸ Identity",
		func(): app.open_faction_roster(-1, "identity"))
	colour.alignment = HORIZONTAL_ALIGNMENT_LEFT
	colour.tooltip_text = "v3's own rule for this category: which colour a faction *is* belongs to CIVIL, how heavily it is painted belongs here. The Factions window's Identity tab holds the colour picker whose colour this wash draws in."
	var edit := DccWidgets.action(tint, "Edit territories → Civilization ▸ Territories",
		func(): app.select_domain_category("civilization", "Territories"))
	edit.alignment = HORIZONTAL_ALIGNMENT_LEFT

	## **Rewritten 2026-09-01: two of these three stopped being data gaps and
	## nobody moved the note.** It said claim hatching and the influence
	## gradient "rest on data that does not exist" -- that
	## `CivData::territory` is one plurality owner per cell "with no
	## contested-claim value and no influence field for a gradient to ramp".
	## CV-23 closed exactly that: `sample_bridge::territory_influence` builds
	## owner, rival, influence and contested per cell on demand, `#[func]
	## civ_territory_influence` aggregates it, and `sample_bridge`'s own
	## `"contested"` debug raster already *draws* it -- dimmed owner tint
	## inside, the rival's colour hatched in past `CONTEST_HATCH_T`, with a
	## four-row legend. So what is missing here is a control and a legend in
	## THIS panel, not a quantity in the engine, and the note says which.
	##
	## One `§ Not built` for the category, not one per section: Ruling L gives
	## Feature style a single one (L311), and the way-style gap beneath it is
	## the same kind of statement about the same category.
	var gaps := DccWidgets.section(parent, "Not built")
	var contested := DccWidgets.action(gaps, "Claim hatching and the influence ramp → Layers ▸ Civilization ▸ Contested borders",
		func():
			## `set_debug_layer` then open the popover, the same pair
			## `render_workspace.gd`'s own "Biome colour table → Layers ▸
			## Biomes" row uses: setting the layer behind the picker's back
			## would leave its rows naming a different view, and the popover
			## rebuilds its rows on open.
			app.viewport.set_debug_layer("contested")
			app.layers_popover.open())
	contested.alignment = HORIZONTAL_ALIGNMENT_LEFT
	## `territory_influence()`: how evenly the owner and its nearest rival reach
	## each cell, computed on demand from the capitals (one shortest-path search
	## per capital) and held nowhere.
	contested.tooltip_text = "How evenly a faction and its nearest rival reach each cell. Secure interiors keep a dimmed owner tint, frontiers hatch into the rival's colour, and the popover carries the ramp's own legend. Recomputed each time you open this, not stored."
	DccWidgets.note(gaps,
		"Border line width and style. The faction "
		+ "wash has no outline at all -- it is a per-cell "
		+ "fill and nothing traces its edge -- and the province line that does "
		+ "exist (build_province_boundary_texture) is one cell wide in one "
		+ "hard-coded ink tone, with no argument for either. Claim hatching and "
		+ "the influence gradient are NOT in that state: both are real and both "
		+ "are drawn, as the Contested borders view above. What they lack is a "
		+ "styling control and a legend inside this category, which is a "
		+ "different kind of gap from a missing quantity. Fill opacity and "
		+ "identity colour, above, are the two that already have one.")
	DccWidgets.note(gaps,
		"Per-class colour, casing, dash pattern and route glow "
		+ "Width and opacity under Ways are the two "
		+ "controls the reference ships and they act on the whole layer; the "
		+ "five per-type styles under them are fixed, and making "
		+ "one editable means a style record keyed by way type for the overlay "
		+ "to read instead of its own WAY_STYLE constant.")


## Layer surfaces the reference had, or the design asks for, that this shell
## genuinely does not carry -- stated rather than left to be inferred from
## their absence, per `menus.gd`'s own honesty rule.
func _build_layer_gaps(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Not built")
	## **This note said the opposite until 2026-09-03**, and the reason it gave
	## was wrong about the renderer as well as stale: it claimed terrain,
	## hillshade and colour relief were "composited into one raster by render.rs
	## before it crosses the boundary, so there are no separable outputs to order
	## or blend". Both composites already existed inside `land_color`, hardcoded
	## -- a normal-over lerp and a multiply -- and `render::LayerStack` moved the
	## operator and the slot out of source and into data. Opacity, blend mode and
	## order are live for those three above. What is still missing is the *other*
	## thirteen rows of v3's stack, and they are missing for a different reason.
	##
	## **"Those three" is two at the shipped default** (2026-09-06): Colour
	## relief's row folds to its name and its state while `ramp_strength` is
	## `0.0`, because `LayerStack::composite` skips the layer and controls over
	## it move no pixel -- measured at 0 bytes across three seeds. The note below
	## says three because three is what the *stack* carries; the sentence added
	## to it is what the reader sees when they look.
	DccWidgets.note(sec,
		"Per-layer opacity, blend mode and order are "
		+ "live for the terrain raster's three categories -- the stack above. "
		+ "Colour relief's row is folded to a name and a state until its ramp has "
		+ "a strength, because the renderer skips that layer while it contributes "
		+ "nothing; the Colour relief slider under Colours brings the "
		+ "row's controls back. "
		+ "They are not live for the rest of the design's layer list, and that is "
		+ "a different problem, not the same one half-finished: Water is a sibling "
		+ "of Terrain rather than one of its children (sea colour folds its own "
		+ "shade in and has no ramp at all), the design's fourth child "
		+ "\"Hand-drawn hillshade\" is the Painter block and is already switchable "
		+ "under Style, and the annotation and civilisation rows are separate "
		+ "overlay passes drawn after the raster, with a visibility switch each "
		+ "and no slot in it to order. Per-layer zoom range and the picking/clip "
		+ "switches rest on that second separation, not on the one that landed.")
	DccWidgets.note(sec,
		"Show rivers in biome view (#showRivers) and Rivers as ways are one switch "
		+ "here: the Rivers row under Layers. Since the owner's 2026-09-22 ruling a "
		+ "generated world's rivers are drawn only as smoothed vector strokes over "
		+ "WorldGen.get_rivers(min_order) -- lake-coloured, with the channel's own "
		+ "width on the ground -- and nothing river-shaped is baked into the "
		+ "terrain texture. A loaded save still shows its one-cell raster rivers, "
		+ "because its format carries no channel network to draw.")
	## Corrected 2026-09-24 (ALIGNMENT_AUDIT Part 2 B12). The reference's
	## `#sharpBiomes` is a RENDER toggle (`state.viz.sharpBiomes`, default
	## true, v2.11 7755), not a classification dial; this port applies its
	## "on" state unconditionally -- `render.rs::bio_jitter`, called from
	## `land_color` with no switch.
	DccWidgets.note(sec,
		"Sharper ecotones (finer biome detail) is always on here, as it is by "
		+ "default in the reference -- the map breaks up biome edges with fine "
		+ "noise -- but there is no switch to turn it off.")
	## ◄ Visibility / zoom's own `§ Partly built`: Ruling L folds that
	## category into Layers (L321-322), and its gap notes are about per-layer
	## zoom ranges and the declutter budget -- both statements about the layer
	## stack this category now holds, so they come with it rather than being
	## dropped with the category name.
	var gaps := DccWidgets.section(parent, "Partly built")
	DccWidgets.note(gaps,
		"The zoom ladder exists for the two layers the reference ships one for: "
		+ "ways drop by type below their CIV_LOD_ROAD threshold (Feature "
		+ "style ▸ Ways), and a town's drawn layout crossfades in over a 24-10 km "
		+ "span. Neither is a *user* range, and the other fourteen layers v3 "
		+ "lists have none at all -- a per-layer "
		+ "zoom range needs each of those layers to be a stack row, which the "
		+ "overlay passes are not. Per-layer ordering exists for the terrain raster's three "
		+ "categories (Layers - Terrain raster) and does not reach them.")
	DccWidgets.note(gaps,
		"Declutter budget  ·  still not built\n"
		+ "Collision itself IS resolved -- this note claimed otherwise until "
		+ "2026-09-03, on the day the culler landed. Labels are culled against each "
		+ "other, and the labelling pass "
		+ "reports its own drawn/culled counts above, and the icon placement pass's "
		+ "'avoid label boxes' rule suppresses a glyph that lands on a label's box "
		+ "using that same culler. What is not built is a BUDGET: a cap on how much "
		+ "annotation a given zoom may spend. That needs a per-layer zoom range to "
		+ "spend it over, and that needs the annotation overlays to be stack rows -- "
		+ "which the raster stack does not do.\n"
		+ "Two ladders do exist, both ported: way types by CIV_LOD_ROAD, and the "
		+ "24-10 km urban-layout crossfade.")
	## Population-density clause corrected 2026-09-24 (ALIGNMENT_AUDIT Part 2
	## B12) to agree with `layers_popover.gd`'s `GAP_LAYERS["popdensity"]`:
	## `estimate_regional_density_km2` builds the per-cell field inside
	## `civ_regional_population()` and integrates it to one total. Trade
	## influence: no such field in cartalith-civ (`territory_influence` is
	## political, not trade).
	DccWidgets.note(gaps,
		"Population density, political control as a *choropleth*, and trade "
		+ "influence: control is a real debug view above. Population density is "
		+ "estimated cell by cell but only its world total is kept, so there is "
		+ "nothing to draw yet. No trade-influence field is computed at all.")


# ===========================================================================
# Map context (`MAP_CONTEXT_SCOPE.md` CM-1, CM-2)
# ===========================================================================

## This workspace's `context_actions` provider -- the contract is in
## `shell/context_broker.gd`'s header.
##
## **One row in CM-1: Ruling AX F4.** A settlement right-clicked in CARTO gets
## *"Settlement actions in CIVIL ›"*, which switches the domain and re-opens
## the same request there, so CIVIL's own rows (CX-01) appear at the same spot.
## Not CIVIL's verbs inline -- that is the fork the owner answered. Before CM-1
## a right-click in CARTO opened nothing at all.
##
## **Since CM-2, §4.3's other CARTO rows that this file already does.**
##
## **CM-5 residual, closed:** every row below the settlement-handoff one used
## to be withheld from the phone outright (`req["form"] == "phone"` returned
## early), on the same stale "the phone has no presenter for a §4.1 row" theory
## `world_workspace.gd::context_actions()`'s own note records -- true only
## while CM-1's `PopupMenu` was the phone's sheet. CM-5's `PhoneMenu.
## peek_card()` draws a plain action row exactly as the desktop card does, and
## Edit text / Delete label / Delete icon / Label this / Add label here /
## Stamp armed icon / Start export region are all plain taps, so they are no
## longer gated here. `View field ▸` and `Style preset ▸` genuinely do not
## reach the phone -- both carry `children` (a real submenu the sheet has no
## row type for), and `context_broker.gd::_present_phone()`'s own filter
## strips them there, the same mechanism that strips `Copy coordinate ▸` and
## WORLD's `param` rows. Each row runs the function the dock's own control
## runs:
##
##   label hit    Edit text of "…"…    the label list's `edit` button
##                                     (`label_select` + the edit form)
##                Delete label "…"     its `×` button (`label_delete`)
##                Label manager…       the Labels category's own button
##                                     (`app.open_label_manager`), on its row
##   icon hit     Delete icon "…"      the icon list's `×` (`icon_delete`)
##   named hit    Label this: "…"      `_create_label`, the New-label dialog's
##                                     own Create body, with the hit's name
##   any cell     Add label here…      `_prompt_label_name`, the Label tool's
##                                     click on empty ground
##                Stamp armed icon     `icon_place`, as `_on_icon_click` does;
##                  here               disabled with the reason when nothing
##                                     is armed or no pack is loaded
##                View field ▸         the Layers popover's eight hot-keyed
##                                     views, same order, `set_debug_layer`
##                Style preset ▸       the Map style tiles (`_render.
##                                     _apply_preset`)
##                Start export         arms Region select with its first
##                  region here        corner here (`GlobalTools._region_drag`)
##
## **Omitted, with the reason** (§4.2): *Reset arc* and *Duplicate* -- no
## control in the shell does either today, so they would be new verbs; icon
## *Properties* -- the icon's settings live in the tool options bar while Icon
## is armed and there is no per-icon properties surface to open.
##
## Only the FIRST hit of each kind gets rows, the same rule CIVIL's provider
## uses for its settlement; Select ▸ narrows `hits` to one object to reach the
## others.
func context_actions(req: Dictionary) -> Array:
	if String(req.get("domain", "")) != "cartography":
		return []
	var rows: Array = []
	var first: Dictionary = {}
	for h in req.get("hits", []):
		var kind := String(h["kind"])
		if not first.has(kind):
			first[kind] = h
	if first.has("settlement"):
		var h: Dictionary = first["settlement"]
		var raw: Dictionary = req.duplicate()
		rows.append({"id": "carto.settlement_in_civil",
			"label": "Settlement actions in CIVIL ›", "section": "object",
			"enabled": true, "header": String(h.get("label", "Place")),
			"callable": _open_in_civil.bind(raw)})
	if not bridge.has_world:
		return rows
	## CP-4 / CP-5 (`COLOUR_PAINT_SCOPE.md` §14): while a colour-paint tool is armed its brush settings are `"tool"`
	## rows, which the phone's tool strip draws as `-` value `+` chips: size, colour, material, blend and Land only for
	## the brush; level, cap, grow and Land only for the fill. Empty for every other tool.
	if colour_paint != null:
		rows.append_array(colour_paint.tool_rows(String(req.get("armed_tool", ""))))
	var gx := float(req.get("gx", 0.0))
	var gy := float(req.get("gy", 0.0))
	if first.has("label"):
		var li := int(first["label"]["id"])
		var lt := String(first["label"].get("label", "(untitled)"))
		rows.append({"id": "carto.label_edit", "label": "Edit text of “%s”…" % lt, "section": "object",
			"enabled": true, "callable": func() -> void:
				bridge.label_select(li)
				app.set_tool_options(_build_label_tool_options_row)
				_rebuild_label_panel()})
		rows.append({"id": "carto.label_delete", "label": "Delete label “%s”" % lt, "section": "object",
			"enabled": true, "danger": true, "callable": func() -> void:
				bridge.label_delete(li)
				app.viewport.refresh_annotations()
				app.set_tool_options(_build_label_tool_options_row)
				_rebuild_label_panel()})
		## `LABEL_MANAGER_SCOPE.md` Q1 and 4.6 ("opened from ... a label's context card"; the verifier's defect D8): the
		## manager opens with this label's row selected and in view. Its key is the manager's `h:<label_list index>`.
		## `chip` 2 (after the note's 1): the phone's hold card leads with it, so the manager is on the card at `peek`; before,
		## the four chips were Note, Rename, Move and Edit text and the manager was only in the `half` list (6T passes
		## 2026-12-12 and 2026-12-13, finding 5: "has no Label manager… item").
		rows.append({"id": "carto.label_manager", "label": "Label manager…", "section": "object", "chip": 2,
			"enabled": true, "callable": func() -> void:
				var lm = app.open_label_manager()
				if lm != null:
					lm.reveal("h:%d" % li)})
	if first.has("icon"):
		var ii := int(first["icon"]["id"])
		var it := String(first["icon"].get("label", "icon"))
		rows.append({"id": "carto.icon_delete", "label": "Delete icon “%s”" % it, "section": "object",
			"enabled": true, "danger": true, "callable": func() -> void:
				bridge.icon_delete(ii)
				app.viewport.refresh_annotations()
				_rebuild_icon_panel()})
	for kind in ["settlement", "landmark"]:
		if first.has(kind) and String(first[kind].get("label", "")) != "":
			var nm := String(first[kind]["label"])
			rows.append({"id": "carto.label_this", "label": "Label this: “%s”" % nm, "section": "place",
				"enabled": true, "callable": func() -> void: _create_label(gx, gy, nm)})
			break
	## MS-5 (`MOBILE_SHELL_PROPOSAL.md` section 2.1): CARTO's lead verbs on empty ground are Add label, Stamp icon, View
	## field, Style preset and Export region (`GlobalTools.lead_chip`, ranks 1 to 5; the sheet shows the first four).
	rows.append(GlobalTools.lead_chip({"id": "carto.add_label", "label": "Add label here…", "section": "place",
		"enabled": true, "callable": func() -> void: _prompt_label_name(gx, gy)}, 1, req))
	var stamp := {"id": "carto.stamp_icon", "label": "Stamp armed icon here", "section": "place",
		"enabled": false, "callable": func() -> void:
			if bridge.icon_place(gx, gy) >= 0:
				app.viewport.refresh_annotations()
				_rebuild_icon_panel()}
	if not bridge.has_asset_pack():
		stamp["reason"] = "no asset pack loaded — Assets ▸ Import asset pack .zip…"
	elif bridge.icon_armed().is_empty():
		stamp["reason"] = "no icon armed — arm Icon in TOOLS and pick one in its options bar"
	else:
		stamp["enabled"] = true
	rows.append(GlobalTools.lead_chip(stamp, 2, req))
	var views := _view_field_rows()
	if not views.is_empty():
		rows.append(GlobalTools.lead_chip({"id": "carto.view_field", "label": "View field", "section": "place",
			"enabled": true, "children": views,
			## MS-5: on the phone this submenu is a jump to the Layers popover, which holds the view field with its
			## fields in groups (the same popover MAP's own row opens).
			"phone_jump": _jump_view_field}, 3, req))
	if _render != null:
		var presets: Array = []
		for i in RenderWorkspace.STYLE_PRESETS.size():
			presets.append({"id": "carto.style.%d" % i, "label": String(RenderWorkspace.STYLE_PRESETS[i][0]),
				"enabled": true, "callable": _render._apply_preset.bind(i)})
		rows.append(GlobalTools.lead_chip({"id": "carto.style_preset", "label": "Style preset", "section": "place",
			"enabled": true, "children": presets,
			## MS-5: on the phone the presets live in CARTO > Style, so the row opens that category in the sheet.
			"phone_jump": _jump_style_presets}, 4, req))
	rows.append(GlobalTools.lead_chip({"id": "carto.region_start", "label": "Start export region here", "section": "go",
		"enabled": true, "callable": func() -> void:
			app.arm_tool("region")
			GlobalTools._region_drag(app, gx, gy)
			app.set_status("hint", "Region: drag or click to the opposite corner", "text_ghost")}, 5, req))
	return rows

## MS-5: the phone card's *View field* jump: opens the Layers popover (`DccShell.layers_popover`), which on the phone is
## a full sheet. Does nothing when the shell has no popover (a probe harness).
func _jump_view_field() -> void:
	var lp = app.get("layers_popover")
	if lp != null:
		lp.open()

## MS-5: the phone card's *Style preset* jump: opens CARTO > Style (where the presets are) and lifts the sheet to half
## so the category is on screen. `select_domain_category` moves the rail node with the dock, as every other jump does.
func _jump_style_presets() -> void:
	app.select_domain_category("cartography", "Style")
	app.set_phone_detent("half")

## The phone strip's Commit / Discard for the fill helper's previewed outline (`tool_strip.gd::_verbs` asks every
## workspace); `{}` for every other tool, as the other workspaces answer.
func draft_verbs(tool_id: String) -> Dictionary:
	if colour_paint != null and tool_id == ColourPaintTool.ColourFill.TOOL_ID:
		return colour_paint.fill.verbs()
	return {}

## The shared element rows (`GlobalTools.element_rows`) changed a label or icon: redraw this workspace's two lists.
func on_annotations_changed() -> void:
	_rebuild_label_panel()
	_rebuild_icon_panel()

## The Layers popover's eight hot-keyed views, in its own order: the first
## eight *available* `debug_layers()` items (`layers_popover.gd::rebuild`'s
## `_hotkey_ids`), each with its digit and a `●` on the one drawn now.
func _view_field_rows() -> Array:
	var out: Array = []
	var current: String = app.viewport.debug_view()
	for g in bridge.debug_layers():
		for it in (g as Dictionary)["items"]:
			var item: Dictionary = it
			if not bool(item.get("available", false)) or out.size() >= 8:
				continue
			var id := String(item["id"])
			out.append({"id": "carto.view.%s" % id, "label": String(item["label"]), "enabled": true,
				"shortcut": ("%s  %d" % [DccIcons.SYMBOLS["on"], out.size() + 1]) if id == current else str(out.size() + 1),
				"callable": func() -> void: app.viewport.set_debug_layer(id)})
	return out

## Deferred: this runs inside the broker's own `id_pressed`, and the re-resolve
## rebuilds that very popup.
func _open_in_civil(req: Dictionary) -> void:
	app.select_domain("civilization")
	app.context_broker.resolve.call_deferred(req)

## `MAP_CONTEXT_SCOPE.md` CM-3's ring, CARTO's four diagonals (§5.1). Matches
## `design/map-context-2026-09-25/Main.dc.html`'s `DIAG.carto` table.
##
## **CM-3 residual, closed**: the Icon▸ sub-ring now offers a fourth entry,
## Custom, alongside `ICON_FAMILIES`' settlement/feature/poi -- the previous
## pass's own comment here explained why it could not (`icon_arm()`'s numeric
## `family`/`variant` cannot address `ManualIconFamily::Custom`'s open,
## two-level `set -> slot` vocabulary) and flagged it rather than fabricating
## a slot with no function behind it. `icon_arm_custom(slot, set, ...)`
## (`icon_bridge.rs`) is that function now: Custom arms the first FILLED
## custom slot the loaded pack actually carries (`icon_custom_slots()`, read
## off `self.asset_pack`, never the editing-session library --
## `icon_custom_slots`'s own Rust doc comment says why), the same "click
## arms this family's own first slot" shape every other family entry here
## already has (`_arm_ring_icon_family`'s `_icon_variant_idx = 0`). Disabled
## with its reason, per §4.2's disabled-with-reason rule, when the pack has
## no custom art at all.
func ring_slots(req: Dictionary) -> Dictionary:
	if String(req.get("domain", "")) != "cartography":
		return {}
	var finalized := bool(req.get("finalized", false))
	var armed := String(req.get("armed_tool", ""))
	if not bridge.has_world:
		var none := {}
		for dir in ["NW", "NE", "SE", "SW"]:
			none[dir] = {"label": "", "enabled": false, "reason": "no world loaded"}
		return none
	var out := {}
	## §5.2 rule 1's lock list keeps Label and Icon live when finalized.
	out["NW"] = {"label": "Label", "glyph": "tool_label", "shortcut": "L",
		"armed": armed == "label", "enabled": true,
		"callable": func() -> void: app.arm_tool("label")}

	var icon_children: Array = []
	for i in ICON_FAMILIES.size():
		var fam: Dictionary = ICON_FAMILIES[i]
		icon_children.append({"label": String(fam.get("label", "")), "callable": _arm_ring_icon_family.bind(i)})
	var custom_slots: Array = bridge.icon_custom_slots()
	if custom_slots.is_empty():
		icon_children.append({"label": "Custom", "enabled": false,
			"reason": "no custom icons imported"})
	else:
		var first: Dictionary = custom_slots[0]
		icon_children.append({"label": "Custom",
			"callable": _arm_ring_custom_icon.bind(String(first.get("slot", "")), String(first.get("set", "")))})
	out["NE"] = {"label": "Icon", "glyph": "tool_icon", "shortcut": "I", "children": icon_children,
		"armed": armed == "icon", "enabled": not icon_children.is_empty()}
	if icon_children.is_empty():
		out["NE"]["reason"] = "no icon families available"

	var view_children: Array = []
	for v in _view_field_rows():
		var vd: Dictionary = v
		view_children.append({"label": String(vd.get("label", "")), "callable": vd.get("callable", Callable())})
	out["SE"] = {"label": "View", "glyph": "layers", "shortcut": "1-8", "children": view_children,
		"enabled": not view_children.is_empty()}
	if view_children.is_empty():
		out["SE"]["reason"] = "no layer views available"
	elif finalized:
		out["SE"]["enabled"] = false
		out["SE"]["reason"] = "world finalized"

	## OUTSTANDING_WORK.md "Style preset follow-ups": `STYLE_PRESETS` grew from
	## 7 to 15 in `de0a5b1`, and `radial_ring.gd`'s sub-ring places `n` items
	## evenly around `SUB_RING_RADIUS` (84 px, Ruling BC) with `SSLOT` (56 px)
	## slots -- the chord between neighbours only clears 56 px up to about
	## n=9 (`2*84*sin(pi/9) ≈ 57.5px`; n=10 drops to `≈ 51.9px`, an overlap;
	## measured 15 for 15 pairwise-overlapping at 15, `_ctxring_probe.gd` V2).
	## `design/map-context-2026-09-25/Main.dc.html`'s own `STYLES` array (the
	## mockup this ring's geometry is taken from verbatim, per Ruling BC) has
	## exactly six entries -- `['Vibrant','Default','Antique','Ink',
	## 'Watercolor','Print']` -- and those six are, unchanged, `STYLE_PRESETS`'
	## own first six rows in the same order. So the ring keeps the mockup's
	## own six literally (no invented "most-used" metric -- this build has no
	## usage telemetry to rank by) and adds a seventh "All styles..." wedge for
	## the eight Ruling BI presets the mockup predates, matching the DCC
	## vocabulary's own overflow shape (Icon NE's disabled-with-reason
	## "Custom" fallback) rather than paging or a bare length cap with nothing
	## behind it. Seven total sits well inside the ~9-slot geometric ceiling,
	## with the same margin Freehand's own 8-exactly sub-ring already uses.
	const STYLE_RING_CAP := 6
	var style_children: Array = []
	if _render != null:
		var n: int = mini(STYLE_RING_CAP, RenderWorkspace.STYLE_PRESETS.size())
		for i in n:
			style_children.append({"label": String(RenderWorkspace.STYLE_PRESETS[i][0]),
				"callable": _render._apply_preset.bind(i)})
		if RenderWorkspace.STYLE_PRESETS.size() > STYLE_RING_CAP:
			style_children.append({"label": "All styles...",
				"callable": func() -> void: app.select_domain_category("cartography", "Style")})
	out["SW"] = {"label": "Style", "glyph": "domain_render", "children": style_children,
		"enabled": not style_children.is_empty()}
	if style_children.is_empty():
		out["SW"]["reason"] = "no style presets available"
	elif finalized:
		out["SW"]["enabled"] = false
		out["SW"]["reason"] = "world finalized"
	return out

## Mirrors `_build_icon_tool_options_row()`'s own Family dropdown exactly
## (`_icon_family_idx`, `_icon_variant_idx`, `_arm_icon_from_ui()`), then arms
## unconditionally: `app.arm_tool("icon")` no-ops when Icon is already armed
## (`app.gd::arm_tool`'s own early return), so re-arming from the ring while
## already on Icon would silently keep stamping the OLD family without this
## direct call.
func _arm_ring_icon_family(i: int) -> void:
	_icon_custom_armed = {}  ## See `_icon_custom_armed`'s own doc comment.
	_icon_family_idx = i
	_icon_variant_idx = 0
	_arm_icon_from_ui()
	app.arm_tool("icon")
	app.set_tool_options(_build_icon_tool_options_row)

## The ring's Custom entry (CM-3 residual): arms an explicit `set`/`slot`
## pair -- `ManualIconFamily::Custom` is not one of `ICON_FAMILIES`' three
## families and has no `_icon_family_idx` to set, so this goes through
## `_icon_custom_armed` and `_arm_icon_from_ui()`'s own priority check rather
## than calling `icon_arm_custom` here directly, the same one-writer shape
## `_arm_ring_icon_family` already uses for the numeric path (so a later
## regenerate's own `_arm_icon_from_ui()` call re-arms the SAME custom icon,
## not silently reverts to the last numeric family).
func _arm_ring_custom_icon(slot: String, set_name: String) -> void:
	_icon_custom_armed = {"slot": slot, "set": set_name}
	_arm_icon_from_ui()
	app.arm_tool("icon")
	app.set_tool_options(_build_icon_tool_options_row)


# ===========================================================================
# Tool arming / click-drag wiring
# ===========================================================================

## Registers the icon and label tools' click, drag and release handlers with `app` and connects
## `tool_armed` to `_on_any_tool_armed`, which does both tools' cleanup. No Escape handler is registered
## on purpose; `app.gd`'s default disarm covers it.
func _register_tools() -> void:
	app.register_tool_click_handler("icon", _on_icon_click)
	app.register_tool_drag_handler("icon", _on_icon_drag)
	app.register_tool_release_handler("icon", _on_icon_release)

	## Ruling EW item 4 (CL-11): a click places a point of interest of the kind the tool options row holds.
	app.register_tool_click_handler("poi", _on_poi_click)
	app.register_tool_drag_handler("poi", _on_poi_drag)
	app.register_tool_release_handler("poi", _on_poi_release)
	app.viewport.overlay.set_touch_hold_claim(_on_poi_hold_claim)
	## Ruling FD (PP-5): an icon dragged from the palette is dropped through the same path as a click.
	app.viewport.overlay.set_pin_drop_handler(func(kind: String, gx: float, gy: float) -> void:
		if app.armed_tool != "poi":
			app.arm_tool("poi")
		drop_pin(gx, gy, kind))
	app.register_tool_click_handler("label", _on_label_click)
	app.register_tool_drag_handler("label", _on_label_drag)
	app.register_tool_release_handler("label", _on_label_release)
	## Owner report 2026-11-23: on touch a drag with the Label tool panned the map, so no label could be moved or resized.
	## The Icon and Pins tools had the same fault (OUTSTANDING_WORK "Labels on touch ... Still open from it"), so the one
	## hook routes by the armed tool (`_touch_grab`).
	app.viewport.touch_grab_cb = _touch_grab

	## Neither tool needs its own Escape handler: `DCC_SHELL_SPEC.md` §4.5.6's
	## "otherwise disarms back to Inspect" is exactly `app.gd`'s own default
	## fallback (no handler registered -> disarm to inspect), and that default
	## still calls `arm_tool("inspect")`, which fires `tool_armed` -- routed
	## to `_on_any_tool_armed` below, which is what actually disarms the
	## engine-side icon selection and clears the label drag/handle state. A
	## bespoke escape handler here would only duplicate that cleanup.
	app.tool_armed.connect(_on_any_tool_armed)


## The single place both tools' engine-side/overlay cleanup happens, reached
## whether a tool was armed by clicking its own button, by clicking a
## *different* tool's button, or by the default Escape fallback in `app.gd`
## (which also calls `arm_tool`, and so also emits this signal) -- see
## `_register_tools()`'s own comment.
func _on_any_tool_armed(id: String) -> void:
	if id != "icon":
		bridge.icon_disarm()
	app.viewport.overlay.label_tool_armed = id == "label"
	_push_label_sel(id == "label")
	## `05-right-dock-and-bars.md` §1.10/§1.9, GUI replacement stage 5.
	## `rdMode4()`'s own fall-through: Label/Icon (rule 3) always win the
	## right dock over Stops (rule 6), which is why the Anno calls sit inside
	## their own branches below and the Stops call sits only in `_`, gated on
	## `id == "inspect"` so it never fires while Measure/Region are arming
	## through this same signal (`global_tools.gd`'s own handler owns those
	## two, and connection order between the two listeners is not something
	## to depend on -- `leave_stops_context()`/`leave_anno_context()` below
	## are no-ops unless THIS file's own context is the live one, so this is
	## safe regardless of which handler runs first).
	match id:
		"icon":
			_arm_icon_from_ui()
			app.set_tool_options(_build_icon_tool_options_row)
			_rebuild_icon_panel()
			if app.right_dock_ctrl.has_method("show_anno"):
				app.right_dock_ctrl.show_anno()
		"label":
			app.set_tool_options(_build_label_tool_options_row)
			_rebuild_label_panel()
			if app.right_dock_ctrl.has_method("show_anno"):
				app.right_dock_ctrl.show_anno()
		"poi":
			## Ruling FD: the options row names the tool; the palette is the dock's section (`RightDock.TOOL_PINS`).
			reload_pin_catalog()
			app.set_tool_options(_build_poi_tool_options_row)
			app.right_dock_ctrl.show_pins()
			## PP-6: on the phone the sheet's body follows the tool (the palette replaces the domain's dock categories).
			app.phone_refresh_sheet_body()
		_:
			## Ruling FD: a disarm ends change mode and any pin drag (its undo stream is closed below).
			## PP-6: and on the phone the sheet hands its body back to the domain's dock categories.
			app.phone_refresh_sheet_body()
			_pin_state["change_idx"] = -1
			_pin_state["change_name"] = ""
			_pin_state["change_lm"] = -1
			_pin_state["change_lm_key"] = ""
			_pin_drag = {}
			_label_drag_mode = DragMode.NONE
			_label_drag_index = -1
			_auto_drag = false
			_icon_drag_mode = IconDragMode.NONE
			_icon_drag_index = -1
			## The reference's own `pointercancel` (line 9753) drops
			## `_carIconBrush.painting` alongside every other in-flight drag,
			## and disarming the tool is this shell's equivalent event: a
			## stroke interrupted by Escape must not leave the flag set, or
			## the next `map_dragged` on a re-armed Icon tool would resume
			## painting without a press.
			_icon_brush_painting = false
			## A gesture a disarm interrupted must not leave the undo stream open: the next one-shot edit would merge into it.
			bridge.annotation_stream_end()
			app.viewport.tool_overlay.set_handles([])
			## Lane GATE, 2026-09-13: was this file's own `_show_style_tool_
			## options()`, which hardcoded "CARTOGRAPHY · STYLE" regardless of
			## the mode actually active -- arming Region (or Inspect) while
			## CARTO sat in Labels (or Icons, or Terrain appearance) painted
			## STYLE over an open Labels panel, the same contradiction
			## `_on_workspace_changed()`'s own comment already describes fixing
			## once for the navigation half of this row. `app.gd` owns the
			## caption text now (`_tool_options_cartography_default()`), so
			## this is the only writer and it always reads the live mode.
			## (Measure also reaches this `_` branch, but never shows the
			## result: `tool_bar.gd::DccToolBar` claims `tool_options_row`
			## outright for Sculpt/Paint/Measure through its own separate
			## `tool_armed` listener, in every domain -- found and confirmed by
			## `_cartocaption_probe.gd`'s first run, which asserted the mode
			## caption for Measure too and failed on a row that was never a
			## `Label` to begin with.)
			if app.active_domain() == "cartography":
				app._tool_options_cartography_default()
			if app.right_dock_ctrl.has_method("leave_anno_context"):
				app.right_dock_ctrl.leave_anno_context()
			if id == "inspect" and app.active_domain() == "cartography" and app.right_dock_ctrl.has_method("show_stops"):
				app.right_dock_ctrl.show_stops()
			elif app.right_dock_ctrl.has_method("leave_stops_context"):
				app.right_dock_ctrl.leave_stops_context()


## `right_dock.gd`'s CTX_ANNO (§1.10) reads `label_get_selected()`/
## `label_list()`/`icon_list()` fresh on every rebuild, so a selection or a
## count change here (create, select, drag-release, delete, clear-all) has
## to re-announce it the same way `_refresh_right_dock_paint()`
## (`world_workspace.gd`) does for Paint. Called from both `_rebuild_label_
## panel()`'s and `_rebuild_icon_panel()`'s own tails rather than from every
## individual click/drag/delete handler that already funnels into one of
## those two -- gated on the armed tool so `_on_world_changed`'s own
## unconditional rebuild of both panels on every regenerate cannot steal the
## right dock from whatever context was actually showing.
func _refresh_right_dock_anno() -> void:
	if (app.armed_tool == "label" or app.armed_tool == "icon") and app.right_dock_ctrl.has_method("show_anno"):
		app.right_dock_ctrl.show_anno()


## `GUI_GAP_REGISTER.md` **RF-05**: the row follows the data, in both
## directions. Enabled the moment a match produces per-way volumes; disabled
## again, with the reason back on it, the moment a world change drops them --
## and the switch itself is turned off, because leaving it *on* over an empty
## reading would be a live toggle that draws nothing.
func _refresh_trade_load_row(available: bool) -> void:
	if _trade_load_toggle == null or not is_instance_valid(_trade_load_toggle):
		return
	_trade_load_toggle.disabled = not available
	if available:
		_trade_load_toggle.tooltip_text = ""
	else:
		if _trade_load_toggle.button_pressed:
			_trade_load_toggle.button_pressed = false
			app.viewport.overlay.set_show_trade_load(false)
		_trade_load_toggle.tooltip_text = ("No trade match has been run on this world. "
			+ "Civilization ▸ Economy ▸ Trade flows ▸ Match trade flows produces the per-way volume this "
			+ "draws; it is computed on demand and held nowhere, so a generate clears it.")


## Resets everything that described the previous world: forwards the event to the
## nested RENDER panel (which `app.gd` cannot reach), re-reads the layer checks,
## clears handles and any in-flight icon or label drag, rebuilds both list
## panels, re-reads the icon pack's filled-slot counts, and re-runs the labelling
## pass. Must run on both `generation_finished` and `world_loaded`.
func _on_world_changed() -> void:
	## RENDER first: it is nested in this workspace (`_render`), so
	## `app.gd`'s own `on_world_changed` broadcast never reaches it -- that
	## walks the *registered* workspaces, and RenderWorkspace stopped being
	## one at the 2026-08-20 domain merge. Until 2026-09-01 nothing else
	## reached it either: `grep "world_loaded|generation_finished" ` over
	## `render_workspace.gd` matched nothing, so five of the six things
	## `project_bridge.rs`'s `AppearanceDoc` restores on File ▸ Open showed
	## launch-time values afterwards -- and the ramp editor, which pushes its
	## whole shell-side list on any stop edit, would then write the pre-open
	## ramp back over the restored one. See `RenderWorkspace.on_world_changed`.
	if _render != null:
		_render.on_world_changed()
	_sync_layers()
	app.viewport.tool_overlay.set_handles([])
	_label_drag_mode = DragMode.NONE
	_label_drag_index = -1
	_auto_sel = ""
	_auto_drag = false
	_icon_drag_mode = IconDragMode.NONE
	_icon_drag_index = -1
	if app.armed_tool == "icon":
		_arm_icon_from_ui()
	_rebuild_icon_panel()
	## `filled` is a count over the *loaded pack*, and File ▸ Open restores one
	## with the project. Re-reading here is the same reason the labelling pass
	## re-runs below: the previous answer describes a world that no longer
	## exists. The chips and sliders themselves are built once and stay.
	_refresh_icon_placement_rows()
	_rebuild_label_panel()
	## Every feature the generated pass names -- continents, provinces,
	## settlements, lakes, landmarks -- has just been replaced, so the previous
	## run describes a world that no longer exists. Re-running is also what
	## restores the class typography table, which `WorldGen::absorb` resets with
	## the rest of the label bridge (see `LabelBridge::typography`).
	_regenerate_labels_when_ready()

## Queue item 2a (2026-11-30): bumped by every `_regenerate_labels_when_ready`, so a wait a newer world change
## superseded ends without running.
var _label_wait_token := 0

## `_regenerate_labels()` once the markers' table is built for the world as it stands (`EngineBridge.market_table_ready`).
## A generated settlement label is placed once at its town's market, so it reads the exact table; opening a save built it
## here, on the main thread (0.9 s at 384 cells, 3.6 to 7.7 s at 2 048). Now its job builds it and the labels follow it
## a moment later. Must never run for a world a later change replaced.
func _regenerate_labels_when_ready() -> void:
	_label_wait_token += 1
	var token := _label_wait_token
	var waits := 0
	while not bridge.market_table_ready():
		await get_tree().create_timer(0.05).timeout
		if token != _label_wait_token or not is_inside_tree():
			return
		## 004 hang report: labels that wait for ever on the markers' table show in logcat (`cartalith-gen`).
		waits += 1
		if waits >= 100 and waits % 20 == 0:
			bridge.gen_log("labels still waiting for the markers' table after %d s" % [waits / 20])
	## LM-3 (Q4): the world's own saved class dials, read before the run pushes the dials back as its typography, so an
	## opened world keeps its sizes rather than taking the last world's.
	_reload_label_class_specs()
	_regenerate_labels()

## Re-read every layer checkbox from `app.viewport.layer_visible()` -- the
## read-back half of the pair `render_workspace.gd::_sync_color_space()`'s own
## comment describes. `set_pressed_no_signal`, not the plain `button_pressed`
## property: writing the value back into the engine it was just read from is
## the asymmetry `_sync_appearance`'s own note describes, and here it would
## also fire `set_layer_visible()` right back with the value this loop just
## read out of it.
func _sync_layers() -> void:
	for id in _layer_checks:
		(_layer_checks[id] as CheckBox).set_pressed_no_signal(app.viewport.layer_visible(String(id)))


# ===========================================================================
# Icon tool (§4.5.5)
# ===========================================================================

## Pushes the panel's icon selection to the engine: a Custom icon armed from the ring wins when
## `_icon_custom_armed` is set, otherwise the chosen family and variant, each with scale, rotation, jitter
## and the brush settings. Re-sent on every change and after a regenerate, because the engine's editor is
## rebuilt then. Does nothing without an asset pack.
func _arm_icon_from_ui() -> void:
	if not bridge.has_asset_pack():
		return
	## CM-3 residual: a Custom arm made from the ring takes priority over the
	## ordinary family/variant path until something explicitly clears it
	## (`_arm_ring_icon_family`, or the Family dropdown -- both do) -- see
	## `_icon_custom_armed`'s own doc comment for why this has to be checked
	## on every re-arm rather than only when the ring itself is clicked.
	if not _icon_custom_armed.is_empty():
		bridge.icon_arm_custom(String(_icon_custom_armed.get("slot", "")),
			String(_icon_custom_armed.get("set", "")), _icon_scale, _icon_rotation, _icon_jitter)
		bridge.icon_brush_set(_icon_brush_on, _icon_brush_r, _icon_brush_density)
		return
	var fam: Dictionary = ICON_FAMILIES[_icon_family_idx]
	bridge.icon_arm(fam.key, _icon_variant_idx, _icon_scale, _icon_rotation, _icon_jitter)
	## The brush's three settings ride along on every re-arm rather than only on
	## their own sliders' `value_changed`, for the reason the armed selection
	## does: the engine's editor is rebuilt by `absorb()` on every generate, so
	## a brush set before a regenerate would otherwise silently revert to
	## `IconBrush::default()` while this row still showed the user's numbers.
	bridge.icon_brush_set(_icon_brush_on, _icon_brush_r, _icon_brush_density)


## Display names for one manual-icon family's slots, from the engine's own
## `slot_title()` table rather than from `String.capitalize()`.
##
## The ids in `ICON_FAMILIES` above are the engine's frozen vocabularies
## verbatim (`slots.rs`'s `PACK_SETTLEMENT_SLOTS` / `PACK_ICON_SLOTS` /
## `PACK_POI_SLOTS`, checked element for element) and `icon_arm`'s
## `variant` indexes them, so the ORDER here is load-bearing and is not
## touched -- only the wording is. Capitalising the id disagreed with the
## engine on about a quarter of them: `tree_conifer` reads "Conifer tree",
## `ruin` reads "Ruin / old settlement", `shrine` reads "Shrine / temple",
## `cave` reads "Cave / tunnel". `library.rs`'s own module doc calls those
## titles functionally load-bearing, and the asset library window shows
## them, so the same slot was named two ways in two panels.
##
## `feature` → `icons` is the one family rename
## (`manual.rs::ManualIconFamily::pack_family`); settlement and poi carry
## across unchanged. Falls back to `capitalize()` per slot, so an older
## cdylib with no `as_family_slots` (or a slot the library does not carry)
## reads exactly as it did before rather than blank.
func _slot_labels(family_key: String, slots: Array) -> Array:
	var titles := {}
	var pack_family := "icons" if family_key == "feature" else family_key
	for row in bridge.as_family_slots(pack_family):
		var d: Dictionary = row
		## `title`, not `name`: `Node.name` is a base-class property and a local
		## called that shadows it.
		var title := String(d.get("name", ""))
		if not title.is_empty():
			titles[String(d.get("id", ""))] = title
	var out: Array = []
	for sl in slots:
		out.append(String(titles.get(String(sl), String(sl).capitalize())))
	return out

## Tool options row: `CARTO · ICON` · family · variant · scale · rotation ·
## jitter (`DCC_SHELL_SPEC.md` §4.5.5's own table). Live: every control
## re-arms immediately, matching the reference's "the armed selection is
## whatever the row currently shows" model -- there is no separate Arm button.
func _build_icon_tool_options_row(row: HBoxContainer) -> void:
	row.add_child(DccTheme.mono_label("CARTO · ICON", "accent", DccTheme.FS_SMALL, 2, true))
	if not bridge.has_asset_pack():
		row.add_child(DccTheme.label(
			"no asset pack loaded — Assets ▸ Import asset pack .zip… to place icons",
			"stale", DccTheme.FS_MICRO))
		row.add_child(DccTheme.spacer())
		return

	var fam_labels: Array = []
	for f in ICON_FAMILIES:
		fam_labels.append(String(f.label))
	DccWidgets.choice(row, "Family", fam_labels, _icon_family_idx, func(i: int):
		## Switching family from the ordinary dropdown always means "arm one
		## of the three numeric families", so a Custom arm made from the
		## ring (CM-3 residual) must not silently keep overriding it --
		## see `_arm_icon_from_ui()`'s own doc comment for the priority rule.
		_icon_custom_armed = {}
		_icon_family_idx = i
		_icon_variant_idx = 0
		_arm_icon_from_ui()
		## Rebuilds the whole row so the Variant list follows the new family --
		## `set_tool_options`' own contract ("replace the bar's contents").
		app.set_tool_options(_build_icon_tool_options_row))

	var slots: Array = ICON_FAMILIES[_icon_family_idx].slots
	var slot_labels: Array = _slot_labels(String(ICON_FAMILIES[_icon_family_idx].key), slots)
	DccWidgets.choice(row, "Variant", slot_labels, _icon_variant_idx, func(i: int):
		_icon_variant_idx = i
		_arm_icon_from_ui())

	DccWidgets.slider(row, "Scale", ICON_SCALE_MIN, ICON_SCALE_MAX, 0.1, _icon_scale, "×", func(v: float):
		_icon_scale = v
		_arm_icon_from_ui())
	DccWidgets.slider(row, "Rotation", -180.0, 180.0, 1.0, _icon_rotation, "°", func(v: float):
		_icon_rotation = v
		_arm_icon_from_ui())
	DccWidgets.slider(row, "Jitter", 0.0, 1.0, 0.05, _icon_jitter, "", func(v: float):
		_icon_jitter = v
		_arm_icon_from_ui())

	_build_icon_brush_controls(row)

	var armed := bridge.icon_armed()
	if not armed.is_empty():
		row.add_child(DccTheme.mono_label(
			"→ %s/%s ×%.2f" % [armed.get("family", ""), armed.get("slot", ""), float(armed.get("scale", 1.0))],
			"text_dim", DccTheme.FS_MICRO))
	row.add_child(DccTheme.spacer())


## The density brush's own three controls -- `carIconBrushChk` and, revealed
## by it, `carIconBrushR`/`carIconBrushD` (reference lines 1654-1657).
##
## **Progressive disclosure is the reference's own**, not an invention here:
## `#carIconBrushOpts` ships `style="display:none"` and its checkbox listener
## (line 13511) is the only thing that shows it. Rebuilding the row is how
## every other structural change in this bar is made -- the Family choice one
## screen up does the same when the Variant list has to follow it.
##
## Drawn only against a cdylib that carries the binding. `icon_brush()` is
## empty both before any world and on an older library, and three sliders that
## silently reach nothing would be exactly the dead control this shell's own
## unwired audit exists to catch. A world is guaranteed by then: the sliders
## write through `icon_brush_set`, which needs the editor `absorb()` creates.
func _build_icon_brush_controls(row: HBoxContainer) -> void:
	if bridge.icon_brush().is_empty():
		return
	DccWidgets.toggle(row, "Brush", _icon_brush_on, func(on: bool):
		_icon_brush_on = on
		_arm_icon_from_ui()
		app.set_tool_options(_build_icon_tool_options_row),
		"Density brush (_carIconBrushStamp): drag to paint a blue-noise stand of the armed icon instead of stamping one per click. Unlike click-placement it never paints into water, and each icon takes its own size from the slot's scatter rule rather than the Scale dial.")
	if not _icon_brush_on:
		return
	DccWidgets.slider(row, "Radius", ICON_BRUSH_R_MIN, ICON_BRUSH_R_MAX, 1.0,
		_icon_brush_r, " cells", func(v: float):
			_icon_brush_r = v
			_arm_icon_from_ui())
	DccWidgets.slider(row, "Density", ICON_BRUSH_DENSITY_MIN, ICON_BRUSH_DENSITY_MAX, 0.05,
		_icon_brush_density, "", func(v: float):
			_icon_brush_density = v
			_arm_icon_from_ui(),
		"How tightly one stamp packs: spacing is max(1.2, 3/sqrt(density)) cells, so this is a floor on separation rather than a count. One stamp is capped at 1500 darts whatever the radius.")


## Pointerdown-on-the-handle-starts-a-resize, a-miss-falls-through-to-place
## precedence (reference lines 9664-9671: `_carIconHitTest` checked before
## the click handler's own place/select branch) -- `IconEditor::handles`
## doesn't require `sel` to already be selected, but the reference's own
## `_iconHandle` is only ever set for `_iconSelected`, so checking it here
## against whatever `icon_get_selected()` currently names reproduces that.
##
## **The handle branch is skipped while a modifier is down.** Shift or Ctrl
## means "change what is selected", and a modified press that landed on the
## handle circle would otherwise start a resize instead -- the one gesture in
## this handler that cannot be undone by clicking again.
##
## **The brush branch is checked before all of that**, which is the
## reference's own precedence and not a choice made here: its pointerdown
## listener tests `_carIconBrush.on` at line 9657 and only reaches the resize/
## select block at 9664 if the brush is off. A consequence worth stating,
## because it looks like a bug from inside the shell: **with the brush on, the
## resize handle is unreachable.** Turning the brush off gets it back.
func _on_icon_click(gx: float, gy: float) -> void:
	## One undo step for the whole gesture (a brush stroke's stamps, a resize drag's samples): opened on the press,
	## closed by `_on_icon_release` (and by disarming the tool). A click that places an icon is its own step regardless.
	bridge.annotation_stream_begin()
	var mode := EngineBridge.selection_mode_from_input()
	if _icon_brush_on and mode == EngineBridge.SEL_REPLACE and not bridge.icon_armed().is_empty():
		_icon_brush_painting = true
		if bridge.icon_brush_stamp(gx, gy) > 0:
			app.viewport.refresh_annotations()
			_rebuild_icon_panel()
		return

	var sel := bridge.icon_get_selected()
	## On a touch form the handle's circle is finger-sized (`icon_handles` takes the zoom) and covers a small icon whole
	## (measured 2026-11-29, `tools/touch_grab_drive.gd`: r 6.4 cells around a point 1.3 cells off a ~2-cell icon on the
	## phone), so the reference's handle-first order left a finger no way to move it. There a press on the icon's own box
	## moves it and the rest of the circle still resizes; the mouse keeps the reference's order.
	##
	## The handle point itself lies INSIDE the box (0.91 of the box's half-side out along each axis, `icon_handle`), so a
	## box-always-wins rule left a finger no way to start a resize from the handle (2026-12-01 row). On touch the box
	## and the handle therefore split the overlap at the midline between the icon's centre and the handle point: nearer
	## the handle resizes, nearer the centre moves. The mouse is unchanged.
	var h: Dictionary = {}
	if sel >= 0 and mode == EngineBridge.SEL_REPLACE and bridge.icon_get_selection().size() == 1:
		h = bridge.icon_handles(sel, app.viewport.zoom()).get("resize", {})
	var on_body := DccTheme.is_touch() and sel >= 0 and bridge.icon_pick_all(gx, gy).has(sel)
	if on_body and not h.is_empty():
		var ic0 := bridge.icon_get(sel)
		var press := Vector2(gx, gy)
		on_body = press.distance_to(Vector2(float(ic0["x"]) + 0.5, float(ic0["y"]) + 0.5)) < press.distance_to(Vector2(h["x"], h["y"]))
	if not h.is_empty() and not on_body:
		if Vector2(gx, gy).distance_to(Vector2(h["x"], h["y"])) <= float(h["r"]):
			_begin_icon_handle_drag(sel, gx, gy)
			return

	## Hit an existing icon before falling through to place, mirroring
	## `_on_label_click` one section down and the reference's own
	## hit-then-select click sequencing (`_carIconHitTest`, line 9664).
	## Without this branch there was no way to re-select a placed icon at
	## all: every click on one stamped a *duplicate* on top of it, and the
	## resize handle was reachable only for whatever icon happened to be
	## selected by having been placed last. `icon_hit_test` was bound and
	## wrapped from the start and called by nothing until 2026-09-01.
	##
	## Before the asset-pack guard on purpose: selecting an icon that is
	## already on the map does not need a pack loaded, and refusing it
	## there would make an unloaded pack look like a dead map.
	## `IconEditor::hit_test` performs the selection itself, in whichever mode
	## the modifier named (`EngineBridge.SEL_*`): plain click replaces,
	## Ctrl/Cmd adds or removes, Shift takes the range from the last one.
	var hit := bridge.icon_hit_test_mode(gx, gy, mode)
	if hit >= 0:
		## A plain press on an icon also starts a MOVE (`_on_icon_drag` carries it; a press with no travel only selected
		## it). The touch twin is `_icon_touch_grab`, which hands a finger on the selected icon to this press.
		if mode == EngineBridge.SEL_REPLACE:
			var ic := bridge.icon_get(hit)
			if ic.has("x") and ic.has("y"):
				_icon_drag_mode = IconDragMode.MOVE
				_icon_drag_index = hit
				_icon_drag_cx = gx - float(ic["x"])   ## MOVE keeps the grab offset here, so the icon does not jump to the finger
				_icon_drag_cy = gy - float(ic["y"])
		_update_icon_handles_overlay()
		_rebuild_icon_panel()
		return

	## A modified click that hit nothing is a missed selection gesture, not a
	## request to stamp another icon on top of empty ground. Falling through
	## would make Ctrl-click-on-empty place an icon, which is neither what the
	## modifier means anywhere else in this shell nor recoverable in one step.
	if mode != EngineBridge.SEL_REPLACE:
		return

	if not bridge.has_asset_pack():
		app.set_status("hint", "load an asset pack first — Assets ▸ Import asset pack .zip…", "accent")
		return
	var idx := bridge.icon_place(gx, gy)
	if idx < 0:
		return
	app.viewport.refresh_annotations()
	_rebuild_icon_panel()


## Captures the resize drag's fixed reference values -- `_iconResize`'s own
## `{icon,cx,cy,startScale,startDist}` (reference line 9669), mirroring
## `_begin_label_handle_drag`'s pattern one handle down: an icon has no
## rotate/arc, so `IconDragMode` only ever has the one mode to capture, and
## `icon_resize` (unlike `label_resize_size`) already writes the result
## straight into the icon's own `scale` -- no separate `icon_set` commit
## call is needed the way `label_set({"size":...})` is.
func _begin_icon_handle_drag(index: int, gx: float, gy: float) -> void:
	_icon_drag_mode = IconDragMode.RESIZE
	_icon_drag_index = index
	var ic := bridge.icon_get(index)
	_icon_drag_cx = float(ic.get("x", gx)) + 0.5
	_icon_drag_cy = float(ic.get("y", gy)) + 0.5
	_icon_drag_start_dist = maxf(1.0,
		Vector2(gx + 0.5, gy + 0.5).distance_to(Vector2(_icon_drag_cx, _icon_drag_cy)))


## Handles pointer movement while the Icon tool is armed: with the density brush
## on, stamps under the pointer and refreshes only if something was placed; with
## a resize handle grabbed, rescales that icon about its centre; with an icon
## pressed (MOVE), carries it, keeping the grab offset (one undo step: the
## press opened the annotation stream, the release closes it). Deliberately does
## not rebuild the list panel per sample (frame drops); `_on_icon_release` does it
## once.
func _on_icon_drag(gx: float, gy: float) -> void:
	## The brush's own `pointermove` (reference line 9719), which redraws only
	## when a stamp actually placed something -- `if(_carIconBrushStamp(gx,gy))
	## drawCivLayerAuto()`. The list panel is deliberately NOT rebuilt per
	## sample: a stroke can add dozens of icons across a few dozen moves, and
	## rebuilding a row per icon per sample is the one thing here that would
	## drop frames. `_on_icon_release` rebuilds it once at the end.
	if _icon_brush_painting:
		if bridge.icon_brush_stamp(gx, gy) > 0:
			app.viewport.refresh_annotations()
		return
	if _icon_drag_index < 0:
		return
	if _icon_drag_mode == IconDragMode.MOVE:
		if bridge.icon_move(_icon_drag_index, gx - _icon_drag_cx, gy - _icon_drag_cy):
			app.viewport.refresh_annotations()
			_update_icon_handles_overlay()
		return
	if _icon_drag_mode != IconDragMode.RESIZE:
		return
	bridge.icon_resize(_icon_drag_index, _icon_drag_cx, _icon_drag_cy, gx, gy, _icon_drag_start_dist)
	app.viewport.refresh_annotations()
	_update_icon_handles_overlay()


## Ends an icon drag or brush stroke: refreshes the map once and rebuilds the
## list panel once so its `x scale` readouts show the final values. The release
## position and validity are unused. Never leave a drag mode set after this.
func _on_icon_release(_gx: float, _gy: float, _valid: bool) -> void:
	bridge.annotation_stream_end()
	## Reference line 9739: the stroke ends and the map gets one full render,
	## "so the finished stand composites like any other icon edit".
	if _icon_brush_painting:
		_icon_brush_painting = false
		app.viewport.refresh_annotations()
		_rebuild_icon_panel()
		return
	if _icon_drag_mode != IconDragMode.NONE:
		var moved := _icon_drag_mode == IconDragMode.MOVE
		var idx := _icon_drag_index
		_icon_drag_mode = IconDragMode.NONE
		_icon_drag_index = -1
		_rebuild_icon_panel()   ## Syncs the list row's own `×scale` readout to the drag's final value.
		## A moved icon is re-selected so the Context panel re-reads its row: `RightDock._live_icon` keys the icon it shows
		## by position too, and called the moved icon deleted (seen 2026-11-29 on the phone, `touch_grab_drive.gd`).
		if moved and app.selection == {"kind": "icon", "id": idx}:
			app.select("icon", idx, {"history": false})
		## The press selected the icon, and on the phone a selection opens the right sheet over the map; a tap hides it
		## again (`DccApp._on_element_tapped`, Ruling EO), a drag never reached that. A move is not a request to read, so
		## the sheet goes too: the moved icon stays in view, its detail a swipe away. A no-op off the phone.
		if moved:
			app.phone_hide_right_sheet()


## Builds the "Placed icons" section: the list body that `_rebuild_icon_panel`
## fills, the Clear-all button, and the usage note. Builds the container only;
## the rows are drawn by `_rebuild_icon_panel`.
func _build_icon_panel(parent: Control) -> void:
	## `#carIconList` (`DCC_SHELL_SPEC.md` §4.5.5): "Both keep their list
	## panels ... with counts and Clear-all."
	var sec := DccWidgets.section(parent, "Placed icons")
	_icon_list_body = VBoxContainer.new()
	_icon_list_body.add_theme_constant_override("separation", 2)
	sec.add_child(_icon_list_body)
	_icon_clear_btn = DccWidgets.action(sec, "Clear all icons", func():
		bridge.icon_clear_all()
		app.viewport.refresh_annotations()
		_rebuild_icon_panel())
	DccWidgets.as_command(_icon_clear_btn, "clear_all_icons", "Clear all icons")
	DccWidgets.note(sec,
		"Arm the Icon tool above, then click the map to stamp it. Family, "
		+ "variant, scale, rotation and jitter live in the tool options bar "
		+ "while Icon is armed. Placing an icon selects it and shows its own "
		+ "on-canvas resize handle -- drag it to rescale in place; delete and "
		+ "re-place to change family/slot.\n"
		+ "Brush, in the same bar, switches click-to-stamp for drag-to-paint: "
		+ "a stand of the armed icon scattered under the pointer, thinned to a "
		+ "minimum separation and never painted into water. Painting does not "
		+ "select, and while the brush is on the resize handle is out of reach "
		+ "-- switch it off to get the handle back.")


## `GUI_GAP_REGISTER.md` **CA-20**: `DCC_SHELL_SPEC.md` §4.5.5 asks for "counts
## and Clear-all", and both panels shipped the Clear-all without the count and
## without gating it, so the button was live over an empty list -- a press that
## could not change anything, which is the same class of defect as a dead
## binding even though the binding here is real. The count goes on the button
## because it is the button's own subject, and the disabled state carries its
## reason the way every other disclosed gap in this shell does.
##
## Deliberately **not** gated on `bridge.has_world`: a label or icon can only
## exist over a world, so the list count already answers that, and a second
## condition would just be able to disagree with the first.
static func _set_clear_state(btn: Button, noun: String, n: int, why: String) -> void:
	if btn == null or not is_instance_valid(btn):
		return
	btn.text = "Clear all %s" % noun if n == 0 else "Clear all %s (%d)" % [noun, n]
	btn.disabled = n == 0
	btn.tooltip_text = why if n == 0 else "Removes all %d placed %s. Not undoable." % [n, noun]


## Redraws the placed-icon rows from `bridge.icon_list()` and updates the
## Clear-all button's count and enabled state. A no-op before the panel is built.
## Call after anything that adds, removes or rescales an icon.
func _rebuild_icon_panel() -> void:
	if _icon_list_body == null:
		return
	for child in _icon_list_body.get_children():
		_icon_list_body.remove_child(child)
		child.queue_free()
	var list: Array = bridge.icon_list()
	_set_clear_state(_icon_clear_btn, "icons", list.size(),
		"No icons placed yet -- arm the Icon tool above and click the map. "
		+ "There is nothing to clear.")
	if list.is_empty():
		_icon_list_body.add_child(DccTheme.label("none placed", "text_ghost", DccTheme.FS_MICRO))
	## Read once, not per row: the fallback for an older cdylib whose
	## `icon_list()` carries neither `selected` nor `primary`.
	var primary_idx := bridge.icon_get_selected()
	for entry in list:
		var d: Dictionary = entry
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)
		var text := "%s / %s  ·  ×%.2f" % [String(d.get("family", "")), String(d.get("slot", "")), float(d.get("scale", 1.0))]
		var l := DccTheme.mono_label(text, "text_dim", DccTheme.FS_SMALL)
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		l.clip_text = true
		## `icon_list()` now carries `selected` (in the selection set) and
		## `primary` (the one the resize handle belongs to). The accent is
		## membership, so a Ctrl-click that added a second icon is visible;
		## the primary keeps the brighter `text` weight on top of it. Falls
		## back to the old index comparison against a cdylib whose `icon_list`
		## carries neither key -- which is exactly `primary`.
		var is_primary := bool(d.get("primary", int(d.get("index", -1)) == primary_idx))
		var is_sel := bool(d.get("selected", is_primary))
		if is_sel:
			l.add_theme_color_override("font_color", DccTheme.c("accent" if is_primary else "text"))
		row.add_child(l)
		var idx: int = int(d.get("index", -1))
		var del := Button.new()
		del.text = "×"
		del.tooltip_text = "Delete"
		del.focus_mode = Control.FOCUS_NONE
		del.custom_minimum_size = Vector2(22, 20)
		del.pressed.connect(func():
			bridge.icon_delete(idx)
			app.viewport.refresh_annotations()
			_rebuild_icon_panel())
		row.add_child(del)
		_icon_list_body.add_child(row)
	_update_icon_handles_overlay()
	_refresh_right_dock_anno()


## Draws the selected icon's resize handle (`icon_handles`,
## `GUI_GAP_REGISTER.md` CA-05) through the same `tool_overlay.gd` primitive
## the Label tool's own handles already use -- `_update_label_handles_
## overlay`'s one-handle mirror.
##
## **Drawn only for a selection of exactly one.** The handle rescales one
## icon's own `scale` from a baseline snapshotted when it became the primary
## (`IconEditor::resize` refuses any index that is not the primary), so on a
## multi-selection there is no honest single circle to draw: one that acted on
## the primary alone would be a handle pointing at part of what is highlighted.
## Handles on a multi-selection are a design question this step deliberately
## does not answer -- and clearing them costs the single-select behaviour
## nothing, since a set of one is exactly what it always had.
func _update_icon_handles_overlay() -> void:
	var idx := bridge.icon_get_selected()
	if idx < 0 or bridge.icon_get_selection().size() != 1:
		app.viewport.tool_overlay.set_handles([])
		return
	var h: Dictionary = bridge.icon_handles(idx, app.viewport.zoom()).get("resize", {})
	app.viewport.tool_overlay.set_handles([h] if not h.is_empty() else [])


# ===========================================================================
# Label tool (§4.5.5)
# ===========================================================================

## The handle branch is skipped while a modifier is down, and while more than
## one label is selected -- `_on_icon_click`'s own note on why, plus: the three
## handles resize/rotate/arc **one** label's geometry, and applying them to a
## set is a design question, not a free consequence of holding one.
func _on_label_click(gx: float, gy: float) -> void:
	## One undo step for the whole gesture (a move, resize, rotate or arc drag): opened on the press, closed by
	## `_on_label_release` (and by disarming the tool).
	bridge.annotation_stream_begin()
	var sel_mode := EngineBridge.selection_mode_from_input()
	var sel := bridge.label_get_selected()
	if sel >= 0 and sel_mode == EngineBridge.SEL_REPLACE and bridge.label_get_selection().size() == 1:
		var mode := _handle_hit(sel, gx, gy)
		if mode != DragMode.NONE:
			_begin_label_handle_drag(sel, mode, gx, gy)
			return

	var hit := _hand_label_hit(gx, gy, sel_mode)
	if hit < 0 and sel_mode == EngineBridge.SEL_REPLACE:
		## F3/F4: a generated label under the pointer is edited and dragged through its override, never a second label.
		var ak := _auto_label_at(gx, gy)
		if ak != "":
			## A press on the label already selected starts a drag of it (on touch the press arrives as the drag begins):
			## it must not raise the phone's sheet and re-centre the map under the finger 0.4 s into the drag
			## (`_reveal_label_form`; measured, Ruling IF's drive: a 14 px jump of the map mid-drag on the phone).
			var fresh := ak != _auto_sel
			bridge.label_select(-1)
			_auto_sel = ak
			## Ruling IT item 2 (rest): a river's name is laid along its river, so it is renamed and hidden but not dragged.
			_auto_drag = not app.viewport.overlay.is_river_label_key(ak)
			_label_drag_mode = DragMode.NONE
			_label_drag_index = -1
			app.viewport.tool_overlay.set_handles([])
			app.set_tool_options(_build_label_tool_options_row)
			_rebuild_label_panel()
			if fresh:
				_reveal_label_form(gx, gy)
			return
	if hit >= 0:
		_auto_sel = ""
		_auto_drag = false
		## A modified click selects; it does not also arm a position drag. A
		## Ctrl-drag that moved the label it had just added to the set would
		## make the two gestures fight over one press.
		_label_drag_mode = DragMode.MOVE if sel_mode == EngineBridge.SEL_REPLACE else DragMode.NONE
		_label_drag_index = hit if sel_mode == EngineBridge.SEL_REPLACE else -1
		app.set_tool_options(_build_label_tool_options_row)
		_rebuild_label_panel()
		if hit != sel:   ## as for a generated label above: a press on the label already selected is a drag, not a reveal
			_reveal_label_form(gx, gy)
	else:
		_label_drag_mode = DragMode.NONE
		_label_drag_index = -1
		_auto_sel = ""
		_auto_drag = false
		## A modified click on empty ground missed a selection; it is not a
		## request for the New label dialog (`_on_icon_click`'s own reasoning
		## against falling through to place).
		if sel_mode == EngineBridge.SEL_REPLACE:
			_prompt_label_name(gx, gy)


## Touch (owner report 2026-11-23, "impossible to modify existing labels"): a tap that selects a label shows its form. On the
## phone the form lives in the sheet, which sits at peek (a title) once the Label tool is armed from the map, so the selecting
## tap raises it to half; and if the label would then lie under the sheet the view is centred on it, so the label being edited is
## still on screen to drag. On every form it opens the Labels category so the form exists to be seen (owner report
## 2026-11-28: on the desktop too, the Label tool armed from the tool strip left the CARTO dock on Style, and a selected label
## had no form anywhere); the sheet is only raised from peek.
func _reveal_label_form(gx: float, gy: float) -> void:
	## The form is the Labels category's, and the Label tool can be armed from the tool row without opening it, which left a
	## selected label with no form anywhere. Opening an open category is a no-op.
	open_category("Labels")
	if not DccTheme.is_phone() or app.phone_detent() != "peek":
		return
	app.set_phone_detent("half")
	get_tree().create_timer(0.4).timeout.connect(func() -> void:   # after the sheet's rise animation has settled
		if app.armed_tool != "label":
			return
		var top_y: float = app._phone_sheet_col.get_global_rect().position.y
		var at: Vector2 = app.viewport.global_position + app.viewport.grid_to_view(gx, gy)
		if at.y < top_y - 60.0:
			return
		## `move_view_to` centres a cell on the whole view, which is under the sheet; centre the cell that puts this label
		## half way up the part of the map the sheet leaves clear.
		var shown: Rect2 = app.viewport.overlay.displayed_rect()
		var px_per_cell: float = app.viewport.overlay.get_global_transform_with_canvas().get_scale().x * shown.size.x / maxf(float(bridge.grid_size().x), 1.0)
		var lift: float = (app.viewport.get_global_rect().get_center().y - top_y * 0.5) / maxf(px_per_cell, 0.0001)
		app.viewport.move_view_to(gx, gy + lift))


## Grid-space hit test against the currently-selected label's own three
## handle circles (`label_handles`), checked *before* the plain box hit test
## above -- matching the reference's own load-bearing test order (resize,
## then rotate, then arc, then the label boxes; `labels.rs`'s own
## `LabelHandles` doc comment). Each handle's `x`/`y`/`r` are already in the
## same grid-coordinate space `gx`/`gy` live in (`label_handles`'s own doc
## comment), so no offset is needed here -- only the drag-math calls below
## need the `+0.5` cell-centred `cx`/`cy`.
func _handle_hit(index: int, gx: float, gy: float) -> int:
	var h := bridge.label_handles(index, app.viewport.zoom(), app.viewport.label_px_per_cell())
	if h.is_empty():
		return DragMode.NONE
	var pad := _touch_pad_cells()
	for pair in [["resize", DragMode.RESIZE], ["rotate", DragMode.ROTATE], ["arc", DragMode.ARC]]:
		var hd: Dictionary = h.get(pair[0], {})
		if hd.is_empty():
			continue
		if Vector2(gx, gy).distance_to(Vector2(hd["x"], hd["y"])) <= maxf(float(hd["r"]), pad):
			return pair[1]
	return DragMode.NONE


## A 44 dp touch target, as a radius in grid cells: 22 dp times the form's px-per-dp, over the map's screen px per cell.
## 0.0 on a mouse form, so a desktop hit is exactly the handle's drawn circle. The handles are drawn small (a few px at
## far zoom); a fingertip cannot land on that (`MOBILE_SHELL_PROPOSAL.md` section 2.5, the 44 dp floor).
func _touch_pad_cells() -> float:
	if not DccTheme.is_touch():
		return 0.0
	var ov: Control = app.viewport.overlay
	var gw := float(bridge.grid_size().x)
	var shown: Rect2 = ov.displayed_rect()
	var px_per_cell: float = ov.get_global_transform_with_canvas().get_scale().x * shown.size.x / maxf(gw, 1.0)
	return 22.0 * (DccTheme.phone_scale() if DccTheme.is_phone() else 1.0) / maxf(px_per_cell, 0.0001)


## The hand-placed label drawn under grid point `(gx, gy)`, selected the way the click's modifier says, or -1 (nothing drawn
## there; the selection is left alone). The pick is the overlay's over the boxes it draws (`MapOverlay.hand_label_index_at`),
## not the engine's `label_hit_test_mode` square, which on a 2048-class world is a few px inside a 100-300 px name (the same
## defect `_auto_label_at` fixed for generated names, owner report 2026-11-28). The engine still applies the modifier: it is
## asked at the picked label's own anchor, which its box is centred on, so replace/toggle/extend stay its rules; a plain click
## selects through `label_select` (the anchor of a label hidden under another's box would pick the other one).
func _hand_label_hit(gx: float, gy: float, sel_mode: int) -> int:
	var i: int = app.viewport.overlay.hand_label_index_at(gx, gy)
	if i < 0:
		return -1
	if sel_mode == EngineBridge.SEL_REPLACE:
		return i if bridge.label_select(i) else -1
	var lb := bridge.label_get(i)
	return bridge.label_hit_test_mode(float(lb.get("x", gx)), float(lb.get("y", gy)), app.viewport.label_px_per_cell(), sel_mode, app.viewport.zoom())


## `LABEL_MANAGER_SCOPE.md` section 4.3 (Ruling JK): the Label manager's Locate and Edit hand one label to the Label tool.
## `key` is a manager row key: `h:<index>` for a hand-placed label (selected through `label_select`, as a plain click on it
## does), else a generated row's engine key (held as `_auto_sel`, as a click on a generated name does). The Label tool must
## already be armed (the caller arms it). `open_form` also opens the Labels category so the label's form shows (Edit);
## Locate leaves the dock where it is. The selection glow follows from the Label tool's own push (`_push_label_sel`, reached through the `_auto_sel` setter for a generated name and the handles update for a hand label; the LM-2 probe checks both glow). Never drags, never edits the label, never moves the view. False for a hand index the
## engine refuses.
func select_label_for_manager(key: String, open_form: bool) -> bool:
	_label_drag_mode = DragMode.NONE
	_label_drag_index = -1
	_auto_drag = false
	if key.begins_with("h:"):
		var i := int(key.trim_prefix("h:"))
		_auto_sel = ""
		if not bridge.label_select(i):
			return false
	else:
		bridge.label_select(-1)
		_auto_sel = key
		app.viewport.tool_overlay.set_handles([])
	app.set_tool_options(_build_label_tool_options_row)
	_rebuild_label_panel()
	if open_form:
		open_category("Labels")
	return true


## The generated label drawn under grid point `(gx, gy)`, as its key, or `""`: the overlay's pick over the boxes it draws
## (`MapOverlay.generated_label_key_at`, owner report 2026-11-28: the engine's square box missed every drawn name on a
## 2048-class world).
func _auto_label_at(gx: float, gy: float) -> String:
	return app.viewport.overlay.generated_label_key_at(gx, gy)


## `ViewportHost.touch_grab_cb`, routed by the armed tool: does a one-finger press at screen point `at` land on something the
## armed placing tool can drag (Label, Icon, Pins)? True gives the finger to the tool; false lets the drag pan. Read-only, and
## false for every other tool, so a tool without a grab test keeps today's pan.
func _touch_grab(at: Vector2) -> bool:
	match String(app.armed_tool):
		"label":
			return _label_touch_grab(at)
		"icon":
			return _icon_touch_grab(at)
		"poi":
			return _poi_touch_grab(at)
	return false


## The Icon tool's grab test: true on the single selected icon's resize handle (the radius `_on_icon_click` tests, so the
## press it hands over resizes) or on that icon's own box (`icon_pick_all`, which selects nothing, so the press moves it;
## where the two overlap, `_on_icon_click` splits them at the midline between the icon's centre and the handle point on
## touch). Either way the finger is the tool's, so this test needs no split of its own.
## Selected-only, like the Label tool: an icon brush lays dense stands, and a grab on ANY icon would leave no ground to pan
## from. A press on an unselected icon still pans; a tap on it selects it. With the density brush on a press paints, so
## nothing is grabbed (a brush stroke on touch is not this row). Must never select or place anything.
func _icon_touch_grab(at: Vector2) -> bool:
	if bridge.generating or _icon_brush_on:
		return false
	var sel := bridge.icon_get_selected()
	if sel < 0 or bridge.icon_get_selection().size() != 1:
		return false
	var ov: Control = app.viewport.overlay
	var req: Dictionary = ov.request_at(ov.get_global_transform_with_canvas().affine_inverse() * at, "touch")
	if req.is_empty():
		return false
	var gx := float(req["gx"])
	var gy := float(req["gy"])
	var h: Dictionary = bridge.icon_handles(sel, app.viewport.zoom()).get("resize", {})
	if not h.is_empty() and Vector2(gx, gy).distance_to(Vector2(h["x"], h["y"])) <= float(h["r"]):
		return true
	return bridge.icon_pick_all(gx, gy).has(sel)


## The Pins tool's grab test: true on any placed pin (`MapOverlay.poi_at`, the pick `_on_poi_click` makes), so the press
## reaches `_on_poi_click`, which starts the move, and the drag carries it. Any pin, not only a selected one: that is what a
## mouse press on a pin does (pins are sparse markers, so bare map stays to pan from). False in change mode, where a map press
## changes nothing. Must never select or move anything itself.
func _poi_touch_grab(at: Vector2) -> bool:
	if bridge.generating or int(_pin_state["change_idx"]) >= 0 or int(_pin_state["change_lm"]) >= 0:
		return false
	var ov: Control = app.viewport.overlay
	return int(ov.poi_at(ov.get_global_transform_with_canvas().affine_inverse() * at)) >= 0


## The Label tool's grab test: does a finger pressed at screen point `at` land on what the Label tool already holds, so the
## drag that follows moves or resizes it instead of panning the map? True on the selected hand-placed label's body or any of
## its three handles (finger-sized, `_handle_hit`), or on the selected generated label's body. Read-only: it selects nothing
## (`request_at` and `_auto_label_at` are pure picks), so a press on an unselected label still pans, and a tap
## on it still selects it through the ordinary click path.
func _label_touch_grab(at: Vector2) -> bool:
	if app.armed_tool != "label" or bridge.generating:
		return false
	var ov: Control = app.viewport.overlay
	var req: Dictionary = ov.request_at(ov.get_global_transform_with_canvas().affine_inverse() * at, "touch")
	if req.is_empty():
		return false
	var gx := float(req["gx"])
	var gy := float(req["gy"])
	var sel := bridge.label_get_selected()
	if sel >= 0 and bridge.label_get_selection().size() == 1:
		if _handle_hit(sel, gx, gy) != DragMode.NONE:
			return true
		if app.viewport.overlay.hand_label_index_at(gx, gy) == sel:   # the drawn box, not the engine's square
			return true
	if _auto_sel != "" and _auto_label_at(gx, gy) == _auto_sel:
		return true
	return false


## Captures the drag's fixed reference values -- `label_resize_size`/
## `label_rotate_deg`/`label_arc_value` all take a `cx`/`cy` and internally
## add their own `+0.5` to whatever `gx`/`gy` they're later called with
## (`labels.rs`'s `wx = gx + 0.5 - cx`), because `label_box`'s own `px`/`py`
## are `lb.x + 0.5`/`lb.y + 0.5`, not the raw stored position
## (`label_box`'s own doc comment). `cx`/`cy` here reproduce that offset so
## the drag math lines up with the same geometry `label_handles` drew.
func _begin_label_handle_drag(index: int, mode: int, gx: float, gy: float) -> void:
	_label_drag_mode = mode
	_label_drag_index = index
	var lb := bridge.label_get(index)
	_label_drag_cx = float(lb.get("x", gx)) + 0.5
	_label_drag_cy = float(lb.get("y", gy)) + 0.5
	match mode:
		DragMode.RESIZE:
			_label_drag_start_size = float(lb.get("size", 16.0))
			_label_drag_start_dist = maxf(1.0,
				Vector2(gx + 0.5, gy + 0.5).distance_to(Vector2(_label_drag_cx, _label_drag_cy)))
		DragMode.ARC:
			_label_drag_grab_angle = float(lb.get("angle", 0.0))
			_label_drag_side = _label_side_from_handles(index)
		_:
			pass


## The label box's own `side` isn't a field `label_get`/`label_handles`
## expose directly, but `handle_circles`' resize handle sits at local
## `(side/2, side/2)` regardless of the label's rotation, so its distance
## from the box centre is always `side/2 * sqrt(2)` -- solved back out here
## rather than adding a new Rust accessor for one derived number.
##
## The box centre here is `(lb.x, lb.y)`, **not** `_label_drag_cx`/`_cy` --
## those carry the OTHER drag math's own `+0.5` (`label_resize_size`/
## `label_rotate_deg`/`label_arc_value`'s internal `gx + 0.5 - cx`, a
## reference-ported constant unrelated to how a box is drawn; see
## `_begin_label_handle_drag`'s own doc comment). The resize handle this
## function measures against comes from `shell_label_box`'s box instead
## (`label_handles` -> `handle_circles(lb, box_, ..)`), which since
## 2026-09-28 sits at `(lb.x, lb.y)` with no added half cell
## (`OUTSTANDING_WORK.md` "Map-data residuals", item 1) -- mixing the two
## conventions here would put every centre half a cell off the handle it is
## meant to measure.
func _label_side_from_handles(index: int) -> float:
	var h := bridge.label_handles(index, app.viewport.zoom(), app.viewport.label_px_per_cell())
	var resize_h: Dictionary = h.get("resize", {})
	if resize_h.is_empty():
		return 40.0
	var lb := bridge.label_get(index)
	var centre := Vector2(float(lb.get("x", 0.0)), float(lb.get("y", 0.0)))
	return Vector2(resize_h["x"], resize_h["y"]).distance_to(centre) * sqrt(2.0)


## Applies one pointer-move sample of a Label-tool drag in the mode `map_clicked`
## set (move, resize, rotate or arc), each through the bridge's own geometry
## helper so the maths lives in the engine, then refreshes the map and the handle
## overlay. Does nothing when no label is grabbed.
func _on_label_drag(gx: float, gy: float) -> void:
	if _auto_drag and _auto_sel != "" and not bridge.generating:
		bridge.auto_label_set(_auto_sel, {"x": gx, "y": gy})
		app.viewport.refresh_annotations()
		return
	if _label_drag_index < 0:
		return
	## Mid-generation (2026-10-12): `label_resize_size` / `label_rotate_deg` / `label_arc_value`
	## are `#[func]`s with no honest empty default (0.0 would shrink or spin the label), so the
	## drag sample is dropped while the worker holds `WorldGen`; the next sample after the run
	## resumes. `label_move` / `label_set` are gated by the bridge itself.
	if bridge.generating:
		return
	match _label_drag_mode:
		DragMode.MOVE:
			bridge.label_move(_label_drag_index, gx, gy)
		DragMode.RESIZE:
			var s := bridge.label_resize_size(
				_label_drag_start_size, _label_drag_cx, _label_drag_cy, gx, gy, _label_drag_start_dist)
			bridge.label_set(_label_drag_index, {"size": s})
		DragMode.ROTATE:
			var deg := bridge.label_rotate_deg(_label_drag_cx, _label_drag_cy, gx, gy)
			bridge.label_set(_label_drag_index, {"angle": deg})
		DragMode.ARC:
			var a := bridge.label_arc_value(
				_label_drag_cx, _label_drag_cy, _label_drag_grab_angle, _label_drag_side, gx, gy)
			bridge.label_set(_label_drag_index, {"arc": a})
		_:
			return
	app.viewport.refresh_annotations()
	_update_label_handles_overlay()


## Ends a Label-tool drag: clears the drag mode and rebuilds the label panel once
## so its field readouts show the final values. Position and validity unused.
func _on_label_release(_gx: float, _gy: float, _valid: bool) -> void:
	bridge.annotation_stream_end()
	if _auto_drag:
		_auto_drag = false
		_rebuild_label_panel()   ## Syncs the form's text and the edited list to the drag's result.
	if _label_drag_mode != DragMode.NONE:
		_label_drag_mode = DragMode.NONE
		_label_drag_index = -1
		_rebuild_label_panel()   ## Syncs the dock's own field readouts to the drag's final values.


## Writes one field (`key`) of label `idx` through `label_set` and refreshes the
## map and handles. Ignores a negative index (no label selected).
func _apply_label_field(idx: int, key: String, value) -> void:
	if idx < 0:
		return
	_hold_field_stream()
	bridge.label_set(idx, {key: value})
	app.viewport.refresh_annotations()
	_update_label_handles_overlay()


## How long a label field (a slider drag, typing, the colour picker) may sit idle before its edits stop merging into
## one undo step. A labelled judgement, not a measurement: longer than the gap between two keystrokes or two frames of
## a drag, shorter than a pause to look at the result. Typing "Ashford" is one step; typing, pausing, typing more is two.
const FIELD_STREAM_IDLE_S := 0.6

## The idle timer of the open field stream, or null when none is open (see `_hold_field_stream`).
var _field_stream_timer: SceneTreeTimer = null

## Keeps one undo stream open across a burst of `_apply_label_field` writes: the first write opens it
## (`annotation_stream_begin`, so that write is a new step), every write restarts the idle timer, and the timer
## closing it ends the step. The map-drag paths bracket their own gesture and never reach this.
func _hold_field_stream() -> void:
	if _field_stream_timer == null:
		bridge.annotation_stream_begin()
	var t := get_tree().create_timer(FIELD_STREAM_IDLE_S)
	_field_stream_timer = t
	t.timeout.connect(func() -> void:
		if _field_stream_timer == t:
			_field_stream_timer = null
			bridge.annotation_stream_end())

## Commits the label edit session in the engine, refreshes the map, redraws the
## tool-options row and the label panel. Counterpart of `_cancel_label_edit`.
func _confirm_label_edit() -> void:
	bridge.label_confirm_edit()
	app.viewport.refresh_annotations()
	app.set_tool_options(_build_label_tool_options_row)
	_rebuild_label_panel()


## Abandons the label edit session in the engine (the label returns to its
## pre-edit state), then refreshes exactly as `_confirm_label_edit` does.
func _cancel_label_edit() -> void:
	bridge.label_cancel_edit()
	app.viewport.refresh_annotations()
	app.set_tool_options(_build_label_tool_options_row)
	_rebuild_label_panel()


## Reference's own click-on-empty-ground branch: prompt for a name, then
## `label_create` (which selects the new label itself). No existing
## LineEdit-based prompt pattern exists elsewhere in `shell/` to reuse
## (`new_world_dialog.gd` is a full multi-section form, not a one-field
## prompt) -- this is the minimal `AcceptDialog` + `LineEdit` shape instead.
## Added to `app`, not `self`: this workspace panel is a dock body, not a
## viewport root, and `app.gd`'s own `_pick_file`/`open_new_world` already
## establish that popups belong on the app root.
func _prompt_label_name(gx: float, gy: float) -> void:
	var dlg := AcceptDialog.new()
	## **The dialog names the role it is about to create in**, because the role
	## it creates in changed: a new label used to be Settlement always
	## (`MapLabel::new`'s own default) and now takes whichever role the Label
	## classes panel has selected, along with that role's base size and size
	## mode. That is the point of a per-role editor -- the selected role is the
	## one receiving new work -- and it is exactly the kind of change that has
	## to be visible at the moment it happens rather than discovered afterwards.
	var role_name := String(_label_class_spec(_label_class).get("label", _label_class))
	dlg.title = "New %s label" % role_name.to_lower()
	## The protocol applied by hand rather than `DccWidgets.prompt()`, and the
	## reason is behavioural rather than stylistic. `prompt()` calls back only
	## on a non-empty stripped string; this site passes `edit.text` straight to
	## `label_create()` with **no empty guard**, so an unnamed label is
	## creatable today. Whether that should stay possible is a question about
	## labels, not about dialogs, and converting would have answered it
	## silently. `prompt()` also takes an `initial` value where this wants a
	## `placeholder_text`, which is a different affordance.
	##
	## `phone_window()` before the OK text, never after: it sets
	## `ok_button_text` to "Close", which would eat "Create" on phones only.
	var phone := DccWidgets.phone_window(dlg, app)
	dlg.get_ok_button().text = "Create"
	dlg.min_size = Vector2i(320, 0)

	var margin := MarginContainer.new()
	for side in ["left", "top", "right", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 12)
	var edit := LineEdit.new()
	## The placeholder names the same role as the title (6T and Pad device passes 2026-12-12: the title read
	## "New settlement label" over a field saying "Region name", a leftover from when every new label was a region).
	edit.placeholder_text = "%s name" % role_name
	edit.custom_minimum_size = Vector2(260, 0)
	var create := func():
		_create_label(gx, gy, edit.text)
		dlg.queue_free()
	## Borderless on a phone means no title bar, so the role this label is about
	## to be created in -- the whole point of the header above -- would vanish
	## exactly where it matters most.
	if phone:
		var col := VBoxContainer.new()
		col.add_theme_constant_override("separation", 0)
		dlg.add_child(col)
		DccWidgets.phone_head(col, dlg.title, "")
		col.add_child(margin)
		## **Create sits under the field, at the top of the sheet, not in the dialog's bottom bar** (6T device pass
		## 2026-12-12, frame `s45_place.jpg`: the bottom bar's Create was cut by the keyboard). The bar is placed
		## above the keyboard height the shell polls (`DccWidgets.phone_present`), and on the 6T's SwiftKey that
		## reading fell short of the drawn keyboard; a button under the field never reaches the keyboard's half of
		## the screen whatever the reading. The field keeps its natural height instead of filling the sheet. The
		## bar's own OK stays the `confirmed` route for code, only hidden.
		var stack := VBoxContainer.new()
		stack.add_theme_constant_override("separation", 12)
		margin.add_child(stack)
		stack.add_child(edit)
		DccWidgets.action(stack, "Create", create, true).name = "LabelPromptCreate"
		dlg.get_ok_button().visible = false
	else:
		margin.add_child(edit)
		dlg.add_child(margin)
	app.add_child(dlg)

	edit.text_submitted.connect(func(_t: String): create.call())
	dlg.confirmed.connect(create)
	dlg.canceled.connect(func(): dlg.queue_free())
	if phone:
		app.phone_fit(dlg, 1.0)
	if not DccWidgets.phone_present(dlg, app):
		dlg.popup_centered()
	## Deferred, not immediate. `phone_present()` resizes and rescales the
	## window after this line would have run, and a focus grab that lands
	## before the final layout puts the caret in a control that is about to
	## move -- the same reason `DccWidgets.prompt()` defers its own.
	edit.grab_focus.call_deferred()


## A new label, in the role the Label classes panel has selected: the body the
## New-label dialog's Create always ran, lifted out (CM-2) so the map context
## card's *Label this* row creates a label the same way. Returns its index, or
## -1 when the engine refused.
func _create_label(gx: float, gy: float, text: String) -> int:
	## A new label is a create, a reclass and a style set: one undo step, named for what the user did.
	bridge.annotation_compound_begin(("Add label “%s”" % text) if text.strip_edges() != "" else "Add unnamed label")
	var idx := _create_label_steps(gx, gy, text)
	bridge.annotation_compound_end()
	return idx

## [`_create_label`]'s engine calls, inside its undo compound.
func _create_label_steps(gx: float, gy: float, text: String) -> int:
	var idx := bridge.label_create(gx, gy, text)
	if idx >= 0:
		## The role and its two defaults, applied in the one place a label
		## comes into existence -- "applies to new ones" is not a policy
		## written anywhere else, it is these three lines. The engine's own
		## `MapLabel::new` values (`LABEL_NEW_SIZE`/`LABEL_NEW_SIZE_MODE`)
		## are what they replace, and an untouched panel replaces the mode
		## with the identical value.
		bridge.label_set_class(idx, _label_class)
		var spec := _label_class_spec(_label_class)
		bridge.label_set(idx, {
			"size": float(spec.get("size", LABEL_NEW_SIZE)),
			"size_mode": String(_label_role_size_mode.get(_label_class, LABEL_NEW_SIZE_MODE)),
		})
		app.viewport.refresh_annotations()
		app.set_tool_options(_build_label_tool_options_row)
		_rebuild_label_panel()
	return idx


## Tool options row: `CARTO · LABEL` -- per §4.5.5's table this carries
## text/size-mode/arc/letter-spacing/anchor/font-role for whichever label is
## selected. The full seven-field form (plus Confirm/Cancel) lives in the
## dock below; this row is the fast-glance summary plus the two commit
## actions, matching how the spec's own right-dock description already
## overlaps the toolbar row's fields.
func _build_label_tool_options_row(row: HBoxContainer) -> void:
	row.add_child(DccTheme.mono_label("CARTO · LABEL", "accent", DccTheme.FS_SMALL, 2, true))
	var idx := bridge.label_get_selected()
	if idx < 0 and _auto_sel != "":
		row.add_child(DccTheme.mono_label("editing generated label", "text_dim", DccTheme.FS_SMALL))
		row.add_child(DccTheme.label(String(bridge.auto_label_get(_auto_sel).get("text", "")), "text_faint", DccTheme.FS_MICRO))
		row.add_child(DccTheme.spacer())
		return
	if idx < 0:
		row.add_child(DccTheme.label(
			"click empty ground to create a label, or an existing one to edit — full form in the dock below",
			"text_ghost", DccTheme.FS_MICRO))
		row.add_child(DccTheme.spacer())
		return
	var lb := bridge.label_get(idx)
	row.add_child(DccTheme.mono_label("editing #%d" % idx, "text_dim", DccTheme.FS_SMALL))
	row.add_child(DccTheme.label(String(lb.get("text", "")), "text_faint", DccTheme.FS_MICRO))
	DccWidgets.action(row, "Confirm", _confirm_label_edit, true)
	DccWidgets.action(row, "Cancel", _cancel_label_edit)
	row.add_child(DccTheme.spacer())


# -- The Point of interest tool (Ruling EW item 4, CL-11, `CITY_MAP_LOOK_SCOPE.md`) -------------------------------------
#
# **Why CARTO, beside Label and Icon.** A point of interest is the user's own hand-placed mark: it has no simulation
# meaning, it is saved with the world as `annotations/pois.json`, and its edits go through the same annotation undo
# ledger (`AnnoStore::Pois`) as a label's and an icon's. CARTO already owns the other two such tools, and the Context
# card's Move / Rename / Delete / Note rows (`GlobalTools._poi_rows`) are domain-independent, so the placed mark stays
# editable from WORLD and CIVIL. CIVIL's tools place simulated things (settlements, ways), which a POI is not.

## **Ruling FD (`PIN_PALETTE_SCOPE.md` PP-3 to PP-5): CL-11's tool is now the Pins tool.** It is the same tool id (`poi`), the
## same engine store and the same undo ledger; what changed is how a pin's kind is chosen (the dock's palette,
## `pin_palette.gd`, not a twelve-item picker) and how it is placed (a click or a dragged icon drops it at once, named later
## from its card, instead of asking for a name first). The palette's state lives here so it survives the dock's rebuilds.
##
## `kind`: the armed pin name, `""` before anything is picked (a click then places nothing and says why). `mark` and
## `free_label`: the free-text kind (a `?` or `!` pin with the user's words); `free_label` non-empty means the armed pin is
## free-text and `kind` is its mark. `query`, `closed`: the palette's search text and closed categories. `change_idx`: the pin
## whose kind the next palette pick replaces (change mode, from the card's Change kind), or -1.
var _pin_state := {"kind": "", "mark": "other", "free_label": "", "query": "", "closed": {}, "change_idx": -1, "change_name": "", "change_lm": -1, "change_lm_key": ""}

## The live palette node, or null while the dock shows something else. Never held across a rebuild by anyone else.
var _pin_palette: VBoxContainer = null

## A drag of a placed pin in progress: `{idx, grab: Vector2 (cells, press minus the tip), moved: bool}`, or `{}`. One
## annotation stream spans press to release, so the whole drag is ONE undo step.
var _pin_drag := {}

## The Pins tool's options row: its name and the one line that says what a click does.
func _build_poi_tool_options_row(row: HBoxContainer) -> void:
	if DccTheme.is_phone():
		## PP-6: on the phone the options row IS the palette (the phone has no right dock on screen): recents at the sheet's
		## peek, category chips, search and the grid above it. One builder with the dock's (`build_pin_palette`).
		build_pin_palette(row)
		return
	row.add_child(DccTheme.mono_label("CARTO · PINS", "accent", DccTheme.FS_SMALL, 2, true))
	## PP-6: the touch words (tablet): a tap drops, and both drags need a long press (a plain finger drag pans the map).
	var hint := "pick a pin in the dock, then click the map to drop it (or drag it from the dock) · drag a placed pin to move it · Esc stops"
	if DccTheme.is_touch():
		hint = "pick a pin in the dock, then tap the map to drop it (or press and hold it, then drag it onto the map) · press and hold a placed pin, then drag, to move it"
	row.add_child(DccTheme.label(hint, "text_ghost", DccTheme.FS_MICRO))
	row.add_child(DccTheme.spacer())

## Builds the palette into `parent` (the right dock's Pins section). Called by `RightDock._build_pins` on every dock rebuild;
## the palette reads and writes `_pin_state` in place so nothing is lost.
func build_pin_palette(parent: Control) -> void:
	reload_pin_catalog()
	var pal := PinPaletteScript.new()
	pal.setup(app, _pin_state)
	pal.kind_picked.connect(_on_pin_kind_picked)
	pal.free_picked.connect(_on_pin_free_picked)
	pal.change_cancelled.connect(_end_pin_change)
	_pin_palette = pal
	pal.tree_exiting.connect(func() -> void:
		if _pin_palette == pal:
			_pin_palette = null)
	parent.add_child(pal)

## Ruling FP: re-reads the asset library's pins into the palette's catalog (`PinPalette.load_catalog`) and, when the palette is
## on screen, rebuilds its grid and recents. Called at every dock build, on arming the Pins tool, and by the asset library window
## after a pin is added, edited or removed, so the palette never shows a pin the library no longer holds.
func reload_pin_catalog() -> void:
	if bridge != null:
		PinPaletteScript.load_catalog(bridge.as_pin_catalog())
	_refresh_pin_palette()

## Ruling FP: makes sure the open world holds the picture of custom pin `kind` before a pin of it is placed or re-kinded, so the
## world saves the icon. Takes it from the library (`as_pin_catalog`); a kind the world already holds needs nothing; a kind in
## neither is refused (`false`, with a status line) and **never falls back to another pin**. Syncs the map's registry so the pin
## draws at once.
func ensure_custom_pin(kind: String) -> bool:
	if not PinMarkerScript.is_custom(kind):
		return true
	for c in bridge.poi_custom_pins():
		if String((c as Dictionary).get("id", "")) == kind:
			return true
	for e in bridge.as_pin_catalog():
		var d: Dictionary = e
		if String(d.get("kind", "")) == kind:
			if bridge.poi_register_custom_pin(kind, String(d["name"]), String(d["color"]), d["png"]):
				PinMarkerScript.sync_world_pins(bridge.poi_custom_pins())
				return true
			break
	app.set_status("hint", "That custom pin is not in the asset library or in this world, so it cannot be placed.", "accent")
	return false

## The tool strip's recents (`tool_strip.gd`, phone): the same pick as a tile in the palette.
func pin_pick_kind(kind: String) -> void:
	_on_pin_kind_picked(kind)

## The armed pin name, `""` before anything is picked (the strip lights that recent).
func pin_armed_kind() -> String:
	return String(_pin_state["kind"]) if String(_pin_state["free_label"]) == "" else ""

## The palette's pick. In change mode it IS the change (one undo step, `poi_set_kind`) and ends change mode; otherwise it arms
## the kind for the next drop. Either way the kind is pushed to the per-user recents (never the world).
func _on_pin_kind_picked(kind: String) -> void:
	DccSettings.pin_recent_push(kind)
	var cl := int(_pin_state["change_lm"])
	if cl >= 0:
		## Ruling FD item 3: a generated landmark's pick shows it as that kind (display only; the generation data never moves).
		if bridge.landmark_set_kind_override(String(_pin_state["change_lm_key"]), kind):
			app.viewport.refresh_annotations()
			app.set_status("hint", "Landmark now shown as %s · Edit > Undo puts it back" % PinPaletteScript.label_for(kind), "text_ghost")
		_end_pin_change()
		return
	var ci := int(_pin_state["change_idx"])
	if ci >= 0:
		var nm := String(bridge.poi_get(ci).get("name", ""))
		if not ensure_custom_pin(kind):
			_end_pin_change()
			return
		if bridge.poi_set_kind(ci, kind):
			app.viewport.refresh_annotations()
			app.set_status("hint", "Changed the kind of %s to %s · Edit > Undo puts it back" % [nm if nm != "" else "the pin", PinPaletteScript.label_for(kind)], "text_ghost")
		_end_pin_change()
		return
	_pin_state["kind"] = kind
	_pin_state["free_label"] = ""
	_refresh_pin_palette()

## The palette's free-text pick (`mark` is `other` or `notice`): applies to the pin being changed, or arms for the next drop.
func _on_pin_free_picked(mark: String, label: String) -> void:
	var ci := int(_pin_state["change_idx"])
	if ci >= 0:
		if bridge.poi_set_free_kind(ci, mark, label):
			app.viewport.refresh_annotations()
			app.set_status("hint", "Changed the kind to “%s” · Edit > Undo puts it back" % label, "text_ghost")
		_end_pin_change()
		return
	_pin_state["kind"] = mark
	_pin_state["free_label"] = label
	_refresh_pin_palette()

## Repaints the live palette in place (no dock rebuild: that would lose the search field's focus).
func _refresh_pin_palette() -> void:
	if _pin_palette != null and is_instance_valid(_pin_palette):
		_pin_palette.refresh()

## PP-4: the card's Change kind. Arms the Pins tool (so the palette is the dock's section) with `idx` as the pin the next pick
## replaces. Deferred rebuild, because this is reached from a card row's own press.
func begin_pin_change(idx: int) -> void:
	var pd: Dictionary = bridge.poi_get(idx)
	if pd.is_empty():
		return
	_pin_state["change_idx"] = idx
	var nm := String(pd.get("name", ""))
	_pin_state["change_name"] = nm if nm != "" else String(pd.get("kind_label", "this pin"))
	app.arm_tool("poi")
	_show_pin_surface.call_deferred()
	if DccTheme.is_phone():
		## The sheet opens at half so the grid is under the thumb.
		app.set_phone_detent("half")

## Ruling FD item 3: Change kind for GENERATED landmark `li` (an index into `bridge.landmarks()`). The same palette in change
## mode; the next pick is `landmark_set_kind_override` (display only, one undo step) and the free-text label is not offered.
func begin_landmark_change(li: int) -> void:
	var lms: Array = bridge.landmarks()
	var names: Array = bridge.landmark_names()
	if li < 0 or li >= lms.size() or li >= names.size():
		return
	_pin_state["change_idx"] = -1
	_pin_state["change_lm"] = li
	_pin_state["change_lm_key"] = String((names[li] as Dictionary).get("key", ""))
	_pin_state["change_name"] = String((names[li] as Dictionary).get("name", "this landmark"))
	app.arm_tool("poi")
	_show_pin_surface.call_deferred()
	if DccTheme.is_phone():
		app.set_phone_detent("half")

## Redraws the surface the palette lives on: the right dock's Pins section (desktop, tablet) or the phone tool sheet's options
## row (phone, PP-6), which is rebuilt in place and shown instead of the dock's categories while the Pins tool is armed.
func _show_pin_surface() -> void:
	if DccTheme.is_phone():
		app.set_tool_options(_build_poi_tool_options_row)
		app.phone_refresh_sheet_body()
		## Back to the top: the change banner and Cancel are the first rows, and the sheet keeps its old scroll offset.
		(app.get("_phone_tool_scroll") as ScrollContainer).scroll_vertical = 0
	else:
		app.right_dock_ctrl.show_pins()

## Leaves change mode (a pick, Cancel, or the tool disarming) and redraws the palette's surface.
func _end_pin_change() -> void:
	_pin_state["change_idx"] = -1
	_pin_state["change_name"] = ""
	_pin_state["change_lm"] = -1
	_pin_state["change_lm_key"] = ""
	if app.armed_tool == "poi":
		_show_pin_surface.call_deferred()

## The press of the Pins tool. Over a placed pin it starts a MOVE (the drag handler carries it; a press-release with no
## travel opens the pin's card instead); over bare map it DROPS the armed pin. In change mode a map click changes nothing.
func _on_poi_click(gx: float, gy: float) -> void:
	_pin_drag = {}
	var ov := app.viewport.overlay
	## The pin under the CLICK, not under the last pointer sample: a touch tap sends a press with no motion before it, so
	## `last_mouse_pos()` is wherever the previous gesture ended (PP-6). `(gx, gy)` is the press's own grid point.
	var hit := int(ov.poi_at(ov._point_to_screen(Vector2(gx, gy), ov._displayed_rect())))
	if hit >= 0:
		_begin_pin_drag(hit, gx, gy)
		return
	if int(_pin_state["change_idx"]) >= 0 or int(_pin_state["change_lm"]) >= 0:
		app.set_status("hint", "Pick the new kind in the palette (or Cancel) before clicking the map.", "accent")
		return
	drop_pin(gx, gy)

## Starts carrying pin `hit` from the press at grid `(gx, gy)`: the grab offset, and the one annotation stream that makes the
## whole drag ONE undo step. Shared by a press with the mouse and by a touch hold (`_on_poi_hold_claim`).
func _begin_pin_drag(hit: int, gx: float, gy: float) -> void:
	var pd: Dictionary = bridge.poi_get(hit)
	if pd.is_empty():
		return
	_pin_drag = {"idx": hit, "grab": Vector2(gx - float(pd["x"]), gy - float(pd["y"])), "moved": false}
	bridge.annotation_stream_begin()

## PP-6, the touch twin of pressing a placed pin: a HOLD (the map's own 480 ms phone, 500 ms tablet) on a placed pin with the Pins
## tool armed lifts it, so the finger that stays down drags it (`map_dragged` -> `_on_poi_drag`) and the lift ends it
## (`map_released` -> `_on_poi_release`, one undo step). A plain drag with a finger pans the map (the Pins tool is a tap tool,
## `DccApp.tool_kind`), so without this the only way to move a pin on touch was the card's Move row. Holds elsewhere, and every
## hold with another tool armed, are the card's or the ring's as before. Registered with `MapOverlay.set_touch_hold_claim`.
func _on_poi_hold_claim(pos: Vector2, gx: float, gy: float) -> bool:
	if app.armed_tool != "poi" or int(_pin_state["change_idx"]) >= 0 or int(_pin_state["change_lm"]) >= 0 or (bridge != null and bridge.generating):
		return false
	var hit := int(app.viewport.overlay.poi_at(pos))
	if hit < 0:
		return false
	_pin_drag = {}
	_begin_pin_drag(hit, gx, gy)
	if _pin_drag.is_empty():
		return false
	app.set_status("hint", "Lifted the pin · drag it where it should go, then lift your finger · Edit > Undo puts it back", "text_ghost")
	return true

## Drag of the Pins tool: carries a pressed pin, keeping the grab offset so the pin does not jump to the pointer. Every sample
## is `poi_move` inside the open stream, so release leaves ONE undo step.
func _on_poi_drag(gx: float, gy: float) -> void:
	if _pin_drag.is_empty():
		return
	var grab: Vector2 = _pin_drag["grab"]
	if bridge.poi_move(int(_pin_drag["idx"]), gx - grab.x, gy - grab.y):
		_pin_drag["moved"] = true
		app.viewport.refresh_annotations()

## Release of the Pins tool: closes the move's undo stream; a press that never moved is a click on the pin, which selects it
## and opens its card (the same card a left click opens with Inspect, `DccApp.open_marker_card_for_poi`).
func _on_poi_release(_gx: float, _gy: float, _valid: bool) -> void:
	if _pin_drag.is_empty():
		return
	var drag := _pin_drag
	_pin_drag = {}
	bridge.annotation_stream_end()
	if bool(drag["moved"]):
		app.set_status("hint", "Moved the pin · Edit > Undo puts it back", "text_ghost")
	else:
		app.open_poi_card(int(drag["idx"]))

## Drops the armed pin at grid `(gx, gy)`: the ONE drop path (a click, a dragged icon and the probes all come here). Places it
## unnamed (one undo step), records the kind in the recents, selects it and opens its card (with the Note section) and then the
## Name prompt, so the user names it at once or dismisses it and keeps an unnamed pin. Returns the pin's index, or -1.
func drop_pin(gx: float, gy: float, kind_override: String = "") -> int:
	var kind := kind_override if kind_override != "" else String(_pin_state["kind"])
	if kind == "":
		app.set_status("hint", "Pick a pin in the dock first, then click the map.", "accent")
		return -1
	var free := String(_pin_state["free_label"]) if kind_override == "" else ""
	if free == "" and not ensure_custom_pin(kind):
		return -1
	var idx: int
	if free != "":
		idx = bridge.poi_add_free(gx, gy, kind, free, "")
	else:
		idx = bridge.poi_add(gx, gy, kind, "")
	if idx < 0:
		app.set_status("hint", "Cannot place a pin there. Click a spot on the map.", "accent")
		return -1
	DccSettings.pin_recent_push(kind)
	app.viewport.refresh_annotations()
	_refresh_pin_palette()
	_after_drop(idx)
	return idx

## After a drop: select the new pin, open its card and ask for its name (Name field focused). A pin inside a town that is not
## yet drawn (Ruling FC) is placed all the same; the status line says why it is not visible yet.
func _after_drop(idx: int) -> void:
	app.select("poi", idx)
	app.open_poi_card(idx)
	var ov := app.viewport.overlay
	if ov._poi_town_hidden(idx, ov._displayed_rect()):
		app.set_status("hint", "Placed inside a town: the pin shows once the town layout is on screen (zoom in) · Edit > Undo takes it back", "text_ghost")
	else:
		app.set_status("hint", "Placed · name it, or leave it unnamed · Edit > Undo takes it back", "text_ghost")
	GlobalTools.rename_prompt(app, "Name this pin", "", func(nm: String) -> void:
		if bridge.poi_rename(idx, nm):
			app.viewport.refresh_annotations()
			app.set_status("hint", "Named the pin %s" % nm, "text_ghost"))

## Places a point of interest and refreshes the map: the one path the click's dialog and the probes both take. Returns
## its index, or -1 (and says why on the status line) when the engine refused (off the grid, no world).
func place_poi(gx: float, gy: float, kind: String, nm: String) -> int:
	var idx := bridge.poi_add(gx, gy, kind, nm)
	if idx < 0:
		app.set_status("hint", "Cannot place a pin there. Click a spot on the map.", "accent")
		return -1
	app.viewport.refresh_annotations()
	app.set_status("hint", "Placed %s · Edit > Undo takes it back" % nm, "text_ghost")
	return idx


# -- The ENV prototype's two new CARTO panels (stage 2, 2026-08-31) -----------
#
# BUILD_ANSWERS §2.1 turned CARTO's four rail nodes into four real destinations
# and named what two of them hold: "LABELS and ICONS are new and real". They are
# new *to the design*; what follows is the whole of what the prototype specifies
# for each, drawn here in full and **disabled, with the reason on the control**,
# because this port's engine has no call behind any of it.
#
# The disclosure is not a hedge. `cartalith-civ::labels::MapLabel` is one
# hand-placed label -- text, position, size, arc, angle, font, colour
# (`lib.rs:7782`'s `label_dict`) -- and `label_create` is the only way one comes
# into existence (`lib.rs:7826`).
#
# **The Icons half stopped being true too, and is replaced here rather than
# softened (2026-09-03).** It read: "Icons are still that story: `icon_bridge.rs`
# arms a family/slot for the Icon tool to *stamp*, and every icon on the map got
# there by a click. There is no generated-icon pass for a minimum spacing or a
# placement rule to constrain, so `_build_icon_placement()` below is unchanged
# and still drawn disabled." Both clauses are now false. The owner's 2026-09-02
# ruling built the pass -- `icon_bridge/generate.rs`, `IconEditor::generate`,
# `PlacementFamily`'s four families and a sea-marks asset family -- and
# `_build_icon_placement()` is bound to it through `_run_icon_placement()`, with
# the spacing slider and both cull toggles live. And a click is no longer the
# only manual route either: the density brush (`icon_bridge/brush.rs`) paints a
# stand of the armed icon under a drag.
#
# **The Labels half of this paragraph is no longer true, and was replaced
# rather than softened (2026-09-02).** It read: "There is no label *class*, no
# automatic labelling pass to assign one, no `halo` or `tracking` field to set,
# and no collision test." `LARGE_ITEM_RULINGS.md`'s owner ruling built the first
# three -- `MapLabel::class`, `labels::generate_labels`, and `LabelTypography`
# carrying size/halo/tracking -- and `_build_label_classes()` is bound to them.
# **The fourth landed too, and this line calling it absent went stale the same
# way (2026-09-03).** `LabelGenSettings::cull` / `generate_labels`'s
# suppress-on-overlap pass is real, and the "collision culling" toggle below
# (bound to `_label_cull`, `DccWidgets.toggle` inside `_build_label_classes()`)
# is live, not disabled -- the class order it culls by is `LABEL_CLASSES`'s own
# largest-reading-first order, per `generate_labels`'s own doc comment.
#
# So the choice was between omitting these panels, faking them against local
# state that reaches nothing, and drawing them disabled with their reason. The
# house rule settles it: "a control with nothing behind it is a defect: draw it
# disabled WITH its reason." A faked slider is worse than an absent one, because
# a user who moves it and sees no change learns that the *map* is broken.
#
# The design's own default values are kept on the disabled controls rather than
# zeroed, because they are real design values (`parts.js:395`'s `LABD()` and
# `:398`'s `ICOD()`) and the next pass, the one that binds these, should not have
# to re-read the prototype to find them.

## The five label classes and their typography (`ENV:698`-`721`,
## `parts.js:363`/`:376`-`:387`).
##
## `CL` in `parts.js:363` is `[id, label, swatch, spec, count]` and this is that
## array transcribed. The `spec` column is the prototype's own compact notation:
## `26/2.5 · .28 em` reads size / halo / tracking, which is exactly the three
## sliders below it, so the row doubles as the class's own summary.
##
## **Now the fallback, not the source.** `bridge.label_class_table()` serves the
## same five specs from `cartalith_civ::labels::LABEL_TYPOGRAPHY_DEFAULTS`, and
## `_label_class_specs_from_engine()` prefers it; this array is what a cdylib
## predating that binding gets. The two are kept identical on purpose, and the
## Rust side is the one with a test pinning them.
##
## **The counts are still not transcribed.** `parts.js:363`'s
## `4 · 11 · 48 · 22 · 37` and `:372`'s `122 drawn · 9 culled` are the
## prototype's mock data over its mock world. The counts drawn in the dock are
## the real ones, from `labels_generated_counts()`, and read `--` until the pass
## has actually run over this world.
const LABEL_CLASSES: Array = [
	{"id": "continental", "label": "Continental", "swatch": "#e0a34a",
		"spec": "26/2.5 · .28 em", "size": 26.0, "halo": 2.5, "track": 0.28},
	{"id": "region", "label": "Region", "swatch": "#c8cbcd",
		"spec": "18/2 · .20 em", "size": 18.0, "halo": 2.0, "track": 0.20},
	{"id": "settlement", "label": "Settlement", "swatch": "#a9adb0",
		"spec": "13/1.5 · .06 em", "size": 13.0, "halo": 1.5, "track": 0.06},
	{"id": "water", "label": "Water", "swatch": "#6f9fb5",
		"spec": "15/1.5 · .14 em italic", "size": 15.0, "halo": 1.5, "track": 0.14},
	{"id": "landmark", "label": "Landmark", "swatch": "#8d9296",
		"spec": "11/1.2 · .06 em", "size": 11.0, "halo": 1.2, "track": 0.06},
]

## The prototype's own slider domains, read off the inverse maps in
## `parts.js:383`-`:385`: `size` is `Math.round(8+p*26)` so 8-34 px, `halo` is
## `p*4` so 0-4 px, `track` is `p*0.4` so 0-0.40 em. Stated as constants because
## a range is a design value like any other and guessing one later would be
## guessing at a design value.
const LABEL_SIZE_RANGE := Vector2(8.0, 34.0)
## Halo slider domain in px, 0-4, from the prototype's `p*4` inverse map per the block above; fallback when the engine's `halo_range` is absent.
const LABEL_HALO_RANGE := Vector2(0.0, 4.0)
## Tracking slider domain in em, 0-0.40, from the prototype's `p*0.4` per the block above; fallback when the engine's `tracking_range` is absent.
const LABEL_TRACK_RANGE := Vector2(0.0, 0.40)

## Which class the panel's three sliders describe. `parts.js:395`'s
## `LABD().sel` is `'settlement'`, and the design's own fallback when `sel`
## matches nothing is `CL[2]` -- also settlement (`parts.js:378`).
var _label_class := "settlement"
## The `Class` OptionButton, held so `_sync_label_class()` can re-seat it
## when a role is chosen from the list instead of from the dropdown.
var _label_class_picker: OptionButton
var _label_class_rows: Dictionary = {}     ## key -> the row's name Label.
var _label_class_count_cells: Dictionary = {}  ## key -> the row's count Label.
## The "<CLASS> · TYPE" mono caption above the class dials; its text is set in `_sync_label_class()`.
var _label_class_title: Label
var _label_class_fields: Array = []        ## The three `DccWidgets.slider()` dicts.

# -- Roles: the route in, the role defaults, and the hand-placed tally --------
#
# **What was already here, opened at the symbol before any of this was added.**
# The pass that built this block was briefed that "the list exists, the route
# into a role does not". Half of that was already false: the
# `DccWidgets.choice(fields, "Class", ...)` below has selected a role since the
# class panel shipped, and `_sync_label_class()` re-seats the three dials on it.
# Three other things were genuinely missing, and they are what this builds:
#
#   1. **A route from the list itself.** The five rows were a `ColorRect` and
#      three `Label`s with nothing to press, so selecting a role meant finding a
#      dropdown under a second heading. Each row is a flat `Button` now: the
#      thing you are looking at is the thing you press.
#   2. **Role-level defaults for a hand-placed label's `size` and `size_mode`.**
#      Both were per-label and nothing else set them -- a role's base size is
#      the one control that fixes a whole class of labels at once instead of one
#      edit per label.
#   3. **A per-role count of the labels you placed.** The count column that was
#      already there counts the *generated* pass
#      (`labels_generated_counts()`); nothing answered "how many labels have I
#      placed in this role".
#
# **The disagreement rule, decided and stated: a role default is a template for
# NEW labels plus an explicit, counted apply. It never overwrites silently, and
# it is deliberately not a fallback.**
#
# A fallback -- "the label draws at its role's size unless it has its own" --
# is the shape to want and the engine cannot express it. `MapLabel.font` and
# `MapLabel.color` are `Option<String>` read through `font_or_default()` /
# `color_or_default()`, so the engine *has* the unset-then-fall-back idiom and
# deliberately withholds it from `size`/`size_mode`: both are plain fields,
# `label_dict()` emits a concrete value for both on every row, and
# `map_overlay.gd::_draw_labels` draws the stored number. Resolving a fallback
# at draw time is a change to `cartalith-civ`, not to this panel.
#
# The cheap shell-side imitation -- a sentinel size meaning "follows the role"
# -- is the mistake `MISTAKES.md` opens with: never encode "no value" as a
# plausible value. `8.0` is a real size a user can choose.
#
# So a new label takes the selected role's defaults at creation, and an existing
# one changes only when `Apply to the N labels...` is pressed, which names the
# values it will overwrite and the count it will reach. The label list marks
# every label whose size and mode currently **match** its role's base -- match,
# not follow: nothing binds them, and the mark is a comparison made when the
# list is rebuilt.

## Per-role `size_mode`, `key -> "fixed"`/`"zoom"`. **Two consumers now, not
## one.** It always drove a new hand-placed label's own starting default
## (shell-side, and the engine is the reason rather than the obstacle:
## `LabelTypography` carries size/halo/tracking/italic/ink and no size mode,
## and `LabelTypography::set_field()` has exactly three arms -- a size mode is
## a property of a placed label, not of the type spec the pass draws with).
## Since 2026-09-21 it also drives what `map_overlay.gd` draws the
## **generated** pass's own labels of that role at -- every change here is
## pushed to it via `_push_generated_size_mode_override()`, so the two never
## disagree about what "this role's size mode" means. That does not touch a
## hand-placed label already on the map, which keeps whatever it has until
## the explicit Apply below, exactly as it always did.
var _label_role_size_mode: Dictionary = {}

## `MapLabel::new`'s own two defaults, transcribed with their source for the
## same reason `LABEL_CLASSES` above is: they are what `label_create` gives a
## label before any role default reaches it, and this file has to know the
## before-value to seed the after-value with something that is not a guess.
## `labels.rs`: `size: DEFAULT_LABEL_SIZE` (16.0) and `size_mode:
## LabelSizeMode::Zoom` (the enum's `#[default]`, the reference's
## `sizeMode: 'zoom'`).
const LABEL_NEW_SIZE := 16.0
## The size mode a new label gets before any role default reaches it, `"zoom"`: `LabelSizeMode::Zoom`, the enum's default, per the block above.
const LABEL_NEW_SIZE_MODE := "zoom"

## The per-label font picker's real, bundled choices -- parallel arrays
## because an `OptionButton` wants display strings and `_apply_label_field`
## wants the exact value `map_overlay.gd::_label_font_for()` matches on.
## `""` is `set_font`'s own "reset to default" sentinel (`label_bridge.rs`);
## it round-trips as `"Georgia, serif"` (`font_or_default()`), which is why a
## label loaded from disk still resolves to index 0 below rather than -1.
const LABEL_FONT_CHOICE_LABELS := ["Default", "IBM Plex Mono", "Fira Code", "Fira Sans", "Cinzel"]
## The exact font values written by the per-label font picker, parallel to `LABEL_FONT_CHOICE_LABELS`; `""` is `set_font`'s reset-to-default sentinel.
const LABEL_FONT_CHOICE_VALUES := ["", "IBM Plex Mono", "Fira Code", "Fira Sans", "Cinzel"]

## The practical default this panel seeds `_label_role_size_mode` with,
## per class, rather than `LABEL_NEW_SIZE_MODE` uniformly. Owner-approved,
## 2026-09-21: settlement names and POI (landmark) markers hold a constant
## on-screen size as the user zooms -- "fixed" in this shell's own vocabulary,
## see `map_overlay.gd::_label_font_px()` and `_label_unit()` -- so they stay
## legible rather than growing to unreadable or shrinking away; continent and
## water names keep the untouched `LABEL_NEW_SIZE_MODE` default, which also
## matches `MapLabel::new`'s own engine-side default for a hand-placed label of
## those roles.
##
## **Region (province) joined the fixed set with Ruling AP's fix, 2026-10-05**
## -- a labelled judgement, flagged for the owner. Once "fixed" really holds its
## size, a "zoom" province name is the one label that still grows with the map,
## and at deep zoom it dwarfs the very town it labels (a 96 px nominal name at
## zoom 16 is 1 536 screen px). The reference's own default holds a constant
## on-screen size for every class (its `'zoom'` string, the opposite spelling
## of this shell's -- see `labels.rs::LabelSizeMode`), so this is the
## closer-to-reference default. Revert by deleting the `"region"` row here AND
## in `map_overlay.gd::_generated_size_mode_override`. Not an engine change: `cartalith-civ`'s
## own `LabelGenSettings::default()` still emits every class at `Zoom`; this
## table is what this shell chooses to draw with it, and only this shell.
const LABEL_PRACTICAL_SIZE_MODE_BY_CLASS := {
	"region": "fixed",
	"settlement": "fixed",
	"landmark": "fixed",
}

## Send the current `_label_role_size_mode` to the overlay so a generated
## label of each role draws at that role's own mode. Called once after the
## panel seeds its defaults, and again on every explicit change through the
## "Size mode" role-default control below.
func _push_generated_size_mode_override() -> void:
	if app != null and app.viewport != null and app.viewport.overlay != null:
		app.viewport.overlay.set_generated_size_mode_override(_label_role_size_mode)

var _label_role_rows: Dictionary = {}          ## key -> the row `Button`.
var _label_role_tally: Dictionary = {}         ## key -> `{placed, matching}`.
var _label_role_line: Label                    ## The selected role's own tally.
## The "Apply to this role's labels" button; its text and `disabled` are rewritten from the count of labels that would change.
var _label_role_apply: Button
## The role's Size mode OptionButton (Fixed / Zoom with map); `.selected` is re-set from the role's stored mode.
var _label_role_mode: OptionButton
var _label_role_italic: Label                  ## A readout of a live spec value.

## Whether `label_class_table()` answered at all.
##
## `false` means an older cdylib: `label_class_of()` then returns `""` for every
## index and the per-label `Class` row already resolves that to settlement. That
## is a safe *default* for one label and a **fabricated tally** over 118 of
## them, so the counts read `--` with that reason instead of filing every label
## under Settlement. The two bindings ship together -- `label_class_table`,
## `label_class_of` and `label_set_class` are all `#[func]`s of the one
## `#[godot_api(secondary)] impl WorldGen` in `label_bridge/generate.rs` -- so
## the table's own emptiness is a sound test for the other two.
var _label_role_binding := true

## The five type specs currently in force, in engine order. Each entry is
## `label_class_table()`'s own row shape (`key`, `label`, `size`, `halo`,
## `tracking`, `italic`, `ink`), and this array is what
## `_regenerate_labels()` pushes back to the engine.
##
## **The engine is the source of these, not this file.** `LABEL_CLASSES` above
## survives only as the fallback for a cdylib that predates
## `label_class_table()`, which is why its literals are still there and still
## match: `cartalith_civ::labels::LABEL_TYPOGRAPHY_DEFAULTS` carries the same
## five specs and is pinned digit for digit by its own test.
var _label_class_specs: Array = []
## `key -> {available, drawn, over_cap, suppressed}` from the last run. Empty
## before the first one, which is what makes the count column read `--`.
var _label_class_counts: Dictionary = {}
## True once the last labelling run answered `ok`; the "generated" signal for the Ruling AZ cue, deliberately not a count (see the block below).
var _label_gen_ran := false
## The mono summary Label above the class rows; carries the engine's own refusal sentence before a world exists.
var _label_class_summary: Label

## Ruling AZ's cue -- "no generated labels" said where the labels are shown,
## distinct from "generated and legitimately found nothing to name".
##
## **The distinguishing signal is `_label_gen_ran`, not a count.** `labels_
## generate()` (`label_bridge/generate.rs`) answers `ok: false` in exactly one
## case -- no world exists yet (`self.labels.is_none()`) -- and `ok: true` with
## five zeroed rows for a world that has nothing to name, which its own doc
## comment calls "a different and more useful answer than a refusal". Reading
## `total == 0` here instead would conflate the two: an ocean-only world with
## real settlements-but-zero-landmarks is `ok: true`, and MISTAKES.md's own
## rule is not to encode "no value" as a plausible one. `bridge.has_world`
## gates the cue itself off before any world exists, where the summary label
## already carries the engine's own refusal sentence and a Generate button
## would have nothing to run against.
##
## `_label_terrain_stale` is the second half: a sculpt commit invalidates the
## drawn run without dropping it (`engine_bridge.gd`'s own audit comment on
## `labels_clear_generated`), so `_label_gen_ran` alone would stay true over a
## run that no longer matches the terrain beneath it. Cleared by the same
## `_regenerate_labels()` that would otherwise leave it stuck.
var _label_terrain_stale := false
## The VBox holding the "Generate labels" cue (note above button); hidden unless there is a world and labels are missing or stale.
var _label_gen_cue: Control
## The cue's note Label: "Labels haven't been generated..." or "The terrain has changed since...".
var _label_gen_cue_note: Label
## The cue's "Generate labels" button, which runs the labelling pass over the current world.
var _label_gen_cue_btn: Button

## The `collision culling` toggle's state.
##
## **This declaration was missing**, and its absence took the whole file down:
## `_label_cull` is read and written by the toggle built in
## `_build_label_class_panel` and was declared nowhere, so
## `cartography_workspace.gd` failed to load with *"Parse Error: Identifier
## `_label_cull` not declared in the current scope"* -- the entire CARTO
## workspace, not just the label block. Found 2026-09-02 by
## `godot --headless --check-only`, at `0f0fe55` and not before it.
##
## `true` because that is where the engine starts (`LabelBridge::new` turns
## culling on at the shell's boundary where `LabelGenSettings::default()` has it
## off) and where the design draws it (`parts.js:387`).
var _label_cull := true

## `label_class_table()`'s rows, or this file's own transcription of the same
## design values when the binding is absent.
func _label_class_specs_from_engine() -> Array:
	var table: Dictionary = bridge.label_class_table()
	var rows: Array = table.get("classes", [])
	if not rows.is_empty():
		return rows.duplicate(true)
	return LABEL_CLASSES.map(func(c: Dictionary) -> Dictionary:
		return {"key": c["id"], "label": c["label"], "size": c["size"],
			"halo": c["halo"], "tracking": c["track"], "italic": c["id"] == "water",
			"ink": c["swatch"]})

## `LABEL_MANAGER_SCOPE.md` LM-3 (Q4 at its default: one source). Re-reads the five class slots' size, halo and spacing from
## the engine's live table into `_label_class_specs` and re-syncs the dials, so the dock shows what the world holds: the
## world's saved dials after an open, the Label manager's writes, an undo of either. Nothing else in a spec moves; the run
## that follows pushes these same values back, which records no undo step since nothing changed. Never writes the engine.
func _reload_label_class_specs() -> void:
	var rows: Array = bridge.label_class_table().get("classes", [])
	var moved := false
	for row: Dictionary in rows:
		for spec: Dictionary in _label_class_specs:
			if String(spec.get("key", "")) != String(row.get("key", "")):
				continue
			for f in ["size", "halo", "tracking"]:
				if row.has(f) and float(spec.get(f, 0.0)) != float(row[f]):
					spec[f] = float(row[f])
					moved = true
	if moved:
		_sync_label_class()

## `parts.js:363`'s own compact notation, rebuilt from the live numbers rather
## than carried as a frozen string -- a dial the user moved has to show in the
## row it belongs to, or the list and the dials disagree on screen.
func _label_spec_text(spec: Dictionary) -> String:
	var size := float(spec.get("size", 0.0))
	var halo := float(spec.get("halo", 0.0))
	var track := float(spec.get("tracking", 0.0))
	var size_s := "%d" % int(round(size))
	var halo_s := ("%d" % int(round(halo))) if is_equal_approx(halo, round(halo)) else ("%.1f" % halo)
	var out := "%s/%s · %s em" % [size_s, halo_s, String("%.2f" % track).trim_prefix("0")]
	return out + " italic" if bool(spec.get("italic", false)) else out

## One `[min, max]` pair out of `label_class_table()`, or `fallback` when the
## binding is absent or the pair is malformed. A range is two numbers or it is
## not a range -- a one-element array would otherwise become a slider whose
## maximum is whatever `[1]` returned.
func _label_range(table: Dictionary, key: String, fallback: Vector2) -> Vector2:
	var r: Array = table.get(key, [])
	if r.size() != 2:
		return fallback
	return Vector2(float(r[0]), float(r[1]))

## The engine's per-class typography row whose `key` is `key`, or `{}` when none
## matches. Returns the live entry from `_label_class_specs`, not a copy: the
## class dials write through it.
func _label_class_spec(key: String) -> Dictionary:
	for entry in _label_class_specs:
		var d: Dictionary = entry
		if String(d.get("key", "")) == key:
			return d
	return {}


## Builds the "Label classes" section: one pressable row per generated-label
## class with its two counts, the class picker, the size/halo/tracking dials,
## the collision-culling switch and the role-default controls. Specs come from the engine (`_label_class_specs_from_engine`), not from the
## design's static table, so what is shown is what the generated pass uses.
func _build_label_classes(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Label classes")
	_label_class_specs = _label_class_specs_from_engine()
	## **Both count columns are named here**, because a row now carries two
	## numbers and an unlabelled pair of right-aligned figures is a guess. The
	## sentence about hand-placed labels keeping their own size is still exactly
	## true: `Apply to the N labels...` in the role defaults below is the only
	## thing that writes a role's size onto one, and a user has to press it.
	DccWidgets.note(sec,
		"The engine places these. Continent, province, settlement, lake and "
		+ "landmark names are generated from the world's own features and styled "
		+ "per class; press a row to edit that role. The first number is what "
		+ "the last generated run drew, the second is how many labels you placed "
		+ "in that role. Moving a dial re-runs the pass when you let go of it. "
		+ "Region labels you place by hand are the section below and are never "
		+ "replaced by a run -- they take their class's halo and tracking, and "
		+ "keep their own size, font and colour.")

	## Ruling AZ. Built once, hidden until `_refresh_label_gen_cue()` has
	## something to say -- exactly the shape `_build_icon_placement()`'s own
	## "no generated placement pass" note uses one screen up, a note beside the
	## action that answers it rather than a separate dialog.
	## Stacked, not side by side: the note (190 px at its narrowest) beside the button (167 px on the tablet's 44 px floor)
	## needed 365 px, wider than the tablet's 320 px dock column, so with the cue showing the whole CARTO dock grew under
	## the map and the Labels panel's right-hand controls (collision culling, the label form) could not be reached
	## (measured 2026-11-28, `generated_labels_drive.gd` R3b, after reopening a world).
	_label_gen_cue = VBoxContainer.new()
	_label_gen_cue.add_theme_constant_override("separation", 6)
	_label_gen_cue.visible = false
	sec.add_child(_label_gen_cue)
	_label_gen_cue_note = DccWidgets.note(_label_gen_cue, "")
	_label_gen_cue_btn = DccWidgets.action(_label_gen_cue, "Generate labels",
		_regenerate_labels, true)
	DccWidgets.as_command(_label_gen_cue_btn, "generate_labels", "Generate labels")
	_label_gen_cue_btn.tooltip_text = "Runs the labelling pass now, over the world as it stands -- the same pass a class dial's release already re-runs."

	var rows := DccWidgets.group(sec, "Classes", true)
	## The two count columns' own heading, at the widths the cells below use
	## (44 and 30) so the three line up as columns rather than as three strings
	## that happen to end near each other.
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 8)
	head.add_child(DccTheme.spacer())
	for pair in [["drawn", 44], ["placed", 30]]:
		var h := DccTheme.mono_label(String(pair[0]), "text_ghost", DccTheme.FS_MICRO, 1)
		h.custom_minimum_size.x = float(pair[1])
		h.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		head.add_child(h)
	rows.add_child(head)
	for entry in _label_class_specs:
		var cl: Dictionary = entry
		var key := String(cl.get("key", ""))
		## Every role starts at its practical default (`LABEL_PRACTICAL_
		## SIZE_MODE_BY_CLASS`) -- `LABEL_NEW_SIZE_MODE` for every role that
		## table does not name, so an untouched panel and an untouched
		## `MapLabel::new` still agree for those, the same discipline
		## `_build_settlement_class_filter()` states for its own defaults ("an
		## untouched panel and an untouched overlay agree").
		_label_role_size_mode[key] = LABEL_PRACTICAL_SIZE_MODE_BY_CLASS.get(key, LABEL_NEW_SIZE_MODE)
		## **The row is the route into the role.** A flat `Button` carrying the
		## row as a full-rect child, which is `right_dock.gd::_stacked_bar()`'s
		## own shape for "a composed row that is one control": a `Button` lays
		## out no children of its own, so the `HBoxContainer` is anchored and
		## every cell in it is `MOUSE_FILTER_IGNORE` -- a cell left on the
		## `Control` default of `STOP` would still be hit-tested and would eat
		## the press over its own width, which is why the count cell's tooltip
		## moved up to the button in `_refresh_label_class_row()`.
		##
		## Full width, so the touch floor is a *height* question here and the
		## width axis is satisfied by the dock. `phone_fit()` floors both axes
		## for any `BaseButton` under the dock; `tablet_fit()` floors height
		## only, and reaches this row because `register_workspace()` defers one
		## pass over the whole panel after `_build()` returns. The explicit
		## height below means the row does not depend on either having run.
		var btn := Button.new()
		btn.flat = true
		btn.focus_mode = Control.FOCUS_NONE
		btn.clip_contents = true
		btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		btn.custom_minimum_size.y = DccTheme.role_px("btn_min_h") if DccTheme.is_tablet() else 22
		btn.pressed.connect(_set_label_class.bind(key))
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 8)
		row.set_anchors_preset(Control.PRESET_FULL_RECT)
		row.mouse_filter = Control.MOUSE_FILTER_IGNORE
		btn.add_child(row)
		## Which role is selected, encoded as presence rather than hue: a 2 px
		## bar that is there or is not. The name's accent ink beside it and the
		## `WATER · TYPE` title below both say the same thing, so the state
		## survives a reader who cannot separate the two colours -- this shell's
		## own rule for a lit-one-of-a-set (`_mode_switch_segment()`: "the state
		## has to be legible without colour alone").
		var mark := ColorRect.new()
		mark.color = Color(0, 0, 0, 0)
		mark.custom_minimum_size = Vector2(2, 12)
		mark.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		mark.mouse_filter = Control.MOUSE_FILTER_IGNORE
		row.add_child(mark)
		## `width:11px;height:11px;border-radius:3px` (`ENV:702`). A `ColorRect`
		## rather than a themed swatch: these five colours are the design's own
		## literals and are NOT tokens -- `#a9adb0` and `#6f9fb5` appear nowhere
		## in `DccTheme.PALETTE`, and routing them through `c()` would silently
		## substitute the nearest token. They now arrive from the engine's own
		## `LabelTypography::ink`, which is also what a generated label is drawn
		## in, so the swatch and the map cannot disagree.
		var sw := ColorRect.new()
		sw.color = Color(String(cl.get("ink", "#ffffff")))
		sw.custom_minimum_size = Vector2(11, 11)
		sw.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		sw.mouse_filter = Control.MOUSE_FILTER_IGNORE
		row.add_child(sw)
		var name_l := DccTheme.label(String(cl.get("label", key)), "text", DccTheme.FS_SMALL)
		name_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		## The row is anchored inside the button, so its own minimum no longer
		## propagates out to the dock -- which removes the DS-03 overflow route
		## and puts the *squeeze* here instead: on a 400 px tablet dock the four
		## fixed columns and the larger type leave the name less than it wants.
		## Trimmed with an ellipsis rather than cut, the same pair
		## `DccWidgets._row()` uses for the identical fault. The name is the
		## expanding cell and every sibling is fixed-width, so `clip_text`'s
		## collapse to a 1 px minimum cannot make it vanish here -- it takes
		## whatever the fixed columns leave.
		name_l.clip_text = true
		name_l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		row.add_child(name_l)
		var spec_l := DccTheme.mono_label(_label_spec_text(cl), "text_dim", DccTheme.FS_MICRO)
		row.add_child(spec_l)
		## The drawn-count column (`ENV:706`, `width:44px;text-align:right`).
		var count := DccTheme.mono_label("--", "text_ghost", DccTheme.FS_MICRO)
		count.custom_minimum_size.x = 44
		count.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		row.add_child(count)
		## **The second count, and it answers a different question.** The column
		## to its left is the generated pass's (`labels_generated_counts()`);
		## this one is how many labels *you* placed in this role, tallied from
		## `label_list()` -- which carries no class of its own, so the role comes
		## from `label_class_of(index)` one call per label
		## (`_label_role_recount()`).
		var placed := DccTheme.mono_label("--", "text_ghost", DccTheme.FS_MICRO)
		placed.custom_minimum_size.x = 30
		placed.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		row.add_child(placed)
		rows.add_child(btn)
		_label_class_rows[key] = name_l
		_label_role_rows[key] = {"btn": btn, "mark": mark}
		_label_class_count_cells[key] = {"count": count, "spec": spec_l, "placed": placed, "btn": btn}

	## Every role is seeded now; tell the overlay before anything draws, so a
	## fresh panel and a fresh render agree from the first frame rather than
	## drawing at the engine's own uniform `Zoom` default until a dial moves.
	_push_generated_size_mode_override()

	## One line under the list rather than a per-row second number: the design
	## draws a single summary (`parts.js:372`, "122 drawn · 9 culled") and the
	## rows themselves stay one number wide.
	_label_class_summary = DccTheme.mono_label("", "text_faint", DccTheme.FS_MICRO, 2)
	## DS-03. This slot carries two very different strings: the one-line
	## "122 drawn - 9 culled - N ms" the design draws, and -- when there is no
	## world yet -- the engine's own `reason`, which is a 155-character
	## sentence (`label_bridge/generate.rs`). Without autowrap a `Label`'s
	## minimum width is that whole sentence: measured 1 546 px inside a 400 px
	## dock, and because the dock's `ScrollContainer` disables its horizontal
	## axis that minimum propagated outward and grew the left dock to 1 589 px,
	## eating 1 189 px of the map. Its twin two hundred lines below,
	## `_icon_gen_summary`, is filled from the same `res["reason"]` shape and
	## has always wrapped; this one was simply missed.
	_label_class_summary.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	rows.add_child(_label_class_summary)

	## `labSelTitle` (`parts.js:378`): the selected class's own name plus
	## ` · TYPE`.
	var fields := DccWidgets.group(sec, "Type", true)
	_label_class_title = DccTheme.mono_label("", "text_faint", DccTheme.FS_MICRO, 2)
	fields.add_child(_label_class_title)
	## The selected role's own tally, in words under its title: how many labels
	## are in it and how many of them still match its base. Wrapped for the
	## reason `_label_class_summary` above carries a comment about -- this dock's
	## `ScrollContainer` has its horizontal axis disabled, so an unwrapped
	## `Label`'s minimum width propagates out and grows the dock.
	_label_role_line = DccTheme.mono_label("", "text_faint", DccTheme.FS_MICRO, 1)
	_label_role_line.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	fields.add_child(_label_role_line)
	## **Kept, not discarded.** This return was thrown away until 2026-09-06,
	## which was harmless while the dropdown was the ONLY route into a role.
	## The row press added a second route, and the two then disagreed on
	## screen: pressing Water moved the marks, the title, the three dials and
	## the Apply button while this still read Settlement. No data was lost --
	## every consumer reads `_label_class` -- but the panel contradicted
	## itself. `_sync_label_class()` now re-seats it.
	_label_class_picker = DccWidgets.choice(fields, "Class",
		_label_class_specs.map(func(c: Dictionary) -> String: return String(c.get("label", ""))),
		_label_class_index(_label_class),
		func(i: int): _set_label_class(String((_label_class_specs[i] as Dictionary).get("key", ""))),
		"Which class the three dials below describe.")

	## The domains come from the engine too (`LABEL_CLASS_*_RANGE`), so a value
	## the engine would clamp cannot be reachable on the dial that sends it.
	## The three constants above are the fallback for a cdylib without the
	## binding, exactly as `LABEL_CLASSES` is for the specs.
	var table: Dictionary = bridge.label_class_table()
	## The one place the panel can tell an older cdylib from a current one --
	## see `_label_role_binding`'s own declaration for why the tally depends on
	## it and the per-label `Class` row does not.
	_label_role_binding = not table.is_empty()
	var cl0: Dictionary = _label_class_spec(_label_class)
	## **One tooltip per dial, not one shared string.** The shared one said
	## *"Applies to every label of this class, generated or hand-placed"*, and
	## that is true of two of the three: `labels_render_list()` hands every row
	## -- generated and hand-placed alike -- its class's `halo_em`/`tracking_em`,
	## and `map_overlay.gd::_draw_labels` strokes and tracks with them. `size`
	## is the exception: a hand-placed label draws at its own `size`
	## (`_label_font_px`), and this dial is the role's *base*, which reaches one
	## only at creation or through the explicit apply below.
	_label_class_fields = [
		_label_class_dial(fields, "size", "size", _label_range(table, "size_range", LABEL_SIZE_RANGE),
			1.0, float(cl0.get("size", 13.0)), " px",
			"The size the generated pass draws this role at, and the base a NEW hand-placed label of this role is created at. Labels already placed keep their own size until you apply it below. Released, not dragged: letting go re-runs the labelling pass."),
		_label_class_dial(fields, "halo", "halo", _label_range(table, "halo_range", LABEL_HALO_RANGE),
			0.1, float(cl0.get("halo", 1.5)), " px",
			"The outline every label of this role is stroked with, generated or hand-placed -- it is what keeps a name legible over terrain. Released, not dragged: letting go re-runs the labelling pass."),
		_label_class_dial(fields, "tracking", "tracking", _label_range(table, "tracking_range", LABEL_TRACK_RANGE),
			0.01, float(cl0.get("tracking", 0.06)), " em",
			"Letter spacing for every label of this role, generated or hand-placed. Released, not dragged: letting go re-runs the labelling pass."),
	]

	## `hLabColl` / `labCollNote` (`parts.js:387`-`:389`). **Live.** The pass
	## measures every label's box and suppresses one that lands on a label
	## already placed; what it suppresses is counted, not silently dropped, and
	## the summary line below the class list is where the count goes.
	DccWidgets.toggle(fields, "collision culling", _label_cull,
		func(on: bool):
			_label_cull = on
			_regenerate_labels(),
		"On, a label whose box lands on one already placed is suppressed and counted below. Off, every candidate is drawn and names overlap.")
	## Two sentences, and the second one is the one that has to be there.
	##
	## Boxes are ESTIMATED. The engine has no font -- glyph advances belong to
	## the loaded face, which is the seam `cartalith-civ/src/labels.rs`'s header
	## has always drawn -- so a box is `size * (glyphs * mean advance +
	## tracking) `, with the mean advance measured off this shell's own font by
	## `_label_advance_ratio()` and sent with every run. That is a good estimate
	## and it is not a measurement of the actual string, so a name one or two
	## glyphs wider than the mean can still touch its neighbour. Saying so is
	## cheaper than a user discovering it and concluding the toggle is broken.
	DccWidgets.note(fields,
		"Suppression is by rank: within a class the heavier feature keeps its "
		+ "name, and a bigger class wins over a smaller one under it. Labels "
		+ "you placed by hand are never suppressed -- they take space from the "
		+ "pass, not the other way round.\n"
		+ "Boxes are estimated from this font's average glyph width, not "
		+ "measured per name, so an unusually wide name can still touch its "
		+ "neighbour.")

	## -- Role defaults, and the four type fields that are not here -----------
	##
	## **`halo` and `tracking` are NOT among the missing ones**, and this is
	## written here because the pass that built this block was briefed that they
	## were -- that `family`, `weight`, `tracking`, `case` and `halo` all "have
	## no engine behind them", with halo called out as the one that matters.
	## Opened at the symbol: `LabelTypography::set_field()` accepts exactly
	## `size`, `halo` and `tracking`; `labels_generate`'s `typography` option
	## carries all three; `labels_render_list()` resolves them to `halo_em` /
	## `tracking_em` on every row, generated and hand-placed; and
	## `map_overlay.gd::_draw_labels` turns those into `outline_w` and
	## `track_px` and draws them. Both dials are live, both are two rows above
	## this one, and dashing halo "prominently" would have shipped a false
	## reason for the one field that keeps a name legible over terrain.
	##
	## Three are genuinely absent, and the reason is the same one twice over: no
	## field to hold the value, and no renderer that would read one.
	var defaults := DccWidgets.group(sec, "Role defaults", true)
	DccWidgets.note(defaults,
		"These are the role's own defaults for the labels you place by hand. A "
		+ "new label takes them at the moment it is created; labels already on "
		+ "the map keep whatever they have until you press Apply, which says "
		+ "how many it will change. Nothing here rewrites a size you set "
		+ "yourself without being asked. The base size is the size dial above, "
		+ "so the role's generated names and its new hand-placed ones start at "
		+ "the same figure.")
	_label_role_mode = DccWidgets.choice(defaults, "Size mode",
		["Fixed", "Zoom with map"], 0 if _label_role_size_mode.get(_label_class, LABEL_NEW_SIZE_MODE) == "fixed" else 1,
		func(i: int):
			_label_role_size_mode[_label_class] = "fixed" if i == 0 else "zoom"
			_push_generated_size_mode_override()
			_refresh_label_role_controls(),
		"Fixed holds a constant on-screen size as you zoom; Zoom with map grows and shrinks with the terrain. Two things happen when you change this: it becomes the base for any NEW hand-placed label of this role (existing ones keep theirs until you press Apply below), and it takes effect immediately on the generated pass's OWN labels of this role -- no Apply needed for those, since a generated label is redrawn from this role's own settings on every run.")
	## `italic` is a real attribute and is deliberately not a dial: the water
	## row is the only spec that carries it (`parts.js:363`), and
	## `set_field(\"italic\", ...)` returns `None` with a Rust test pinning that
	## it does. So this is a readout of a live value, not a dashed field.
	_label_role_italic = DccTheme.mono_label("", "text_dim", DccTheme.FS_MICRO, 1)
	_label_role_italic.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	defaults.add_child(_label_role_italic)
	_label_role_apply = DccWidgets.action(defaults, "Apply to this role's labels",
		_apply_role_defaults_to_labels)
	DccWidgets.as_command(_label_role_apply, "apply_role_base", "Apply base to this role's labels",
		"Acts on the label role chosen above it in the dock, so it cannot be pinned; it runs from search for that role.")

	## There is no role-level font-family setting to hold: a label's own
	## typography record only carries size/halo/tracking/italic/ink, and the
	## per-label font choice lives on the label's own edit form
	## (`map_overlay.gd::_label_font_for()`), not here.
	## LM-3: a category's font, colour, case and italic live in the Label manager's Style (per world, one resolver in Rust);
	## the two dead rows that stood here are its pointer now. Weight stays dead: no field holds one.
	var to_style := DccWidgets.action(defaults, "Font, colour and case: Label manager",
		func() -> void: app.open_label_manager("style"))
	to_style.tooltip_text = "Opens the Label manager on its Style column, where each label category (and all labels) takes a font, colour, case, size, halo and spacing."
	_dead_text_row(defaults, "Weight",
		"No weight field on LabelTypography or MapLabel, and every loaded face this picker offers has no weight axis to select from.")
	_sync_label_class()


## The mean glyph advance of the font this shell draws with, as a fraction of
## the font size -- the one number `labels::label_cull_rect` cannot work out for
## itself, and the reason its boxes are an estimate rather than a guess.
##
## Measured once and cached: `get_string_size` over a fixed probe string at a
## large size, divided by `size * length`. Large deliberately -- at 12 px the
## per-glyph rounding in the returned width is a percent or two of the answer.
##
## `get_theme_default_font()` is the same call `map_overlay.gd` draws labels
## with, so this measures the face that will actually be on screen. A null font
## (no theme yet) falls back to the engine's own shipped estimate by sending
## nothing.
const LABEL_ADVANCE_PROBE := "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
## Memo for the measured glyph-advance ratio; `0.0` means not measured yet, a positive value is returned as is.
var _label_advance_ratio_cache := 0.0

## Average glyph advance per pixel of font size for the theme's default font,
## measured once from `LABEL_ADVANCE_PROBE` at 64 px (large to keep per-glyph
## rounding negligible) and cached. Returns 0.0 when there is no font yet, which
## callers send as "no estimate" so the engine uses its own shipped one. Never
## cache a failed measurement.
func _label_advance_ratio() -> float:
	if _label_advance_ratio_cache > 0.0:
		return _label_advance_ratio_cache
	var font := get_theme_default_font()
	if font == null:
		return 0.0
	var px := 64
	var w := font.get_string_size(LABEL_ADVANCE_PROBE, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x
	if w <= 0.0:
		return 0.0
	_label_advance_ratio_cache = w / (float(px) * float(LABEL_ADVANCE_PROBE.length()))
	return _label_advance_ratio_cache


## One live class dial. `on_change` writes the spec and repaints the row's own
## `26/2.5 · .28 em` summary; the re-run is deferred to `on_release`.
##
## **The split is the whole reason this is not a plain `slider()` call.** The
## pass sweeps every named feature in the world and, for the Water class, runs a
## connected-component fill over the whole `build_water_bodies` raster
## (`labels::lake_features`). Re-running that on every `value_changed` sample of
## a drag would put an O(gw*gh) pass on a per-frame path.
func _label_class_dial(parent: Control, label_text: String, field: String,
		range_: Vector2, step: float, value: float, unit: String, tip: String) -> Dictionary:
	return DccWidgets.dock_slider(parent, label_text, range_.x, range_.y, step, value, unit,
		func(v: float):
			var spec := _label_class_spec(_label_class)
			if not spec.is_empty():
				spec[field] = v
				_refresh_label_class_row(_label_class)
				_refresh_label_role_controls(),
		tip,
		_regenerate_labels)


## Position of class `id` in `_label_class_specs`; falls back to 2 (settlement,
## the prototype's `CL[2]`) for an unknown id so the picker always has a valid
## selection.
func _label_class_index(id: String) -> int:
	for i in _label_class_specs.size():
		if String((_label_class_specs[i] as Dictionary).get("key", "")) == id:
			return i
	return 2   ## `parts.js:378`'s own fallback -- `CL[2]`, settlement.

## Selects class `id` for the three dials and re-seats the UI on it. Only changes
## the dock's selection; it writes nothing to the engine.
func _set_label_class(id: String) -> void:
	_label_class = id
	_sync_label_class()

## Repaint the class list's ink and re-seat the three dials on the newly
## selected class's current values.
##
## The dials are live now, so `s.value = ...` fires `value_changed` and with it
## the `on_change` above -- which would write the *incoming* class's number onto
## whichever spec `_label_class` names. Since `_label_class` is already the new
## class by the time this runs, that write is a no-op re-assignment of the value
## being seated, not a cross-class leak. It is still worth knowing, which is why
## it is written down rather than defended with a re-entrancy guard nothing else
## in this file uses.
func _sync_label_class() -> void:
	## The dropdown is a second view of `_label_class`, so it follows a row
	## press. Guarded on validity because the panel is rebuilt wholesale.
	if is_instance_valid(_label_class_picker):
		var want := _label_class_index(_label_class)
		if _label_class_picker.selected != want:
			_label_class_picker.selected = want
	var cl := _label_class_spec(_label_class)
	if cl.is_empty():
		return
	for key in _label_class_rows:
		var l: Label = _label_class_rows[key]
		if is_instance_valid(l):
			l.add_theme_color_override("font_color",
				DccTheme.c("accent") if key == _label_class else DccTheme.c("text"))
	## The selected row's presence bar -- the half of the selection that is not
	## a hue. See the `mark` `ColorRect` in `_build_label_classes()`.
	for key in _label_role_rows:
		var parts: Dictionary = _label_role_rows[key]
		var mark: ColorRect = parts.get("mark")
		if mark != null and is_instance_valid(mark):
			mark.color = DccTheme.c("accent") if key == _label_class else Color(0, 0, 0, 0)
	if _label_class_title != null and is_instance_valid(_label_class_title):
		_label_class_title.text = "%s · TYPE" % String(cl.get("label", "")).to_upper()
	if _label_class_fields.size() == 3:
		for pair in [[0, "size"], [1, "halo"], [2, "tracking"]]:
			var d: Dictionary = _label_class_fields[int(pair[0])]
			var s: HSlider = d["slider"]
			if is_instance_valid(s):
				s.value = float(cl.get(String(pair[1]), s.value))
				(d["readout"] as Label).text = (d["format"] as Callable).call(s.value)
	_refresh_label_role_controls()


## Repaint one class row's spec string and drawn count.
func _refresh_label_class_row(key: String) -> void:
	var cells: Dictionary = _label_class_count_cells.get(key, {})
	if cells.is_empty():
		return
	var spec_l: Label = cells["spec"]
	if is_instance_valid(spec_l):
		spec_l.text = _label_spec_text(_label_class_spec(key))
	var count_l: Label = cells["count"]
	if not is_instance_valid(count_l):
		return
	if not _label_gen_ran:
		count_l.text = "--"
		count_l.add_theme_color_override("font_color", DccTheme.c("text_ghost"))
		count_l.tooltip_text = "The labelling pass has not run over this world yet. Generate or open a world, or move a dial, and this becomes a count."
		return
	var c: Dictionary = _label_class_counts.get(key, {})
	var drawn := int(c.get("drawn", 0))
	var available := int(c.get("available", 0))
	count_l.text = "%d" % drawn
	count_l.add_theme_color_override("font_color",
		DccTheme.c("text") if drawn > 0 else DccTheme.c("text_ghost"))
	## Zero drawn is a real answer and the tooltip has to say which kind it is:
	## a world with no lakes over the floor and a world whose lakes were all
	## capped away are different situations.
	if available == 0:
		_set_label_row_tip(cells, "Nothing in this world to label at this class.")
	elif drawn < available:
		_set_label_row_tip(cells, "%d drawn of %d available; %d over the cap." % [drawn, available, available - drawn])
	else:
		_set_label_row_tip(cells, "%d drawn, every candidate this class found." % drawn)


## The count column's own explanation, written onto the **row button** rather
## than onto the count `Label`.
##
## The label is `MOUSE_FILTER_IGNORE` now, because a cell left on the `Control`
## default of `STOP` is still hit-tested inside its ignoring parent and would
## swallow the press over its own 44 px -- a dead strip in the middle of the
## control that selects the role. So the tooltip moves up one level, where it
## still answers a hover anywhere on the row, and the row's "press to select"
## sentence is appended to it rather than replacing it.
static func _set_label_row_tip(cells: Dictionary, why: String) -> void:
	var btn: Button = cells.get("btn")
	if btn != null and is_instance_valid(btn):
		btn.tooltip_text = why + "\nPress this row to edit the role."


## One hand-placed label's role key, resolved the same way the per-label
## `Class` row resolves it: `label_class_of()` answers `""` both for an
## out-of-range index and on a cdylib without the binding, and the design's own
## fallback for an unmatched class is settlement (`parts.js:378`'s `CL[2]`, and
## `MapLabel::class`'s own default).
func _label_role_of(index: int) -> String:
	var key := String(bridge.label_class_of(index))
	return key if not key.is_empty() else "settlement"


## Walk `label_list()` and tally the hand-placed labels per role.
##
## `label_list()` carries no class -- `label_dict()` is nine fields and class is
## not one of them, deliberately (`label_class_of`'s own doc comment says why it
## is a separate call) -- so this is one `label_class_of()` per label. That is
## why it runs on create/delete/reclass/world-change and on a dial's *release*,
## and never from a drag sample.
##
## `matching` is a **comparison, not a binding**: how many of the role's labels
## currently sit at the role's base size and mode. Nothing holds them there and
## nothing will move them without the Apply button.
func _label_role_recount() -> void:
	_label_role_tally.clear()
	for entry in _label_class_specs:
		_label_role_tally[String((entry as Dictionary).get("key", ""))] = {"placed": 0, "matching": 0}
	if _label_role_binding:
		for entry in bridge.label_list():
			var d: Dictionary = entry
			var key := _label_role_of(int(d.get("index", -1)))
			if not _label_role_tally.has(key):
				_label_role_tally[key] = {"placed": 0, "matching": 0}
			var t: Dictionary = _label_role_tally[key]
			t["placed"] = int(t["placed"]) + 1
			if _label_matches_role(d, key):
				t["matching"] = int(t["matching"]) + 1
	for key in _label_class_count_cells:
		var cells: Dictionary = _label_class_count_cells[key]
		var placed_l: Label = cells.get("placed")
		if placed_l == null or not is_instance_valid(placed_l):
			continue
		if not _label_role_binding:
			## Not "0". A cdylib without `label_class_of` reports no class for
			## any label, and filing all of them under Settlement would be a
			## fabricated attribution rather than a missing one.
			placed_l.text = "--"
			placed_l.add_theme_color_override("font_color", DccTheme.c("text_ghost"))
			continue
		var n := int((_label_role_tally[key] as Dictionary)["placed"])
		placed_l.text = "%d" % n
		placed_l.add_theme_color_override("font_color",
			DccTheme.c("text") if n > 0 else DccTheme.c("text_ghost"))
	_refresh_label_role_controls()


## Does this label sit at its role's base?
##
## Both halves, not just the size: a label at the base size in the other size
## mode is not following the role, and calling it "matching" would be a false
## green in the one place the panel promises to show the difference.
func _label_matches_role(lb: Dictionary, key: String) -> bool:
	var spec := _label_class_spec(key)
	if spec.is_empty():
		return false
	var base := float(spec.get("size", LABEL_NEW_SIZE))
	var mode := String(_label_role_size_mode.get(key, LABEL_NEW_SIZE_MODE))
	return is_equal_approx(float(lb.get("size", -1.0)), base) \
		and String(lb.get("size_mode", "")) == mode


## The cheap half: everything that reads the *selected* role's own state, with
## no walk over the labels. Safe from a drag sample; `_label_role_recount()` is
## not.
func _refresh_label_role_controls() -> void:
	var spec := _label_class_spec(_label_class)
	var name_s := String(spec.get("label", _label_class))
	var base := float(spec.get("size", LABEL_NEW_SIZE))
	var mode := String(_label_role_size_mode.get(_label_class, LABEL_NEW_SIZE_MODE))
	if _label_role_mode != null and is_instance_valid(_label_role_mode):
		_label_role_mode.selected = 0 if mode == "fixed" else 1
	if _label_role_italic != null and is_instance_valid(_label_role_italic):
		var italic := bool(spec.get("italic", false))
		_label_role_italic.text = "italic: %s — set by the class spec, not editable" \
			% ("on" if italic else "off")
	var t: Dictionary = _label_role_tally.get(_label_class, {})
	var placed := int(t.get("placed", 0))
	var matching := int(t.get("matching", 0))
	if _label_role_line != null and is_instance_valid(_label_role_line):
		if not _label_role_binding:
			_label_role_line.text = "This build cannot report which role a placed label is in."
		elif placed == 0:
			_label_role_line.text = "No labels placed in %s yet." % name_s
		else:
			_label_role_line.text = "%d placed in %s · %d already at the base (%d px, %s)" \
				% [placed, name_s, matching, int(round(base)), mode]
	if _label_role_apply == null or not is_instance_valid(_label_role_apply):
		return
	var changeable := placed - matching
	_label_role_apply.text = "Apply base to %s (%d)" % [name_s, changeable]
	_label_role_apply.disabled = changeable <= 0 or not _label_role_binding
	if not _label_role_binding:
		_label_role_apply.tooltip_text = "This version of Cartalith cannot say which role a placed label is in, so there is nothing to apply to."
	elif placed == 0:
		_label_role_apply.tooltip_text = "No labels are in this role yet. New ones take the base as they are created."
	elif changeable <= 0:
		_label_role_apply.tooltip_text = "All %d %s labels are already at %d px, %s." % [placed, name_s, int(round(base)), mode]
	else:
		_label_role_apply.tooltip_text = "Overwrites size and size mode on %d of the %d %s labels, setting them to %d px, %s. The other %d are already there. This is the only thing that changes a size you set yourself." \
			% [changeable, placed, name_s, int(round(base)), mode, matching]


## Overwrite `size` and `size_mode` on every hand-placed label of the selected
## role. The one destructive route the role defaults have, and it is behind a
## button that states the count and the values before it runs.
func _apply_role_defaults_to_labels() -> void:
	if not _label_role_binding:
		return
	var spec := _label_class_spec(_label_class)
	if spec.is_empty():
		return
	var base := float(spec.get("size", LABEL_NEW_SIZE))
	var mode := String(_label_role_size_mode.get(_label_class, LABEL_NEW_SIZE_MODE))
	for entry in bridge.label_list():
		var d: Dictionary = entry
		var idx := int(d.get("index", -1))
		if idx < 0 or _label_role_of(idx) != _label_class:
			continue
		bridge.label_set(idx, {"size": base, "size_mode": mode})
	app.viewport.refresh_annotations()
	_update_label_handles_overlay()
	_rebuild_label_panel()


## One role-level type field the engine has nowhere to put. A row with an em
## dash where the control would be, its reason on the row, dimmed the same way
## `_dead_slider()` dims an inert dial.
##
## A dash rather than a plausible default: `MISTAKES.md`'s first rule is never
## to encode "no value" as a value, and a family box reading `Georgia` would
## name a family the renderer never asks for.
func _dead_text_row(parent: Control, label_text: String, why: String) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if DccTheme.is_tablet() else 24
	row.tooltip_text = why
	var fs := DccTheme.role_px("fs_prose") if DccTheme.is_tablet() else DccTheme.FS_SMALL
	var l := DccTheme.label(label_text, "text_secondary", fs)
	l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS  ## an ellipsis, not a hard cut (OUTSTANDING "Dock labels", 2026-11-23)
	l.tooltip_text = l.text
	l.mouse_filter = Control.MOUSE_FILTER_PASS
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	row.add_child(l)
	row.add_child(DccTheme.spacer())
	var dash := DccTheme.mono_label("--", "text_ghost",
		DccTheme.role_px("fs_readout") if DccTheme.is_tablet() else DccTheme.FS_SMALL)
	dash.custom_minimum_size.x = DccWidgets.ROW_VALUE_W
	dash.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	row.add_child(dash)
	parent.add_child(row)
	_mark_inert(row)
	return row


## Push the five specs to the engine, run the pass, and repaint what it said.
##
## Called from `_on_world_changed` (the world's features have all been replaced)
## and from any class dial's release. Never from a drag sample -- see
## `_label_class_dial`.
## Drops the generated label run and leaves hand-placed labels alone (`bridge.labels_clear_generated`), then brings every
## readout of that run back to "never generated": the class counts, the summary line and the Ruling AZ cue, which then
## offers Generate labels. **For New World's Auto-populate with Names off** (`auto_populate.gd`, owner report 2026-11-13):
## the shell runs the labelling pass on every `generation_finished`, so a Create with Names off had labels anyway.
## Not an edit: the next `generation_finished` or Generate labels press runs the pass again, exactly as for any world.
func clear_generated_labels() -> void:
	if not bridge.labels_clear_generated():
		return
	_label_class_counts.clear()
	_label_gen_ran = false
	for key in _label_class_count_cells:
		_refresh_label_class_row(String(key))
	if _label_class_summary != null and is_instance_valid(_label_class_summary):
		_label_class_summary.text = "No generated labels."
	_label_role_recount()
	_label_terrain_stale = false
	_refresh_label_gen_cue()
	app.viewport.refresh_annotations()

## The map area, in px, whose fit of the world the label cull assumes. A labelled judgement, not a measurement of any one
## device: about the map area the desktop and tablet shells give a world with both docks open (996 px wide at 1700x1000
## tablet, measured 2026-11-23); the height only matters for a grid taller than 0.6 of its width.
const LABEL_CULL_REF_PX := Vector2(1000.0, 600.0)

## Pixels per grid cell of the world fitted into `LABEL_CULL_REF_PX` -- `map_overlay.gd::_displayed_rect()`'s own rule
## (`min(width / gw, height / gh)`) on a fixed frame instead of the live control. `0.0` with no world, which the caller
## sends as "no estimate" (the engine then keeps its last value).
func _label_cull_ppc() -> float:
	var g: Vector2i = bridge.grid_size()
	if g.x <= 0 or g.y <= 0:
		return 0.0
	return minf(LABEL_CULL_REF_PX.x / float(g.x), LABEL_CULL_REF_PX.y / float(g.y))

## Asks the engine to generate the map labels with the user's typography per class and the collision-cull settings.
## `px_per_cell` is the fit of a FIXED reference frame, so one seed gives one label list on every window size and form;
## the on-screen hit tests read the live fit instead. It also tells the overlay the same cull toggle for its runtime
## half, then records the per-class counts.
func _regenerate_labels() -> void:
	var typography := {}
	for entry in _label_class_specs:
		var d: Dictionary = entry
		typography[String(d.get("key", ""))] = {
			"size": float(d.get("size", 0.0)),
			"halo": float(d.get("halo", 0.0)),
			"tracking": float(d.get("tracking", 0.0)),
		}
	## **`cull` was not being sent**, so the `collision culling` toggle moved a
	## variable and nothing else: `labels_generate`'s own three-state fold reads
	## an absent `cull` key as "keep whatever the last run used", and the last
	## run was always `LabelBridge::new`'s on-by-default. The toggle read as
	## live, was not, and neither was the font measurement --
	## `_label_advance_ratio()` was written, documented three lines above as
	## "sent with every run", and called from nowhere. Both fixed here, in the
	## one call that was always meant to carry them.
	## `px_per_cell` sizes the cull boxes (the engine boxes `map_overlay.gd::_label_font_px`'s clamped font from it). It was the
	## live map area's fit, so the same seed gave a different label list in a window of another size, or with the docks in
	## another state (measured 2026-11-23, tablet 1700x1000: map area 996 px -> 659 px moved 27 labels to 29, 3 of the 27 gone,
	## 5 new; the OUTSTANDING row "two Creates of one seed differ"). A seed must name one world, so it is the fit of a FIXED
	## reference frame now (`_label_cull_ppc()`), the same on every form. The on-screen hit-test and handles still read the
	## live fit (`label_px_per_cell()`): they size boxes for what is drawn, not for what is generated.
	var cull := {"on": _label_cull, "advance_ratio": _label_advance_ratio()}
	var ppc := _label_cull_ppc()
	if ppc > 0.0:
		cull["px_per_cell"] = ppc
	var res: Dictionary = bridge.labels_generate({
		"typography": typography,
		"cull": cull,
	})
	## The runtime half of collision culling (`map_overlay.gd::_ensure_live_label_cull`): the list above is view-independent, the
	## live fit and zoom are only known to the overlay, so the same toggle drives both.
	if app.viewport != null and app.viewport.overlay != null:
		app.viewport.overlay.set_label_live_cull(_label_cull)
	_label_class_counts.clear()
	_label_gen_ran = bool(res.get("ok", false))
	for entry in res.get("classes", []):
		var c: Dictionary = entry
		_label_class_counts[String(c.get("key", ""))] = c
	for key in _label_class_count_cells:
		_refresh_label_class_row(String(key))
	if _label_class_summary != null and is_instance_valid(_label_class_summary):
		if not _label_gen_ran:
			## The engine's own sentence, not a rewrite of it -- it names the
			## precondition, and paraphrasing it here would be a second copy to
			## drift.
			_label_class_summary.text = String(res.get("reason", ""))
		else:
			var total := int(res.get("total", 0))
			var suppressed := 0
			for key2 in _label_class_counts:
				suppressed += int((_label_class_counts[key2] as Dictionary).get("suppressed", 0))
			_label_class_summary.text = "%d drawn · %d culled · %d ms" % [
				total, suppressed, int(res.get("elapsed_ms", 0))]
	## The hand-placed half of the same two-column row, and the reason it is
	## here rather than on the dial's `on_change`: this is the release path, and
	## a recount is one `label_class_of()` per label. A `size` dial that has just
	## moved has also just moved how many labels still match the base, so the
	## second column and the tally line go stale on exactly this event.
	_label_role_recount()
	## Ruling AZ: this run is current now, whatever it found -- clear the
	## staleness flag `sculpt_draft_changed` sets, on the same call that just
	## re-read the terrain.
	_label_terrain_stale = false
	_refresh_label_gen_cue()
	app.viewport.refresh_annotations()
	## F3: the changed-labels list reads the run that just finished, so it is redrawn from here (a loaded world's saved
	## edits only become visible once the pass has run).
	_rebuild_label_panel()


## Ruling AZ's cue, refreshed after every `_regenerate_labels()` and after
## every `sculpt_draft_changed`. Three states, in the order checked:
##
## 1. No world -- hidden. `_label_class_summary` already carries the engine's
##    own refusal sentence, and a Generate button would have nothing to run
##    against.
## 2. Never generated for this world (`not _label_gen_ran`) -- shown, plain
##    words, no code names (Ruling AQ).
## 3. Generated, but a sculpt committed since (`_label_terrain_stale`) --
##    shown, a different sentence: this run is not wrong, it is old.
##
## Otherwise hidden -- a legitimately-empty run (`ok: true`, every class at
## zero) says so in `_label_class_summary`'s own "0 drawn" line, which is a
## fact about this world, not a call to action.
func _refresh_label_gen_cue() -> void:
	if _label_gen_cue == null or not is_instance_valid(_label_gen_cue):
		return
	if not bridge.has_world:
		_label_gen_cue.visible = false
		return
	if not _label_gen_ran:
		_label_gen_cue_note.text = "Labels haven't been generated for this world yet."
		_label_gen_cue.visible = true
	elif _label_terrain_stale:
		_label_gen_cue_note.text = "The terrain has changed since labels were last generated."
		_label_gen_cue.visible = true
	else:
		_label_gen_cue.visible = false


## The four placement families -- **read from the engine now, not transcribed.**
##
## This used to be `parts.js:364`'s `FAM` table copied in by hand, above a
## comment stating why it could not be wired: *"SEA MARKS has no counterpart in
## the engine's three families at all. Mapping one onto the other would be
## inventing a correspondence the design does not state."* Owner ruling
## 2026-09-02 answered that by building the missing family rather than the
## mapping (`cartalith_assets::slots::Family::SeaMark`,
## `PACK_SEAMARK_SLOTS`), so the design's four placement families are now four
## real engine families and `bridge.icon_placement_families()` is the table.
##
## The two lists still answer different questions and are still not reconciled:
## `ICON_FAMILIES` above is the *arming* vocabulary the Icon tool stamps from,
## indexed positionally by `icon_bridge::resolve_variant`; this one is the
## *placement* vocabulary a generated pass runs over. TREES is the clearest
## case -- it is the five `tree_*` slots, not the whole `icons` art family that
## also holds mountains and boulders.
##
## The design's own `[filled, total]` pairs are gone with the transcription,
## and deliberately: they described the design's art, `filled` was never a
## measurement of anything in this project, and the engine now answers both
## halves for the pack actually loaded.
var _icon_placement_rows: Array = []

## `parts.js:398`'s `ICOD()` defaults and `:391`-`:392`'s inverse maps:
## `scale` is `0.5+p*1.5` so 0.50-2.00, `spacing` is `p*40` so 0-40 px.
const ICON_SCALE_RANGE := Vector2(0.5, 2.0)
## Min-spacing slider domain in cells, 0-40, from the prototype's `p*40` map per the block above.
const ICON_SPACING_RANGE := Vector2(0.0, 40.0)

## The family chip selected for Automatic placement (an id such as `"PLACES"`); sent as `family` with the generate options. Default is the design's, intent beyond that unverified.
var _icon_placement_family := "PLACES"
var _icon_family_chips: Dictionary = {}   ## id -> Button
## The slot-coverage line under the family chips, refreshed in `_sync_icon_placement()`.
var _icon_slot_line: Label
## The result summary Label of the placement section; shows `res["reason"]` on a refusal.
var _icon_gen_summary: Label
## Automatic placement icon scale, default 1.0, sent as `scale`; slider domain `ICON_SCALE_RANGE`.
var _icon_gen_scale := 1.0
## Automatic placement minimum spacing in cells, default 14.0 (no source found for the default at this line), sent as `min_spacing`.
var _icon_gen_spacing := 14.0
## Automatic placement toggle "avoid label boxes", default on, sent as `avoid_labels`.
var _icon_gen_avoid_labels := true
## Automatic placement toggle "enforce min spacing", default on, sent as `enforce_spacing`.
var _icon_gen_enforce_spacing := true
## Automatic placement toggle "snap sea marks to coast", default off, sent as `snap_coast`.
var _icon_gen_snap_coast := false

## Builds the "Automatic placement" section: the family chips, the slot-coverage
## line, the scale and spacing sliders, the avoid-labels / enforce-spacing /
## snap-to-coast switches and the Run button. When the cdylib lacks
## `icon_placement_families` the controls are drawn inert and say why, instead of
## falling back to design figures nobody can check.
func _build_icon_placement(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Automatic placement")
	_icon_placement_rows = bridge.icon_placement_families()
	if _icon_placement_rows.is_empty():
		## An older cdylib. Say which half is missing rather than falling back
		## to the design figures this block used to print: a number nobody can
		## check is worse than no number.
		DccWidgets.note(sec,
			"Generated icon placement is not available in this version of Cartalith, "
			+ "so the controls below are "
			+ "drawn inert. Rebuild the extension to use it.")
	else:
		DccWidgets.note(sec,
			"Places a whole family at once: the engine picks the cells, then "
			+ "thins what it picked against the rules below. Each family draws "
			+ "from its own source -- PLACES from the settlements, TREES from "
			+ "the biome scatter rules, SEA MARKS from a sweep of the water, "
			+ "pin from the landmarks -- so a family with no source in this "
			+ "world places nothing and says so. Generated icons join the same "
			+ "list hand-placed ones are in: select, resize and delete them the "
			+ "same way, and Clear all removes both. Running it twice over one "
			+ "world places nothing the second time.")

	var fam := DccWidgets.group(sec, "Family", true)
	## Tablet: a wrapping flow instead of one line. Four chips (PLACES, TREES, SEA MARKS,
	## POI) are 321 px on one line, wider than the 320 px landscape dock
	## (`DccTheme.W_DOCK_TABLET`) can hold once its margins are taken. The chips are the
	## same buttons either way, so `_icon_family_chips` and the highlight are unchanged;
	## desktop and phone keep the `HBoxContainer`.
	var chips: Container
	if DccTheme.is_tablet():
		chips = HFlowContainer.new()
		chips.add_theme_constant_override("h_separation", 4)
		chips.add_theme_constant_override("v_separation", 4)
	else:
		chips = HBoxContainer.new()
		chips.add_theme_constant_override("separation", 4)
	fam.add_child(chips)
	for entry in _icon_placement_rows:
		var f: Dictionary = entry
		var id := String(f.get("key", ""))
		var b := DccWidgets.segment(chips, id, func(): _set_icon_placement_family(id))
		b.tooltip_text = "Place the %s family. Draws from the %s asset family." % [id, String(f.get("family", ""))]
		_icon_family_chips[id] = b
	if _icon_placement_rows.is_empty():
		_mark_inert(chips)

	## `icoSlotLine` (`parts.js:390`), rewritten against the engine's own answer.
	## `slots` is the family's frozen vocabulary size and `filled` is how many of
	## those the loaded pack has art for -- both measured, where the design's
	## `[filled, total]` pair described the design's own art and had to be
	## labelled "(design figures)" because nothing here could check it.
	_icon_slot_line = DccTheme.mono_label("", "text_dim", DccTheme.FS_MICRO)
	_icon_slot_line.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	fam.add_child(_icon_slot_line)

	if _icon_placement_rows.is_empty():
		_dead_slider(fam, "icon scale", ICON_SCALE_RANGE, 0.01, _icon_gen_scale, "×")
		_dead_slider(fam, "min spacing", ICON_SPACING_RANGE, 1.0, _icon_gen_spacing, " cells")
	else:
		DccWidgets.dock_slider(fam, "icon scale", ICON_SCALE_RANGE.x, ICON_SCALE_RANGE.y, 0.01,
			_icon_gen_scale, "×", func(v: float): _icon_gen_scale = v,
			"Per-instance size of every icon this pass places, clamped to the same bounds a hand-placed icon uses.")
		## **Cells, not pixels.** `parts.js:392`'s inverse map is `p*40` with no
		## unit stated; the engine measures spacing in grid cells, because that
		## is the frame an icon's own x/y and its box are in and it is the only
		## one that does not change under zoom.
		DccWidgets.dock_slider(fam, "min spacing", ICON_SPACING_RANGE.x, ICON_SPACING_RANGE.y, 1.0,
			_icon_gen_spacing, " cells", func(v: float): _icon_gen_spacing = v,
			"Minimum centre-to-centre separation, in grid cells. Only applied while `enforce min spacing` is on; icons never overlap each other's glyph regardless.")

	## `icoRules` (`parts.js:393`), all three, in the design's order and with its
	## own wording. `snapCoast` starts off; the other two start on
	## (`parts.js:398`). All three are live now.
	var rules := DccWidgets.group(sec, "Placement rules", true)
	var rule_specs: Array = [
		["avoid label boxes", _icon_gen_avoid_labels,
			"On, an icon whose glyph lands on a label's box is suppressed and counted. Measured with the same culler the labelling pass uses, against every label on the map, generated or hand-placed.",
			func(on: bool): _icon_gen_avoid_labels = on],
		["enforce min spacing", _icon_gen_enforce_spacing,
			"On, the run is thinned to the minimum spacing above. Off, icons are still kept from overlapping each other's own glyph -- what this adds is the slider.",
			func(on: bool): _icon_gen_enforce_spacing = on],
		["snap sea marks to coast", _icon_gen_snap_coast,
			"On, every SEA MARKS glyph is pulled to the nearest coast cell -- water with land against it -- and one with no coast in reach is dropped rather than left in open sea. Applies to SEA MARKS only; the other three families are never moved.",
			func(on: bool): _icon_gen_snap_coast = on],
	]
	for r in rule_specs:
		var cb := DccWidgets.toggle(rules, String(r[0]), bool(r[1]), r[3] as Callable, String(r[2]))
		cb.tooltip_text = String(r[2])
		if _icon_placement_rows.is_empty():
			cb.disabled = true
			_mark_inert(cb.get_parent() as Control)

	var run := DccWidgets.action(sec, "Place this family", _run_icon_placement)
	DccWidgets.as_command(run, "place_this_family", "Place this family",
		"Places the icon family chosen above it in the dock, so it cannot be pinned; it runs from search for that family.")
	run.disabled = _icon_placement_rows.is_empty()

	## Where every counter the pass returns goes. Four rejection reasons, and
	## they are disjoint -- a candidate is charged to exactly one -- so a run
	## that placed nothing still says which wall it hit.
	_icon_gen_summary = DccTheme.mono_label("", "text_dim", DccTheme.FS_MICRO)
	_icon_gen_summary.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	sec.add_child(_icon_gen_summary)

	_sync_icon_placement()

## Re-read the engine's family table and repaint the slot line from it.
##
## Only the *numbers* move: which four families exist is a design table that
## does not change during a session, so the chips are not rebuilt (rebuilding
## them would drop the user's selection on every generate()).
func _refresh_icon_placement_rows() -> void:
	var rows: Array = bridge.icon_placement_families()
	if rows.is_empty():
		return
	_icon_placement_rows = rows
	_sync_icon_placement()

## Selects the placement family `id` (PLACES, TREES, SEA MARKS, POI) and
## refreshes the chip highlight and slot line. Changes only the dock's state.
func _set_icon_placement_family(id: String) -> void:
	_icon_placement_family = id
	_sync_icon_placement()

## Run the pass and report every counter it returned.
func _run_icon_placement() -> void:
	var res: Dictionary = bridge.icon_generate({
		"family": _icon_placement_family,
		"scale": _icon_gen_scale,
		"min_spacing": _icon_gen_spacing,
		"avoid_labels": _icon_gen_avoid_labels,
		"enforce_spacing": _icon_gen_enforce_spacing,
		"snap_coast": _icon_gen_snap_coast,
	})
	if _icon_gen_summary != null and is_instance_valid(_icon_gen_summary):
		if not bool(res.get("ok", false)):
			## The engine's own sentence, not a rewrite of it -- same rule
			## `_regenerate_labels` follows for the same reason.
			_icon_gen_summary.text = String(res.get("reason", ""))
		else:
			var parts: Array[String] = ["%d placed" % int(res.get("placed", 0))]
			for pair in [["culled_spacing", "spaced out"], ["culled_label", "on a label"],
					["off_coast", "no coast"], ["unknown_slot", "wrong family"]]:
				var n := int(res.get(String(pair[0]), 0))
				if n > 0:
					parts.append("%d %s" % [n, String(pair[1])])
			if int(res.get("snapped", 0)) > 0:
				parts.append("%d snapped" % int(res.get("snapped", 0)))
			parts.append("%d ms" % int(res.get("elapsed_ms", 0)))
			_icon_gen_summary.text = " · ".join(parts)
	_rebuild_icon_panel()
	app.viewport.refresh_annotations()

## Re-seats the family chips' highlight and rewrites the slot line from the
## engine's `filled` and `slots` counts for the selected family. Never invents a
## count: with no pack art loaded it says every slot draws its procedural glyph.
func _sync_icon_placement() -> void:
	for id in _icon_family_chips:
		DccWidgets.set_segment_on(_icon_family_chips[id], id == _icon_placement_family)
	for entry in _icon_placement_rows:
		var f: Dictionary = entry
		if String(f.get("key", "")) == _icon_placement_family and _icon_slot_line != null:
			var filled := int(f.get("filled", 0))
			var slots := int(f.get("slots", 0))
			if filled == 0:
				_icon_slot_line.text = "%d slots · no pack art loaded, every slot draws its procedural glyph" % slots
			else:
				_icon_slot_line.text = "%d of %d slots carry pack art · unfilled slots fall back to the procedural glyph" \
					% [filled, slots]


## **Make an inert control LOOK inert.**
##
## `disabled = true` / `editable = false` stops a control moving; it does not
## reliably say so. Godot draws a disabled `CheckBox` with its `checked` icon at
## full strength and a `chip()` with `set_segment_on()`'s accent border still
## painted, so the first screenshot of these two panels showed an accent-filled
## "collision culling" box and a lit PLACES chip that a user would reasonably try
## to press. The tooltip carries the reason, but a tooltip is only found by
## someone who already suspects something is wrong.
##
## A `modulate` on the whole row is the cheapest signal that covers every control
## type at once -- label, box, chip, slider grip -- and it composes with the
## `text_ghost` readout `_dead_slider()` already sets rather than fighting it.
## `.55` is the same ratio `DccTheme`'s own `text_ghost`/`text` pair sits at
## against `panel`, so a dimmed row lands where a disclosed-gap note already
## does instead of at a new, fourth ink level.
const INERT_DIM := 0.55

## Dims a control row to `INERT_DIM` to mark it as a disclosed-gap control; null- and freed-safe. Static, touches only the node's `modulate`.
static func _mark_inert(node: Control) -> void:
	if node != null and is_instance_valid(node):
		node.modulate = Color(1.0, 1.0, 1.0, INERT_DIM)

## One dial the design specifies and the engine cannot serve: drawn at its
## design default, with its design range, and inert.
##
## `editable = false` rather than omitting the slider, and rather than a plain
## readout: the range is part of what the design states (a 0-4 px halo is a
## different claim from a 0-40 px one), and only a real `HSlider` shows it. The
## `tooltip` is the same string on the row and the grip so a hover anywhere over
## it answers the question.
func _dead_slider(parent: Control, label_text: String, range_: Vector2, step: float,
		value: float, unit: String) -> Dictionary:
	var why := "Not bound -- see the note at the top of this section. Drawn at the design's own default and range."
	var d := DccWidgets.dock_slider(parent, label_text, range_.x, range_.y, step, value, unit,
		func(_v: float): pass, why)
	var s: HSlider = d["slider"]
	s.editable = false
	s.tooltip_text = why
	## `text_ghost` is what every other disclosed-gap readout in this shell uses
	## (`_set_clear_state`'s disabled button, `Workspace._not_built`'s note), so
	## an inert value reads the same way here as it does there.
	(d["readout"] as Label).add_theme_color_override("font_color", DccTheme.c("text_ghost"))
	_mark_inert(d["row"])
	return d

## Builds the "Region labels" section (`#carLabelList`): the placed-label list
## body, the Clear-all button and the edit-session body. Rows are drawn by
## `_rebuild_label_panel`. Named "Region labels" after the reference's own
## vocabulary (GUI_GAP_REGISTER CA-13).
func _build_label_panel(parent: Control) -> void:
	## `#carLabelList` (`DCC_SHELL_SPEC.md` §4.5.5).
	##
	## **"Region labels", not "Placed labels"** (`GUI_GAP_REGISTER.md` CA-13,
	## owner report 2026-08-24: "it isn't possible to drop a name for a region
	## on the map as in the HTML version"). It always was possible -- arm Label
	## in TOOLS, click empty ground, type the name -- and a live drive confirmed
	## the whole path works, handles and all. What was missing was any word
	## anywhere that connected this section to the thing the owner was looking
	## for. The reference calls them region labels in every place it names them
	## (`FUNCTION_INDEX.md`: `_civPopulateLabelEditor` "Build the region-label
	## editor", `_civRenderLabelList`, `clearLabels` "Clear region labels"), so
	## this is the reference's own vocabulary, not a new coinage.
	var sec := DccWidgets.section(parent, "Region labels")
	_label_list_body = VBoxContainer.new()
	_label_list_body.add_theme_constant_override("separation", 2)
	sec.add_child(_label_list_body)
	_label_clear_btn = DccWidgets.action(sec, "Clear all labels", func():
		bridge.label_clear_all()
		app.viewport.refresh_annotations()
		app.viewport.tool_overlay.set_handles([])
		_rebuild_label_panel())
	DccWidgets.as_command(_label_clear_btn, "clear_all_labels", "Clear all labels")
	sec.add_child(DccTheme.rule())
	_label_edit_body = VBoxContainer.new()
	_label_edit_body.add_theme_constant_override("separation", 2)
	sec.add_child(_label_edit_body)


## Redraws the placed-label rows from `bridge.label_list()` with each row's
## selection, role and base state, and updates the Clear-all button's count and
## enabled state. A no-op before the panel is built. Call after anything that
## adds, removes, edits or selects a label.
func _rebuild_label_panel() -> void:
	if _label_list_body == null:
		return
	for child in _label_list_body.get_children():
		_label_list_body.remove_child(child)
		child.queue_free()
	var list: Array = bridge.label_list()
	_set_clear_state(_label_clear_btn, "labels", list.size(),
		"No region labels placed yet -- arm Label (L) in TOOLS above and click "
		+ "empty ground. There is nothing to clear.")
	if list.is_empty():
		## An empty state that says how to leave it, the same way Logistics'
		## own "No committed routes yet -- draw one with the Route tool above"
		## does (`infrastructure_workspace.gd`). "none placed" was true and
		## useless: it named the absence without naming the tool that ends it.
		DccWidgets.note(_label_list_body,
			"None yet -- arm Label (L) in TOOLS above, then click empty ground " +
			"and type the region's name. Drag its handles to size, rotate and " +
			"arc it.")
	for entry in list:
		var d: Dictionary = entry
		var idx: int = int(d.get("index", -1))
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)
		var name_text: String = String(d.get("text", ""))
		var l := DccTheme.mono_label(name_text if not name_text.is_empty() else "(untitled)", "text_dim", DccTheme.FS_SMALL)
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS  ## an ellipsis, not a hard cut (OUTSTANDING "Dock labels", 2026-11-23)
		l.tooltip_text = l.text
		l.mouse_filter = Control.MOUSE_FILTER_PASS
		## `selected` is membership of the selection set and `primary` is the
		## one carrying the edit session -- at one selected label they are the
		## same bool and this reads exactly as it always did.
		if bool(d.get("selected", false)):
			l.add_theme_color_override("font_color",
				DccTheme.c("accent" if bool(d.get("primary", true)) else "text"))
		row.add_child(l)
		## **Which role this label is in, and whether it is still at that role's
		## base.** The half of the role-defaults decision that shows on screen:
		## a default that can be applied but never applies itself is only honest
		## if the list says which labels took it and which are carrying their own
		## value. The word is *base*, not *following* -- nothing binds a label to
		## its role, and this is a comparison made when the list is rebuilt.
		##
		## `MOUSE_FILTER_STOP` because a `Label` ignores the mouse by default
		## and would never show the tooltip that carries the distinction.
		if _label_role_binding:
			var role_key := _label_role_of(idx)
			var role_name := String(_label_class_spec(role_key).get("label", role_key)).to_lower()
			var at_base := _label_matches_role(d, role_key)
			var cell := DccTheme.mono_label(
				"%s · %s" % [role_name, "base" if at_base else ("%dpx" % int(round(float(d.get("size", 0.0)))))],
				"text_ghost" if at_base else "text_dim", DccTheme.FS_MICRO)
			cell.mouse_filter = Control.MOUSE_FILTER_STOP
			cell.tooltip_text = ("At this role's base size and mode. Nothing holds it there -- change its size below and it keeps the new one." if at_base
				else "Carries its own size or size mode, not the role's base. Apply the role's defaults from Label classes above to bring it back.")
			row.add_child(cell)
		## **Both axes, and the tablet floor is authored here rather than left to
		## a fitter.** Measured at 1600x1000 `--force-touch` before this line
		## existed: `edit` laid **44 x 29** and `×` laid **27 x 29** against a
		## 44 px floor -- one height defect and one that misses on *both* axes,
		## which is `MISTAKES.md`'s own "a floor applies to the TARGET, not to
		## its taller axis" in the flesh.
		##
		## Neither fitter reaches them. `tablet_fit()` floors height only and
		## runs once, from `register_workspace()`'s deferred pass over the panel;
		## these rows are built later, by `_rebuild_label_panel()`, so at tablet
		## density they were reached by nothing at all. `phone_fit()` does reach
		## them -- it re-runs on `node_added` under a dock and floors both axes
		## -- so the phone was never affected and the authored figures below are
		## deliberately left as the pre-scaled desktop pair for it to multiply.
		var tap := float(DccTheme.role_px("btn_min_h")) if DccTheme.is_tablet() else 0.0
		var sel := Button.new()
		sel.text = "edit"
		sel.tooltip_text = "Select for editing"
		sel.focus_mode = Control.FOCUS_NONE
		sel.custom_minimum_size = Vector2(maxf(34.0, tap), maxf(20.0, tap))
		sel.pressed.connect(func():
			bridge.label_select(idx)
			app.set_tool_options(_build_label_tool_options_row)
			_rebuild_label_panel())
		row.add_child(sel)
		var del := Button.new()
		del.text = "×"
		del.tooltip_text = "Delete"
		del.focus_mode = Control.FOCUS_NONE
		del.custom_minimum_size = Vector2(maxf(22.0, tap), maxf(20.0, tap))
		del.pressed.connect(func():
			bridge.label_delete(idx)
			app.viewport.refresh_annotations()
			app.set_tool_options(_build_label_tool_options_row)
			_rebuild_label_panel())
		row.add_child(del)
		_label_list_body.add_child(row)

	## Create, delete, reclass and clear-all all land here, and every one of them
	## moves a per-role count. This is the only place the second column is
	## refreshed from a change to the labels themselves; `_regenerate_labels()`
	## refreshes it from a change to a role's base.
	_build_auto_edits_list()
	_label_role_recount()
	_rebuild_label_edit_form()
	_refresh_right_dock_anno()


## F3: the generated labels the user has changed or hidden, each with an `edit` (select it on the map) and a `↺`
## (restore the generator's own). Only changed ones are listed -- hundreds of untouched generated labels would drown the
## panel, and any of them is one click on the map away. Hidden ones are the reason the list exists: a hidden label cannot
## be clicked, so this is the only way back to it.
func _build_auto_edits_list() -> void:
	var edited: Array = []
	for entry in bridge.auto_label_list():
		if bool((entry as Dictionary).get("edited", false)):
			edited.append(entry)
	if edited.is_empty():
		return
	_label_list_body.add_child(DccTheme.mono_label("Generated labels you changed", "text_dim", DccTheme.FS_MICRO))
	var tap := float(DccTheme.role_px("btn_min_h")) if DccTheme.is_tablet() else 0.0
	for entry in edited:
		var d: Dictionary = entry
		var key := String(d.get("key", ""))
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)
		var l := DccTheme.mono_label(String(d.get("text", "")) + (" (hidden)" if bool(d.get("hidden", false)) else ""),
			"text_dim", DccTheme.FS_SMALL)
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS  ## an ellipsis, not a hard cut (OUTSTANDING "Dock labels", 2026-11-23)
		l.tooltip_text = l.text
		l.mouse_filter = Control.MOUSE_FILTER_PASS
		row.add_child(l)
		var sel := Button.new()
		sel.text = "edit"
		sel.tooltip_text = "Select this generated label for editing"
		sel.focus_mode = Control.FOCUS_NONE
		sel.custom_minimum_size = Vector2(maxf(34.0, tap), maxf(20.0, tap))
		sel.pressed.connect(func():
			bridge.label_select(-1)
			_auto_sel = key
			_rebuild_label_panel())
		row.add_child(sel)
		var back := Button.new()
		back.text = "↺"
		back.tooltip_text = "Restore the generated label"
		back.focus_mode = Control.FOCUS_NONE
		back.custom_minimum_size = Vector2(maxf(22.0, tap), maxf(20.0, tap))
		back.pressed.connect(func():
			bridge.auto_label_reset(key)
			if _auto_sel == key:
				_auto_sel = ""
			app.viewport.refresh_annotations()
			_rebuild_label_panel())
		row.add_child(back)
		_label_list_body.add_child(row)


## F3: the form for the selected generated label -- text, size, hide and restore, all written through its override.
func _build_auto_edit_form(key: String) -> void:
	var g := bridge.auto_label_get(key)
	if g.is_empty():
		_auto_sel = ""
		DccWidgets.note(_label_edit_body, "Select a label above, or click one on the map, to edit its text and style.")
		return
	DccWidgets.note(_label_edit_body, "Generated %s label. Your changes sit over it and survive a regenerate; ↺ restores it." % String(g.get("class", "")))
	var text_row := HBoxContainer.new()
	text_row.add_theme_constant_override("separation", 8)
	text_row.custom_minimum_size.y = 24
	text_row.add_child(DccTheme.mono_label("Text", "text_dim", DccTheme.FS_SMALL))
	var text_edit := LineEdit.new()
	text_edit.name = "AutoLabelText"
	text_edit.text = String(g.get("text", ""))
	text_edit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	text_edit.text_changed.connect(func(v: String): _apply_auto_field(key, "text", v))
	## Deferred: removing this edit from the tree (a rebuild) emits `focus_exited` synchronously, which would re-enter the
	## rebuild that is freeing it.
	text_edit.focus_exited.connect(_rebuild_label_panel.call_deferred)
	text_row.add_child(text_edit)
	_label_edit_body.add_child(text_row)
	DccWidgets.dock_slider(_label_edit_body, "Size", LABEL_SIZE_MIN, LABEL_SIZE_MAX, 1.0, float(g.get("size", 16.0)), "px",
		## The size is sent with `size_mode` `fixed` (owner report 2026-11-28, "resize it"): a water or continent name is drawn `zoom`, at size x px a
		## cell / 2, which on a 2048-class world is under the 8 px floor at any slider value, so the slider moved nothing on the
		## map. Fixed is what the slider's "px" means: that many screen px at every zoom.
		func(v: float): _apply_auto_field(key, "size", v, {"size_mode": "fixed"}),
		"This generated label's own size in screen px; it stays where you leave it.")
	var hide_btn := DccWidgets.action(_label_edit_body, "Show" if bool(g.get("hidden", false)) else "Hide",
		func():
			_apply_auto_field(key, "hidden", not bool(bridge.auto_label_get(key).get("hidden", false)))
			_rebuild_label_panel())
	hide_btn.name = "AutoLabelHide"
	var reset_btn := DccWidgets.action(_label_edit_body, "Restore generated", func():
		bridge.auto_label_reset(key)
		_auto_sel = ""
		app.viewport.refresh_annotations()
		_rebuild_label_panel())
	reset_btn.name = "AutoLabelRestore"
	## The form sits at the foot of a long dock: bring it on screen, as a click on the map asked for it.
	var scroll := text_row.get_parent()
	while scroll != null and not scroll is ScrollContainer:
		scroll = scroll.get_parent()
	if scroll != null:
		(scroll as ScrollContainer).ensure_control_visible.call_deferred(reset_btn)
		(scroll as ScrollContainer).ensure_control_visible.call_deferred(text_row)
		## Again once the phone sheet has finished rising (see the hand-placed form): a scroll against its old height leaves
		## the form out of view.
		get_tree().create_timer(0.4).timeout.connect(func() -> void:
			if is_instance_valid(text_row) and is_instance_valid(scroll):
				(scroll as ScrollContainer).ensure_control_visible(text_row))


## One field of generated label `key` through its override, inside the same idle-merged undo stream a hand-placed
## label's fields use. `also`: further fields written in the same call (the size slider sends `size_mode` with `size`).
func _apply_auto_field(key: String, field: String, value, also: Dictionary = {}) -> void:
	_hold_field_stream()
	var values := also.duplicate()
	values[field] = value
	bridge.auto_label_set(key, values)
	app.viewport.refresh_annotations()


## The full seven-field form (`DCC_SHELL_SPEC.md` §4.5.5's right-dock
## description, repurposed into this dock per this file's own top comment)
## for whichever label `label_get_selected()` names, or a placeholder note
## when none is selected. Rebuilt wholesale only from coarse events (select/
## deselect/create/delete/confirm/cancel) -- a live slider drag or keystroke
## calls `_apply_label_field` directly instead of rebuilding, so the control
## being dragged/typed into is never torn down mid-gesture.
func _rebuild_label_edit_form() -> void:
	for child in _label_edit_body.get_children():
		_label_edit_body.remove_child(child)
		child.queue_free()
	var idx := bridge.label_get_selected()
	if idx < 0 and _auto_sel != "":
		_build_auto_edit_form(_auto_sel)
		_update_label_handles_overlay()
		return
	_auto_sel = ""
	if idx < 0:
		DccWidgets.note(_label_edit_body,
			"Select a label above, or click one on the map, to edit its text and style.")
		_update_label_handles_overlay()
		return
	var lb: Dictionary = bridge.label_get(idx)
	if lb.is_empty():
		_update_label_handles_overlay()
		return

	var text_row := HBoxContainer.new()
	text_row.add_theme_constant_override("separation", 8)
	text_row.custom_minimum_size.y = 24
	text_row.add_child(DccTheme.mono_label("Text", "text_dim", DccTheme.FS_SMALL))
	var text_edit := LineEdit.new()
	text_edit.text = String(lb.get("text", ""))
	text_edit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	text_edit.text_changed.connect(func(v: String): _apply_label_field(idx, "text", v))
	## Deferred, as the generated label's form does: freeing this edit (a rebuild while it still has focus, which a tap on the
	## map after typing causes) emits `focus_exited` synchronously, and a direct call re-entered the rebuild that was freeing
	## it, leaving the outer form half built (found by `labels_touch_drive.gd`, tablet: `add_child` on a null parent).
	text_edit.focus_exited.connect(_rebuild_label_panel.call_deferred)
	text_row.add_child(text_edit)
	_label_edit_body.add_child(text_row)
	## The form sits under the list, at the foot of a long dock: bring it on screen, as a tap on the map asked for it (the
	## generated label's form does the same). Deferred: the rows above are laid out a frame later.
	var form_scroll := text_row.get_parent()
	while form_scroll != null and not form_scroll is ScrollContainer:
		form_scroll = form_scroll.get_parent()
	if form_scroll != null:
		(form_scroll as ScrollContainer).ensure_control_visible.call_deferred(text_row)
		## And once more after the phone sheet has finished rising (its height animates, and a scroll computed against the
		## old height leaves the form out of view).
		get_tree().create_timer(0.4).timeout.connect(func() -> void:
			if is_instance_valid(text_row) and is_instance_valid(form_scroll):
				(form_scroll as ScrollContainer).ensure_control_visible(text_row))

	## Step 1 of the Labels ruling, reachable: which typographic class this
	## hand-placed label belongs to. It sets the halo and tracking it draws with
	## (`map_overlay.gd::_draw_labels`) and its priority in the collision
	## culler, live since 2026-09-03 (`labels.rs`'s `generate_labels`, class
	## order first, weight second); size, font and colour stay this form's own
	## three fields below, because those are the user's and the class has no
	## claim on them.
	var cls := String(bridge.label_class_of(idx))
	if cls.is_empty():
		cls = "settlement"   ## `MapLabel::class`'s own default.
	## Guarded on the spec list rather than assumed: `_build_label_classes()`
	## fills it, and an `OptionButton` seeded with an out-of-range selection over
	## an empty option list is an error, not an empty row.
	if not _label_class_specs.is_empty():
		DccWidgets.choice(_label_edit_body, "Class",
			_label_class_specs.map(func(c: Dictionary) -> String: return String(c.get("label", ""))),
			_label_class_index(cls),
			func(i: int):
				bridge.label_set_class(idx, String((_label_class_specs[i] as Dictionary).get("key", "")))
				app.viewport.refresh_annotations()
				## Deferred, never direct: this callable is running inside the
				## `OptionButton`'s own `item_selected`, and a rebuild frees that
				## button. `dcc_shell.gd::_rebuild_mode_switch()` states the same
				## hazard in the same words -- freeing the control that is
				## mid-emit takes the process with it. The rebuild is what keeps
				## the per-role counts and this label's own `role · base` mark
				## from describing the role it was in a moment ago.
				_rebuild_label_panel.call_deferred(),
			"Sets the halo and tracking this label draws with, from the class table above. Not part of the Confirm/Cancel snapshot -- like a reposition, it commits immediately.")

	## `on_release` rather than a rebuild per sample, for the reason
	## `_label_class_dial()` gives for its own split: the mark in the list above
	## has to end up right, and recomputing it on every tick of a drag would put
	## a walk over every label on a per-frame path. Deferred for the same
	## mid-emit reason as the class row.
	DccWidgets.dock_slider(_label_edit_body, "Size", LABEL_SIZE_MIN, LABEL_SIZE_MAX, 1.0, float(lb.get("size", 16.0)), "px",
		func(v: float): _apply_label_field(idx, "size", v),
		"This label's own size. It starts at its role's base and stays where you leave it -- a role default never comes back to overwrite it.",
		func(): _rebuild_label_panel.call_deferred())
	DccWidgets.choice(_label_edit_body, "Size mode", ["Fixed", "Zoom with map"],
		0 if String(lb.get("size_mode", "fixed")) == "fixed" else 1,
		func(i: int):
			_apply_label_field(idx, "size_mode", "fixed" if i == 0 else "zoom")
			_rebuild_label_panel.call_deferred())
	DccWidgets.dock_slider(_label_edit_body, "Arc", -1.0, 1.0, 0.01, float(lb.get("arc", 0.0)), "",
		func(v: float): _apply_label_field(idx, "arc", v))
	DccWidgets.dock_slider(_label_edit_body, "Angle", -180.0, 180.0, 1.0, float(lb.get("angle", 0.0)), "°",
		func(v: float): _apply_label_field(idx, "angle", v))

	## A real picker over what this project actually has, not free text. The
	## three entries are exactly what `map_overlay.gd::_label_font_for()`
	## recognises: this shell's own default face (Fira Sans, `dark_theme.tres`'
	## `default_font`) and the two other faces already bundled and loaded --
	## IBM Plex Mono (`DccTheme.FONT_MONO`) and Fira Code
	## (`map_overlay.gd::FONT_CODE`, sourced since 2026-08-25 but unwired until
	## now). Not a system-font scan: this project ships exactly these faces
	## (`fonts/`) and offering more would be offering names nothing can draw.
	var font_now := String(lb.get("font", ""))
	var font_idx := LABEL_FONT_CHOICE_VALUES.find(font_now)
	if font_idx < 0:
		font_idx = 0   ## Anything unrecognised -- an older save's free text
						## included -- reads as Default, matching what
						## `_label_font_for()` actually draws it as.
	DccWidgets.choice(_label_edit_body, "Font", LABEL_FONT_CHOICE_LABELS, font_idx,
		func(i: int): _apply_label_field(idx, "font", LABEL_FONT_CHOICE_VALUES[i]),
		"The bundled faces a label can be drawn in. Default is the shell's own theme face (Fira Sans).")

	var color_row := HBoxContainer.new()
	color_row.add_theme_constant_override("separation", 8)
	color_row.custom_minimum_size.y = 24
	color_row.add_child(DccTheme.mono_label("Color", "text_dim", DccTheme.FS_SMALL))
	var picker := ColorPickerButton.new()
	picker.color = Color(String(lb.get("color", "#f4e9c8")))
	## Measured at 1600x1000 `--force-touch` before this line: **60 x 24**
	## against a 44 px floor. A `ColorPickerButton` is a `BaseButton` and this
	## form is rebuilt long after `register_workspace()`'s one deferred
	## `tablet_fit()`, so nothing floored it -- the same gap the list rows above
	## had, on the same surface. `phone_fit()` reaches it and is unaffected, so
	## the authored pair stays the desktop one for it to scale.
	var pick_tap := float(DccTheme.role_px("btn_min_h")) if DccTheme.is_tablet() else 0.0
	picker.custom_minimum_size = Vector2(maxf(60.0, pick_tap), maxf(20.0, pick_tap))
	picker.color_changed.connect(func(c: Color): _apply_label_field(idx, "color", "#%s" % c.to_html(false)))
	## OK / Cancel / was-now. A non-OK close sends the opening colour back through
	## the SAME `_apply_label_field` write the live drag uses. The label panel is
	## not rebuilt from the live handler (that would free the picker mid-drag).
	DccWidgets.confirmable_color(picker,
		func(c: Color): _apply_label_field(idx, "color", "#%s" % c.to_html(false)))
	color_row.add_child(picker)
	_label_edit_body.add_child(color_row)

	DccWidgets.note(_label_edit_body,
		"Font now renders (since 2026-09-21): the engine still stores whatever "
		+ "string this picker writes, and map_overlay.gd draws it in that real "
		+ "face. Letter-spacing is not per label: it belongs to the class, in "
		+ "the section above, and this label takes its class's value. Anchor "
		+ "is still not stored on a label (it is listed as \"Not "
		+ "modelled\") and is not exposed here.")

	var actions := HBoxContainer.new()
	actions.add_theme_constant_override("separation", 6)
	DccWidgets.action(actions, "Confirm", _confirm_label_edit, true)
	DccWidgets.action(actions, "Cancel", _cancel_label_edit)
	DccWidgets.action(actions, "Delete", func():
		bridge.label_delete(idx)
		app.viewport.refresh_annotations()
		app.set_tool_options(_build_label_tool_options_row)
		_rebuild_label_panel())
	_label_edit_body.add_child(actions)

	_update_label_handles_overlay()


## Draws the selected label's resize/rotate/arc handles (`tool_overlay.gd`'s
## `set_handles`, already built) -- filters out any `{}` slot (a fixed-size
## label has no resize handle) per that method's own doc comment.
##
## Drawn only for a selection of exactly one, for the reason
## `_update_icon_handles_overlay` gives one section up -- more so here, since
## these three handles write `size`/`angle`/`arc` into one label and there is
## no defined meaning for rotating a set about nothing in particular.
func _update_label_handles_overlay() -> void:
	_push_label_sel(String(app.armed_tool) == "label")
	var idx := bridge.label_get_selected()
	if idx < 0 or bridge.label_get_selection().size() != 1:
		app.viewport.tool_overlay.set_handles([])
		return
	var h := bridge.label_handles(idx, app.viewport.zoom(), app.viewport.label_px_per_cell())
	if h.is_empty():
		app.viewport.tool_overlay.set_handles([])
		return
	var raw: Array = []
	for key in ["resize", "rotate", "arc"]:
		var hd: Dictionary = h.get(key, {})
		if not hd.is_empty():
			raw.append(hd)
	app.viewport.tool_overlay.set_handles(raw)
