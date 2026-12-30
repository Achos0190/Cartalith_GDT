extends Control
class_name ViewportHost

## The map surface (`DCC_SHELL_SPEC.md` §9).
##
## §9 let the viewport carry exactly five things beyond the map itself: the
## brush cursor, the layers button, the scale bar, the projection/zoom readout
## and the cursor coordinates. Anything else that could live in a dock does.
##
## **It is six.** `05-right-dock-and-bars.md` §5.2 puts a *context chip* in the
## top-left cluster beside the Layers button -- `vpContext`, the one furniture
## binding §0 of the replacement plan lists as missing and the 2026-08-31
## re-export supplies. That is a newer canvas than §9 and it wins (owner ruling,
## 2026-08-25), so the budget is six and this comment says six rather than
## leaving the count to be discovered by counting. `set_viewport_context()` is
## its only writer; `DccShell._refresh_viewport_context()` is the only caller.
## `app.gd`'s own comment on `resource_overlay` still cites the "exactly five
## things" figure -- that file is not this pass's to edit.
##
## The three raster layers stack in draw order -- terrain, territory fill,
## province boundaries -- and `map_overlay.gd` draws the vector layers
## (settlements, roads, sea routes) on top from world data, re-fitting itself
## every frame so a window resize needs no notification.

## Re-emits `overlay`'s signal of the same name (wired in `_ready`) so the shell connects to the
## host, not to the overlay node; suppressed while `_generating()`. Consumed by `app.gd`
## `_wire_selection`.
signal settlement_selected(data: Variant, index: int)
## `map_overlay.gd`'s settlement hover, re-emitted by `_on_hovered()`; dropped while a generate is
## running. Never carries a stale index across a world change.
signal settlement_hovered(data: Variant, index: int)
## Ruling AL: `map_overlay.gd`'s landmark twins of the two above, re-emitted.
signal landmark_selected(data: Variant, index: int)
signal icon_selected(data: Variant, index: int)   ## `map_overlay.gd`'s own, forwarded.
## Re-emits `overlay`'s `landmark_hovered` (wired in `_ready`), suppressed while `_generating()`,
## like `settlement_selected`.
signal landmark_hovered(data: Variant, index: int)
## The cursor's grid cell under the map (`valid` false = off the map), re-emitted by
## `_on_sampled()` after the coordinates label is written; dropped while generating.
signal cursor_sampled(gx: float, gy: float, valid: bool)
## The top-left Layers button was pressed. A signal rather than a direct call so this node stays
## ignorant of the popover chrome (the same reason `pan_mode_changed` is one).
signal layers_button_pressed()
signal map_clicked(gx: float, gy: float)   ## §4.5 tool click-placement primitive.
signal map_dragged(gx: float, gy: float)   ## §4.5 tool drag-paint primitive.
signal map_released(gx: float, gy: float, valid: bool)   ## §4.5 tool drag-end primitive.
## ET-D2: `map_overlay.gd`'s `map_stroke_sample`, relayed under the same
## `_generating()` gate as `map_dragged`. Fires just before `map_dragged` for the
## same motion; `pressure`/`tilt_x`/`tilt_y` are `null` unless `is_pen`.
signal map_stroke_sample(gx: float, gy: float, pressure: Variant, tilt_x: Variant, tilt_y: Variant, is_pen: bool)
## `_civCtxShow`'s right-click (`map_overlay.gd`'s own signal, re-emitted). A
## shim since CM-1: nothing in the shell connects to it; `context_requested`
## below is the live path.
signal map_right_clicked(gx: float, gy: float, hit: int, screen_pos: Vector2)
## `map_overlay.gd`'s CM-1 `context_requested`, re-emitted -- the request
## `app.gd` hands to `context_broker.gd` (`MAP_CONTEXT_SCOPE.md` §3).
signal context_requested(req: Dictionary)

## Every successful `set_layer_visible()` call, below -- the single write path
## all eight layer ids share, whichever of the two arms (a node's own
## `.visible`, or one of `overlay`'s `set_show_*`/`set_landmark*_visible`
## setters) actually handled it. Added so a write from OUTSIDE the CARTO ▸
## Layers checkboxes -- `civilization_workspace.gd`'s landmark-funnel "Show
## rejected" chip is the one real caller today -- reaches them live instead of
## only on the next world change: before this signal, `_sync_layers()` ran on
## `_on_world_changed()` alone, so clicking that chip left CARTO's own
## checkbox reading "off" until a regenerate. Mirrors `map_overlay.gd`'s own
## `trade_load_changed` -- a value with more than one writer, echoed back so
## every reader of it can stay honest without polling.
signal layer_visibility_changed(layer: String, shown: bool)

## Every `set_pan_mode()` that actually changed the mode -- the latch the
## thumb cluster's ✋ arms. It becomes the phone toast, because a
## latched mode whose only announcement is a repainted 44 dp disc is the
## failure `PhoneViewportControls.dc.html`'s ANATOMY footnote names: the
## finger that armed it has already left the screen, and on a handset there is
## no hover, no cursor and no status bar in view to say what changed. A signal
## rather than a direct call for the same reason `layers_button_pressed` is one:
## this node stays ignorant of the chrome. `_build_navpad()` makes the one
## connection, to `_announce_pan_mode()` below.
signal pan_mode_changed(on: bool)

## 3D-1 (`3D_VIEWPORT_SCOPE.md` §3.14): the viewport switched between the 2D map
## and the 3D view. `menus.gd`'s `Window ▸ 3D view` check and this node's own
## navpad pill re-read their state here.
signal view_mode_changed(is_3d: bool)

## `map_overlay.gd`, preloaded rather than named by `class_name` so this file does not depend on
## that script's registration; `_ready()` instantiates it as `overlay`.
const OVERLAY_SCRIPT := preload("res://map_overlay.gd")
## 3D-1's view mode (`view3d.gd`), preloaded rather than named by its
## `class_name` so this file parses in a tree whose `.godot` class cache
## predates 3D-1 (a new `class_name` registers only on an import pass).
const View3DScene := preload("res://shell/view3d.gd")
## Named steps for the device lag log (`lag_log.gd`), used by `set_3d()`.
const LagLog := preload("res://shell/lag_log.gd")
## Preferences > Text size: the phone's HUD labels write their authored size on every re-inset, so they re-apply the factor
## after that write (`DccTextSize.apply` rebases on a size it did not write), or the next inset would reset them to 100 %.
const _TextSize := preload("res://shell/dcc_text_size.gd")
const PinMarker := preload("res://shell/pin_marker.gd")
## AP-3's switch, as the app sets it (Ruling CQ Q2, owner, 2026-10-18: draw
## settlement, POI, sea-mark and custom pack art on the map "behind a switch,
## on in the app"). `map_overlay.gd`'s own default is off; this line is the
## one place the app turns it on, and setting it `false` restores the
## placeholder glyphs everywhere, export included. See
## `refresh_settlement_traits()`.
const PACK_MARKER_ART := true
## AP-5's switch, as the app sets it (Ruling CQ Q3, owner, 2026-10-18: move
## feature icons "to a sprite pass that stays sharp at deep zoom ... with
## export following the screen"). `true` draws the pack's scattered feature
## icons on the overlay at screen resolution (`map_overlay.gd`, "AP-5");
## `false` bakes them into the map texture as before, byte for byte. The
## engine's own default is off; `setup()` hands this to the bridge, which
## applies it before every texture build.
const PACK_FEATURE_ICONS := true
## Ruling CR's switched sprite-chain fix (2026-10-18), as the app sets it.
## `PACK_SPRITE_AREA_BLIT`: a pack sprite baked into the map texture is
## drawn with a premultiplied area filter instead of one bilinear sample
## per pixel (thin strokes stop breaking up, no dark fringe); it reaches the
## screen only where a sprite is still baked, which with
## `PACK_FEATURE_ICONS` on is none of the feature icons.
## `PACK_PREMULTIPLIED_BAKE`: the asset library's bakes (pack export,
## thumbnails, REFINE) resample and composite in premultiplied alpha, so a
## soft-edged sprite survives export -> open -> export byte for byte. Both
## are a disclosed re-baseline (`DECISIONS.md` §7p); the engine's own
## defaults are off, which keeps every Rust pin. `setup()` hands them to the
## bridge.
const PACK_SPRITE_AREA_BLIT := true
const PACK_PREMULTIPLIED_BAKE := true
## Deep-zoom tile compositing -- see `_build_lod_tile()` and the shader's own
## header. Since `LOD_DETAIL_SCOPE.md` LOD-D2 a tile texture IS map pixels
## (`renderBiomeTileRGBA`'s own output), so the shader draws it; it keeps
## `base_tex` bound for LOD-D3's morph and reads it nowhere today.
const LOD_TILE_SHADER := preload("res://shell/lod_tile.gdshader")
## LOD-D7 (Ruling AV): deep-zoom tiles for the Layers popover's info views. The
## manager's own header says what it draws and what it must never do; this file
## only decides WHEN it is active and which tiles are wanted.
const INFO_TILES_SCRIPT := preload("res://shell/info_tiles.gd")
## Ruling LC item 56: the religion layer (wash, legend, hover line). Its own file so this one only creates and forwards.
const RELIGION_WASH_SCRIPT := preload("res://shell/religion_wash.gd")

## The base map raster: a `TextureRect` created by `_raster()` in `_ready` and a child of
## `_camera`, so it pans and zooms with it. `_apply_shore_field` and `_apply_river_paint` set
## shader parameters on its material.
var map_view: TextureRect
## **Ruling LA (a) (owner, 2026-12-20): the plate frame, drawn OUTSIDE the map** -- a `_camera` child under
## `map_view`, so it pans and zooms with the map and covers no cell. It draws `_frame_tex` (the engine's four strips,
## `WorldGen.plate_frame_images`) around `overlay.displayed_rect()` grown by `_frame_cells` cells (`_plate_rect`).
## Before the ruling the engine baked the frame over the raster's own outermost cells, and towns placed there had no
## pin, plan or click target. Must never take input.
var _frame_layer: Control
## The frame's four strips `[top, bottom, left, right]` as textures; empty when the look draws no frame.
var _frame_tex: Array[ImageTexture] = []
## The frame's margin in cells (`WorldGen.get_plate_margin_cells`), `0` without a frame.
var _frame_cells := 0
## Territory-fill raster, a `_raster()` child of `_camera`; created hidden (`visible = false` in
## `_ready`) and toggled by `set_layer_visible`.
var territory_view: TextureRect
## Province-fill raster, a `_raster()` child of `_camera`; created hidden (`visible = false` in
## `_ready`) and toggled by `set_layer_visible`.
var province_view: TextureRect
## Religion wash (Ruling LC item 56), a `_raster()` child of `_camera` above the province fill and below `_debug_layer`; its
## material and texture are `religion_wash.gd`'s. Hidden until the layer is switched on.
var religion_view: TextureRect
var _religion: Node
## The map-overlay Control: `map_overlay.gd` set onto a plain `Control` in `_ready`
## (`OVERLAY_SCRIPT`), full-rect inside `_camera`. Owns hit-testing and the selection signals that
## this host forwards.
var overlay: Control
## The active tool's draw-and-input layer (`ToolOverlay`), full-rect inside `_camera`, handed
## `overlay` in `_ready` so it can read its data; the `_ready` comment records that it is
## `MOUSE_FILTER_IGNORE`.
var tool_overlay: ToolOverlay
var _preview_layer: TextureRect   ## Sculpt/Paint's live draft raster. See `set_preview_texture()`.
var _preview_image: Image = null  ## CPU mirror of `_preview_layer`. See `set_preview_patch()`.
var _preview_patchable := false   ## Whether `_preview_layer.texture` may seed that mirror.
var _debug_layer: TextureRect     ## The Layers popover's field raster. See `set_debug_layer()`.
var _debug_view := "off"          ## Which view `_debug_layer` currently holds.
var _info = null                  ## LOD-D7's `info_tiles.gd` manager (untyped: no class_name).
var _paint_orig_layer: TextureRect  ## The armed paint layer's as-generated raster. See `set_paint_original()`.

## Scale-bar caption chrome label, bottom-left; made by `_chrome()` in `_ready`, a direct child of
## `self` so it is not panned or zoomed (see `_camera`). Positioned by `_apply_safe_insets` and
## `_update_scale_bar`.
var _scale_label: Label
## §5.4's graphical rule -- `ENV:914-916` draws the km label and a ruled bar as
## one `flex-direction:column;gap:3px` stack (the column is `ENV:914`, the label
## `:915`, the bar `:916`), and only the label existed here.
var _scale_rule: Control
## True while there is a km figure worth drawing the rule for (a world, a grid, a laid-out viewport): what
## `_update_scale_bar()` used to write straight into `_scale_rule.visible`. A separate flag because on the phone
## `_apply_safe_insets()` may also hide the phone's bar for want of room, and must be able to bring it back when
## the room returns without asking `_update_scale_bar()` again. Starts false on the phone (nothing measured yet) and
## true elsewhere (the desktop rule has always stood from the build).
var _scale_valid := true
## Whether the phone's scale unit (label and segmented bar as one pill, at the TOP of the map band on the edge
## opposite the side drawer) is laid out right now: it fits between the corner chrome and the bottom reserve.
## Read by the probe; written only by `_apply_safe_insets()`. Replaced the 2026-11-17 vertical rule, whose label
## floated detached mid-map (owner, 2026-11-29: "rethink how the scale bar is laid out").
var _scale_top := false
## Whether the laid-out unit's bar runs VERTICALLY (a phone in portrait; owner, 2026-11-29 on the first cut: "vertical
## would be better on a phone in portrait mode, horizontal would be good for horizontal mode on phone"). False in
## landscape, where the bar is horizontal, and whenever `_scale_top` is false. Written only by `_apply_safe_insets()`.
var _scale_vert := false
## The phone unit's drawn bar length in px: `w_scale_bar` shrunk to the round number (1/2/5 x 10^n of the displayed
## unit) at or under what `w_scale_bar` px spans, so the label names a round distance. Every other form keeps
## `w_scale_bar` itself (the canvas's fixed-width bar). 0 until the first `_update_scale_bar()`.
var _scale_bar_px := 0.0
## The phone's two label texts: the round bar length (drawn with the bar) and the per-cell figure, which is all
## the label may say when the bar is not drawn (no room: a bare "20 km" over no bar would be a false scale).
var _scale_bar_text := ""
var _scale_cell_text := ""
## Which edge the phone unit is on this pass, set by `_apply_safe_insets()` and read by the draw.
var _scale_on_right := false
## Zoom readout chrome label, top-right; made by `_chrome()` in `_ready`, text set by
## `_update_zoom_readout`, positioned by `_apply_safe_insets`.
var _readout_label: Label
## `render_workspace.gd`'s active Map style preset name (or "Custom" once a
## manual edit or a loaded named look diverges from all five), pushed in via
## `set_style_readout()` -- see that method's own doc comment for why this
## file does not read it itself. "Default" until the workspace's first build,
## matching `_build_map_style()`'s own initial chip selection.
var _style_readout := "Default"
## The live overlay treatment `set_overlay_treatment()` last received (`{}` =
## the shipped colours).
var _overlay_treatment: Dictionary = {}
## Cursor-coordinates chrome label, bottom-right; made by `_chrome()` in `_ready`, positioned by
## `_apply_safe_insets`.
var _coords_label: Label
## §5.2's viewport context chip. Written by `DccShell._refresh_viewport_context()`
## -- see `set_viewport_context()`.
var _vp_context: Label
## §5.3's `vpField`: the active layer's display name, third part of the
## top-right readout. Held rather than re-read, because it changes only when
## `set_debug_layer()` runs and `_update_zoom_readout()` runs on every zoom.
var _vp_field := "relief"
## The Layers popover's button, built in `_ready`; its press is re-emitted as
## `layers_button_pressed`.
var _layers_btn: Button
## The touch navpad (`GUI_GAP_REGISTER.md` SH-14) and its one stateful member.
## `null` on desktop -- see `_build_navpad()` for the reachability call.
##
## **A row, not a column, since DS-13.** Owner ruling 2026-09-05: a
## thumb-reachable bottom cluster. The type is load-bearing enough to state --
## `_navpad_probe.gd` types its own local off it.
var _navpad: HBoxContainer
## The navpad's pan-mode (hand) button; `set_pan_mode()` syncs its pressed state without emitting
## and repaints it via `_navpad_paint`.
var _pan_btn: Button
## MS-5 (item 1): the navpad's rocker (`-` | `+`) and recentre, kept so `_apply_hand()` can put them in the
## order Handedness asks for. The 3D/2D pill that stood here left the row: 3D is reached from MAP's own row
## (`DccShell._refresh_phone_map_row()`, MS-3) and from `Window ▸ 3D view`.
var _rocker: HBoxContainer
var _recentre_btn: Button
## The hand the row was last laid out for (`"left"` or `"right"`), so a change in Preferences ▸ Handedness is
## noticed by the next safe-inset pass and the row mirrors without a restart. Empty until the first pass.
var _applied_hand := ""
## 3D-1: the 3D view mode (`view3d.gd`), created on first entry by `set_3d()`
## and kept for the session. **Null until the user first opens 3D**, which is
## what keeps a 2D-only session byte-identical to before this milestone.
var _view3d: View3DScene = null
## 3D-3: true while the 3D view shows, so 2D's LOD tiles stay parked (§3.12).
var _lod_parked_3d := false
## `_lod_parents_due` as it was when 3D parked the tiles, restored on leaving.
var _lod_parents_due_parked := false
## The zoom rocker's hairline. Held because `_apply_touch_scale()` has to grow
## it with everything else, and it is the one navpad child that is not a
## `Button` and so is invisible to that pass's meta filter.
var _zoom_rule: ColorRect
## The `EngineBridge` given to `setup()`; the source for the shore-field and river textures and for
## `last_width_km` in `refresh()`. Null until `setup()` runs, and callers null-check it.
var _bridge: EngineBridge
## Map width in km, copied from `_bridge.last_width_km` in `refresh()`; drives `_zoom_max` and the
## scale bar. 0.0 means no world yet and `_update_scale_bar` returns early.
var _width_km := 0.0

## Default matches the original hardcoded 10 px inset every corner label and
## the layers button used before phone chrome existed. `DccShell` overrides
## this (`set_safe_insets()`) once it knows its own chrome's edges -- on
## phone the map (and this node with it) is edge-to-edge behind that chrome,
## so a flat 10 px would land this node's own chrome under the app bar/rail/
## tool sheet instead of in the visible gap between them.
var _safe_insets := {"left": 10.0, "top": 10.0, "right": 10.0, "bottom": 10.0}
## The last scale `_apply_touch_scale()` applied, so a re-inset on rotation --
## which does not change it -- does no work. See that function for HD-03.
var _touch_scale := 1.0
## The navpad glyph's name, kept for the same reason `DccWidgets
## .TOOL_GLYPH_META` keeps a tool's: an `ImageTexture` in hand cannot be grown
## without resampling it.
const NAVPAD_GLYPH_META := "dcc_navpad_glyph"

## §13's 44 px floor applies here too -- this button is real, on-screen, and
## tappable on phone, not workspace/dock content this file is exempt from
## touching. Tablet gets the same floor (its own target range is "44-52 px");
## only pointer-first Windows keeps the original compact 26 px hit box.
##
## `--force-touch` is `DccShell._ready()`'s own testing-only override, adopted
## here verbatim for the same reason it exists there: no dev/CI box has touch
## hardware, so without it `_build_navpad()` below is unreachable outside a
## real device and could only ever be verified on one.
var _touch := (DisplayServer.is_touchscreen_available() and OS.has_feature("mobile")) \
	or "--force-touch" in OS.get_cmdline_user_args()

# -- Camera (§4.5.1 Pan / zoom) ------------------------------------------------
#
# `LOD_TILING_BASE_SCOPE.md` (2026-08-17) deliberately kept `cartalith-spatial`'s
## tiling standalone -- "no camera... revisit when a concrete need appears
## rather than building it speculatively." That need was named directly
## (owner, 2026-08-19: "don't forget to wire zoom/pan"), and §4.5.1 has always
## specified it as a global tool, present in every domain. This is that wiring
## -- a camera transform over the single existing raster, nothing about tiled
## LOD, which is its own, separately scoped decision
## (`LOD_TILING_INTEGRATION_SCOPE.md`).
var _camera: Control    ## Hosts map_view/territory_view/province_view/overlay;
	## `scale`/`position` on THIS node is the whole transform. Chrome
	## (`_scale_label` etc.) stays a direct child of `self`, outside it, so it
	## is never itself panned or zoomed.
const ZOOM_MIN := 0.4
## `lodMaxZoom()` (reference 10672) -- **not** a constant, and the fix for the
## owner's 2026-08-24 "LOD zooming doesn't seem to go that deep either".
##
## This file used to cap zoom at a flat `8.0`, which is the reference's cap on
## `viewT.scale` (13381) and nothing else. But the reference *hands off* at
## 2.2x: `enterLodFromView` (13953) pins `viewT.scale` back to 1 and gives the
## camera to the tiled-LOD viewer, whose own zoom `_lodZoom` runs to
## `lodMaxZoom()` -- and that function exists because of an owner report with
## the same shape as this one. Its comment (v0.88) says so outright: *"highest
## zoom stops at 20km, I'd like to drop down to 5km ... Scale the cap so a
## real-world span of <=5km is always reachable, never less generous than the
## old x64 for small/default maps."*
##
## So the reachable depth is a property of the **map's real width**, not a
## screen-space constant. Measured before changing anything, on a default 800 km
## world: this port stopped at `z8` = a **100 km** visible span, where the
## reference reaches `z160` = **5 km**. Twenty times short, and visibly so --
## the deepest view this port could reach was a smooth blur.
##
## `_zoom` here means exactly what `_lodZoom` means there (the map's full width
## divided by the visible span), so the number ports directly.
const ZOOM_MAX_FLOOR := 64.0    ## `Math.max(64, ...)` -- never less generous
	## than the pre-v0.88 hardcoded x64 for small or default maps.
const ZOOM_TARGET_SPAN_KM := 5.0   ## `(state.mapWidthKm||800)/5` -- the span
	## the owner asked to be able to reach on any map size.
var _zoom_max := ZOOM_MAX_FLOOR   ## `lodMaxZoom()` for the live world;
	## recomputed in `refresh()`, floored until one exists.
const ZOOM_WHEEL_STEP := 1.15   ## Multiplicative per wheel notch.
## The camera's zoom factor, applied as `_camera.scale`; clamped to `ZOOM_MIN`..`_zoom_max` in
## `_zoom_at` and set by `_zoom_at` and the fit logic.
var _zoom := 1.0
## True while a pan drag is held (set from the mouse button in `_input`); motion then moves
## `_camera.position`.
var _panning := false
## Screen position of the previous pan-drag event; `_input` adds the delta to `_camera.position`
## each motion event.
var _pan_last_screen := Vector2.ZERO
## The navpad's ✋ (`GUI_GAP_REGISTER.md` SH-14) -- the reference's `panMode`
## (9582), which despite the ✋ glyph is a **latching toggle**, not a
## press-and-hold: `panBtn`'s whole handler is `panMode=!panMode` (13963).
## Checked before assuming, because "hold to pan" is what the button looks
## like it means. While it is on, the reference gives a plain button-0
## pointerdown to the pan drag (9623) and suppresses the armed tool
## (13924) -- both of which fall out of `_panning` below for free.
var _pan_mode := false

# -- MS-5: touch routing by the armed tool (`MOBILE_SHELL_PROPOSAL.md` section 2.5, items 3 to 6) ----------
#
# One finger on a touch map used to do exactly one thing: belong to the armed tool, unless the latch was on.
# That left a phone with no one-finger pan at all while Inspect was armed (`phone_menu.gd::GESTURES` claimed
# one) and no double-tap. These constants and the `_tp_*` state below are the routing that replaces it; every
# line of it is gated on `_touch`, so a mouse run is byte-for-byte what it was.

## How the armed tool treats a one-finger drag (`DccApp.tool_kind()` classifies every tool id).
const TOOL_NONE := 0      ## Inspect: the drag pans; double-tap and thumb zoom are on.
const TOOL_PLACING := 1   ## A tap places something: the drag pans; double-tap and thumb zoom are off.
const TOOL_DRAWING := 2   ## One finger draws; the latch appears and turns the gestures on.
## A second tap within this many ms of the first one's lift is a double-tap. 300 ms is Android's
## `ViewConfiguration.getDoubleTapTimeout()` (AOSP, `ViewConfiguration.DOUBLE_TAP_TIMEOUT`), the figure
## the proposal cites; `06-phone.md` section 7 states the same 300 ms. Glass-tuned in MS-10.
const DOUBLE_TAP_MS := 300
## ... and within this many physical px of it: `06-phone.md` section 7's 34 px. A labelled design figure, not
## Android's (`ViewConfiguration.getScaledDoubleTapSlop()` is 100 dp, far looser than a thumb's wobble).
const DOUBLE_TAP_PX := 34.0
## The double-tap's zoom, a factor: section 4 and `06-phone.md` section 7 give x1.7.
const DOUBLE_TAP_ZOOM := 1.7
## ... eased over this many ms (`06-phone.md` section 7's 240 ms).
const DOUBLE_TAP_ANIM_MS := 240
## Thumb zoom's rate: one doubling of the zoom per this fraction of the viewport's height of slide. A labelled
## judgement, not a measurement: a thumb's one-handed reach is a fraction of the screen, so the rate scales with
## it rather than with density; 0.15 puts roughly seven doublings across a full-height slide. Sliding DOWN zooms
## IN (Ruling EB item 3, Google Maps and Android's own quick scale; `MAP_INTERACTION_RESEARCH.md` section 2).
const THUMB_DOUBLING_FRAC := 0.15

## The one-finger machine's states. IDLE: no finger. CANDIDATE: down, not yet a tap or a drag, the overlay holds
## its press back. DRAW: down with a drawing tool, which owns the finger. PANLATCH: down with the latch on, so
## the existing `_pan_mode` branch owns it. PANNING: a tap-or-place tool's drag, past the slop. THUMB: the
## second press of a double-tap. IGNORE: a second finger has landed, so this finger's events end here. HELD: the
## hold fired, so the card or ring owns the finger.
const _TP_IDLE := 0
const _TP_CANDIDATE := 1
const _TP_DRAW := 2
const _TP_PANLATCH := 3
const _TP_PANNING := 4
const _TP_THUMB := 5
const _TP_IGNORE := 6
const _TP_HELD := 7
## SH-3: down with a DRAWING tool armed while the finger is only allowed to navigate (`_finger_navigates()`):
## the overlay holds the press back like a tap tool's, a drag past the slop pans, and a lift that never became a
## drag or a hold is DISCARDED, so a finger tap draws nothing.
const _TP_FINGERNAV := 8

var _tool_kind := TOOL_NONE
## A placing tool's "this press lands on what I hold" test: `Callable(screen_pos: Vector2) -> bool`, or invalid. Set by the
## tool's owner (`CartographyWorkspace._touch_grab`, for Label, Icon and Pins); consulted only for a one-finger press with a
## `TOOL_PLACING` tool armed.
var touch_grab_cb: Callable = Callable()
var _tp := _TP_IDLE
var _tp_origin := Vector2.ZERO
var _tp_last := Vector2.ZERO
var _tp_ms := 0
var _tp_travel := 0.0
var _tp_zoomed := false
## Touch indices of the fingers that went down on the map (not on a dock, the sheet or the row), and whether two
## or more have been down since the last time none was: the stray-stroke guard's latch (Ruling EC item 3).
var _fingers: Dictionary = {}
var _multi_touch := false
## SH-3: when the last pen event (contact or hover) arrived, `Time.get_ticks_msec()`, or -1 for none yet. The palm
## rule reads it (`StylusInput.in_palm_window`); a pen event also latches `_pen_seen`.
var _pen_last_ms := -1
## SH-3: a pen has been seen since this host started. Not stored: it gates hiding the pan latch, and a stored
## flag would hide the latch on a device the pen has since left. Resets with the process.
var _pen_seen := false
## The last tap's `{pos, ms}`, or empty; consumed by the double-tap that matches it.
var _last_tap: Dictionary = {}
var _dt_tween: Tween
var _dt_prev := 0.0
var _dt_at := Vector2.ZERO

# -- Deep-zoom tile compositing (`LOD_TILING_INTEGRATION_SCOPE.md` milestone M1) ---
#
## The gap M1 exists to close: `_raster()` below sets `TEXTURE_FILTER_NEAREST`
## on `map_view`, so the moment a cell occupies more than one screen pixel the
## base raster shows visibly blocky single-cell squares -- the reference's own
## owner complaint the scope document quotes verbatim (`docs/HANDOFF.md`,
## "There is still a certain pixilated quality to the map when we zoom").
## `_update_lod()` below is what switches the affected screen region over to
## `amplify_region`/`refine_tile`-synthesized tiles (already ported and
## golden-tested, `cartalith-terrain::amplify`/`tile_render` -- this file adds
## no new numerical logic of its own, only screen<->grid geometry, the same
## kind `_zoom_at` below already does) once that threshold is actually
## crossed. Below the threshold this is a complete no-op and Z1 (the
## coordinating session's zoom/pan) is entirely unaffected -- `_lod_active`
## starts `false` and every early-return path above leaves it that way.
##
## Threshold: "more than roughly one screen pixel per grid cell" (the
## milestone's own wording) is exactly `native_px_per_cell * _zoom > 1.0`,
## where `native_px_per_cell` is the *unzoomed* fit scale `_update_lod()`
## computes the same way `map_overlay.gd`'s own `_displayed_rect()` does
## (`min(control_px / grid_cells)` per axis) -- `_zoom` alone is not
## sufficient, since a small preset (512) already exceeds one px/cell at
## `_zoom == 1.0` in most windows, while a large one (8192) needs real zoom
## to reach it. `LOD_PX_PER_CELL_THRESHOLD` names that "roughly one" plainly
## rather than burying `1.0` in the formula below.
const LOD_PX_PER_CELL_THRESHOLD := 1.0
## ...and a second gate the reference has and this file was missing: the
## camera must actually be zoomed IN. `LOD_AUTO_SCALE = 2.2` (reference
## 13952), tested against `viewT.scale` in the wheel handler (reference
## 13986), is a pure camera-zoom threshold, independent of grid resolution.
## Without it the px-per-cell test alone turns deep zoom on at the *fit* view
## for any grid narrower than the viewport -- a 512-cell world in a 900 px map
## rect is already at 1.7 px/cell before the user touches the wheel -- so the
## LOD layer was live on every freshly generated world, which is half of why
## the owner's "a zoom action exposes the underlying heightmap" was visible
## with no zoom action at all. Both conditions must hold, as in the reference:
## px-per-cell says the detail is *resolvable*, this says it was *asked for*.
const LOD_AUTO_ZOOM := 2.2
## **Jump entry** (2026-12-08, `OUTSTANDING_WORK.md` "Jump-entry pyramid level";
## `docs/evidence/planet-look-jq3-2026-12-08/README.md` section 4). How far past the
## px-per-cell at which the layer comes up (`LOD_PX_PER_CELL_THRESHOLD` and
## `LOD_AUTO_ZOOM`, whichever binds) an ENTRY call may land and still be treated
## as the gradual entry `_lod_parents_due` describes. `2.0` is one pyramid level
## (a level's px-per-cell doubles per level, `lod_bridge::level_px_per_cell`), so
## it is not a tuning: below it the entry level is the one a gradual zoom would
## have come up at, whose fade against the base map is the scope's entry rule;
## at or above it the camera has skipped at least one whole level, and fading the
## deep level against the coarse base map draws the base map (the level's `morph`
## is near 0 at its own entry, `mix(base, tile, morph)` in `lod_tile.gdshader`).
## No product zoom step reaches it from below the threshold in one call (wheel
## 1.15, button and key 1.35, a double-tap frame at most 1.7); what reaches it is
## a direct zoom (the assistant's `zoom_to`) and, far more often,
## `invalidate_lod_tiles()` at a deep zoom (an appearance, layer or sculpt change
## frees the tiles and the next call is an entry at the same zoom).
const LOD_JUMP_ENTRY_RATIO := 2.0
## A real bound, not a cache: right at the threshold crossing is where the
## *most* tiles are visible at once (zooming in further shows fewer, larger
## ones), and synthesizing an unbounded burst in one call the instant a fast
## wheel-scroll crosses the line would stall a frame for no good reason.
## This bounds only the *synthesis* calls a single `_update_lod()` invocation
## may issue -- an already-built tile that is still wanted is never freed or
## re-synthesized just because it falls outside the closest-`N`-to-centre
## set, and whatever misses this call's budget is queued in `_lod_backlog`
## rather than dropped: `_process()` below drains a few more of it every
## frame until either the backlog empties or the next `_update_lod()` call
## replaces it with a freshly-computed one.
##
## Before `_lod_backlog` existed, a viewport wanting more than this many
## *new* tiles at once (a large window, or a fast zoom crossing the
## threshold) left the excess permanently missing: `_apply_lod_tiles`'s
## reconciliation only ever acted on the current `wanted` vs. `_lod_tiles`,
## and a camera that stops moving never calls `_update_lod()` again to give
## the dropped tiles a second chance -- confirmed with a real headless
## repro (grid 512, a 1920x1080 viewport, 64 tiles wanted at the default
## zoom) before this comment was updated: `built` stuck at exactly 48 across
## five redundant `_update_lod()` calls with nothing about the camera
## changing between them. Background synthesis is exactly what
## `_lod_backlog`/`_process()` now are; the one piece still out of this
## milestone's scope is a persistent bake across sessions (the Z5 atlas
## cache, `LOD_TILING_INTEGRATION_SCOPE.md` M3).
const MAX_LOD_TILES_PER_UPDATE := 48
## How many backlog tiles `_process()` synthesizes per frame once
## `_update_lod()` couldn't fit everything into one call's
## `MAX_LOD_TILES_PER_UPDATE` budget. Small on purpose -- this runs every
## frame while a backlog exists (not once per input event like the cap
## above), so it only needs to be large enough to drain a few hundred queued
## tiles over a couple of seconds without itself becoming a per-frame stall.
const MAX_LOD_TILES_PER_CATCHUP := 6

var _lod_layer: Control   ## Child of `_camera`, drawn directly above
	## `map_view` and below every overlay (territory, provinces, the Layers
	## debug raster, previews, vectors) -- it replaces the base raster at deep
	## zoom rather than sitting on top of the stack. See its `_ready()`
	## construction site for why that distinction is load-bearing.
var _lod_debug_layer: Control   ## Child of `_lod_layer`, above its tiles --
	## the chunk-debug overlay. See its construction site in `_ready()`.
var _lod_dbg_grid := false      ## The reference's `_lodGrid`,
var _lod_dbg_colors := false    ## `_lodChunkCol` and
var _lod_dbg_labels := false    ## `_lodLabels` (reference line 10933).
var _lod_tiles: Dictionary = {}   ## `"%d,%d,%d" % [z, col, row]` -> the live
	## `Sprite2D` showing that pyramid chunk, so a pan/zoom that doesn't
	## touch a given chunk leaves its node (and the Rust call that built it)
	## alone -- see `_update_lod()`'s own doc comment on why this is what
	## keeps calling it once per mouse-motion sample affordable.
	##
	## The level is **in the key** since 2026-08-24, which retired a whole
	## parallel `_lod_tile_detail` dictionary: at the old fixed 64-cell tile
	## grid an index meant the same ground at every detail tier, so the tier
	## had to be tracked beside it and compared; under the pyramid a chunk
	## index only means anything *with* its level, and a chunk at a level
	## nobody wants any more is simply a key absent from `wanted`, which the
	## reconciliation in `_apply_lod_tiles` already frees.
	##
	## **Two levels live here at once since LOD-D3** -- the level being drawn
	## and the level above it, kept as the parent fallback (`_lod_child_level`
	## / `_lod_parent_level`). So a level change no longer empties this
	## dictionary: going one level deeper leaves every tile of the level just
	## left in `wanted` as a parent, and only the level *above that* is freed.
var _lod_backlog: Dictionary = {}   ## `"%d,%d,%d"` -> `Vector3i(z, col, row)`
	## -- chunks the most recent `_update_lod()` wanted but couldn't fit inside
	## `MAX_LOD_TILES_PER_UPDATE`'s per-call synthesis budget. Replaced
	## wholesale on every `_update_lod()` call (never merged), so a camera
	## move that stops wanting a backlogged tile drops it for free the next
	## time `_update_lod()` runs, rather than `_process()` wastefully
	## building it anyway. See `MAX_LOD_TILES_PER_UPDATE`'s own doc comment
	## for why this queue exists at all.
var _lod_backlog_grid := Vector2i.ZERO   ## The geometry `_lod_backlog`'s
var _lod_backlog_origin := Vector2.ZERO   ## entries were computed against --
var _lod_backlog_size := Vector2.ZERO   ## `_process()` reuses it rather than
	## re-deriving it from the camera, since it is exactly what the
	## `_update_lod()` call that filled the backlog already had on hand, and is
	## guaranteed current: any camera motion that would invalidate it also
	## calls `_update_lod()`, which replaces the whole backlog (and this
	## geometry) before `_process()` next runs.
	##
	## A `_lod_backlog_n` (tiles per axis) sat beside these until LOD-D3 and is
	## gone rather than kept: the backlog now holds **two levels at once**
	## (`_lod_parent_level`), so there is no single tiles-per-axis for it.
	## Every consumer derives it from the tile's own level instead -- one
	## fewer thing that can be right for one of the two.

## **LOD-D6.** `"%d,%d,%d"` -> `Vector3i(z, col, row)` for every chunk handed
## to the background synthesiser and not yet landed.
##
## Distinct from `_lod_backlog`, which is the chunks nobody has *asked* for
## yet: a tile in flight must not be asked for twice, and a tile that lands
## after its chunk stopped being wanted must be dropped rather than added.
## `_drain_lod_tiles()` is the only thing that removes an entry.
var _lod_pending: Dictionary = {}

## **How many times one chunk may be re-requested after the engine dropped it**
## (`_reconcile_lod_pending()`), per world. A bound, not a tuning: it exists so a chunk the
## coloriser refuses for good (an index outside its level) costs two retries and then stops,
## instead of `_update_lod()` -> request -> drop -> `_update_lod()` for ever. Two covers a
## drop caused by a re-render landing mid-request (the second ask is against the new
## generation); a chunk that fails twice is not coming. Planet-look item 5, 2026-12-01.
const LOD_REDROP_MAX := 2

## `"%d,%d,%d"` -> how many times `_reconcile_lod_pending()` has re-requested that chunk after
## a drop. Erased when the chunk lands, cleared with the world (`_clear_lod_tiles()`).
var _lod_redrops: Dictionary = {}

## **LOD-D6's tile cache** -- `"%d,%d,%d"` -> a detached `Sprite2D`, kept alive
## after its chunk left the view so that panning back or re-entering a level
## costs no synthesis at all. `_lod_cache_order` is the LRU order, oldest
## first, and the cap is the quality tier's `cache_tiles`
## (`lod_worker::budget_for_tier`).
##
## A parked tile is `remove_child`ed from `_lod_layer`, not freed, so it draws
## nothing while parked. `_clear_lod_tiles()` frees the whole cache: every
## entry belongs to the world and appearance that built it, and the engine's
## own cache key is what decides that -- this side must never outlive it.
var _lod_cache: Dictionary = {}
## LRU order of `_lod_cache` keys, oldest first. `_park_lod_tile` appends, `_restore_lod_tile` and
## eviction erase, `_drop_lod_cache` empties it; it must always mirror `_lod_cache`'s keys (see the
## comment above).
var _lod_cache_order: Array[String] = []

## **LOD-D6's escape hatch, for probes and for a binary that cannot thread.**
##
## `true` puts tile synthesis back on the main thread, inside `_update_lod()`,
## exactly as it ran before LOD-D6. It changes no pixel -- both paths end in
## `lod_worker::LodSnapshot::render_tile`, which is the milestone's whole
## determinism argument -- only *when* the tile appears.
##
## It exists because several committed probes read `_lod_tiles` one to four
## frames after moving the camera and assert on what they find
## (`_d3morph_probe`'s level census, `_mapsharp_probe`'s two
## nothing-owed-to-a-redraw pixel diffs, `_lodsweep_probe`'s planted-defect
## runs, which erase entries from `_lod_tiles` and re-capture three frames
## later). Those probes test the *compositor*, not the threading, and a
## deterministic tile arrival is the premise they were written against. They
## set this, in one line each, and keep testing what they were built to test.
##
## It is also what `_update_lod()` falls back to against a binary built before
## `lod_prepare` existed, so an older `.dll` degrades to the pre-D6 behaviour
## rather than to a blank pyramid.
var _lod_sync := false

## The engine's answer to `lod_budget()` for the live quality tier, re-read
## once per `_update_lod()` call rather than per tile. Empty against a binary
## built before LOD-D6, which is what `_lod_budget_value()` tests.
var _lod_budget: Dictionary = {}

## **LOD-D3's morph table**: pyramid level -> how far that level has faded in
## at the current zoom, `WorldGen::lod_morph` (`lod_bridge::morph_for_zoom`).
##
## Rebuilt by each `_update_lod()` for the at most two levels on screen, rather
## than asked per tile: it is a function of the zoom and the level only, so a
## per-tile call would be sixty crossings of the gdext boundary per mouse-motion
## sample for two distinct answers. `_process()`'s backlog drain reads the same
## table for the same reason the geometry above is cached -- any camera motion
## that would stale it runs `_update_lod()` first.
var _lod_morph: Dictionary = {}

## The level `_update_lod()` last chose, and the level drawn **beneath** it.
##
## **LOD-D3's parent fallback.** `_update_lod()` wants both: the chosen level's
## tiles, and the tiles one level up covering the same ground. The second set
## costs about a quarter of the first (a parent tile covers four children) and
## it is what removes holes -- a child that has not been synthesised yet has
## its parent underneath rather than the base map, and a level change reuses
## the level it came from instead of freeing it and leaving bare ground.
##
## `-1` for both when nothing is live, and `_lod_parent_level` is `-1` at level
## 0, which has no parent: a tile at level 0 blends against `map_view` through
## the shader's `base_tex` instead, which is also what every tile does on the
## frame the pyramid first comes up.
var _lod_child_level := -1
## Pyramid level currently held as the parent layer; set from `pz` in `_update_lod` and compared
## against `_lod_child_level` in `_refresh_lod_blend`.
var _lod_parent_level := -1

## Whether a parent level is wanted at all -- **false until the camera has
## changed pyramid level at least once since the pyramid came up**, or true
## from the first call when the pyramid came up a whole level or more past its
## own threshold (a jump entry, `LOD_JUMP_ENTRY_RATIO`, 2026-12-08).
##
## This is the scope's entry rule, kept as one flag rather than inferred from
## the levels: *"the entry level's parent is `map_view.texture` sampled
## linearly. The 0.15 s layer tween is removed, and `t` supplies the fade."*
## The transition the pyramid coming up has to survive is the whole LAYER
## against the base map, and the only thing that can fade that is the entry
## level's own `t` against `base_tex`. Give the entry level a parent TILE and
## the parent arrives opaque, the base map is covered immediately, and the
## fade has nothing left to do -- measured at `mean |dL*|` 2.34 on entry
## (512x384, seed 483920) against 2.25 before this milestone, i.e. no better.
##
## A flag rather than "is `z` one more than last time": it has to stay false
## for the entry level's whole band and then true for good, and it has to be
## right when the camera jumps more than one level in a notch, which
## comparing adjacent levels is not.
var _lod_parents_due := false

## **EF-9.4's toggle** (`ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §8.3): `-1`
## follows the quality tier's `ef9_refine` budget value (`lod_budget()`: `true`
## on Balanced, Quality and Ultra, `false` on Performance -- Ruling CL,
## 2026-10-18, `LodBudget::ef9_refine`), `0` forces it off and `1` on for this
## session. Set by `set_ef9_refine()`; the D0 harness
## (`_lodsweep_probe.gd --ef9 on|off`) is its caller today -- no menu row draws
## it yet.
var _ef9_override := -1
## Per-call EF-9.4 roles, `key -> EF9_ROLE_PROMOTED`, rebuilt by every
## `_update_lod()`: the `z0 + 1` tiles the continuous model wants this call
## (`_ef9_plan()`). **Empty means no `z0 + 1` layer**; whether the per-pixel
## weight runs at all is `_ef9_on`, and with that false every branch below is
## today's by control flow, not by a computation that happens to agree.
var _ef9_roles: Dictionary = {}
## Whether EF-9's continuous model drove the last `_update_lod()`: enabled, a
## world with a boost field that boosts something, and a `.dll` that answers.
## `false` for the whole session while EF-9 is off.
var _ef9_on := false
## EF-9's boost field is being built on its own thread (`lod_ef9_boost()` answered
## `pending`; Ruling CL item 4). Until it lands the view draws today's picture;
## `_process()` polls and redraws the moment it is ready, and keeps itself
## alive while this is true. Reset by every `_update_lod()`.
var _ef9_wait := false
## The last plan's state for `ef9_state()` (probes): `basis`, `promoted`;
## `{}` when EF-9 did not run.
var _ef9_last: Dictionary = {}
## `lod_continuous_level()` and `lod_ef9_gain()` at the last `_update_lod()` --
## the two per-call uniforms of the per-pixel weight (`lod_tile.gdshader`).
var _ef9_lam := 0.0
var _ef9_gain := 0.0
## The boost texture (`lod_ef9_boost_texture()`), its texels per axis, and the
## engine cache key it was fetched under; refetched only when the key moves
## (another world, a sculpt, a sea-level change -- `Ef9Cache::key_for`).
var _ef9_boost_tex: Texture2D = null
var _ef9_boost_n := 0
var _ef9_boost_key := ""
## Whether any tile material was switched to the per-pixel weight, so the
## today's-path blend switches them back (live and parked) once EF-9 stops.
## `false` for the whole session while EF-9 is off.
var _ef9_pp_used := false
## The keys `_update_lod()` wanted on its last EF-9 call; `_drain_lod_tiles()`
## installs nothing else while `_ef9_on`. Empty whenever EF-9 is off.
##
## Why (2026-10-18, measured): a `z0 + 1` tile requested before a level switch
## can land after it, outside the view, as a tile of the new drawn level. Its
## parent is not in the new parent set, so `_refresh_lod_blend()`'s all-or-none
## rule turned the whole level to the base-map blend for one frame -- seed
## 71077345, 512x384, sweep, frames 220 -> 222: T_i 5.84 and 5.87 against about
## 1.0 around them, the boundary ratio 5.71. Off, nothing is requested a level
## ahead, so today's drain is unchanged.
var _ef9_wanted: Dictionary = {}
## A `z0 + 1` tile of the continuous model: drawn with its own per-pixel
## weight over the `z0` layer (`_refresh_ef9_blend()`).
const EF9_ROLE_PROMOTED := 1
## Whether LOD tile mode is on; written only by `_set_lod_active` (the single authority), read by
## `_update_lod`, `_sync_info_tiles` and `visible_grid_rect`.
var _lod_active := false

## Set when something this file would have asked `WorldGen` was skipped because a worker held
## it (`_generating()`): a camera move's `_update_lod()`, or a Layers pick. Cleared by
## `_resume_after_engine_busy()`, which replays them. A flag and not "always replay" so a run
## that skipped nothing costs the viewport nothing.
var _engine_skipped := false
## Narrower than `_engine_skipped`: a Layers pick (`_debug_view`) that `set_debug_layer()` could
## not build yet. Kept apart so a skipped camera move does not re-render a field raster.
var _debug_pick_deferred := false
## **§2.5's "Tiled LOD — `auto on zoom` (default) · `manual`", the reference's
## `state.lodAuto` (line 13479).**
##
## The reference gates exactly one thing on it: the wheel handler's
## `if(state.lodAuto && !_lodOn && e.deltaY<0 && ...) enterLodFromView(...)`
## (line 13986). It never prevents the LOD view from being entered, only from
## being entered *by zooming*. That distinction is why `manual` is a usable
## mode there and would be a trap here without the request below -- a
## suppressor with no way in makes deep detail unreachable, which is worse
## than not offering the choice.
##
## So: `_lod_auto` false suppresses automatic entry, and
## `request_lod_entry()` is the way in. Once entered, manual mode keeps the
## pyramid up while the camera stays past the threshold and drops it on the
## way out, exactly as auto does -- the mode is about *entering*, not about
## staying.
var _lod_auto := true
## Set true by `request_lod_entry()` (a manual entry into LOD) while `_lod_auto` is off; cleared in
## `_update_lod` and `set_lod_auto`, and tested by `_update_lod` when deciding whether to stay in
## LOD.
var _lod_manual_request := false

## The export tile-border preview (`#lodShowGrid` / `drawExportTileGrid`).
## `_export_grid_cols`/`_rows` mirror `data_manager_window.gd`'s `_tx_cols`/
## `_tx_rows`; that window pushes them here whenever they change, so this is a
## cache of one authority rather than a second one.
var _export_grid_layer: Control
## Whether the export tile-border preview is shown; set by `set_export_tile_grid`, read by
## `_set_lod_active` (hidden while LOD is active) and `export_tile_grid_enabled`.
var _export_grid_on := false
## Export split's column count, cached from `data_manager_window.gd` by `set_export_tile_grid`;
## `_draw_export_tile_grid` draws `cols - 1` dividers.
var _export_grid_cols := 4
## Export split's row count, cached by `set_export_tile_grid`; `_draw_export_tile_grid` draws `rows
## - 1` dividers.
var _export_grid_rows := 4

## Bind the engine bridge: forward its world-change signals to `refresh()` /
## `refresh_annotations()` and bind the LOD-D7 info-tile manager. Call once, after `_ready()`. Must
## never be skipped -- every `_bridge` read below assumes it ran.
func setup(bridge: EngineBridge) -> void:
	_bridge = bridge
	## Ruling HG: the overlay asks the engine where each settlement's marker stands beside the drawn river, and asks
	## again when the world's `civ.bank_sites` switch is flipped (no regenerate: the switch moves no settlement).
	overlay.set_bank_resolver(_bridge.settlement_bank_offsets)
	_bridge.bank_params_changed.connect(overlay.bank_stale)
	_bridge.drawing_params_changed.connect(_on_drawing_params_changed)
	## Queue item 2a (2026-11-30): the live map's roads never build the markers' table here (`refresh`, `roads(false)`);
	## an export copy reads the exact ones, and the drawn ones are read again when the table lands.
	overlay.set_roads_source(_bridge.roads)
	_bridge.roads_landed.connect(_on_roads_landed)
	## Ruling LA (a): every repaint of the map comes through `color_texture()`, which emits this; the frame follows
	## the look, the colour space and the grid, all of which only change with such a repaint.
	_bridge.color_texture_rebuilt.connect(_rebuild_plate_frame)
	## AP-5 (Ruling CQ Q3): the engine's feature-icon switch, before any
	## texture is built (the bridge applies it at every build).
	bridge.feature_icon_overlay = PACK_FEATURE_ICONS
	bridge.sprite_area_blit = PACK_SPRITE_AREA_BLIT
	bridge.premultiplied_bake = PACK_PREMULTIPLIED_BAKE
	if _info != null:
		_info.bind(bridge)
	## A good run repaints everything (`refresh()`, which frames the new world); a FAILED
	## one leaves the old world standing, so it only replays what `_process`, `_update_lod` and
	## `set_debug_layer` skipped while the worker held the engine (`_resume_after_engine_busy`).
	bridge.generation_finished.connect(func(ok: bool):
		if ok:
			refresh()
		else:
			_resume_after_engine_busy())
	bridge.world_loaded.connect(refresh)
	## Ruling FS (2026-11-17): an `urban_*` switch changes how every town is laid out, so the map's cached town
	## layouts and planned boxes are dropped and re-laid on the next draw (`EngineBridge.urban_params_changed`).
	## Guarded for a bridge script from before the signal.
	if bridge.has_signal("urban_params_changed"):
		bridge.urban_params_changed.connect(forget_all_urban_layouts)
	## The landmark pass and the viewshed refine set `bridge.generating` too but change no tiles'
	## world, so the same replay is all they owe the viewport.
	bridge.landmark_refine_finished.connect(func(_r: Dictionary): _resume_after_engine_busy())
	## The landmark pass's placements reach the map through here and nowhere
	## else. Connected in the ONE place that owns `overlay` rather than left to
	## whoever presses the button: `CivilizationWorkspace._lm_run()` was the
	## only caller of `landmark_run()` and it did not push the result at the
	## map, which is the second half of the owner's 2026-09-01 report -- the
	## pass placed 239 landmarks and `MapOverlay._landmarks` stayed `[]`
	## forever, so the rings only ever appeared if the user happened to go to
	## Cartography afterwards and drag an icon. A caller that forgets is the
	## bug; a caller that cannot forget is the fix.
	bridge.landmark_finished.connect(func(_r: Dictionary):
		refresh_annotations()
		_resume_after_engine_busy())
	## RV-4: every repaint (`EngineBridge.color_texture()`, the one door every
	## `map_view.texture = ...` line goes through) rebuilds the shore field
	## beside the map texture, so the base map's shoreline follows it here.
	if bridge.has_signal("color_texture_rebuilt"):
		bridge.color_texture_rebuilt.connect(_apply_shore_field)
		## Ruling HV: the coastline is contoured from the same shore field, so it goes stale with the same signal (its own
		## connection: `_apply_shore_field` is also reached from the river-fit path, which does not change the field).
		bridge.color_texture_rebuilt.connect(_refresh_coast_lines)

## **The base map's smooth shoreline** (RV-4, and "Coastlines and lake shores
## are pixel-stepped", 2026-09-27). `map_view` draws the map NEAREST, so its
## coast used to follow cell edges -- a stair-step at fit zoom and x1.4.
## `map_shore.gdshader` redraws only the pixels between a water cell centre and
## a land one, splitting them along `WorldGen::shore_field_texture`'s
## sub-cell shoreline with an antialiased edge; every other pixel is the
## nearest texel as before, so land keeps its crisp cells and every style
## preset's colours (the texture's bytes are untouched).
##
## Called after each map rebuild (`color_texture_rebuilt`) and once from
## `_ready`. Must never leave the material on with a field from another world:
## no field (a binary without the binding, mid-generation, or the reference
## look, which builds none) turns it off, and the shader itself ignores a
## field whose size is not the texture's.
const MAP_SHORE := preload("res://shell/map_shore.gdshader")
## Ruling HV: the overlay's coastline source: the bridge's trace, or `null` while the engine cannot be read (a generation
## holds `WorldGen`, so a read from a draw or a click then would panic); the overlay keeps the trace stale and asks again.
func _fetch_coast():
	if not _engine_readable():
		return null
	return _bridge.coast_lines()

## Ruling HV: tells the overlay its coastline is out of date and where to fetch it again (the bridge's `coast_lines`),
## from the shore field the map was last drawn from. Called with every repaint and after the border lines (`refresh`),
## since the trace leaves out runs that follow one. The trace itself runs only when the Coast layer or an export wants it.
func _refresh_coast_lines() -> void:
	if overlay != null and _bridge != null and overlay.has_method("set_coast_source"):
		overlay.set_coast_source(_fetch_coast)

## Install or refresh the smooth-shoreline material on `map_view` from the bridge's shore field
## (RV-4); turns it off when the bridge has none. See the block above for the reasoning.
func _apply_shore_field() -> void:
	if map_view == null:
		return
	var mat := map_view.material as ShaderMaterial
	if mat == null:
		mat = ShaderMaterial.new()
		mat.shader = MAP_SHORE
		map_view.material = mat
	var fld: Texture2D = _bridge.shore_field_texture() if _bridge != null and _bridge.has_method("shore_field_texture") else null
	mat.set_shader_parameter("shore_field", fld)
	mat.set_shader_parameter("shore_on", fld != null)
	_apply_river_paint()

## **RIM-1/RIM-6: the rivers painted into the map** (Ruling BU). Hands
## `map_shore.gdshader` the river distance field, the styled river colour map,
## the width the field was built for and (RIM-2) the preset's bank-outline
## strength and ink (`river_paint_params`; strength 0 draws no outline), and
## switches the painting on when
## all of them exist, the shore field does (the river merges into it), the
## Rivers layer is on and no field view covers the map. Called with the shore
## field after every repaint, by the Rivers switch and by the field views --
## the three things that change the answer. Must never leave the painting on
## with a field from another world: the shader itself ignores a field whose
## size is not the map's grid at one or two texels a cell. When it is off for
## want of a field the overlay's stroke is the river (`rivers_painted()` is
## what it asks), so a river is never both drawn twice and never lost.
func _apply_river_paint() -> void:
	if map_view == null or _bridge == null:
		return
	var mat := map_view.material as ShaderMaterial
	if mat == null:
		return
	var fld: Texture2D = _bridge.river_field_texture() if _bridge.has_method("river_field_texture") else null
	var col: Texture2D = _bridge.river_color_texture() if fld != null else null
	var params: Dictionary = _bridge.river_paint_params() if fld != null and _bridge.has_method("river_paint_params") else {}
	## `fld` is null while `generating` (the three river reads above are gated).
	var on := fld != null and col != null and not params.is_empty() 		and _engine_readable() and _debug_view == "off"
	mat.set_shader_parameter("river_field", fld)
	mat.set_shader_parameter("river_color", col)
	mat.set_shader_parameter("river_width", float(params.get("width", 1.0)))
	## RZ (owner, 2026-11-11): the visibility law's scale, from the world (`river_stroke::set_scale`).
	mat.set_shader_parameter("river_fit_ppc", float(params.get("fit_ppc", 0.46)))
	mat.set_shader_parameter("river_open_start", float(params.get("open_start", 0.044)))
	## RIM-2: the bank outline. A cdylib without the keys hands 0.0 -- off --
	## never a plausible strength; the ink is the preset's own river ink and is
	## only read by the shader when the strength is above 0.
	mat.set_shader_parameter("river_bank", float(params.get("bank", 0.0)))
	mat.set_shader_parameter("river_bank_color", params.get("bank_color", Vector3.ZERO))
	## Ruling HG: everything that changes the river this hands the shader (a repaint, the look's river width, the
	## window the zoom law reads) also changes where a settlement's marker stands beside it.
	if overlay != null:
		overlay.bank_stale()
	## RR (Ruling ES): the detail field (heads from x4, white water and falls from x16) and the
	## look's translucency and arid-floodplain strengths. A cdylib without them hands null / 0.0,
	## which the shader reads as the pre-RR look -- never a plausible strength.
	var det: Texture2D = _bridge.river_detail_texture() if fld != null and _bridge.has_method("river_detail_texture") else null
	mat.set_shader_parameter("river_detail", det)
	mat.set_shader_parameter("river_detail_on", det != null)
	mat.set_shader_parameter("river_translucency", float(params.get("translucency", 0.0)))
	mat.set_shader_parameter("river_floodplain_arid", float(params.get("floodplain_arid", 0.0)))
	mat.set_shader_parameter("river_wet_bank", float(params.get("wet_bank", 0.0)))
	mat.set_shader_parameter("river_on", on)

## Build the whole node stack under `_camera` in draw order (base map, LOD tile layer, territory,
## provinces, field view, paint/preview rasters, vector overlay, tool overlay, export grid) and
## then the fixed-size HUD children (scale bar, Layers button, readouts, navpad). Order is
## load-bearing -- see the per-layer notes. Never add a raster above `overlay`.
func _ready() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_PASS
	## A dialog that opens during a pan gets the button's release instead of this node, and the map then followed the mouse
	## with no button down once it closed. Opening takes the focus from the main window, so a pan ends there.
	get_window().focus_exited.connect(func(): _panning = false)

	## `_camera`'s own logical `size` always equals the viewport's real size
	## (full-rect, same as before) -- `scale`/`position` handle zoom/pan on top
	## of that, which is why `overlay`'s existing `_displayed_rect()` fit-scale
	## math (written entirely in its own local space) needed no changes at all
	## to keep working under a scaled parent.
	##
	## Its size is set by hand (`_fit_camera`) and not by full-rect anchors: with those, writing `position` works the size out
	## anew from the parent's, and while this node is out of the tree, as during a change of form, the parent counts as 0 x 0.
	## After a few quick changes the map was then ten times too large, or gone (2026-12-23).
	_camera = Control.new()
	_camera.size = size
	resized.connect(_fit_camera)   # before every other listener: they measure what is fitted to it
	_camera.mouse_filter = Control.MOUSE_FILTER_PASS
	add_child(_camera)

	## Ruling LA (a): the plate frame, under the map and outside it (see `_frame_layer`).
	_frame_layer = Control.new()
	_frame_layer.set_anchors_preset(Control.PRESET_FULL_RECT)
	_frame_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	## Nearest, as the map's own raster (`_raster()`), so the frame's texels meet the map's at one zoom law.
	_frame_layer.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_frame_layer.draw.connect(_draw_plate_frame)
	_camera.add_child(_frame_layer)

	map_view = _raster()
	_camera.add_child(map_view)
	## The smooth shoreline's material, off until a field arrives.
	_apply_shore_field()

	## Deep-zoom tile overlay (`LOD_TILING_INTEGRATION_SCOPE.md` milestone
	## M1): directly over `map_view` and under *every* overlay, because a
	## refined tile stands in for the blocky base pixels -- it is the base
	## map at deep zoom, not something drawn on top of it. Starts fully
	## transparent and empty; `_update_lod()` is the only thing that ever
	## adds children to it.
	##
	## A tile carries the **same coloriser the map itself runs**, evaluated
	## at tile resolution (`render::render_biome_tile_rgba`, LOD-D2). Two
	## earlier answers are worth knowing about: until 2026-08-23 it carried
	## `render_height_tile_rgba`'s hypsometric ramp, which is the reference's
	## *Relief* view mode, and covering the biome-coloured plate with it is
	## exactly the owner's "a zoom action exposes the underlying heightmap";
	## from then until 2026-09-21 it carried a relief-detail shade ratio the
	## shader multiplied into `map_view`'s own colour, which agreed with the
	## map by construction and could not add detail the map did not have.
	##
	## **This node's position in the stack is load-bearing, and once got it
	## wrong.** It used to be added after `territory_view`, `province_view`
	## and `_debug_layer`, on the reading that "above the base raster" meant
	## "above everything raster." It does not: those three are overlays that
	## happen to be rasters. `_update_lod()` turns this layer on whenever the
	## fit scale exceeds one screen pixel per cell -- which a 384x256 grid in
	## a 900px-wide viewport already does at `_zoom == 1.0`, no zooming
	## needed -- and at `modulate.a == 1.0` its opaque tiles then covered the
	## faction fill, the province boundaries and every one of the Layers
	## popover's field views completely. The popover still highlighted the
	## picked row, `debug_view()` still echoed it back, and the map did not
	## change: the owner's "a host of options such as layers dont work"
	## (2026-08-20), reproduced live and fixed by these four lines moving up.
	_lod_layer = Control.new()
	_lod_layer.set_anchors_preset(Control.PRESET_FULL_RECT)
	_lod_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_lod_layer.modulate.a = 0.0
	_camera.add_child(_lod_layer)

	## Chunk-debug overlay -- the reference's `drawLODChunkDebug` (line 10946),
	## reached there from `drawLODView`'s tail and gated on the same three
	## toggles. A CHILD of `_lod_layer` rather than a sibling, deliberately:
	## it inherits `_lod_layer`'s own `modulate:a`, so the overlay appears and
	## leaves exactly with the tiles it annotates instead of popping a frame
	## early. (That alpha was a 0.15 s tween until LOD-D3 and is a straight
	## on/off now -- the fade moved into the tiles themselves, as a per-level
	## morph; `_set_lod_active()` says why. The overlay still arrives and
	## leaves with the layer, which is all this note ever depended on.)
	## `z_index` puts it above the `Sprite2D` tiles
	## added to the same parent later; `_clear_lod_tiles()` only frees nodes
	## it tracks in `_lod_tiles`, so this one survives a level change.
	_lod_debug_layer = Control.new()
	_lod_debug_layer.set_anchors_preset(Control.PRESET_FULL_RECT)
	_lod_debug_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_lod_debug_layer.z_index = 1
	_lod_debug_layer.visible = false
	_lod_debug_layer.draw.connect(_draw_lod_debug)
	_lod_layer.add_child(_lod_debug_layer)

	territory_view = _raster()
	province_view = _raster()
	territory_view.visible = false
	province_view.visible = false
	_camera.add_child(territory_view)
	_camera.add_child(province_view)
	religion_view = _raster()
	_camera.add_child(religion_view)
	_religion = RELIGION_WASH_SCRIPT.new()
	add_child(_religion)
	_religion.setup(self, religion_view, self)

	## The Layers popover's field raster (`cartalith-render/src/sample.rs`'s debug views),
	## directly over the three base rasters and under everything vector --
	## the reference's own debug overlay sits in exactly that slot, blended
	## over the base map by its `dbgOpacity` slider rather than replacing it.
	## Empty and fully opaque by default; nothing shows until a view is
	## picked, and `modulate.a` is what the popover's opacity slider drives.
	_debug_layer = _raster()
	_camera.add_child(_debug_layer)
	## LOD-D7: the info views' deep-zoom tile layer, directly above the raster
	## it supersedes at depth. The raster stays beneath as the fallback.
	_info = INFO_TILES_SCRIPT.new()
	_info.setup(_camera, _debug_layer, _bridge, _lod_tile_rect)

	## One shared draft-preview layer for every tool whose result is a full
	## raster (`build_sculpt_preview_texture`, `build_paint_preview_texture`)
	## rather than vector geometry `tool_overlay` already covers -- so Sculpt/
	## Paint (and anything landing later) never need their own `TextureRect`
	## wired into this file. Above `_lod_layer` and below `overlay`, matching
	## the same "raster first, vectors on top" order the base layers already
	## use. Empty texture = invisible; nothing shows until a caller sets one.
	## **Ruling BR's "original" raster, under the draft.** While a paint tool is
	## armed `paint_original.gd` puts the layer's as-generated classification
	## here (the engine's own `bclass`/`cterrain` field, which carries no paint
	## override) at the slider's opacity, so the painter can compare their hand
	## paint against what the generator made. Added BEFORE `_preview_layer` so a
	## live dab is never hidden by it, and after `_debug_layer` so it reads over
	## the base map and any Layers-popover field. Empty and invisible until
	## `set_paint_original()` is given a texture. A viewing aid only: nothing
	## here reads or writes world data, a save or an export.
	_paint_orig_layer = _raster()
	_paint_orig_layer.visible = false
	_camera.add_child(_paint_orig_layer)

	_preview_layer = _raster()
	_camera.add_child(_preview_layer)

	overlay = Control.new()
	overlay.set_script(OVERLAY_SCRIPT)
	overlay.set_anchors_preset(Control.PRESET_FULL_RECT)
	_camera.add_child(overlay)
	## The landmark filter and zoom law the user last chose (owner, 2026-10-19),
	## applied before anything draws so the first frame already honours them.
	_apply_landmark_prefs()
	## Every map interaction the overlay reports is relayed only while no
	## generate is running -- `_generating()` says why, and the owner report it
	## closes. One gate at the relay, rather than one per listener: the
	## listeners (right dock, workspaces, tools, the context card) are many,
	## and a new one would otherwise have to remember it.
	overlay.settlement_selected.connect(func(d, i):
		if not _generating(): settlement_selected.emit(d, i))
	overlay.settlement_hovered.connect(_on_hovered)
	overlay.landmark_selected.connect(func(d, i):
		if not _generating(): landmark_selected.emit(d, i))
	overlay.icon_selected.connect(func(d, i):
		if not _generating(): icon_selected.emit(d, i))
	overlay.landmark_hovered.connect(func(d, i):
		if not _generating(): landmark_hovered.emit(d, i))
	overlay.cursor_sampled.connect(_on_sampled)
	overlay.map_clicked.connect(func(gx, gy):
		if not _generating(): map_clicked.emit(gx, gy))
	overlay.map_dragged.connect(func(gx, gy):
		if not _generating(): map_dragged.emit(gx, gy))
	overlay.map_released.connect(func(gx, gy, valid):
		if not _generating(): map_released.emit(gx, gy, valid))
	overlay.map_stroke_sample.connect(func(gx, gy, pressure, tilt_x, tilt_y, is_pen):
		if not _generating(): map_stroke_sample.emit(gx, gy, pressure, tilt_x, tilt_y, is_pen))
	overlay.map_right_clicked.connect(func(gx, gy, hit, pos):
		if not _generating(): map_right_clicked.emit(gx, gy, hit, pos))
	overlay.context_requested.connect(func(req):
		if not _generating(): context_requested.emit(req))
	## The town-layout layer pulls its own data, one deferred batch at a time,
	## because generating a town is real engine work and only the overlay knows
	## which towns are on screen and large enough to be worth drawing. This is
	## the whole of the reference's `_umModelFor` scheduling queue that this
	## port keeps -- `URBAN_MORPHOLOGY_SCOPE.md` puts its LRU and its
	## `setTimeout(...,0)` pump explicitly out of scope (a workaround for the
	## browser's single thread), and the overlay's own index-keyed dictionary,
	## dropped whole on every `set_civ_data`, but that is not the
	## only invalidation this shell needs: `forget_urban_layout()` below
	## drops one settlement's cached layout (a Town plan edit) and
	## `forget_all_urban_layouts()` drops every one (a generation-rules
	## edit), both wired to real callers.
	overlay.urban_layouts_needed.connect(_on_urban_layouts_needed)

	## §4.5.1's tool feedback (Region marquee, Measure ruler) -- above
	## `overlay` in draw order so it's never hidden behind terrain/vector
	## data, `MOUSE_FILTER_IGNORE` always so it never competes with
	## `overlay`'s own hit-testing for the click that feeds it.
	tool_overlay = ToolOverlay.new()
	tool_overlay.set_anchors_preset(Control.PRESET_FULL_RECT)
	tool_overlay.overlay = overlay
	_camera.add_child(tool_overlay)

	## **Export tile borders** -- the reference's `#lodShowGrid`, "Show tile
	## borders on the map" (reference line 1281), whose handler sets
	## `_showExportGrid` and whose draw is `drawExportTileGrid()` (line 9602).
	##
	## `DCC_SHELL_SPEC.md` §2.5 lists it beside the off/grid/colours segment,
	## under "Chunk debug overlay ... + tile borders", and reading the spec
	## alone makes it look like a fourth chunk-debug toggle. **It is not**, and
	## `UNWIRED_FUNCTIONS.md` said so wrongly before the reference was read:
	## the spec groups the two because the reference PANEL puts the checkbox
	## under the same accordion, but the two are different features over
	## different data.
	##
	##   - The chunk-debug segment annotates live pyramid tiles, and its draw
	##     runs inside `drawLODView`'s tail -- LOD ON.
	##   - This draws the **export** split: `refCols` x `refRows` (reference
	##     lines 1276-1277, the Cols/Rows number fields of the tile-export
	##     block), dashed, over the whole map, and its call site is guarded
	##     `if(_showExportGrid && !_lodOn)` at line 8658 -- LOD **OFF**.
	##
	## So it belongs here, a sibling of the overlays and NOT a child of
	## `_lod_layer`, and its cols/rows come from `DataManagerWindow`'s own
	## `_tx_cols`/`_tx_rows` (the same two numbers the export writes, defaulting
	## 4x4 there against the reference's 2x2) rather than from a second store
	## free to disagree with what Export actually emits.
	_export_grid_layer = Control.new()
	_export_grid_layer.set_anchors_preset(Control.PRESET_FULL_RECT)
	_export_grid_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_export_grid_layer.z_index = 2
	_export_grid_layer.visible = false
	_export_grid_layer.draw.connect(_draw_export_tile_grid)
	_camera.add_child(_export_grid_layer)

	## MS-1 S4.4: the chrome is built by `_build_chrome()`, the one path `_ready()` and a class swap's
	## `rebuild_chrome()` both take, so a swapped viewport cannot differ from a cold one's.
	_build_chrome()

	## A resize changes the native fit rect `_update_lod()` positions every
	## tile against (`displayed_origin`/`displayed_size`, computed from
	## `size`) -- without this, resizing the window while zoomed in past the
	## threshold would leave existing tiles positioned against the old
	## window size until the next zoom/pan event.
	## First, so `_update_lod()` below positions tiles against the corrected camera.
	resized.connect(_keep_view_centre_on_resize)
	resized.connect(_update_lod)
	## Ruling EQ item 4: the river opening share follows the live window. A resize that moves the river law's fit
	## re-applies the shader's river parameters and drops the live deep-zoom tiles, which are keyed on it.
	resized.connect(_on_river_view_resized)
	## ...and the navpad is the one piece of chrome positioned absolutely
	## against the *right/bottom* edge rather than anchored there, so unlike
	## the three labels it does not track a resize on its own.
	resized.connect(_apply_safe_insets)

	## `_process()` (deep-zoom backlog catch-up, see `_lod_backlog`'s own doc
	## comment) has nothing to do until `_update_lod()` first populates a
	## backlog -- disabled here rather than paying a per-frame call for a
	## dictionary that starts, and usually stays, empty.
	set_process(false)

	_apply_safe_insets()

## MS-1 S4.4: builds the map's own chrome, the nodes whose size, look and presence depend on the class (the
## Layers button, the scale bar and its rule, the readout and coordinate labels, the context chip and, on touch, the
## navpad). Called once by `_ready()` and again by `rebuild_chrome()` after a class swap; the body is the block
## `_ready()` held, moved unchanged. Everything here is a child of this node and nothing else holds it but the
## fields it sets, so `rebuild_chrome()` can free and rebuild it. Must never touch the map, the overlays or the camera.
func _build_chrome() -> void:
	## §9's chrome, all corner-anchored so it survives any dock width.
	## `false` on the scale bar: §5.4 gives it the ink and no pill.
	_scale_label = _chrome(Control.PRESET_BOTTOM_LEFT, HORIZONTAL_ALIGNMENT_LEFT, false)
	if DccTheme.is_phone():
		## The phone's label floats over the map (at the top edge, as the head of the scale unit, or in a bottom corner
		## when there is no room), over any terrain colour, and measured faint there (2026-11-17 frames): it takes the
		## same scrim and ink as its HUD siblings. `_apply_safe_insets()` sizes and squares it for the unit.
		_scale_label.add_theme_stylebox_override("normal", _hud_scrim_box())
		_scale_label.add_theme_color_override("font_color", DccTheme.c("text_dim"))
	## §5.4's rule, the half of the scale bar this port never drew. See
	## `_draw_scale_rule()` for the geometry and `_update_scale_bar()` for what
	## had to change about the label's *meaning* once a rule exists to bind it
	## to. Added before `_layers_btn` so it sits under the popover, and
	## `MOUSE_FILTER_IGNORE` because it is 120 x 5 px of chrome over a map that
	## owns every gesture in that corner.
	_scale_rule = Control.new()
	_scale_rule.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_scale_rule.set_anchors_preset(Control.PRESET_BOTTOM_LEFT, true)
	_scale_rule.grow_horizontal = Control.GROW_DIRECTION_END
	_scale_rule.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_scale_valid = not DccTheme.is_phone()
	_scale_rule.visible = _scale_valid
	_scale_rule.draw.connect(_draw_scale_rule)
	add_child(_scale_rule)
	_readout_label = _chrome(Control.PRESET_TOP_RIGHT, HORIZONTAL_ALIGNMENT_RIGHT)
	_coords_label = _chrome(Control.PRESET_BOTTOM_RIGHT, HORIZONTAL_ALIGNMENT_RIGHT)

	_layers_btn = Button.new()
	## **`flat = true` until 2026-09-07, and that suppressed the whole box.**
	## `Button` guards every state's stylebox draw with `if (!flat)`, which
	## `_apply_touch_scale()`'s own comment below already records paying for
	## once on a handset ("the pills were invisible over the terrain with only
	## their glyphs showing") -- and it fixed it *only on touch*, deliberately,
	## leaving the pointer branch drawing a bare glyph. So the desktop button
	## had no background and no border, while `ENV:900` gives it both at both
	## densities. The `flat(panel, 3)` box it carried was never drawn at all.
	##
	## `modulate` moves to white with it: `modulate` multiplies everything the
	## control draws, so tinting the glyph that way would have tinted the fill
	## underneath it too. The glyph is tinted through `icon_normal_color`
	## instead, which is the same swap `_apply_touch_scale()` makes for the same
	## reason.
	_layers_btn.flat = false
	_layers_btn.focus_mode = Control.FOCUS_NONE
	_layers_btn.icon = DccIcons.get_icon("layers", 15)
	## Icon-only, so `icon_alignment`'s `LEFT` default would hang the glyph off
	## the left edge of its own hit box. `_apply_touch_scale()` below already
	## sets this -- but only when the scale actually *changes*, and it opens
	## `if is_equal_approx(scale, _touch_scale)` against a `_touch_scale` that
	## initialises to `1.0`. So a touch device running at scale 1.0 (a tablet)
	## never reached that line and kept the misaligned default. Set at
	## construction, where it is true of every device; the copy in the scale
	## pass is left alone because it is idempotent and its comment carries the
	## OnePlus 6T history that found this class of bug.
	_layers_btn.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_layers_btn.tooltip_text = "Layers"
	_layers_btn.modulate = Color.WHITE
	for st in ["icon_normal_color", "icon_hover_color", "icon_pressed_color",
			"icon_focus_color"]:
		_layers_btn.add_theme_color_override(st, DccTheme.c("text_dim"))
	_layers_btn.set_anchors_and_offsets_preset(Control.PRESET_TOP_LEFT)
	## `ENV:900` draws this button as `width:var(--tool);height:var(--tool);
	## border-radius:8px;background:{{layersBtnBg}};border:1px solid var(--hair)`,
	## and `--tool` is **30 px** at `ENV:25` / **44 px** at `ENV:1819`'s
	## `densStr`. This shipped 26/44 with `flat(panel, 3)` and no border at all:
	## four pixels short at pointer density, the wrong radius at both, and
	## missing the one hairline that separates it from the map behind it.
	##
	## Sized off `role_px("w_fab")` rather than a literal pair, which is what
	## put a *consumer* behind that row for the first time -- it read `[36, 36]`
	## and was reachable from nothing but `_roleresolve_probe.gd`, so neither
	## column had ever been compared against the canvas it claimed to come from.
	var hit := DccTheme.role_px("w_fab")
	_layers_btn.custom_minimum_size = Vector2(hit, hit)
	## All four states, not `normal` alone: with `flat` off, any state left
	## unset falls through to the project theme's own `Button` box, which is not
	## this design. The canvas gives the button exactly two appearances
	## (`layersBtnBg`, closed and open) and no hover rule, so hover keeps the
	## closed box and the two pressed states take the open one -- a press here
	## *is* the thing that opens the popover.
	## `disabled` is in the list even though this button is never disabled:
	## `Button::get_minimum_size()` takes the **largest** of every state box, so
	## one un-overridden state's content margins set the control's width. Left
	## out, the project theme's own `disabled` box laid this button at 35 x 30
	## against a 30 x 30 minimum -- measured by `_fixahud_probe.gd`, which is
	## the only reason it was noticed at all.
	for st in ["normal", "hover", "focus", "disabled"]:
		_layers_btn.add_theme_stylebox_override(st, _layers_box(false))
	for st in ["pressed", "hover_pressed"]:
		_layers_btn.add_theme_stylebox_override(st, _layers_box(true))
	_layers_btn.pressed.connect(func(): layers_button_pressed.emit())
	add_child(_layers_btn)

	## §5.2's context chip, the second item of the top-left cluster (`gap:8px`
	## after the Layers button). Empty until `set_viewport_context()` first
	## writes it, and hidden while empty rather than drawing a bare pill.
	##
	## `MOUSE_FILTER_PASS`, not `IGNORE` (except on the phone: Ruling JH item 3, `set_viewport_context()`): the chip carries the one sentence that
	## says which part of the design's string this port cannot answer, and a
	## `Label` needs to receive the pointer to show a tooltip at all. `PASS`
	## forwards the event on rather than swallowing it, and `_input()` above --
	## which runs before GUI dispatch entirely -- is what pans and zooms the
	## camera, so nothing about navigation changes over these ~90 px.
	_vp_context = DccTheme.mono_label("", "text_dim", DccTheme.FS_SMALL, 2)
	_vp_context.add_theme_stylebox_override("normal", _hud_scrim_box())
	_vp_context.mouse_filter = Control.MOUSE_FILTER_PASS
	_vp_context.visible = false
	add_child(_vp_context)

	_build_navpad()
	## `MAP_CONTEXT_SCOPE.md` s.7.3 (fork F5b): the tablet's brush edge sliders. Built on every class and hidden by
	## itself off the tablet or with no brush armed (`edge_sliders.gd`'s header); added last, so it draws above the map's
	## other chrome and its rails take their own touches (`MAP_CHROME_META`).
	add_child(EDGE_SLIDERS.new())

## MS-1 S4.4 (`MOBILE_SHELL_MS1_SPEC.md` section 3.5, `S4_INVENTORY.md` section 17): refreshes the chrome for the
## class the shell has just swapped to. This node is a SURVIVOR of a swap (the map, its tiles and its overlays are
## kept), but its chrome was built for the boot class: the Layers button's size and look (`role_px("w_fab")`, and
## `_apply_touch_scale()`'s repaint once the phone pushes its insets), the navpad's hit size and glyph size, the
## scale rule's visibility (hidden on the phone) and the insets the phone pushes through `set_safe_insets()`. Rather
## than write the inverse of each of those, the chrome is freed and built again by `_build_chrome()`, the same
## function `_ready()` calls, so it equals a cold boot of the new class by construction.
##
## Resets the insets to their flat default and `_touch_scale` to 1.0 (a phone's shell pushes its own right after the
## mount; a tablet's and a desktop's never do), keeps the latch state the armed tool decides (`_tool_kind` is held by
## `set_tool_kind()`; `_sync_pan_btn()` re-reads it), repaints the readout and the scale bar, and re-seats the 3D view
## under the new navpad. The caller repeats `set_viewport_context()` (the shell's `_refresh_viewport_context()` does).
## Never frees a tile, an overlay or the camera, and never changes the zoom, the pan or the world.
func rebuild_chrome() -> void:
	if pan_mode_changed.is_connected(_announce_pan_mode):
		pan_mode_changed.disconnect(_announce_pan_mode)
	for n in [_scale_label, _scale_rule, _readout_label, _coords_label, _layers_btn, _vp_context, _navpad]:
		if n != null and is_instance_valid(n):
			remove_child(n)
			n.free()
	_scale_label = null
	_scale_rule = null
	_readout_label = null
	_coords_label = null
	_layers_btn = null
	_vp_context = null
	_navpad = null
	_rocker = null
	_zoom_rule = null
	_pan_btn = null
	_recentre_btn = null
	_touch_scale = 1.0
	_safe_insets = {"left": 10.0, "top": 10.0, "right": 10.0, "bottom": 10.0}
	## The latch (`_pan_mode`) is the user's and survives; the new button is painted for it without the toast
	## `_announce_pan_mode()` would show (nothing was armed by the user just now).
	var was_pan := _pan_mode
	_pan_mode = false
	_build_chrome()
	if was_pan and _pan_btn != null:
		pan_mode_changed.disconnect(_announce_pan_mode)
		set_pan_mode(true)
		pan_mode_changed.connect(_announce_pan_mode)
	if _view3d != null and _navpad != null:
		move_child(_view3d, _navpad.get_index())
		_view3d.set_frame(_safe_insets, _touch_scale)
	## Only with a world to read: a cold boot draws these two untouched until the first world arrives (the scale rule
	## is then visible, unlabelled), and `_update_scale_bar()` would hide it. With a world the same calls repaint what
	## the swap just freed.
	if _engine_readable():
		_update_zoom_readout()
		_update_scale_bar()
	_apply_safe_insets()

## `_input`, not `_gui_input` or `_unhandled_input` -- verified empirically,
## not assumed: `overlay` sits in front with `MOUSE_FILTER_STOP` for its own
## hover/click handling, and Godot's real dispatch order is `_input` (every
## node, tree order) -> GUI dispatch (`_gui_input`, front-to-back, stops at
## the first `MOUSE_FILTER_STOP` control) -> `_unhandled_input`. A first
## attempt at `_unhandled_input` logged the wheel event but never the MMB
## press or its motion -- GUI dispatch had already consumed them, since
## `MOUSE_FILTER_STOP` swallows every mouse event over a control's rect for
## dispatch purposes, not only the ones its own script chooses to act on.
## `_input` runs before that dispatch, so it sees everything unconditionally;
## `set_input_as_handled()` is then called only for the specific events this
## node actually consumes (wheel, MMB, magnify, and a motion event only while
## actively panning), so plain hover motion still reaches `overlay`'s own
## `_gui_input` exactly as before -- no change needed to `map_overlay.gd`.
##
## Pan is a held modifier (MMB, or Space+LMB), per §4.5.1 exactly: *"Pan / zoom
## | Space (held), MMB | Hand | Always available as a modifier, even with
## another tool armed."* Deliberately not bare LMB-drag -- that would collide
## with every future tool that drags with the primary button (Sculpt, Biome
## paint, Territory), which is precisely why the spec calls it a modifier and
## not a default drag.
## Running before GUI dispatch is what makes the handler above work, and it is
## also its one hazard: `_input` fires for **every** node on **every** event,
## wherever the cursor is. Until 2026-08-24 the wheel branches below took that
## literally -- a notch anywhere in the shell zoomed the map and then called
## `set_input_as_handled()`, which cancels GUI dispatch entirely. So **no
## `ScrollContainer` in the application could be scrolled with the wheel**: the
## left dock (836 px of content in a 774 px window, measured), the right dock,
## every popover and every dialog body. Reported by the owner as "rail scrolling
## doesn't work on mouse hover" and reproduced live at three separate hover
## points, all reading `scroll_vertical == 0` after five notches.
##
## The fix is the guard the LMB branch below already carries for the navpad,
## generalised: a press only belongs to the camera when it lands on this node's
## own rect. `_input` still *sees* everything -- that is still required, for the
## reason the comment above gives -- it just stops *claiming* everything.
## Releases are deliberately exempt: a pan that began on the map and ended over
## a dock must still clear `_panning`, or the camera sticks to the cursor.
## The last magnify gesture `_input` applied, `[process frame, pivot, factor]`: see the `InputEventMagnifyGesture` arm.
var _last_magnify_sig: Array = []
## The last pan gesture `_input` applied, `[process frame, position, delta]`: the same repeat guard, see `InputEventPanGesture`.
var _last_pan_sig: Array = []

## The map's raw input, before GUI dispatch: ignored while the 3D view is shown (so a wheel notch cannot zoom the hidden
## map); a touch device first lets `_touch_input` consume a finger's events; then the mouse wheel zooms about the
## pointer, the middle button pans, and a left drag pans when the navpad's pan mode is on. Handled events are marked so
## the tool overlay never sees them.
func _input(event: InputEvent) -> void:
	## **3D-1: while the 3D view is shown, the 2D camera takes nothing.** This
	## handler runs before GUI dispatch for every event (see above), so without
	## this a wheel notch over the 3D view would zoom the hidden 2D map. Only
	## ever true after the user opened 3D; a session that never does takes the
	## branch below exactly as before.
	if _view3d != null and _view3d.visible:
		return
	## MS-5: touch routing runs first and may consume a finger's emulated mouse events; a mouse never enters.
	if _touch and _touch_input(event):
		return
	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		var over_map := get_global_rect().has_point(mb.position)
		if mb.button_index == MOUSE_BUTTON_WHEEL_UP and mb.pressed and over_map:
			_zoom_at(mb.position - global_position, ZOOM_WHEEL_STEP)
			get_viewport().set_input_as_handled()
		elif mb.button_index == MOUSE_BUTTON_WHEEL_DOWN and mb.pressed and over_map:
			_zoom_at(mb.position - global_position, 1.0 / ZOOM_WHEEL_STEP)
			get_viewport().set_input_as_handled()
		elif mb.button_index == MOUSE_BUTTON_MIDDLE:
			if mb.pressed and not over_map:
				return
			_panning = mb.pressed
			_pan_last_screen = mb.position
			if mb.pressed:
				get_viewport().set_input_as_handled()
		elif mb.button_index == MOUSE_BUTTON_LEFT and _pan_mode:
			## The navpad's ✋ is on, so the primary button *is* the pan drag --
			## exactly the reference's `if(e.button===1||panMode||spaceDown)`
			## (9623). Reuses `_panning`, so the MouseMotion branch below needs
			## no change at all; and handling the press here, before GUI
			## dispatch, is what keeps the armed tool from also seeing it
			## (the reference's own `!panMode` tool guard, 13924).
			##
			## On the phone this is a single finger: Godot's
			## `emulate_mouse_from_touch` (default, and left alone by
			## `project.godot`'s pinch note) delivers a one-finger drag as
			## LEFT press + motion with the LEFT mask set. Two fingers keep
			## going to the magnify/pan gesture pair below, unaffected.
			##
			## One guard the reference does not need: its buttons live outside
			## the canvas element, while this cluster sits *over* the map. This
			## handler runs before GUI dispatch, so without it a tap on ✋ or ⟳
			## would start a pan drag as well as press the button.
			## `get_global_rect()` rather than `get_rect()` -- the former
			## carries every parent offset, so it is right whether or not this
			## control happens to start at the viewport origin.
			## `over_map` extends that same guard to the docks and bars, which
			## `_input` reaches just as freely as the navpad -- see this
			## function's own header.
			if mb.pressed and (not over_map or (_navpad != null \
					and _navpad.get_global_rect().has_point(mb.position))):
				return
			_panning = mb.pressed
			_pan_last_screen = mb.position
			get_viewport().set_input_as_handled()
	elif event is InputEventMouseMotion:
		var mm := event as InputEventMouseMotion
		var space_held := Input.is_key_pressed(KEY_SPACE)
		if _panning or (space_held and (mm.button_mask & MOUSE_BUTTON_MASK_LEFT) != 0):
			_camera.position += mm.position - _pan_last_screen
			_pan_last_screen = mm.position
			get_viewport().set_input_as_handled()
			## Every motion sample, not just on release: `_update_lod()`'s
			## own doc comment explains why this is cheap even at that
			## frequency (only a newly-revealed tile index triggers a real
			## Rust call) -- and updating live means a fast pan reveals new
			## deep-zoom tiles as it crosses into them, not only once the
			## drag ends.
			_update_lod()
		else:
			_pan_last_screen = mm.position
	elif event is InputEventMagnifyGesture:
		## Two-finger pinch, synthesized by the platform on touch. **MS-5 note:** the one-finger pan this
		## paragraph says is "deliberately not wired" is wired since 2026-11-08, for Inspect and the placing
		## tools only (`_touch_motion()`); a DRAWING tool still keeps the finger, for the reason below, and the
		## latch is its one-finger way to move the map. Single-
		## finger drag-to-pan is not wired for a drawing tool: it would
		## collide with an armed tool's own drag the same way bare LMB-drag
		## would on desktop, and the reference makes exactly the same call --
		## its own touch handler comments *"one finger keeps painting/drawing"*
		## (HTML line 13988) and gives the single finger to the tool, never to
		## the camera. Two fingers have no such conflict, so both halves of the
		## gesture pair are safe, and the reference drives both from that one
		## handler: zoom about the centroid **and** pan by the centroid's own
		## delta, in the same `touchmove` (HTML lines 14014-14015).
		var mg := event as InputEventMagnifyGesture
		## **One pinch of factor f is zoom x f, not x f squared** (OUTSTANDING_WORK, labels-cull lane `da74d998`; measured
		## 2026-11-28 on the real shell, `tools/pinch_drive.gd`): Godot 4.7.2 hands an `InputEventMagnifyGesture` sent through
		## `Input.parse_input_event` -- the call Android's gesture handler makes -- to EVERY `_input` TWICE in the same frame
		## as two distinct event objects (a bare node counts 2; `Viewport.push_input` counts 1; a mouse motion or a key counts
		## 1), so factor 1.3 zoomed x1.69. The second delivery is the same event again: same frame, same pivot, same factor.
		## Dropping it is the fix; two genuine events in one frame differ in factor or pivot and both apply. The accepted
		## ceiling: two bit-identical events in one frame lose one.
		var sig := [Engine.get_process_frames(), mg.position, mg.factor]
		if sig == _last_magnify_sig:
			get_viewport().set_input_as_handled()
			return
		_last_magnify_sig = sig
		_zoom_at(mg.position - global_position, mg.factor)
		get_viewport().set_input_as_handled()
	elif event is InputEventPanGesture:
		## The pan half of that pair, and until it existed a phone could not
		## move the camera *at all*: pan above is MMB or Space+LMB, and a
		## handheld has neither -- verified on the real device, where a
		## single-finger `input swipe` across the map moved only the hover
		## cursor and left every map pixel identical.
		##
		## Emitted by the same Android gesture detector `SH-10` turned on
		## (`input_devices/pointing/android/enable_pan_and_scale_gestures`) --
		## the setting name is not incidental, it gates *pan and scale*
		## together, and the shipped APK's own `GodotGestureHandler` carries
		## `handlePanEvent`/`setPanEvent` beside the `onScale` pair SH-10
		## already confirmed. So this arrives for free on a build that already
		## pinches; nothing new had to be enabled.
		##
		## Sign: Android's `GestureDetector` defines `distanceX/Y` as *old
		## focus minus new*, so the delta points opposite the fingers --
		## subtracting it makes the map travel *with* them, which is what
		## every map application does and what the reference's own
		## `viewT.panX += cx - pinch.cx` does with its own (already-inverted)
		## convention. Measured on device, not reasoned into place: the same
		## injected two-finger drag moves the map the way the fingers went.
		##
		## `_zoom` is deliberately untouched -- a pan is not a zoom, and the
		## magnify branch above already owns that half of the gesture, so a
		## real pinch (which fires both) still zooms and pans exactly once
		## each, like the reference's single `touchmove` does.
		var pg := event as InputEventPanGesture
		## The magnify arm's repeat guard, for the same Godot 4.7.2 double delivery (`tools/pinch_drive.gd`'s DIAG line
		## counts a pan sent through `Input.parse_input_event` twice too): an identical event in the same frame is the
		## second delivery and is dropped, so one two-finger drag moves the map once, not twice.
		var psig := [Engine.get_process_frames(), pg.position, pg.delta]
		if psig == _last_pan_sig:
			get_viewport().set_input_as_handled()
			return
		_last_pan_sig = psig
		_camera.position -= pg.delta
		_update_lod()
		get_viewport().set_input_as_handled()

## Zooms so the world point under `screen_pt` stays under it: with `pan` the
## camera's position and `zoom` its scale, a local point maps to screen space
## as `screen = pan + local * zoom`. Solving for the new pan that keeps the
## same local point fixed under `screen_pt` after rescaling gives this directly
## -- no pivot_offset needed, which sidesteps Control's own layout-vs-transform
## interactions around pivot entirely.
##
## **`screen_pt` is THIS NODE's local space, not the viewport's**
## (`GUI_GAP_REGISTER.md` SH-11). `_camera` is a child of `ViewportHost`, so
## `_camera.position` is measured from this node's own origin; an
## `InputEvent.position` is measured from the window's. Subtracting one from
## the other put the pivot out by exactly `global_position * (1/z0 - 1/z1)` --
## **measured at 32.59 px per wheel notch** on the desktop layout
## (`global_position` (412, 70), zoom 1.6727 -> 1.9236), the same drift at
## every probe point, which is the signature of a constant offset rather than
## a pivot error. `zoom_step()` below was always correct because `size * 0.5`
## is already local, and measured 0.00 px on the same run. So the two `_input`
## call sites convert; this function's own maths never needed changing.
func _zoom_at(screen_pt: Vector2, factor: float) -> void:
	var new_zoom: float = clampf(_zoom * factor, ZOOM_MIN, _zoom_max)
	if is_equal_approx(new_zoom, _zoom):
		return
	var local_pt := (screen_pt - _camera.position) / _zoom
	_camera.position = screen_pt - local_pt * new_zoom
	_zoom = new_zoom
	_camera.scale = Vector2(_zoom, _zoom)
	if _bridge != null:
		_bridge.snap_zoom = _zoom   ## the stop snap's reach follows the camera (`set_snap_zoom`)
	_update_zoom_readout()
	_update_scale_bar()   ## `lodSpanKm()` -- see its own doc comment.
	## `overlay`'s settlement pins are re-scaled to compensate for
	## `_camera.scale` above (`map_overlay.gd`'s `_civ_zoom_k()`, see
	## `PIN_SCALE_REF_PX`'s own doc comment for why) -- that compensation is
	## baked into `_draw()`'s cached draw commands, so it needs telling every
	## time zoom actually changes, not just once.
	overlay.set_camera_zoom(_zoom)
	_update_lod()

## The navpad's + / − (`GUI_GAP_REGISTER.md` SH-14). The reference's own two
## buttons are `zoomAt(viewCenter(), 1.35)` and its inverse (13464-13465) --
## the *centre* of the viewport, not the last-touched point, because a button
## press carries no map position of its own. That is `_zoom_at` above with one
## argument filled in; no second zoom path, and every consequence `_zoom_at`
## already handles (the readout, `overlay`'s pin compensation, the deep-zoom
## tile pass) follows from calling it.
const ZOOM_BUTTON_STEP := 1.35   ## Reference 13464. Deliberately coarser than
	## `ZOOM_WHEEL_STEP` (1.15): a wheel notch is cheap and repeatable, a
	## 44 px tap is neither.

## Zooms by `factor` about the centre of the viewport. The navpad's zoom buttons call it with
## `ZOOM_BUTTON_STEP` or its inverse; wheel and pinch go through `_zoom_at` with their own pivot.
func zoom_step(factor: float) -> void:
	## 3D-2 (Ruling EB item 4): while 3D shows, the same buttons move its camera.
	if is_3d():
		_view3d.zoom_step(factor)
		return
	_zoom_at(size * 0.5, factor)

## The navpad's ✋. See `_pan_mode`'s own doc comment for why this latches
## rather than holding. Dropping `_panning` on the way out matters: turning
## the mode off mid-drag would otherwise leave a pan running with no button
## down to end it, since the release would no longer take this file's branch.
func set_pan_mode(on: bool) -> void:
	if _pan_mode == on:
		return
	_pan_mode = on
	if not on:
		_panning = false
	if _pan_btn != null:
		_pan_btn.set_pressed_no_signal(on)
		## §0.4's selected-chip formula -- accent border, accent glyph, accent
		## wash over the same scrim the unarmed pill carries. **Not the accent
		## *fill* with a dark glyph this painted until DS-13**: an accent fill is
		## the phone canvas's one primary-action surface, and a mode is not a
		## primary action. See `_navpad_paint()` for the wash and its source.
		_navpad_paint(_pan_btn, DccTheme.c("panel"),
			DccTheme.c("accent") if on else DccTheme.c("text"), on)
	## The desktop half of `OUTSTANDING_WORK.md`'s "A drag on the map does
	## nothing until the hand tool is armed, with no on-screen cue" -- measured
	## 0 of 1 468 800 px moved by an un-armed drag, with the gap named exactly:
	## "nothing on screen says which tool is armed or that one must be... On a
	## phone there is no cursor to change shape, which is the desktop's cue" --
	## a cue this file had never actually set. `overlay`, not `self`: it is
	## `MOUSE_FILTER_STOP` and full-rect over the whole map, so it is what
	## Godot hit-tests the pointer against, and a control's OWN
	## `mouse_default_cursor_shape` is what a cursor query reads -- not an
	## ancestor's. Touch has no cursor to change (the row's own point); that
	## half is not this.
	overlay.mouse_default_cursor_shape = Control.CURSOR_DRAG if on else Control.CURSOR_ARROW
	## After the state is settled, never before -- a listener that reads
	## `pan_mode()` inside the emit must see the mode it is being told about.
	pan_mode_changed.emit(on)

## Whether the Hand (pan) mode latch is on; the getter for `set_pan_mode()`.
func pan_mode() -> bool:
	return _pan_mode

## MS-5 items 3 and 4: the armed tool changed (`DccApp.arm_tool()` pushes it, with `DccApp.tool_kind()`'s answer).
## Clears the latch -- "it clears when a tool is armed or disarmed" -- drops a pending double-tap, and shows or
## hides the latch: drawn only while the tool draws, because with any other tool a drag already pans and a latch
## would be a control that changes nothing. The one-finger pan that makes hiding it safe is `_touch_input()`'s,
## and it ships in this same change, so no build hides the latch before the drag pans.
func set_tool_kind(kind: int) -> void:
	_tool_kind = kind
	_last_tap = {}
	set_pan_mode(false)
	_sync_pan_btn()

## The armed tool's kind, `TOOL_*`; the getter for `set_tool_kind()`.
func tool_kind() -> int:
	return _tool_kind

## Shows the latch only while the armed tool draws, then re-runs the safe-inset pass so the row's width follows
## (the row is right-anchored on the dominant hand's side, so the latch, at the inner end, grows it inward and
## moves nothing else). A no-op off touch.
func _sync_pan_btn() -> void:
	if _pan_btn == null:
		return
	## SH-3: hidden while the finger only navigates -- with a drawing tool a finger drag already pans, so the
	## latch would be a control that changes nothing (proposal section 2.5 item 3).
	_pan_btn.visible = _tool_kind == TOOL_DRAWING and not _finger_navigates()
	if _layers_btn != null:
		_apply_safe_insets()

## SH-3 (Ruling EC, `MOBILE_SHELL_PROPOSAL.md` section 4): whether a finger only navigates right now -- the user
## turned *Pen draws, finger pans* on (`DccSettings`) AND a pen has been seen. The second half fails safe: with the
## setting on but no pen yet, the finger still draws and the latch still shows, so nobody is locked out of drawing
## by a switch their device cannot honour. The pen is known only by `StylusInput`'s standard-input rule (device >= 0
## on a touch build, or a pen signature elsewhere); best-effort, as Ruling EE leaves it.
func _finger_navigates() -> bool:
	return _pen_seen and DccSettings.pen_draws_finger_pans()

## SH-3: the setting changed (the Preferences row calls this); re-evaluates the latch's visibility. A no-op off
## touch, like `_sync_pan_btn`.
func refresh_stylus_mode() -> void:
	_sync_pan_btn()

## SH-3: notes a pen event for the palm rule and the seen-pen latch. Called for every mouse-class event before the
## finger routing, so a hover (which carries no fields on Android) counts. A finger never does.
func _note_pen(ev: InputEventMouse) -> void:
	if not StylusInput.is_pen_event(ev):
		return
	_pen_last_ms = Time.get_ticks_msec()
	if not _pen_seen:
		_pen_seen = true
		_sync_pan_btn()

## Whether double-tap and thumb zoom are on right now: with no tool armed beyond Inspect, or while the latch
## says "the finger moves the map" (Ruling EC item 4: off with a drawing or placing tool unless the latch is on,
## so the latch has one meaning and a tap with such a tool acts at once, un-delayed).
func _gestures_on() -> bool:
	return _tool_kind == TOOL_NONE or _pan_mode

## Whether a screen point belongs to the map: inside this node and not under the navpad row. `_input` sees
## every event wherever it lands, so this is the same guard the latch branch applies.
func _on_map(pos: Vector2) -> bool:
	if not get_global_rect().has_point(pos):
		return false
	if _navpad != null and _navpad.visible and _navpad.get_global_rect().has_point(pos):
		return false
	## SCROLL-FIX: geometry is not enough. The phone MENU, a sheet or a window is drawn OVER the map, inside the
	## map's rect, and this `_input` hook runs before GUI dispatch -- so a finger dragging the MENU's list was
	## taken as a camera pan (and, by consuming the emulated mouse motion, never reached the list's
	## ScrollContainer: the owner's "scrolling the menu moves the map behind it" on the Pad 3, and why adb swipes
	## did not scroll Preferences). The finger is the map's only when the topmost control that picks at the point
	## is this host or one of its own descendants.
	var top: Node = _topmost_pick(get_viewport(), pos)
	if top == null or top == self:
		return true
	if not is_ancestor_of(top):
		return false
	## Edit-from-context (Ruling EO): `element_chips.gd`'s strip is a child of this host drawn over the map, and a
	## finger on one of its chips must press the chip, not pan or tap the map under it. Flagged by `MAP_CHROME_META`.
	var n: Node = top
	while n != null and n != self:
		if n.has_meta(MAP_CHROME_META):
			return false
		n = n.get_parent()
	return true

## Meta key a control sets (to true) to say a finger on it is its own and never the map's (see `_on_map`).
const MAP_CHROME_META := "map_chrome"

## The tablet's brush edge sliders (`edge_sliders.gd`), preloaded rather than a `class_name`.
const EDGE_SLIDERS := preload("res://shell/edge_sliders.gd")

## Whether `ctl` takes a finger away from the map: every STOP control, and a PASS one only when it does something with
## a touch (a button, slider, text box, list, tree, scroller, or a `gui_input` listener). A PASS control with none of
## those is chrome that only forwards to its parent: the tablet has full-rect PASS layers over the map (found by
## `_scrollfix_probe.gd`, whose bare-map pan failed on the Pad until this rule), and the map must keep its pan under them.
func _blocks_map_touch(ctl: Control) -> bool:
	match ctl.mouse_filter:
		Control.MOUSE_FILTER_STOP:
			return true
		Control.MOUSE_FILTER_PASS:
			return ctl is BaseButton or ctl is Range or ctl is LineEdit or ctl is TextEdit or ctl is ItemList 				or ctl is Tree or ctl is ScrollContainer or not ctl.get_signal_connection_list("gui_input").is_empty()
	return false

## The topmost visible Control (or open embedded Window) under `pos` that Godot's GUI picking would choose (any `mouse_filter` but
## IGNORE -- a PASS control is picked too, it only forwards to its parent), or null. Walks front to back:
## CanvasLayers by descending `layer` first, then children last-to-first, each node's children before the node
## itself. Embedded Windows are skipped (their events are routed to them before this hook sees any), and a
## clipping parent hides the parts of its children outside its rect. Called on a press only, never per motion.
func _topmost_pick(node: Node, pos: Vector2) -> Node:
	var kids := node.get_children()
	if node == get_viewport():
		var layers: Array = kids.filter(func(k): return k is CanvasLayer and (k as CanvasLayer).visible)
		layers.sort_custom(func(a, b): return (a as CanvasLayer).layer > (b as CanvasLayer).layer)
		for l in layers:
			var hit: Node = _topmost_pick(l, pos)
			if hit != null:
				return hit
	for i in range(kids.size() - 1, -1, -1):
		var c: Node = kids[i]
		if c is Window:
			## An open embedded window (a dialog, a phone-presented form) is above everything in this viewport.
			var w := c as Window
			if w.visible and w.is_embedded() and Rect2(Vector2(w.position), Vector2(w.size)).has_point(pos):
				return w
			continue
		if c is CanvasLayer and node == get_viewport():
			continue
		if c is CanvasLayer:
			if not (c as CanvasLayer).visible:
				continue
			var lhit: Node = _topmost_pick(c, pos)
			if lhit != null:
				return lhit
			continue
		if not (c is Control):
			## A Node2D or a plain Node can still parent Controls.
			if c is CanvasItem and not (c as CanvasItem).visible:
				continue
			var nhit: Node = _topmost_pick(c, pos)
			if nhit != null:
				return nhit
			continue
		var ctl := c as Control
		if not ctl.visible:
			continue
		var rect := ctl.get_global_rect()
		if ctl.clip_contents and not rect.has_point(pos):
			continue
		var below: Node = _topmost_pick(ctl, pos)
		if below != null:
			return below
		if rect.has_point(pos) and _blocks_map_touch(ctl):
			return ctl
	return null

## A mouse event that is really a finger: Godot's emulation stamps `device = DEVICE_ID_EMULATION` (-1), and a
## mobile build counts every mouse event as touch, the same two-part test `map_overlay.gd` uses for the same
## reason. A pen or a real mouse on Windows is neither, so it never enters the routing below -- the stylus
## draws, which is Ruling EE's "pen draws" half. The "finger pans" half (SH-3) is `_finger_navigates()`'s, which
## tells a finger from a pen by `StylusInput.is_finger` (device -1) and so does not rely on this test: on a touch
## build `_is_touch_mouse` stays true for a pen too, which keeps its hold-for-the-card behaviour as it was.
func _is_touch_mouse(ev: InputEventMouse) -> bool:
	return ev.device < 0 or OS.has_feature("mobile")

## The touch router. Returns true when it consumed `event`. ScreenTouch and ScreenDrag are only OBSERVED (they
## keep `_fingers` and the multi-touch latch); the finger's emulated LEFT press, motion and release are where
## decisions are made, because those are what `map_overlay.gd` and the existing latch branch act on. The state
## machine is the `_TP_*` block above.
func _touch_input(event: InputEvent) -> bool:
	if event is InputEventScreenTouch:
		var st := event as InputEventScreenTouch
		if st.pressed and not st.canceled:
			_finger_down(st.index, st.position)
		else:
			_finger_up(st.index)
		return false
	if event is InputEventScreenDrag:
		var sd := event as InputEventScreenDrag
		if _fingers.has(sd.index):
			_fingers[sd.index] = sd.position
		return false
	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		_note_pen(mb)
		if mb.button_index != MOUSE_BUTTON_LEFT or not _is_touch_mouse(mb):
			return false
		return _touch_press(mb) if mb.pressed else _touch_release(mb)
	if event is InputEventMouseMotion:
		var mm := event as InputEventMouseMotion
		_note_pen(mm)
		if not _is_touch_mouse(mm):
			return false
		return _touch_motion(mm)
	return false

## A finger landed. A finger that began off the map (a dock, the sheet, the row) is not the map's and is not
## tracked. The SECOND tracked finger is the stray-stroke guard's trigger (Ruling EC item 3, Krita's fix): it
## latches `_multi_touch` until every finger is up, drops a pending double-tap, hands the view to pinch, and asks
## the overlay to end whatever the first finger was doing (`cancel_touch_gesture()`: a withheld press is
## discarded, a live stroke is closed at its last point). From then on this finger's events end in `_touch_*`
## and never reach the tool, so lifting one finger after a pinch cannot draw.
func _finger_down(index: int, pos: Vector2) -> void:
	if not _on_map(pos):
		return
	_fingers[index] = pos
	if _fingers.size() < 2:
		return
	_multi_touch = true
	_last_tap = {}
	_kill_tap_zoom()
	match _tp:
		_TP_CANDIDATE, _TP_DRAW, _TP_FINGERNAV:
			if overlay.cancel_touch_gesture():
				_tp = _TP_IGNORE
		_TP_PANNING, _TP_THUMB, _TP_PANLATCH:
			## One finger had the camera (or the zoom). Two fingers pan and zoom through the platform's gesture
			## events, so the one-finger drag stops here -- left running it would pan twice.
			_panning = false
			_tp = _TP_IGNORE

## Forgets a lifted finger; with none left the multi-touch state ends.
func _finger_up(index: int) -> void:
	_fingers.erase(index)
	if _fingers.is_empty():
		_multi_touch = false

## Classifies a finger's press on the map: ignored if a second finger is down (a stray) or it is a palm near the pen; the
## second press of a double-tap becomes thumb zoom; otherwise the finger is a pan latch, a drawing finger, a finger
## confined to navigation, or a candidate tap-or-pan, by the tool and the settings. Returns true when it consumed the
## event.
func _touch_press(mb: InputEventMouseButton) -> bool:
	if not _on_map(mb.position):
		_tp = _TP_IDLE
		return false
	var now := Time.get_ticks_msec()
	_kill_tap_zoom()
	## The stray finger: a second finger is already down, so this press is not a stroke. Consumed, so neither
	## the tool nor the latch's pan sees it.
	if _multi_touch:
		_tp = _TP_IGNORE
		get_viewport().set_input_as_handled()
		return true
	## SH-3's palm rule: with the finger confined to navigation, a finger that lands while the pen is in contact,
	## hovering, or has just left (`StylusInput.PALM_MS`) is a resting palm. Consumed like the stray finger above,
	## so neither the tool nor the pan sees it. A pen never is (it is not a finger).
	if StylusInput.is_finger(mb.device) and _finger_navigates() \
			and StylusInput.in_palm_window(now, _pen_last_ms):
		_tp = _TP_IGNORE
		get_viewport().set_input_as_handled()
		return true
	_tp_origin = mb.position
	_tp_last = mb.position
	_tp_ms = now
	_tp_travel = 0.0
	_tp_zoomed = false
	if _gestures_on() and not _last_tap.is_empty() \
			and now - int(_last_tap["ms"]) <= DOUBLE_TAP_MS \
			and mb.position.distance_to(_last_tap["pos"]) <= DOUBLE_TAP_PX:
		## The second press of a double-tap. Consumed outright: the overlay never sees it, so no hold timer
		## arms and no card opens however long this finger stays down ("the second press's hold belongs to
		## thumb zoom"), and the tool is not clicked a second time.
		_last_tap = {}
		_tp = _TP_THUMB
		get_viewport().set_input_as_handled()
		return true
	_last_tap = {}
	if _pan_mode:
		_tp = _TP_PANLATCH
	elif _tool_kind == TOOL_PLACING and touch_grab_cb.is_valid() and bool(touch_grab_cb.call(mb.position)):
		## Labels on touch (owner report 2026-11-23, "impossible to modify existing labels"): a placing tool's drag
		## pans, so a selected label could never be moved or resized by finger, nor an icon or a pin moved. The armed
		## tool says this press lands on something it can drag (a selected label's body or handle, the selected icon or
		## its handle, any placed pin); the finger is then the
		## tool's, exactly as with a drawing tool, and the overlay still withholds the press so a tap is a tap.
		_tp = _TP_DRAW
	elif _tool_kind == TOOL_DRAWING:
		## SH-3: a finger confined to navigation does not own a drawing tool's stroke; the pen (device >= 0) does.
		_tp = _TP_FINGERNAV if StylusInput.is_finger(mb.device) and _finger_navigates() else _TP_DRAW
	else:
		_tp = _TP_CANDIDATE
	return false

## Acts on a finger's drag by its class: thumb zoom slides, a candidate stays a tap inside `TOUCH_SLOP` (consumed, so a
## wobble reaches no tool) until the hold fires or it moves past the slop and becomes a camera pan. Classes that belong
## to a tool are left alone (returns false). Returns true when it consumed the event.
func _touch_motion(mm: InputEventMouseMotion) -> bool:
	if (mm.button_mask & MOUSE_BUTTON_MASK_LEFT) == 0:
		return false
	var handled := true
	match _tp:
		_TP_IGNORE:
			pass
		_TP_THUMB:
			if not _tp_zoomed:
				if mm.position.distance_to(_tp_origin) <= OVERLAY_SCRIPT.TOUCH_SLOP:
					get_viewport().set_input_as_handled()
					return true
				## Past the slop: a slide. Zoom starts from HERE, so the first sample is not a jump.
				_tp_zoomed = true
				_tp_last = mm.position
			var dy := mm.position.y - _tp_last.y
			_tp_last = mm.position
			if size.y > 0.0:
				_zoom_at(_tp_origin - global_position, pow(2.0, dy / (size.y * THUMB_DOUBLING_FRAC)))
		_TP_CANDIDATE, _TP_FINGERNAV, _TP_PANNING:
			if _tp == _TP_CANDIDATE or _tp == _TP_FINGERNAV:
				if Time.get_ticks_msec() - _tp_ms >= overlay.touch_hold_ms():
					## The hold fired (the card on a phone, the ring on a tablet): the finger is theirs.
					_tp = _TP_HELD
					return false
				if mm.position.distance_to(_tp_origin) <= OVERLAY_SCRIPT.TOUCH_SLOP:
					## Inside the slop the finger is still a tap. Consumed, so a wobble of a few pixels reaches no
					## tool as a drag: the overlay used to forward every such sample as `map_dragged` with no
					## click before it, to a tool that had not yet been pressed.
					get_viewport().set_input_as_handled()
					return true
				## A drag past the slop with a tap-or-place tool: a camera pan, not a press released to the
				## tool. The overlay's withheld press is dropped without emitting, so a Settlement is not
				## dropped by a pan; the pan starts from the press point, so the map stays under the finger.
				overlay.discard_touch_press()
				_tp = _TP_PANNING
				_tp_last = _tp_origin
			_camera.position += mm.position - _tp_last
			_tp_last = mm.position
			_update_lod()
		_:
			_tp_travel = maxf(_tp_travel, mm.position.distance_to(_tp_origin))
			handled = false
	if handled:
		get_viewport().set_input_as_handled()
	return handled

## Closes a finger's gesture by its class: an ignored or panning finger is consumed; a confined-to-navigation tap draws
## nothing; a thumb tap that did not zoom is a double-tap zoom; a short, still, quick candidate tap is remembered as the
## first half of a double-tap. Returns true when it consumed the event.
func _touch_release(mb: InputEventMouseButton) -> bool:
	var prior := _tp
	_tp = _TP_IDLE
	match prior:
		_TP_IGNORE, _TP_PANNING:
			get_viewport().set_input_as_handled()
			return true
		_TP_FINGERNAV:
			## SH-3: a finger that neither dragged past the slop nor held long enough to open the card (those leave
			## this state) is a tap, and a tap draws nothing here. The withheld press is dropped without emitting,
			## and the lift is consumed so the overlay never sees an unpaired release.
			overlay.discard_touch_press()
			get_viewport().set_input_as_handled()
			return true
		_TP_THUMB:
			if not _tp_zoomed:
				_double_tap_zoom(_tp_origin)
			get_viewport().set_input_as_handled()
			return true
		_TP_CANDIDATE, _TP_PANLATCH:
			## A tap: short, still, and shorter than the hold that would have opened the card. It is only
			## remembered here -- it still reaches the tool or the latch's pan exactly as before.
			_tp_travel = maxf(_tp_travel, mb.position.distance_to(_tp_origin))
			var now := Time.get_ticks_msec()
			if _gestures_on() and _tp_travel <= OVERLAY_SCRIPT.TOUCH_SLOP \
					and now - _tp_ms < overlay.touch_hold_ms():
				_last_tap = {"pos": mb.position, "ms": now}
	return false

## The double-tap's zoom: x1.7 about the finger over 240 ms, ease-out. Driven as a tween of a 0..1 progress that
## `_dt_step()` turns into an incremental factor through `_zoom_at()`, so it is the same zoom path (readout, pin
## compensation, deep-zoom tiles) as the wheel and the pinch, and a new press or a second finger kills it.
func _double_tap_zoom(at_global: Vector2) -> void:
	_kill_tap_zoom()
	_dt_prev = 0.0
	_dt_at = at_global - global_position
	_dt_tween = create_tween()
	_dt_tween.set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	_dt_tween.tween_method(_dt_step, 0.0, 1.0, float(DOUBLE_TAP_ANIM_MS) / 1000.0)

## One tween step of the double-tap zoom: zooms about the tap point by the incremental factor between the previous and
## current progress, so the animation takes the same zoom path as the wheel.
func _dt_step(t: float) -> void:
	_zoom_at(_dt_at, pow(DOUBLE_TAP_ZOOM, t - _dt_prev))
	_dt_prev = t

## Stops a running double-tap zoom, so a new press or a second finger does not fight it.
func _kill_tap_zoom() -> void:
	if _dt_tween != null and _dt_tween.is_valid():
		_dt_tween.kill()
	_dt_tween = null

## `_civMoveViewTo(x, y)` -- the reference's context-menu "📍 Move viewer to"
## op and the Faction Roster's "(focus camera)" link. Centres grid cell
## `(gx, gy)` in the viewport at the current zoom; no zoom change, matching
## the reference, which pans only.
##
## The camera's own contract (`_zoom_at` above) is `screen = position +
## local * zoom`, where `local` is `overlay`'s unscaled control space --
## `overlay` is a FULL_RECT child of `_camera`, so `displayed_rect()` is
## already in exactly that space. Solving that for "put this local point at
## the viewport centre" is the one line below; no other pan/zoom state is
## touched, so a following wheel-zoom still pivots correctly.
##
## `at` (this node's own coordinates) is where the cell is put instead of the centre: the Label manager's Locate puts a
## name in the part of the map its own window leaves free (`label_manager_window.gd::_seek`). `Vector2.INF`, the
## default, is the centre, so every other caller is unchanged. Either way the map is kept covering the node
## (`_keep_map_covering`), so the cell may land short of `at` near a world edge; `grid_to_view` says where it is.
## `within` (this node's coordinates; the whole node when empty) is all the map has to cover: where a dock or a sheet lies over
## the rest, no void can show there, and holding the map to it would hold a place under the sheet (the waiting list, FX-08c).
func move_view_to(gx: float, gy: float, at: Vector2 = Vector2.INF, within := Rect2()) -> void:
	var rect: Rect2 = overlay.displayed_rect()
	if rect.size.x <= 0.0:
		return
	var g := _bridge.grid_size()
	if g.x <= 0 or g.y <= 0:
		return
	var local := rect.position + Vector2((gx + 0.5) / float(g.x), (gy + 0.5) / float(g.y)) * rect.size
	## The plate (map plus frame, Ruling LA (a)) is what may cover the view: a town in the map's edge cells can be
	## brought nearer the centre, with the frame beside it, rather than stopping at the map's own edge.
	_camera.position = _keep_map_covering((size * 0.5 if at == Vector2.INF else at) - local * _zoom, _plate_rect(rect),
		within if within.has_area() else Rect2(Vector2.ZERO, size))
	_update_lod()


## Keeps the camera node as large as this one. Never moves it.
func _fit_camera() -> void:
	_camera.size = size

## The size this node had at its last resize, for `_keep_view_centre_on_resize()`; `Vector2.ZERO` before the first.
var _fit_size_last := Vector2.ZERO

## **A resize keeps the map point at the view's centre where it was (desktop town-title fault, 2026-12-13).**
## The map is fitted to this node (`MapOverlay.displayed_rect_for`, scale = min(width / gw, height / gh)), so a resize
## rescales the whole map about the camera's origin, while `_camera.position` is in screen pixels and was left alone.
## The view therefore jumped by about camera offset x (old width - new width) / old width: measured by
## `tools/town_title_drive.gd` on the desktop, the Label tool's first click opened the Labels category, the CARTO
## dock grew 2 px (map 950 -> 948 px wide) and at x64 (camera -52131 px) the whole map slid 108 px left, carrying
## the town title out from under the pointer so the following drag missed it
## (`docs/evidence/rmb-card-handback-2026-12-13/`). This re-solves the camera so the map point that was at the centre
## is at the new centre, at the same zoom. The overlay is a full-rect grandchild, already at the new size when this
## runs (measured: host and overlay both 948 px in the same call). Must never change the zoom, never clamp (a user who
## panned past an edge stays there) and never act without a world.
func _keep_view_centre_on_resize() -> void:
	if overlay != null and _fit_size_last != Vector2.ZERO and _fit_size_last != size:
		var old_rect: Rect2 = overlay.displayed_rect_for(_fit_size_last)
		var rect: Rect2 = overlay.displayed_rect()
		if old_rect.size.x > 0.0 and rect.size.x > 0.0:
			var frac := ((_fit_size_last * 0.5 - _camera.position) / _zoom - old_rect.position) / old_rect.size
			_camera.position = size * 0.5 - (rect.position + frac * rect.size) * _zoom
	_fit_size_last = size

## The grid point under this node's centre, for the touch planner's fixed crosshair (`journey_crosshair.gd`): the inverse of
## `move_view_to()`'s centring, in the same continuous coordinates the overlay's own `_grid_point()` answers (no +0.5), so a
## waypoint dropped here and one tapped on the same spot agree. `{valid: false, gx: 0, gy: 0}` with no world, or no map under
## the centre (the plate frame lies outside the map since Ruling LA (a): a stop there is no place the map can route to).
func grid_at_view_centre() -> Dictionary:
	var rect: Rect2 = overlay.displayed_rect()
	var g := _bridge.grid_size() if _bridge != null else Vector2i.ZERO
	if rect.size.x <= 0.0 or g.x <= 0 or g.y <= 0 or _zoom <= 0.0:
		return {"valid": false, "gx": 0.0, "gy": 0.0}
	var local: Vector2 = (size * 0.5 - _camera.position) / _zoom
	if not overlay._interior_rect(rect).has_point(local):
		return {"valid": false, "gx": 0.0, "gy": 0.0}
	return {"valid": true, "gx": (local.x - rect.position.x) / rect.size.x * float(g.x),
		"gy": (local.y - rect.position.y) / rect.size.y * float(g.y)}


## Where grid point (`gx`, `gy`) is drawn, in this node's own coordinates: `grid_at_view_centre()`'s forward map, for
## marks the crosshair draws over the map. `Vector2.INF` when there is no map.
func grid_to_view(gx: float, gy: float) -> Vector2:
	var rect: Rect2 = overlay.displayed_rect()
	var g := _bridge.grid_size() if _bridge != null else Vector2i.ZERO
	if rect.size.x <= 0.0 or g.x <= 0 or g.y <= 0:
		return Vector2.INF
	return _camera.position + (rect.position + Vector2(gx / float(g.x), gy / float(g.y)) * rect.size) * _zoom


## Ruling LA (a): the plate -- `rect` (the map, `overlay.displayed_rect()`) grown by the frame's margin on every side,
## in the same space. The frame is a uniform number of cells and the fit is uniform, so one pixel margin serves both
## axes. `rect` itself without a frame or a world. Must never shrink the map.
func _plate_rect(rect: Rect2) -> Rect2:
	var g := _bridge.grid_size() if _bridge != null else Vector2i.ZERO
	if _frame_cells <= 0 or g.x <= 0 or rect.size.x <= 0.0:
		return rect
	return rect.grow(float(_frame_cells) * rect.size.x / float(g.x))

## Ruling LA (a): re-read the frame after the map texture was rebuilt (`EngineBridge.color_texture_rebuilt`). The
## engine renders the strips at one pixel per cell in the session's display space; an empty answer (no frame, no
## world, an older binary) draws nothing.
func _rebuild_plate_frame() -> void:
	_frame_tex.clear()
	_frame_cells = _bridge.plate_margin_cells() if _bridge != null else 0
	if _frame_cells > 0:
		for img in _bridge.plate_frame_images():
			_frame_tex.append(ImageTexture.create_from_image(img))
		if _frame_tex.size() != 4:
			_frame_tex.clear()
			_frame_cells = 0
	if _frame_layer != null:
		_frame_layer.queue_redraw()
	## Plate frame follow-ups item 1: the overlay clips its labels and pins to the same plate (`_plate_clip_rect`).
	if overlay != null:
		overlay.set_plate_margin_cells(_frame_cells)

## Ruling LA (a): draw the four strips around the map, outside it: top and bottom span the plate's full width, left
## and right the map's height. Reads only `overlay.displayed_rect()`, the fit every map layer shares.
func _draw_plate_frame() -> void:
	if _frame_tex.size() != 4:
		return
	var rect: Rect2 = overlay.displayed_rect()
	var plate := _plate_rect(rect)
	if rect.size.x <= 0.0 or plate == rect:
		return
	var m := rect.position.x - plate.position.x
	_frame_layer.draw_texture_rect(_frame_tex[0], Rect2(plate.position, Vector2(plate.size.x, m)), false)
	_frame_layer.draw_texture_rect(_frame_tex[1], Rect2(Vector2(plate.position.x, rect.end.y), Vector2(plate.size.x, m)), false)
	_frame_layer.draw_texture_rect(_frame_tex[2], Rect2(Vector2(plate.position.x, rect.position.y), Vector2(m, rect.size.y)), false)
	_frame_layer.draw_texture_rect(_frame_tex[3], Rect2(Vector2(rect.end.x, rect.position.y), Vector2(m, rect.size.y)), false)

## Owner finding 2026-10-26 (OnePlus 6T): picking a search result near a world edge centred it and left a black
## strip of void, with the world frame running through it, over a third of the view. Centring a point is a
## request to SHOW it, not to expose the area outside the world, so on each axis where the zoomed map is at
## least as large as this node the camera is held so the map still covers the node; on an axis where the map
## is smaller the centred position is kept (nothing can cover there). Applies to `move_view_to()` only: a
## user's own pan, pinch and wheel zoom stay unclamped, exactly as before, so the view can still be dragged
## past an edge on purpose. `rect` is the plate in the camera's own space (`_plate_rect`: the map plus the frame drawn
## outside it since Ruling LA (a); the map alone without a frame), so the frame may show but never the void past it.
## `area` is what has to stay covered, the node or a part of it.
func _keep_map_covering(pos: Vector2, rect: Rect2, area: Rect2) -> Vector2:
	var out := pos
	for axis in 2:
		var lo: float = rect.position[axis] * _zoom   # the map's near edge with the camera at offset 0
		var span: float = rect.size[axis] * _zoom
		if span >= area.size[axis]:
			## Near edge must not pass the area's near edge (pos + lo <= start); far edge must not stop short of the
			## area's far edge (pos + lo + span >= end).
			out[axis] = clampf(pos[axis], area.end[axis] - lo - span, area.position[axis] - lo)
	return out

## `_viewFill()` (reference 13294) -- the default/reset view, which in this app
## means **cover**, not fit: the map fills the display and whichever axis has
## slack loses it off the edges. Called from `refresh()` so a new world never
## opens scrolled off into whatever corner the previous one was zoomed into,
## and from the navpad's ⟳, which is what the reference's own `zoomReset`
## calls (13466) -- deliberately *not* `resetView()` (13390, `scale=1, pan=0`),
## which has not been what that button does since the reference's v1.13.
##
## This used to be plain fit (`_zoom = 1`, `position = ZERO`), which is
## `_camera` at identity over a `STRETCH_KEEP_ASPECT_CENTERED` raster --
## visibly the letterboxed state the reference's own v1.01 was raised to fix
## ("eliminate unused letterbox space"), and on a portrait phone against a
## square world those dead bands are most of the screen. Owner decision,
## 2026-08-23: reset matches the reference and covers.
##
## The scale: `_viewCoverScale()` is `max(1, availW/natW, availH/natH)` over
## the canvas's *natural* size. This camera's `_zoom == 1` is already the
## letterbox-fit rect rather than a natural pixel size, so the same quantity
## here is the fit rect's own shortfall against the viewport -- and it is
## `>= 1` by construction, which is the reference's `max(1, ...)` floor for
## free. **Since Ruling LA (a) the rect covered is the plate** (the map plus the
## frame drawn outside it), which can need a zoom just under 1; see
## `_reset_view_2d`. `overlay.displayed_rect()` is that rect, reused rather than
## recomputing the fit math a third time.
##
## The pan: the reference sets `panX/panY = 0` and lets `_viewClampFill()`
## (13295) settle it. Worked through, that lands the map exactly aligned on
## the tight axis and **asymmetrically cropped on the loose one** -- an
## artifact of `transform-origin: 0 0` over a flex-centred `.canvas-wrap`,
## not an intent; the reference's own comment at 13290 says "cover scale,
## centred". Centred is what this does, so the crop is even on both edges.
## Deviation recorded rather than taken silently (`CLAUDE.md`), and it is the
## only one -- the scale is the reference's, exactly.
##
## The reference's standing pan clamp is deliberately **not** ported. It runs
## on every `applyView()`, not just reset, so it is a change to all four pan
## paths (MMB, Space+LMB, pan gesture, navpad pan mode) rather than to this
## function -- and it would fight `ZOOM_MIN = 0.4`, which lets this camera
## zoom below fit where the reference floors at fit. Reset restores a known
## view, which is the whole point of the button; recorded as open in
## `GUI_GAP_REGISTER.md` rather than bundled in here.
## Whether the 3D view is showing (3D-1).
func is_3d() -> bool:
	return _view3d != null and _view3d.visible

## **3D-2: the 2D view the 3D view opens on** (§3.9, "top-down at the current
## 2D view, then tilt"): the cell under this view's centre and its physical
## pixels per cell, by `visible_grid_rect()`'s own camera arithmetic over
## `_map_display_rect()`. `{}` when no world is on screen, so the 3D view frames
## the world instead of opening on a made-up view.
func view_for_3d() -> Dictionary:
	var disp := _map_display_rect()
	if disp.size.x <= 0.0 or disp.size.y <= 0.0 or _zoom <= 0.0:
		return {}
	var g := _bridge.grid_size()
	## `_camera` is a Control, so `gui/common/snap_controls_to_pixels` draws it
	## at its position ROUNDED to whole pixels: the map the user sees is up to
	## half a pixel off the unrounded position. 3D-3's bar B1 compares the two
	## frames pixel for pixel and measured exactly that residue (best-fit
	## shifts of (-0.5, +0.5), (-0.125, -0.375) and (0, -0.125) px at x16, x4
	## and x64 before this), so the 3D view opens on the map as drawn.
	var local := (size * 0.5 - _camera.position.round()) / _zoom
	var c := Vector2((local.x - disp.position.x) / disp.size.x * g.x, (local.y - disp.position.y) / disp.size.y * g.y)
	var phys := get_viewport().get_final_transform().x.x
	## 3D-3: EF-9.4's boost as 2D runs it -- on or off (`_ef9_enabled()`), and
	## 2D's LOD entry in physical px per cell (`_ef9_plan()`'s `zoom_entry`
	## times the native scale), from which the boost's gain is measured.
	var native_scale := minf(size.x / float(g.x), size.y / float(g.y))
	var entry := native_scale * maxf(LOD_AUTO_ZOOM, LOD_PX_PER_CELL_THRESHOLD / maxf(native_scale, 1e-9)) * phys
	return {"centre": c, "px_per_cell": disp.size.x / float(g.x) * _zoom * phys, "ef9": _ef9_enabled(), "lod_entry_ppc": entry}

## The 3D view node, or null when 3D was never opened this session.
func view3d() -> View3DScene:
	return _view3d

## The 3D view node, created if it does not exist yet. For callers that need
## the gate's state without switching the view (the menus' readout row reads
## the stored result instead, so it never forces this).
func ensure_view3d() -> View3DScene:
	if _view3d == null:
		_view3d = View3DScene.new()
		_view3d.name = "View3D"
		_view3d.visible = false
		## Before `add_child`, so its `_ready()` builds the card at this
		## composition's scale and inside its insets.
		_view3d.set_frame(_safe_insets, _touch_scale)
		add_child(_view3d)
		## Under the navpad, so the `2D` pill stays reachable over the 3D view,
		## and over every 2D layer and chrome label, which describe the 2D map.
		if _navpad != null:
			move_child(_view3d, _navpad.get_index())
		_view3d.exit_requested.connect(func(): set_3d(false))
		## 3D-2: the engine, the generate guard and the 2D base map the
		## backdrop drapes, read live so a regenerate's texture is the one used.
		_view3d.bind_engine(_bridge, _engine_readable, func(): return map_view.texture)
		## 3D-5: a click in 3D is the 2D map's click on the cell under the ray, and a context gesture the same card's
		## request: both leave through the signals every consumer already listens to, under the same generate guard.
		_view3d.map_clicked.connect(func(gx: float, gy: float):
			if not _generating(): map_clicked.emit(gx, gy))
		_view3d.context_asked.connect(func(req: Dictionary): _emit_context_3d(req))
		_view3d.set_marks_source(_measure_marks_3d)
		## 3D-5's hover read-out: the mouse over the 3D terrain samples its cell through the 2D map's own path (the
		## bottom-right coordinate read-out and `cursor_sampled`, which the dock's Sample section listens to). The
		## read-out label is raised above the 3D view, the one chrome label that describes the cursor rather than the
		## 2D map; in 2D the hidden view under it changes nothing.
		_view3d.hovered.connect(_on_sampled)
		if _coords_label != null:
			move_child(_coords_label, _view3d.get_index() + 1)
	return _view3d

## Completes a 3D context request (`View3D.context_request_at`) with the engine's picks and emits it as the 2D map's
## own `context_requested`, so `ContextBroker.resolve` opens the same card (3D-5, `3D_VIEWPORT_SCOPE.md` §3.10, §3.14).
## `{}` in, or a generate running, emits nothing. `hits` holds only what the drape carries: the rivers (their pick
## is the engine's, `ContextBroker.engine_picks`); labels, icons, settlements, landmarks and ways are 2D overlay layers
## that 3D-6 draws, so they are not pickable here and say so in `pick_3d_note()`.
func _emit_context_3d(req: Dictionary) -> void:
	var raw := complete_context_3d(req)
	if not raw.is_empty() and not _generating():
		context_requested.emit(raw)

## `req` (View3D's raw request) plus the hit list and the overlay-local `screen_pos` the broker places a card from.
func complete_context_3d(req: Dictionary) -> Dictionary:
	if req.is_empty():
		return {}
	var raw := req.duplicate()
	var hits: Array = []
	if _context_pick_3d.is_valid() and not _generating():
		for e in _context_pick_3d.call(float(req["gx"]), float(req["gy"]), float(req.get("ppc", 0.0)), 1.0):
			if String((e as Dictionary).get("kind", "")) == "river":
				## The 2D hit's own shape (`map_overlay.gd::_hit`): kind, id, distance, label when it has one.
				var h := {"kind": "river", "id": int(e["id"]), "dist": 0.0}
				if e.get("label") != null and String(e["label"]) != "":
					h["label"] = String(e["label"])
				hits.append(h)
	raw["hits"] = hits
	raw["view3d"] = true
	raw["screen_pos"] = overlay.get_global_transform_with_canvas().affine_inverse() * Vector2(req["anchor"])
	raw.erase("ppc")
	return raw

## The engine-pick resolver `app.gd` hands the overlay (`ContextBroker.engine_picks`), also used for a 3D request's rivers.
var _context_pick_3d := Callable()

func set_context_pick_3d(cb: Callable) -> void:
	_context_pick_3d = cb

## The measure tool's chain as the 3D view draws it (`View3D.set_marks_source`): the points while Measure is the armed
## tool's, none otherwise; `closed` in Area mode. `GlobalTools` holds the chain (`measure_points()`). `ring` is the waiting
## list's (`ToolOverlay.place_ring`), `Vector2.INF` without one.
func _measure_marks_3d() -> Dictionary:
	if _armed_tool_3d.call() != "measure":
		return {"ring": tool_overlay.place_ring}
	return {"points": GlobalTools.measure_points(), "closed": GlobalTools.measure_mode() == "area", "ring": tool_overlay.place_ring}

## Shows or hides the waiting list's ring, in 2D and 3D. For the project's picture only, which is not the list's.
func show_place_ring(on: bool) -> void:
	tool_overlay.ring_layer.visible = on
	if _view3d != null:
		_view3d.ring_layer.visible = on

## Which tool is armed, asked of the app (`app.gd` sets it); "" before it does. Keeps this node ignorant of the app.
var _armed_tool_3d: Callable = func() -> String: return ""

func set_armed_tool_source(cb: Callable) -> void:
	_armed_tool_3d = cb

## **3D-1: switch the viewport between the 2D map and the 3D view**
## (`Window ▸ 3D view`, the navpad pill; `3D_VIEWPORT_SCOPE.md` §3.14). Entering
## runs the capability gate first when this device was never tested or its
## result is stale (§4.2). Since 3D-3 entering parks 2D's deep-zoom tiles
## (§3.12) and leaving rebuilds them; the map and its zoom are never touched,
## and the rebuilt picture is the same (`_view3d_quadtree_probe.gd` leg H).
func set_3d(on: bool) -> void:
	if on == is_3d():
		return
	## Named steps for the device lag log (`lag_log.gd`; the 6T's 2D / 3D switch stalled about 2.9 s, 2026-12-15): which of these
	## calls the time goes in is what a phone run says. They change nothing.
	LagLog.step_begin("set_3d " + ("on" if on else "off"))
	if on:
		LagLog.step_begin("ensure_view3d")
		var v := ensure_view3d()
		LagLog.step_end()
		v.visible = true
		if _panning:
			_panning = false
		LagLog.step_begin("set_entry_view")
		v.set_entry_view(view_for_3d())
		LagLog.step_end()
		## 3D-3 (§3.12, "the 2D tiles give way in 3D"): 2D's deep-zoom tiles
		## and their parked cache are freed while 3D shows, so 3D's layer
		## budget replaces 2D's rather than adding to it; `_update_lod()`
		## builds nothing until 3D is left, which rebuilds them.
		_lod_parked_3d = true
		_lod_parents_due_parked = _lod_parents_due
		LagLog.step_begin("free_2d_tiles")
		_set_lod_active(false)
		LagLog.step_end()
		LagLog.step_begin("view_mode_changed")
		view_mode_changed.emit(true)
		LagLog.step_end()
		LagLog.step_begin("view3d.entered")
		v.entered()
		LagLog.step_end()
	else:
		if _view3d == null:
			LagLog.step_end()
			return
		_view3d.visible = false
		_lod_parked_3d = false
		## Freeing the tiles reset LOD-D3's entry band (`_clear_lod_tiles()`),
		## which would bring 2D back blending with the base raster instead of
		## the parent tiles it had (137 px of one x16 frame differed,
		## `_view3d_quadtree_probe.gd` leg H, 2026-11-13). Leaving 3D is not a
		## new entry, so the flag comes back as it was.
		_lod_parents_due = _lod_parents_due_parked
		LagLog.step_begin("update_lod")
		_update_lod()
		LagLog.step_end()
		LagLog.step_begin("view_mode_changed")
		view_mode_changed.emit(false)
		LagLog.step_end()
	LagLog.step_end()

## The navpad's ⌖ and every "fit the map" command. 3D-2 (Ruling EB item 4):
## while 3D shows it frames the world in 3D and leaves the hidden 2D view as it
## was, so Back to 2D returns to the view the user left.
func reset_view() -> void:
	if is_3d():
		_view3d.frame_world()
		return
	_reset_view_2d()

## The half of `_reset_view_2d()` that belongs to a new picture and not to the camera: the deep-zoom tiles are of
## the old drawing, so they go and are asked for again at the view as it stands; the readout may name a new style.
func _redraw_at_view() -> void:
	_update_zoom_readout()
	_clear_lod_tiles()
	_update_lod()

## The 2D fit `reset_view()` always was. `refresh()` calls this one directly:
## a new world must reset 2D even while 3D shows.
func _reset_view_2d() -> void:
	var cover := 1.0
	var origin := Vector2.ZERO
	## Ruling LA (a): the **plate** (the map plus its frame) covers the view, so the frame shows on the tight axis as
	## it did when it lay inside the map. The floor is `ZOOM_MIN`, not the reference's 1: a plate is wider than the
	## map, so on a view of the map's own aspect it needs a zoom just under 1 to show its frame. Without a frame the
	## plate is the map and this is the cover it always was (`>= 1` by construction).
	var rect: Rect2 = _plate_rect(overlay.displayed_rect())
	if rect.size.x > 0.0 and rect.size.y > 0.0 and size.x > 0.0 and size.y > 0.0:
		cover = clampf(maxf(size.x / rect.size.x, size.y / rect.size.y), ZOOM_MIN, _zoom_max)
		origin = size * 0.5 - rect.get_center() * cover
	_zoom = cover
	_camera.scale = Vector2(_zoom, _zoom)
	if _bridge != null:
		_bridge.snap_zoom = _zoom
	_camera.position = origin
	## `zoomReset` clears `panMode` as well (13466) -- a reset that left the
	## hand latched would put the view back but not the input mode, which is
	## half a reset.
	set_pan_mode(false)
	_update_zoom_readout()
	_update_scale_bar()   ## `lodSpanKm()` -- see its own doc comment.
	overlay.set_camera_zoom(_zoom)   ## See `_zoom_at()`'s own comment on why this call exists.
	## Every existing deep-zoom tile belongs to whatever world/size was live
	## before this reset -- `refresh()` calls this on every new
	## `generate()`/`load_save()`, so a stale tile from a *different* world
	## must not survive to be shown (or, worse, silently reused because its
	## `(tx, ty)` key happens to overlap) against the new one.
	## `_update_lod()` below repopulates from scratch if the new view still
	## qualifies for deep zoom (a small preset can, even at `_zoom == 1.0` --
	## see this file's own `LOD_PX_PER_CELL_THRESHOLD` doc comment).
	_clear_lod_tiles()
	_update_lod()

## `GUI_GAP_REGISTER.md`'s top-right-readout note: `design/Cartalith DCC Shell
## .dc.html` draws `2D · equirect · z 5.2` over `relief · atlas preset` here --
## projection, the active field and the style preset, not grid size and extent
## (those are
## `_bridge.grid_size()`/`last_width_km`/`last_height_km`, and already have a
## home: the WORLD dock readout and the Sample panel). **"2D" is gone as of
## 2026-09-07 -- see the retirement note below `_engine_readable()`; "equirect"
## stays.** It is a constant here and it is also what the *newer* canvas draws
## (`ENV:914`), so it is not filler -- this port has no
## camera projection to switch and works in one flat km grid throughout
## (`DCC_SHELL_SPEC.md` §2.4's own "this port works in one flat km projection
## throughout"). The zoom, the **field** (`_vp_field`, added by GUI replacement
## stage 5 -- the `relief` half of the older canvas's line, which this port had
## dropped) and the style name are the runtime state.
## **Is it safe to ask the engine anything right now?**
##
## Seven functions in this file used to open `if _bridge == null or not
## _bridge.has_world`, and every one of them could still reach a `#[func]` on
## `WorldGen` during a generate. `EngineBridge.generate()` hands the object to a
## worker `Thread` that holds it mutably borrowed until `_finish` (which is why
## `_params_cache` exists there at all), so any `#[func]` reached meanwhile
## aborts with `Gd<T>::bind() failed, already bound`.
##
## `has_world` does not cover it: it is false only until the FIRST world lands.
## On a re-generate it stays true for the whole run, so a mouse move over the
## viewport (`_coords_text`), a camera nudge (`_update_lod`, `_update_zoom_
## readout`) or a resize was enough. Surfaced by `_genstage_probe.gd`, which ran
## a generate with the LOD view up and logged the panic repeatedly at what was
## then line 1384 -- `grid_size()` inside `_update_lod`.
##
## Both conditions mean the same thing to every caller: there is no world this
## frame that can be read. So they take the branch they already had for the
## no-world case rather than needing a second one.
func _engine_readable() -> bool:
	return _bridge != null and _bridge.has_world and not _bridge.generating

## **Is a generate running, so that the map's interaction signals must not be
## relayed?** The same borrow `_engine_readable()` describes, seen from the
## listeners' side: every listener of a relayed map signal (the right dock's
## Sample rows and `_build_sample`, `sculpt_stamp_count` in its tool section,
## `river_at` on a click, the workspaces) reads `WorldGen`, and during a
## re-generate each read fails `Gd<T>::bind()` -- a Rust panic plus a GDScript
## `Invalid call error code 1337` that aborts the listener, and under the
## editor's debugger breaks the running game. Owner report 2026-09-28,
## "starting a new project causes the app to crash/stall";
## `_newproj_probe.gd --hover 1 --repeat 2` reproduced it as 120 such panics
## in `sample_cell`/`get_settlements` over one regenerate, `--click 1` as
## `river_at`, `sample_cell` and `sculpt_stamp_count`.
##
## Deliberately NOT `not _engine_readable()`: before the first world exists
## the listeners already take their own no-world branches, and a click then
## must still reach them. Only the running generate is dropped -- the map it
## would act on is about to be replaced. Must never gate the coordinates
## readout, which `_coords_text` already guards itself.
func _generating() -> bool:
	return _bridge != null and _bridge.generating

## `05-right-dock-and-bars.md` §5.3 composes the top-right readout as
## `equirect · zoom NN% · {{ vpField }}`, and `vpField` -- `UNSPECIFIED:` in that
## document -- is supplied by the re-export as the active layer's display name
## (`vpField:{relief:'relief',biome:'biome',...,flow:'flow accumulation'}[s.layer]`).
## The older `design/Cartalith DCC Shell.dc.html` draws the same corner as
## `relief · atlas preset`, so **both** canvases put the layer name here and only
## this port dropped it: `_style_readout` alone answered "which preset", never
## "which field am I looking at".
##
## **`z%.1f` retired 2026-09-07, and the comment that defended it deleted in the
## same edit -- it was false about the canvas.** It read: this port "has no zoom
## *percentage* ... `_zoom` is a multiplier ... not the prototype's `view.s`
## against a fixed 4096² world". Opened at the symbol instead of paraphrased,
## the prototype's writer is `cartalith-dcc-parts.js:221` --
## `'zoom '+Math.round(v.s*100)+'%'` -- and `view.s` is clamped by
## `Math.min(4,Math.max(0.12,…))` at `ENV:1736` (wheel) and `ENV:1716` (pinch).
## **No world size enters either.** `view.s` is a plain camera-scale multiplier,
## the same kind of quantity as `_zoom`, so the referent the comment said was
## missing is the one this file already has.
##
## The one real difference is what `1.0` *means*, stated rather than papered
## over: `view.s` is px per world cell and the prototype opens at `0.34`
## (`ENV:1245`), so its own rest view reads `zoom 34%`; `_zoom == 1` is the
## letterbox-fit rect here, and since the owner's 2026-08-23 cover ruling
## `reset_view()` opens **above** it. **Neither surface reads 100% at rest, and
## this comment said the port did until `_zoomhud_probe.tscn` measured it**: 1.0831
## -> `zoom 108%` at 1920x1080 over a 256x192 grid. Different anchor, identical
## arithmetic. Two further consequences of porting the writer literally, both
## accepted rather than smoothed: the span runs `40%` (`ZOOM_MIN`) to
## `_zoom_max` = `max(64, ceil(width_km / 5))`, so `6400%` at the floor and
## `40000%` on the 2000 km world the probe generates, against the prototype's
## own `400%` cap; and `roundi()` is `Math.round` here because `_zoom` is
## positive throughout, where the two would disagree on `.5` ties.
##
## **Two of the older canvas's properties retired 2026-09-07.** Both were real
## citations, not inventions -- `grep -c` over `design/Cartalith DCC Shell
## .dc.html` returns **6** occurrences of the literal `2D · equirect · z 5.2`,
## drawn over a second line reading `relief · atlas preset`. So the shipped
## `"2D · … \n%s"` was that artboard transcribed:
##
##   - the leading `2D · `. `ENV:913` has no such token, and it could not carry
##     information here anyway: this readout is drawn only by the 2D map. Since
##     3D-1 (2026-10-19) a 3D view exists, and it covers this whole node with its
##     own status card while it is shown, so the readout still only ever
##     describes 2D and the prefix would still have exactly one value.
##   - the `\n`. `ENV:913` is a **single** right-anchored span
##     (`equirect · <zoom> · {{ vpField }}`); the second line doubled the scrim
##     area this chrome spends on the map for four tokens of text.
##
## **The fourth `·` segment (the style preset) is DRIFT, not a disclosed
## departure -- ruled 2026-09-07 and left in place for one batch only.** The
## clause that kept it said dropping it would "match a canvas that simply has no
## preset concept". `ENV` has one: `ENV:1476` builds
## `presetChips:['Atlas','Parchment','Physical','Ink']` off `ca().preset`, and
## `ca().edited` is exactly this port's `"Custom"`. It also *places* it, twice
## and never in the viewport corner: the lit chip in the CARTO dock, and -- once
## edited -- the **status bar**, via `statusExtra()` at `ENV:1571`
## (`'style edited — layers differ from preset '+…`), which `ENV:1853` feeds to
## the `statusMsg` drawn at `ENV:1219`. So the newer canvas did not omit the
## preset; it put it somewhere else, and under the owner's 2026-08-25 ruling
## that placement wins.
## Nor is anything lost by removing it: `render_workspace.gd` already lights the
## owning tile and shows `_custom_note` on divergence. It is still drawn below
## because deleting it strands `set_style_readout()` and its two call sites in
## `render_workspace.gd` -- a file this lane does not own -- and a live-looking
## writer with no effect is worse than a disclosed extra segment. Removing all
## four together is the follow-up; `GUI_GAP_REGISTER.md`'s closed
## top-right-readout row is the prose that will need correcting with it.
## Until then it is omitted rather than printed as a bare separator when
## `set_style_readout("")` empties it.
func _update_zoom_readout() -> void:
	if not _engine_readable():
		return
	var line := "equirect · zoom %d%% · %s" % [roundi(_zoom * 100.0), _vp_field]
	if _style_readout != "":
		line += " · %s" % _style_readout
	_readout_label.text = line

## `render_workspace.gd` owns the Map style preset (the five chips plus
## "Custom") as its own UI-only state -- nothing in the engine tracks "the
## active look" (`GUI_GAP_REGISTER.md`'s own gap note on this readout: "the
## style preset [is] simply not surfaced on the map at all"). Pushed here
## rather than read from `app` on every frame, matching `set_camera_zoom()`'s
## push-not-poll pattern on `overlay` and keeping this leaf node ignorant of
## which workspace owns which dock.
func set_style_readout(name: String) -> void:
	_style_readout = name
	_update_zoom_readout()

## Province lines are baked by the engine as one fixed dark-brown RGBA texture
## (`build_province_boundary_texture`, ink `[35, 24, 9, 235]`), so the preset's
## border ink cannot be a draw colour here -- it is a `canvas_item` shader on
## `province_view` that keeps the texture's alpha (the line's own shape and
## anti-aliasing) and swaps the RGB. Inline source rather than a `.gdshader`
## file: one three-line shader does not earn a resource, and no new file type
## enters the project. `border_ink` is passed **raw** (no `source_color` hint),
## so a `Color` set here is the value written to the framebuffer, not an sRGB
## value re-linearised.
const BORDER_STYLE_SHADER := "shader_type canvas_item;\n" \
	+ "uniform vec4 border_ink = vec4(0.137, 0.094, 0.035, 1.0);\n" \
	+ "uniform float border_alpha = 1.0;\n" \
	+ "void fragment() {\n" \
	+ "\tfloat a = texture(TEXTURE, UV).a;\n" \
	+ "\tCOLOR = vec4(border_ink.rgb, a * border_alpha);\n" \
	+ "}\n"

## The preset's overlay treatment (`render_workspace.gd`'s `OVERLAY_TREATMENTS`):
## the roads, sea lanes and label inks go to `overlay` (`MapOverlay.
## set_style_treatment`'s own key list), and the two border keys are applied here
## to `province_view`. Pushed in rather than polled, like `set_style_readout()`.
## `{}` -- or a treatment with neither border key -- removes the material
## outright rather than installing an identity one, so Default's province lines
## are drawn by the same code path as before this existed (byte-identical, and a
## `null` material is the cheaper draw besides). Kept in `_overlay_treatment` so
## `border_style()` can read back what is live.
func set_overlay_treatment(t: Dictionary) -> void:
	_overlay_treatment = t.duplicate(true)
	if overlay != null and overlay.has_method("set_style_treatment"):
		overlay.set_style_treatment(_overlay_treatment)
	_apply_border_style()

## Replaces the labels/overlays adjustment stack (ET-C3; `AdjustStack`'s saved form,
## `{"entries":[...]}`) and re-applies the province-border ink, which is a shader parameter
## this node owns and so cannot follow the overlay's own setter. Returns the overlay's
## `{ok, ...}`; `{ok: false, error}` leaves everything as it was.
func set_overlay_adjust(json: String) -> Dictionary:
	if overlay == null or not overlay.has_method("set_overlay_adjust"):
		return {"ok": false, "error": "The map is not ready to take these adjustments."}
	var r: Dictionary = overlay.set_overlay_adjust(json)
	if bool(r.get("ok", false)):
		_apply_border_style()
	return r

## ET-E4: declares the monitor's colour space to the overlay inks (`MapOverlay.set_display_space`)
## and re-applies the province-border ink, a shader parameter this node owns. False for an
## unknown name or no overlay; nothing changes then.
func set_display_space(space_name: String) -> bool:
	if overlay == null or not overlay.has_method("set_display_space"):
		return false
	var ok: bool = overlay.set_display_space(space_name)
	if ok:
		_apply_border_style()
	return ok

## The province-border half of the treatment: the preset's `border_ink` / `border_alpha`
## and, ET-C3, the overlay stack. No material at all when there is neither a border key nor
## a live stack, so Default's lines are drawn by the same path as before the stack existed.
## The stack acts on the ink only (RGB, via `overlay.adjust_overlay_color`); the baked
## texture's own alpha and the preset's `border_alpha` are untouched.
func _apply_border_style() -> void:
	if province_view == null:
		return
	var live: bool = overlay != null and overlay.has_method("overlay_adjust_live") and bool(overlay.overlay_adjust_live())
	if not (_overlay_treatment.get("border_ink") is Color or _overlay_treatment.has("border_alpha") or live):
		province_view.material = null
		return
	var mat := province_view.material as ShaderMaterial
	if mat == null:
		var shader := Shader.new()
		shader.code = BORDER_STYLE_SHADER
		mat = ShaderMaterial.new()
		mat.shader = shader
		province_view.material = mat
	var ink: Color = _overlay_treatment["border_ink"] if _overlay_treatment.get("border_ink") is Color else Color(0.137, 0.094, 0.035)
	if live:
		ink = overlay.adjust_overlay_color(ink)
	mat.set_shader_parameter("border_ink", Color(ink.r, ink.g, ink.b, 1.0))
	mat.set_shader_parameter("border_alpha", float(_overlay_treatment.get("border_alpha", 1.0)))

## Read-back of the border half of the live treatment, for the probe:
## `{"material": false}` when the province lines are drawn unstyled, else the
## ink and alpha the shader is carrying.
func border_style() -> Dictionary:
	if province_view == null or not (province_view.material is ShaderMaterial):
		return {"material": false}
	var mat: ShaderMaterial = province_view.material
	return {"material": true, "ink": mat.get_shader_parameter("border_ink"),
		"alpha": float(mat.get_shader_parameter("border_alpha"))}

## Phone chrome (`DccShell._build_phone_shell()`) sits on top of this node's
## own edges once the map is edge-to-edge behind it (inset rule "DRAW
## EDGE-TO-EDGE, PAD BY INSET") -- without this, the layers button and the
## coordinate/scale-bar labels would land under the app bar, the rail or the
## tool sheet instead of in the visible gap between them. Desktop/tablet never
## call this, so `_safe_insets` stays at its flat 10 px default there.
## The insets the shell last handed `set_safe_insets` (`left`, `top`, `right`, `bottom`, `scale`): the band the phone's
## app bar and bottom chrome cover. Read by floating map bars outside this file (`llm_region.gd`'s painting bar) so they
## sit clear of it; never written through this copy.
func safe_insets() -> Dictionary:
	return _safe_insets.duplicate()

## The part of the map a person can actually see, in canvas (viewport) px: this node's own rect, and on the phone that
## rect less the shell's chrome laid over the edge-to-edge map (`_safe_insets`: the app bar's top card above, the tool
## sheet and bottom bar below, the landscape rail and dock at the sides) and less the armed-tool strip's chip over the
## map's foot (`_pill_reserve()`). Read by `map_overlay.gd::_river_view_clip` so a river name is never laid under that
## chrome (Ruling JX follow-up, 2026-12-09: The Tibarcica laid under the top card on the 393 phone, under the chip on the
## 450 phone). Desktop and tablet: the rect alone (no chrome floats over their map edges; `_safe_insets` there is only
## the 10 px corner-label margin, not a cover). Ceiling: at the sheet's `full` detent `_safe_insets.bottom` is clamped to
## leave one tap target (`phone_content_insets()`), so this then overstates the band by the sheet's overlap. Never empty
## by construction of the clamp, never moves or resizes anything.
func uncovered_rect() -> Rect2:
	var r := get_global_transform_with_canvas() * Rect2(Vector2.ZERO, size)
	if not DccTheme.is_phone():
		return r
	return r.grow_individual(-float(_safe_insets.get("left", 0.0)), -float(_safe_insets.get("top", 0.0)),
		-float(_safe_insets.get("right", 0.0)), -float(_safe_insets.get("bottom", 0.0)) - _pill_reserve())


## Takes the device's safe-area insets and touch scale from the shell, applies them to the touch-sized controls and the
## scale bar, and passes the frame to the 3D view when it exists. Called whenever the insets change, so it must be cheap
## and idempotent.
func set_safe_insets(insets: Dictionary) -> void:
	_safe_insets = insets
	_apply_touch_scale(float(insets.get("scale", 1.0)))
	_update_scale_bar()   ## The phone's bar length and label follow the device scale (and re-lay out, as below).
	_apply_safe_insets()
	if _view3d != null:
		_view3d.set_frame(_safe_insets, _touch_scale)

## HD-03. This node lives in the MAIN viewport, which has no content scale
## (`project.godot`'s `[display]` block records why that is deliberate), so
## every constant in this file is a real device pixel. `NAVPAD_HIT`'s own
## comment asserted the opposite -- "the shipped phone's viewport is ~393 px,
## where that scale is 1.0" -- and it is simply wrong: measured on the real
## composition, `get_viewport_rect()` reports 1080 x 2400 and 1440 x 3168 and
## `DccShell._phone_scale` reports 2.748 and 3.664. A raw 44 px pill is
## therefore 2.83 mm on a 395 ppi panel and **2.19 mm** on the OnePlus 12's
## 510 ppi one, against roughly 7 mm for the 44 dp this shell floors every
## other target at. Not blurry, but the same "unpolished" complaint.
##
## The glyphs are re-rasterised rather than stretched, for the reason
## `DccIcons`' own header gives: growing a 17 px bitmap to 62 px is the smear
## this whole pass exists to remove.
func _apply_touch_scale(scale: float) -> void:
	scale = maxf(1.0, scale)
	if is_equal_approx(scale, _touch_scale) or _layers_btn == null or not _touch:
		return
	_touch_scale = scale
	var hit := maxi(DccTheme.PHONE_TAP_MIN, int(round(44.0 * scale)))
	_layers_btn.custom_minimum_size = Vector2(hit, hit)
	_layers_btn.icon = DccIcons.get_icon("layers", maxi(1, int(round(15.0 * scale))))
	## **The hit rect grew and the paint did not, and on a real handset that is
	## the difference between a control and a smudge.** Two things were wrong
	## together, both found on a OnePlus 6T rather than in a harness:
	##
	## 1. `Button.icon_alignment` defaults to `LEFT`, so the glyph sat in the
	##    top-left *corner* of a 121 px box positioned at the map's own left
	##    edge (`DccShell.phone_content_insets()` returns `left = 0` in
	##    portrait, deliberately -- the map is edge-to-edge). Measured: the
	##    36 px glyph occupied x 2-37, y 307-342, i.e. flush against the panel
	##    edge with the remaining 84 px of its own target empty to the right.
	##    It reads as a clipped icon, which is what it was reported as.
	## 2. `flat = true` **suppresses the background stylebox entirely** -- the
	##    exact trap `_navpad_button()`'s own comment below records paying for
	##    once already ("the first cut was flat, and the pills were invisible
	##    over the terrain with only their glyphs showing"). The Layers button
	##    still had it, so `text_dim` grey drew straight onto whatever biome
	##    happened to be under the top-left corner; over this world's coastal
	##    scrub, with a settlement pin behind it, it was unreadable.
	##
	## Fixed together and only on touch, so the desktop 26 px flat glyph in the
	## dock-framed viewport is byte-identical: the same 92 %-alpha scrim pill
	## the navpad already uses, at the same radius, with the glyph centred in
	## it. `modulate` goes back to white because `_navpad_paint()` tints through
	## `icon_*_color` -- leaving both would multiply the tint twice.
	_layers_btn.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_layers_btn.flat = false
	_layers_btn.modulate = Color.WHITE
	_navpad_paint(_layers_btn, DccTheme.c("panel"), DccTheme.c("text"))
	## `hover_pressed` included: `_navpad_paint()` now overrides it too (the
	## hover-latch fix, this file's own header), and left out of this list it
	## would keep whatever corner radius it was built with (`NAVPAD_HIT / 2`)
	## instead of the real device's `hit / 2` -- unreachable for `_layers_btn`
	## itself (not `toggle_mode`), but this loop's shape is copied by the
	## navpad-children loop below, where `_pan_btn` can reach it.
	for state in ["normal", "hover", "pressed", "hover_pressed"]:
		var lsb: StyleBox = _layers_btn.get_theme_stylebox(state)
		if lsb is StyleBoxFlat:
			(lsb as StyleBoxFlat).set_corner_radius_all(int(hit / 2.0))
	if _navpad == null:
		return
	_navpad.add_theme_constant_override("separation",
		maxi(1, int(round(NAVPAD_GAP * scale))))
	## `find_children`, not `get_children`: since DS-13 the zoom rocker is a
	## nested `HBoxContainer`, so two of the four buttons are grandchildren and a
	## direct-child walk would leave them at the raw 44 px this whole function
	## exists to grow. Sizing every *button* to `hit` is also what the board's
	## own "size by group rather than by child" flag asks for -- the rocker's own
	## width is then two hits plus the rule, with nothing setting it directly.
	for child in _navpad.find_children("", "Button", true, false):
		if not child.has_meta(NAVPAD_GLYPH_META):
			continue
		var b := child as Button
		b.custom_minimum_size = Vector2(hit, hit)
		b.icon = DccIcons.get_icon(String(b.get_meta(NAVPAD_GLYPH_META)),
			maxi(1, int(round(17.0 * scale))))
		## `hover_pressed` included -- see the matching comment on the
		## `_layers_btn` loop above. This is the one that matters: `_pan_btn`
		## is `toggle_mode` and lives in this exact list.
		##
		## `_pill_corners`, not `set_corner_radius_all`: the rocker's halves
		## round one end each, and rounding all four here would undo the capsule
		## at exactly the density it matters on.
		for state in ["normal", "hover", "pressed", "hover_pressed"]:
			var sb: StyleBox = b.get_theme_stylebox(state)
			if sb is StyleBoxFlat:
				_pill_corners(sb as StyleBoxFlat, int(hit / 2.0),
					int(b.get_meta(NAVPAD_SHAPE_META, PILL_FULL)))
	if _zoom_rule != null:
		## The rule is inset off the pill's own height, so it has to be derived
		## from `hit` rather than scaled from its 44 dp authored value -- `hit`
		## carries `PHONE_TAP_MIN`'s floor and a scaled 22 would not.
		_zoom_rule.custom_minimum_size = Vector2(
			maxi(1, int(round(DccTheme.role_px("hairline") * scale))),
			maxf(1.0, hit - 2.0 * round(NAVPAD_RULE_INSET * scale)))
	_navpad.reset_size()

## Sets offsets directly rather than `.position` -- found by screenshot that
## `.position` doesn't hold up here: it's computed against the control's
## *current* size, and for `_readout_label`/`_scale_label` that's still (0, 0)
## the first time this runs (before `refresh()` has ever set their text).
## `grow_horizontal`/`grow_vertical` then auto-expand the rect the next time
## the text changes, growing from whatever edge was implied by that stale
## zero-size baseline -- which, worked through by hand, is exactly the wrong
## edge for a right/bottom-anchored label, and landed the readout ~139 px off
## the left edge of a 393 px screen. Computing both edges from
## `get_minimum_size()` every call sidesteps the growth direction machinery
## entirely instead of trying to keep it fed a correct baseline.
func _apply_safe_insets() -> void:
	if _scale_label == null or _scale_rule == null:
		return  ## Not built yet -- `_ready()` applies the default once itself.
	var l := float(_safe_insets.get("left", 10.0))
	var t := float(_safe_insets.get("top", 10.0))
	var r := float(_safe_insets.get("right", 10.0))
	var b := float(_safe_insets.get("bottom", 10.0))

	## §5.4 is a two-item column (`ENV:914`, `flex-direction:column;gap:3px`):
	## the label on top, the ruled bar under it, both flush to the bottom-left
	## inset. The label therefore floats `tick + gap` higher than it used to,
	## and `stack` is 0 on the phone, where `_scale_rule` is hidden because that
	## canvas draws no bar at all.
	## MS-5 item 2: for a left-handed user the row takes the left edge, so the scale bar and the coordinate
	## readout swap sides with it ("the scale bar takes the other side; the coordinate readout stays under the
	## row"). Only on touch: the desktop has no row, so its corners never move.
	_apply_hand()
	var left_hand := _touch and _applied_hand == "left"
	var phone := DccTheme.is_phone()
	## Which edge the scale bar takes. The phone's is the one OPPOSITE the side drawer's (owner, 2026-11-29: "put it on
	## the opposite side of the side menu on phone"), from `DccSettings.drawer_side()`, the same call that places the
	## drawer's grip, so it follows the handedness setting and a rotation. Every other form keeps the hand's edge.
	var scale_right := left_hand
	if phone:
		var vp_px := get_viewport_rect().size
		scale_right = DccSettings.drawer_side(vp_px.x > vp_px.y) == "left"

	## The phone's unit is built in real device px like the Layers button and the navpad, so it grows by the same HD-03
	## `_touch_scale` (the main viewport is not content-scaled: a raw 11 px label and an 80 px bar are 3 mm on a 1080 px
	## handset). Label font, scrim padding and radius, bar height and bar length all take it; 1.0 elsewhere.
	var k := maxf(1.0, _touch_scale) if phone else 1.0
	if phone:
		## The scale bar's two siblings grow with it (phone audit 2026-11-30: the zoom readout and the context chip were
		## 11 px = 4.2 units at a unit of 2.62), through the one helper so the three cannot drift.
		for hud in [_readout_label, _coords_label, _vp_context]:
			_scale_hud_label(hud, k)
	if phone and _scale_valid:
		_scale_label.text = _scale_bar_text   ## Sized, and fitted below, as the stacked unit; the fallback re-texts it.
		_scale_label.add_theme_font_size_override("font_size", int(round(DccTheme.FS_SMALL * k)))
		_TextSize.apply(_scale_label, _TextSize.factor)
		var lsb0 := _scale_label.get_theme_stylebox("normal")
		if lsb0 is StyleBoxFlat:
			var sb0 := lsb0 as StyleBoxFlat
			sb0.content_margin_left = HUD_PAD_X * k
			sb0.content_margin_right = HUD_PAD_X * k
			sb0.content_margin_top = HUD_PAD_Y * k
			sb0.content_margin_bottom = HUD_PAD_Y * k
			sb0.set_corner_radius_all(int(round(HUD_RADIUS * k)))
	var bar_w := float(DccTheme.role_px("w_scale_bar"))
	var scale_size := _scale_label.get_minimum_size()
	var readout_h := _readout_label.get_minimum_size().y

	## **The phone draws the scale as one unit at the top of the map band** (owner, 2026-11-29: "rethink how the scale
	## bar is laid out"; before it was the 2026-11-17 vertical rule with its label detached mid-map, 190 px of pill
	## beside a thin line). One scrim pill: the round distance on top, a segmented bar under it (down the edge in portrait, along it in landscape: owner, same day, on the first cut), both flush to the
	## edge opposite the side drawer and just under that edge's top-corner chrome (the zoom readout on the right, the
	## Layers button on the left). Not along the bottom: that band is shared by the sheet, the coach tip, the armed-tool
	## pill, the coordinate readout and the zoom row. It is drawn only if it fits between that chrome and the bottom
	## reserve (`b`: the sheet at its detent, the timeline and the gesture inset); at a portrait sheet's `full` detent
	## (`_sheet_covers_map()`: `b` is clamped there, so it cannot be believed) or in a short landscape band, it falls
	## back to a label-only bottom corner (saying only km per cell) rather than overlap.
	## **The zoom readout drops below the Layers row when the context chip would reach it** (phone, and since the Ruling JJ
	## leftovers 2026-12-07 every form: at 1600 x 900 and UI 150 % the map is ~415 units wide and the chip ran into the
	## readout there too; where the two fit nothing moves). a879e3cc grew
	## both by the unit (2.62 on the 6T), and on a 384-393 dp phone "WORLD · RESOLVED" beside the Layers button then ran
	## into "equirect · zoom 338% · relief · Default" in the top-right corner (menu visual check 2026-12-05,
	## `docs/evidence/menu-visual-check-2026-12-05/`). Measured from the chip's own row, as placed further down; the
	## scale unit under the readout (`top_clear`) follows it. Never moves the readout on a phone where the two fit.
	var readout_top := t
	if _vp_context != null and _vp_context.visible and size.x > 0.0:   ## size 0: not laid out yet, decided on the next pass
		var chip_right := maxf(l, float(NAVPAD_EDGE)) + _layers_btn.custom_minimum_size.x + float(VP_CONTEXT_GAP) 			+ _vp_context.get_combined_minimum_size().x
		if chip_right + float(VP_CONTEXT_GAP) > size.x - r - _readout_label.get_minimum_size().x:
			readout_top = t + _layers_btn.custom_minimum_size.y + float(NAVPAD_GAP)
	var top_clear := (readout_top - t + readout_h if scale_right else _layers_btn.custom_minimum_size.y) + float(NAVPAD_GAP)
	var v_top := t + top_clear
	var bar_h := float(DccTheme.role_px("h_scale_tick")) * 2.0 * k
	## Portrait runs the bar down the edge (the screen is tall and narrow, so its length costs height where there is
	## plenty), landscape along it. Cells are square, so `_scale_bar_px` is the same distance either way. The label is
	## never rotated: it is the pill's head, a horizontal line over the bar's end.
	var vp_px2 := get_viewport_rect().size
	var vertical := phone and vp_px2.y > vp_px2.x
	var unit_w := maxf(scale_size.x, (bar_h if vertical else _scale_bar_px) + 2.0 * HUD_PAD_X * k)
	var rule_h := (_scale_bar_px if vertical else bar_h) + HUD_PAD_Y * k
	var unit_h := scale_size.y + rule_h
	_scale_top = phone and _scale_valid and not _sheet_covers_map() \
		and (size.y <= 0.0 or v_top + unit_h <= size.y - b)
	_scale_vert = _scale_top and vertical
	_scale_rule.visible = _scale_valid and (not phone or _scale_top)
	## The label-only fallback lives in the bottom corner, where the coordinate readout takes the hand's own edge, so
	## it goes back to the edge opposite the hand instead of landing on the readout.
	if phone and not _scale_top:
		scale_right = left_hand
	_scale_on_right = scale_right
	if _touch:
		_set_anchor_side(_scale_rule, scale_right)
		_set_anchor_side(_scale_label, scale_right)
		_set_anchor_side(_coords_label, not left_hand)
	if phone and _scale_valid:
		## Stacked on the bar the label's bottom corners square off so label and bar read as one pill.
		var lsb := _scale_label.get_theme_stylebox("normal")
		if lsb is StyleBoxFlat:
			(lsb as StyleBoxFlat).corner_radius_bottom_left = 0 if _scale_top else int(round(HUD_RADIUS * k))
			(lsb as StyleBoxFlat).corner_radius_bottom_right = 0 if _scale_top else int(round(HUD_RADIUS * k))
		if not _scale_top:
			_scale_label.text = _scale_cell_text
		_scale_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT if scale_right else HORIZONTAL_ALIGNMENT_LEFT
		scale_size = _scale_label.get_minimum_size()

	var tick := float(DccTheme.role_px("h_scale_tick")) if _scale_rule.visible else 0.0
	var stack := tick + (float(SCALE_BAR_GAP) if _scale_rule.visible else 0.0)

	if _scale_top:
		## Top-anchored, so the offsets are plain y from the top. `_set_anchor_side` above already chose the edge.
		for c in [_scale_rule, _scale_label]:
			c.anchor_top = 0.0
			c.anchor_bottom = 0.0
			c.grow_vertical = Control.GROW_DIRECTION_END
		var edge := maxf(r if scale_right else l, float(NAVPAD_EDGE))
		_scale_rule.custom_minimum_size = Vector2(unit_w, rule_h)
		var lab_bottom := v_top + scale_size.y
		_scale_label.offset_top = v_top
		_scale_label.offset_bottom = lab_bottom
		_scale_rule.offset_top = lab_bottom
		_scale_rule.offset_bottom = v_top + unit_h
		if scale_right:
			for c in [_scale_rule, _scale_label]:
				c.offset_right = -edge
				c.offset_left = -edge - unit_w
		else:
			for c in [_scale_rule, _scale_label]:
				c.offset_left = edge
				c.offset_right = edge + unit_w
		_scale_rule.queue_redraw()
	else:
		for c in [_scale_rule, _scale_label]:
			c.anchor_top = 1.0
			c.anchor_bottom = 1.0
			c.grow_vertical = Control.GROW_DIRECTION_BEGIN
		_scale_rule.custom_minimum_size = Vector2(bar_w, tick)
		if scale_right:
			_scale_rule.offset_left = -r - bar_w
			_scale_rule.offset_right = -r
		else:
			_scale_rule.offset_left = l
			_scale_rule.offset_right = l + bar_w
		_scale_rule.offset_top = -b - tick
		_scale_rule.offset_bottom = -b
		_scale_rule.queue_redraw()

		if scale_right:
			_scale_label.offset_right = -r
			_scale_label.offset_left = -r - scale_size.x
		else:
			_scale_label.offset_left = l
			_scale_label.offset_right = l + scale_size.x
		_scale_label.offset_top = -b - stack - scale_size.y
		_scale_label.offset_bottom = -b - stack

	var readout_size := _readout_label.get_minimum_size()
	_readout_label.offset_right = -r
	_readout_label.offset_left = -r - readout_size.x
	_readout_label.offset_top = readout_top
	_readout_label.offset_bottom = readout_top + readout_size.y

	var coords_size := _coords_label.get_minimum_size()
	if left_hand:
		_coords_label.offset_left = l
		_coords_label.offset_right = l + coords_size.x
	else:
		_coords_label.offset_right = -r
		_coords_label.offset_left = -r - coords_size.x
	_coords_label.offset_top = -b - coords_size.y
	_coords_label.offset_bottom = -b

	## `NAVPAD_EDGE` as a floor here for the same reason the navpad takes it
	## below: in portrait `DccShell.phone_content_insets()` returns `left = 0`
	## deliberately (the map is edge-to-edge behind the chrome), and with the
	## button now painting a real 121 px pill rather than a bare glyph, a left
	## offset of 0 makes that pill *tangent to the panel edge*. Measured on the
	## handset after the paint fix: the disc ran x 0-121 with the screen at 0.
	## `NAVPAD_EDGE` is §6.2's own `right:12px` for exactly this relationship,
	## and this is the same relationship on the other side -- which is why the
	## two share one constant rather than each carrying an edge.
	## Gated on `_touch` rather than applied unconditionally the way the navpad
	## applies it, because on desktop `l` is 10 and the floor would move a glyph
	## §46 and §48 both measured -- and there it is a flat 26 px flat button with
	## no pill to sit tangent to anything.
	_layers_btn.position = Vector2(maxf(l, float(NAVPAD_EDGE)) if _touch else l, t)
	## **Size, not just position.** This button is positioned directly rather
	## than by a container, so its rect is whatever was baked into its offsets
	## the first time it was laid out and Godot only ever clamps a size *up* to
	## the minimum -- never back down when the minimum shrinks. Measured by
	## `_fixahud_probe.gd` at **35 x 30** against a 30 x 30
	## `custom_minimum_size` and a 30 x 30 `get_combined_minimum_size()`: five
	## pixels of a stale bake that nothing in the layout pass could reclaim, and
	## invisible to any check that reads the minimum instead of the rect.
	## `ENV:900` gives the box one square size at each density and this is where
	## that gets asserted on the control.
	_layers_btn.size = _layers_btn.custom_minimum_size

	## §5.2's cluster: `display:flex; align-items:center; gap:8px`. Centred on the
	## button rather than top-aligned with it -- the button is a 26/44 px square
	## and the chip is one line of 11 px mono, so `align-items:center` is the
	## difference between a row and two things that happen to start at the same y.
	if _vp_context != null:
		var chip := _vp_context.get_combined_minimum_size()
		_vp_context.size = chip
		## `custom_minimum_size` as the floor, not `size` alone: this button is
		## positioned directly rather than by a container, so on the first pass
		## through here -- during `_ready()`, before any layout has run -- its
		## `size` is still (0, 0) and the chip would land on top of it.
		var btn := Vector2(maxf(_layers_btn.size.x, _layers_btn.custom_minimum_size.x),
			maxf(_layers_btn.size.y, _layers_btn.custom_minimum_size.y))
		_vp_context.position = Vector2(
			_layers_btn.position.x + btn.x + float(VP_CONTEXT_GAP),
			_layers_btn.position.y + (btn.y - chip.y) * 0.5)

	## The navpad rides the same insets, so it clears the app bar, the bottom
	## bar, the timeline and the gesture strip without a second set of
	## numbers -- and stacks *above* `_coords_label`, which owns this corner.
	##
	## **That is the board's ONE RULE already, arrived at from the other end.**
	## `PhoneViewportControls.dc.html` writes the sheet-open anchor as
	## `bottom = 84 + _detH(detent) + 12`; `b` here is
	## `DccShell.phone_content_insets()["bottom"]`, which is
	## `_phone_bottom_reserve()` -- the bottom nav, the tool sheet at its current
	## detent, the timeline and the gesture inset, summed from their real sizes.
	## So the row tracks the sheet's top edge with no detent named on this side
	## of the boundary, which is also why a touch *tablet* -- same
	## `_build_navpad()`, no `_phone` anywhere in it -- needs no second path.
	## The one deviation is stated: this shell keeps a coordinate readout in
	## this corner that the board does not draw, so the row clears that too
	## instead of sitting the board's flat 12 above the sheet.
	if _navpad != null:
		var pad := _navpad.get_combined_minimum_size()
		## The row also clears the phone's armed-tool pill (`DccShell.phone_tool_pill_reserve()`, 0 elsewhere):
		## both float at the bottom of the map area and the pill is centred and 188 dp wide, so on a phone the
		## zoom rocker sat on top of INSPECT (owner finding 2026-10-26). Lifting the row by the pill's band is
		## the whole fix; the pill, the sheet and the detent budget are untouched.
		var floor_y := maxf(coords_size.y, _pill_reserve())
		var navpad_x := size.x - maxf(r, float(NAVPAD_EDGE)) - pad.x
		if left_hand:
			## MS-5 item 2: `maxf(l, NAVPAD_EDGE)`, the same floor `_layers_btn` takes on this edge, so the
			## two float at one edge distance and a portrait phone's `left = 0` does not leave the row tangent
			## to the bezel.
			navpad_x = maxf(l, float(NAVPAD_EDGE))
		_navpad.position = Vector2(navpad_x,
			size.y - b - floor_y - float(NAVPAD_GAP) - pad.y)
		## **Hidden when the band it would occupy is not there.** The board hides
		## the whole cluster at the `full` detent, where §5.2 leaves 96 dp of map
		## with nothing left to navigate. Written as the measurement rather than
		## as the detent's name, because this node is not told which detent is
		## live and should not learn: `phone_content_insets()` clamps `bottom` so
		## that exactly one tap target of band survives at `full`
		## (`get_viewport_rect().size.y - top - PHONE_TAP_MIN`), and
		## `_coords_label` already owns it. Measured this batch at both densities
		## rather than read off that formula alone: `full` leaves a band of 115 px
		## at 1080x2400 and 154 px at 1440x3168, which is `PHONE_TAP_MIN` scaled
		## in each case. The same test also catches what a detent name would
		## miss -- a landscape sheet plus an open IME, or any future reserve big
		## enough to push this row up under the app bar, which is where an
		## unguarded `position.y` would put it.
		##
		## `size.y <= 0` is not a verdict. `_ready()` runs this once before any
		## layout pass, and a control that has no height yet has no band to
		## measure; hiding on that would strand the row on a tablet, which never
		## calls `set_safe_insets()` and would be relying on the `resized` signal
		## to undo it.
		_navpad.visible = size.y <= 0.0 \
			or (size.y - t - b) >= (floor_y + float(NAVPAD_GAP) + pad.y)

## MS-5 item 1: arranges the row from the outer edge inward -- recentre, rocker, latch -- for the dominant
## hand's side. Right-handed (the default) reads left to right as latch, rocker, recentre, so the recentre
## stays at the right edge where the thumb learned it, and the latch, the only member that comes and goes
## (`_sync_pan_btn()`), is at the inner end: its arrival moves nothing else. Left-handed is the mirror: recentre,
## rocker, latch. The rocker keeps `-` then `+` left to right either way (the stepper pair's own order).
## Reads `DccSettings.dominant_hand()` and re-arranges only when it changed, so calling it from every safe-inset
## pass costs a string compare. A no-op off touch, where there is no row.
func _apply_hand() -> void:
	if _navpad == null or _pan_btn == null:
		return
	var hand := DccSettings.dominant_hand()
	if hand == _applied_hand:
		return
	_applied_hand = hand
	if hand == "left":
		_navpad.move_child(_recentre_btn, 0)
		_navpad.move_child(_rocker, 1)
		_navpad.move_child(_pan_btn, 2)
	else:
		_navpad.move_child(_pan_btn, 0)
		_navpad.move_child(_rocker, 1)
		_navpad.move_child(_recentre_btn, 2)

## Re-anchors a chrome control to the map's right edge (`right` true) or left edge, bottom either way, keeping
## the growth direction that matches, so `_apply_safe_insets()` can set its offsets from either side.
func _set_anchor_side(c: Control, right: bool) -> void:
	var a := 1.0 if right else 0.0
	c.anchor_left = a
	c.anchor_right = a
	c.grow_horizontal = Control.GROW_DIRECTION_BEGIN if right else Control.GROW_DIRECTION_END

## True while a PORTRAIT phone's tool sheet is at its `full` detent, found by capability like `_pill_reserve()` (this
## node stays ignorant of the shell). There `phone_content_insets()` clamps the bottom reserve to leave one tap target
## of band, so `_safe_insets.bottom` understates the sheet and "it fits above `b`" would be a lie: the scale unit then
## sits under the sheet. False when no ancestor offers it (desktop, tablet, a lone probe scene) and in landscape, where
## the sheet is a right-hand dock and `b` is honest.
func _sheet_covers_map() -> bool:
	var n: Node = get_parent()
	while n != null:
		if n.has_method("phone_detent") and n.has_method("phone_is_landscape"):
			return not bool(n.call("phone_is_landscape")) and String(n.call("phone_detent")) == "full"
		n = n.get_parent()
	return false

## The phone's armed-tool pill band (device px), found by capability so this node stays ignorant of the shell
## (the same pattern as `_announce_pan_mode`); 0 when no ancestor offers it (desktop, tablet, a lone probe scene).
func _pill_reserve() -> float:
	var n: Node = get_parent()
	while n != null:
		if n.has_method("phone_tool_pill_reserve"):
			return float(n.call("phone_tool_pill_reserve"))
		n = n.get_parent()
	return 0.0

## A full-rect, keep-aspect-centred, NEAREST-filtered, mouse-ignoring `TextureRect` -- the one
## factory every raster layer uses, so a layer can never differ in letterboxing or filtering from
## the map under it. Never make it pick input.
func _raster() -> TextureRect:
	var t := TextureRect.new()
	t.set_anchors_preset(Control.PRESET_FULL_RECT)
	t.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	## Keep-aspect-centred, so a non-square map is letterboxed rather than
	## stretched -- the whole point of the sized API.
	t.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	t.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	t.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return t

## The touch navpad -- this port's answer to the reference's mobile-only
## `#zoomOverlay` (HTML 749-754), and `GUI_GAP_REGISTER.md` SH-14's whole
## content. Designed rather than transliterated (owner decision, 2026-08-23):
## the reference draws four bare floating web buttons, a mobile-web idiom this
## shell uses nowhere else, so this is the same four functions in the phone
## canvas's own language. Nothing here is a new mechanism; it is `_layers_btn`
## three more times, one of them split.
##
## **A bottom row since DS-13, not the right-edge column this used to build.**
## Owner ruling 2026-09-05, and `design/proposed-2026-09-05-round2/
## PhoneViewportControls.dc.html`: on a 6.7-inch handset the top two-thirds of
## the right edge is outside the thumb arc, so a column put three of its four
## targets where a one-handed grip cannot reach them. The board's argument for
## *this* band is the spec agreeing with itself rather than an anthropometric:
## `06-phone.md` §3 already commits the bottom of the screen as the reachable
## region by putting the four-tab bar at `bottom:0..84`. This is the next 44 dp
## band above it.
##
## **The four functions did not change; their grouping did.** Zoom out and zoom
## in are inverse operations on one quantity, so they are one rocker split by a
## hairline rather than two identical discs -- what the register called "four
## identical dark pills". Pan latches and recentre fires, so those stay separate.
##
## **This cluster replaces §6.2's FAB column rather than sitting beside it.**
## That floating-furniture table assigns `right:12px; bottom:104px` to a 48 dp
## 3D/2D FAB above a 48 dp recentre FAB, and two things cannot own one anchor.
## Recentre is absorbed -- same anchor, same `view_fill` glyph, same
## `reset_view()`. The 3D/2D FAB was **removed, not rehoused**, at DS-13, when
## `DECISIONS.md` §4 kept v1 2D and there was no viewport to toggle to.
## 3D-1 (2026-10-19, `DECISIONS.md` §4a) rehoused it as this row's fourth pill; **MS-5 (2026-11-08,
## `MOBILE_SHELL_PROPOSAL.md` section 2.5 item 1) took it out again**, for MAP's own 2D / 3D row (Ruling EA 14
## called the pill interim) and `Window ▸ 3D view`. The row is recentre, rocker and latch, and nothing phone-only.
## The half of it that is real did land -- `menus.gd::_build_relief_exag_menu()`
## builds Preferences ▸ Graphics ▸ Relief exaggeration as a live submenu over
## `DccSettings.RELIEF_EXAG_CHOICES` (1x / 2x / 4x) today. 48 dp leaves with the
## column; 44 is §4.2's own disc, which the same frame already draws twice.
##
## **Reachability: every touch device, not phones only.** `_touch` is the gate
## the reference's own `isMobile` gate means -- what that gate is really
## testing is "there is no wheel, no middle button and no space bar", which is
## as true of a tablet as of a phone. `DccShell._phone` would be the wrong
## gate: it is an *aspect-ratio* test (`DccTheme.PHONE_ASPECT_MAX`) that exists to
## pick a layout, and a tablet fails it and takes the desktop shell -- desktop
## chrome with no mouse, which is precisely the case that needs this most.
## Desktop is excluded because it already has all four (wheel, MMB/Space,
## and now this file's `reset_view()` from the same call).
const NAVPAD_HIT := 44     ## §13's floor and §4.2's own disc, in **dp**: the
	## construction-time size, which `_apply_touch_scale()` then multiplies by
	## `DccShell._phone_scale` to reach device pixels.
	##
	## **This used to say the multiply was unnecessary** -- "the shipped
	## phone's viewport is ~393 px, where that scale is 1.0" -- and
	## `_apply_touch_scale()`'s own HD-03 note already records that as simply
	## wrong; the main viewport is not content-scaled, so the constant is dp and
	## the device figure is bigger. Measured again this batch: 115 px at
	## 1080x2400 (`_phone_scale` 2.6214, 7.39 mm at 395 ppi) and 154 px at
	## 1440x3168 (3.4951, 7.67 mm at 510 ppi). The stale half of the sentence is
	## removed here rather than left for a third reader to re-refute.
const NAVPAD_GAP := 10     ## §6.2's own FAB-column `gap:10px`, kept as the row
	## gap the board draws between rocker, latch and recentre, and above the
	## 8 px adjacent-target minimum.
const NAVPAD_EDGE := 12    ## §6.2's `right:12px` -- the floating-furniture
	## table's own edge for the anchor this cluster takes over, and the same
	## number it gives the undo chip's `left:12px` on the other side. **Was 14**,
	## read off `design/Cartalith Android Phone.dc.html`; that canvas is the
	## older of the two and the newer wins (owner ruling 2026-08-25). Used as a
	## *floor* on the safe inset rather than instead of it: portrait phone
	## reports `right: 0.0` (`DccShell.phone_content_insets()`) because no chrome
	## occupies that edge -- correct for a text readout, wrong for a round 44 px
	## target, which would sit against the bezel with half its area in the
	## palm-rejection zone. `_layers_btn` takes the same floor on the left, so
	## the two float at one edge distance rather than two.
## The zoom rocker's hairline: `hairline` wide, inset `margin:11px 0` off a
## 44 dp pill, which leaves 22 dp of drawn rule. The board draws exactly one
## line between the two halves, so the halves themselves suppress the border on
## the edge they share -- see `_navpad_paint()`.
const NAVPAD_RULE_INSET := 11
## Which corners a navpad pill rounds. The rocker is one pill made of two real
## buttons, so each half rounds only its own outer end and the pair reads as the
## capsule the ANATOMY row labels `88 × 44`. It measures a hair over that here:
## two hit targets plus the rule, `2 × 44 + 1` at scale 1 -- and 115 + 3 + 115 =
## 233 px measured at 1080x2400, which is 88.9 dp. The label's 88 is the
## artboard's own figure for the same shape and is carried, not recomputed.
## Stored per-button in
## `NAVPAD_SHAPE_META` so `_apply_touch_scale()` can re-derive the radii at the
## device's own hit size without knowing which child it is looking at.
const PILL_FULL := 0
## Corner-rounding shape ids for `_navpad_button()` (`PILL_FULL` above): round only the left (`-`)
## or right (`+`) half of the zoom rocker so the two halves read as one pill.
const PILL_LEFT := 1
## Shape id for `_navpad_button`: round only the right corners (the `+` half of the zoom rocker);
## consumed by `_pill_corners` and `_navpad_paint`.
const PILL_RIGHT := 2
## Meta key under which `_navpad_button` stores the pill shape id on each button, read back by
## `_apply_touch_scale` and `_navpad_paint`.
const NAVPAD_SHAPE_META := "dcc_navpad_shape"
## `background:rgba(...,.92)` on every floating map control the phone canvas
## draws -- a scrim the map shows through, not an opaque disc. See
## `_navpad_paint()` for what painting it fully opaque cost.
const NAVPAD_ALPHA := 0.92

## Build the touch navpad -- a bottom thumb-reach row of the zoom rocker, the Hand latch and
## recentre. Does nothing on desktop (`_touch` false). See the block above for the design and the
## reachability call.
func _build_navpad() -> void:
	if not _touch:
		return
	_navpad = HBoxContainer.new()
	_navpad.add_theme_constant_override("separation", NAVPAD_GAP)
	_navpad.set_anchors_and_offsets_preset(Control.PRESET_TOP_LEFT)
	_navpad.mouse_filter = Control.MOUSE_FILTER_IGNORE   ## The buttons pick;
		## the row itself must not, or it would eat the map between them.
	add_child(_navpad)

	## The rocker: `−` then `＋`, left to right, the order §0.4's stepper pair is
	## written in. Its own `separation` is 0 -- the two halves must touch, with
	## the hairline the only thing between them.
	var rocker := HBoxContainer.new()
	_rocker = rocker
	rocker.add_theme_constant_override("separation", 0)
	rocker.mouse_filter = Control.MOUSE_FILTER_IGNORE
	rocker.add_child(_navpad_button("zoom_out", "Zoom out",
		func(): zoom_step(1.0 / ZOOM_BUTTON_STEP), PILL_LEFT))
	_zoom_rule = ColorRect.new()
	_zoom_rule.color = DccTheme.c("line")
	## `IGNORE`, so the hairline between the halves is not a dead strip that eats
	## a tap meant for either of them -- it falls through to the map, exactly as
	## the gaps between the row's three groups do.
	_zoom_rule.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_zoom_rule.custom_minimum_size = Vector2(DccTheme.role_px("hairline"),
		NAVPAD_HIT - 2 * NAVPAD_RULE_INSET)
	_zoom_rule.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	rocker.add_child(_zoom_rule)
	rocker.add_child(_navpad_button("zoom_in", "Zoom in",
		func(): zoom_step(ZOOM_BUTTON_STEP), PILL_RIGHT))

	_pan_btn = _navpad_button("tool_pan", "Pan mode", Callable())
	_pan_btn.toggle_mode = true
	## `set_pan_mode()` writes `button_pressed` back (⟳ clears the mode), which
	## would re-enter this handler -- it uses `set_pressed_no_signal()` for
	## exactly that, and this stays the only caller that comes from a finger.
	_pan_btn.toggled.connect(set_pan_mode)

	_recentre_btn = _navpad_button("view_fill", "Reset view", reset_view)

	## MS-5 item 1: the children are added in a fixed order and then ARRANGED by `_apply_hand()`, which puts
	## the recentre at the outer edge, the rocker next and the latch at the inner end -- from whichever edge
	## the dominant hand is on. So a new child here would have to be placed there too; none is expected, because
	## the 3D/2D pill that was the row's fourth member has left it (see `_rocker`'s comment).
	_navpad.add_child(_pan_btn)
	_navpad.add_child(rocker)
	_navpad.add_child(_recentre_btn)
	_apply_hand()
	_sync_pan_btn()
	## Handedness changes in Preferences take effect on the row at once, not at the next resize.
	DccSettings.on_hand_changed(_apply_safe_insets)

	## Connected here rather than in `_ready()` so the announcement exists on
	## exactly the compositions the latch does.
	pan_mode_changed.connect(_announce_pan_mode)

## The board's ANATOMY footnote, verbatim, at its stated 4.5 s: *"A latched mode
## with no announcement is the failure a toggle-only repaint already is."* That
## is sharper after DS-13, not softer -- the armed pill went from an accent
## *fill* to §0.4's wash, which is a quieter mark, so the sentence carries more
## of the load than it did.
##
## Only the arming edge speaks. Disarming needs no toast: the toast's own second
## clause is the instruction for it, and a pill that announces itself twice per
## round trip is noise.
##
## **Found by capability, not by path.** `_show_phone_toast()` belongs to
## `DccShell` and returns immediately off phone, so this is a no-op on desktop
## and on tablet -- the two compositions that build the latch but have no toast
## stack. Walking for the method rather than reaching a known ancestor keeps
## this node's ignorance of the shell intact: it asks for a capability and does
## nothing if the tree does not offer one, which is also what a probe scene
## instantiating `ViewportHost` alone would get.
func _announce_pan_mode(on: bool) -> void:
	if not on:
		return
	var n: Node = get_parent()
	while n != null:
		if n.has_method("_show_phone_toast"):
			n.call("_show_phone_toast",
				"one finger pans — tap again to give it back to the tool",
				null, 4.5)
			return
		n = n.get_parent()

## One navpad button: icon-only, deliberately not `flat` (a flat button would not draw its `normal`
## override), no focus, with its pill `shape` and glyph stored as meta so `_apply_touch_scale()`
## can re-derive size and radii later. Must never take focus from the map.
func _navpad_button(glyph: String, tip: String, on_press: Callable,
		shape: int = PILL_FULL) -> Button:
	var b := Button.new()
	b.set_meta(NAVPAD_SHAPE_META, shape)
	## Deliberately **not** `flat`, unlike `_layers_btn` and every other button
	## in this shell: `Button.flat` suppresses the background stylebox
	## entirely, so a flat button with a `normal` override draws the override
	## nowhere. Caught by screenshot -- the first cut was flat, and the pills
	## were invisible over the terrain with only their glyphs showing.
	b.focus_mode = Control.FOCUS_NONE
	## Every caller passes a glyph; the guard keeps an empty one from asking `DccIcons` for "", which pushes an error.
	if glyph != "":
		b.set_meta(NAVPAD_GLYPH_META, glyph)
		b.icon = DccIcons.get_icon(glyph, 17)
	## **`Button.icon_alignment` defaults to `LEFT`, and these are icon-only.**
	## Without this the 17 px glyph sits flush against the left edge of its own
	## 44 px pill instead of in the middle of it. Measured off a 2560x1600
	## device capture before the fix: all four glyph centres 12.5-13.0 px left
	## of their circle centre, dy 0 -- so the pills read as four rings with
	## something stuck to one side rather than as buttons.
	##
	## `_apply_touch_scale()` above records this exact trap, found on a real
	## OnePlus 6T, and set `icon_alignment` on `_layers_btn` -- and only on
	## `_layers_btn`. The pills built here were never given the same line,
	## so the bug it documents was half-fixed for a year of screenshots. It
	## belongs at construction rather than in the touch-scale pass, because it
	## is true of the button on every device, not only a scaled one.
	b.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
	## Icon-only, so the tooltip is the only accessible name it has.
	b.tooltip_text = tip
	b.custom_minimum_size = Vector2(NAVPAD_HIT, NAVPAD_HIT)
	_navpad_paint(b, DccTheme.c("panel"), DccTheme.c("text"))
	if on_press.is_valid():
		b.pressed.connect(on_press)
	return b

## The one place a navpad radius is written, so `_navpad_paint()` (build) and
## `_apply_touch_scale()` (device) cannot disagree about which corners a rocker
## half rounds. `set_corner_radius_all` first, because a stylebox re-entering
## here after a shape change would otherwise keep the corners the old shape set.
static func _pill_corners(sb: StyleBoxFlat, r: int, shape: int) -> void:
	sb.set_corner_radius_all(0 if shape != PILL_FULL else r)
	match shape:
		PILL_LEFT:
			sb.corner_radius_top_left = r
			sb.corner_radius_bottom_left = r
		PILL_RIGHT:
			sb.corner_radius_top_right = r
			sb.corner_radius_bottom_right = r

## One pill's fill and glyph colour, across all three states. Tinting the
## glyph through `icon_*_color` rather than `modulate` is what lets the fill
## and the glyph carry different colours -- `modulate` multiplies the whole
## control, so an accent pill would drag its own glyph to accent with it.
## `armed` is the pan latch's on-state and nothing else's, and it is §0.4's
## selected-chip formula rather than an accent *fill*: `border-color:var(--acc)`,
## `color:var(--acc)`, an accent wash over the scrim. **This used to paint an
## accent-filled disc with a dark glyph** and the board refuses it -- an accent
## fill is the phone canvas's one primary-action surface, and a mode is not a
## primary action. The wash is `--wash2`, `accent_wash_2`: `dcc_theme.gd`'s own
## note on that token is that the prototype uses it 44 times and always for the
## same distinction, "a control that is armed and will act on the next click".
## The board's ANATOMY disc draws `var(--wash2)`; its comment beside it quotes
## §0.4's `var(--wash)`. The drawing and that third source agree, so the drawing
## is built -- reported rather than resolved silently.
func _navpad_paint(b: Button, fill: Color, ink: Color, armed: bool = false) -> void:
	var pill := StyleBoxFlat.new()
	## A scrim the map shows through, not an opaque disc. Painted fully opaque
	## until 2026-08-25, which over a bright desert or an ice cap read as four
	## black holes punched in the terrain rather than as chrome sitting on top
	## of it. `blend()` over a fully transparent wash returns the base untouched,
	## so the unarmed pill is bit-identical to what it was.
	pill.bg_color = Color(fill, NAVPAD_ALPHA).blend(
		DccTheme.c("accent_wash_2") if armed else Color(0, 0, 0, 0))
	_pill_corners(pill, NAVPAD_HIT / 2, int(b.get_meta(NAVPAD_SHAPE_META, PILL_FULL)))
	## A hairline, because unlike every other button in this shell these float
	## over the *map*: `panel` against dark terrain reads as a shape, against
	## bright desert or ice it does not. The canvas's own floating chips carry
	## the same `rgba(255,255,255,.12)` edge for the same reason.
	pill.set_border_width_all(1)
	## The rocker's two halves share an edge, and the board draws **one** line
	## there, not two abutting borders plus a rule. Each half drops the border on
	## the end it shares; `_zoom_rule` is the line.
	match int(b.get_meta(NAVPAD_SHAPE_META, PILL_FULL)):
		PILL_LEFT:
			pill.border_width_right = 0
		PILL_RIGHT:
			pill.border_width_left = 0
	pill.border_color = DccTheme.c("accent") if armed else DccTheme.c("line")
	b.add_theme_stylebox_override("normal", pill)
	## A visible press, which a 44 px target with no hover state on a
	## touchscreen otherwise has no feedback at all for. Lightened toward the
	## ink rather than swapped for a token, so it works for both fills.
	var down := pill.duplicate() as StyleBoxFlat
	down.bg_color = fill.lerp(ink, 0.22)
	## **GUI_GAP_REGISTER.md phone residue: the first pill kept its tint after
	## a tap, indefinitely.** A real mouse sends `NOTIFICATION_MOUSE_EXIT` when
	## it leaves; a finger just lifts, and nothing on a touchscreen ever tells
	## `BaseButton` the point it was over is gone. `_get_draw_mode()` reads
	## `status.hovering`, which a tap leaves latched true, so every draw after
	## the release keeps returning `DRAW_HOVER` (or, for a `toggle_mode`
	## button, `DRAW_HOVER_PRESSED`) forever -- there is no future event on a
	## touch-only device that would ever clear it. `hover` therefore gets the
	## SAME stylebox as `normal` rather than `down`: a stuck hover and a
	## genuine non-hover now render identically, so the latch has nothing left
	## to show. `pressed` is untouched -- that state tracks the finger
	## actually being down, which a real release event does clear.
	##
	## `hover_pressed` -- reachable only by `_pan_btn`, the one `toggle_mode`
	## pill built here, and only while toggled on -- gets `down` for the same
	## reason `pressed` does: the toggled-on look must read as "on" whether or
	## not the stuck hover flag agrees, not fall through to the engine's own
	## default theme (a colour this pill's two callers never chose).
	## `asset_library_window.gd::_slicer_check()`'s own five-name state list
	## (`normal/pressed/hover/hover_pressed/focus`) is this shell's idiom for
	## "cover every draw mode a `Button` has" -- the three-state version here
	## was the incomplete one. `focus` is not part of this set: every caller
	## of `_navpad_button()` sets `focus_mode = FOCUS_NONE`, so that draw mode
	## can never be reached.
	b.add_theme_stylebox_override("hover", pill)
	b.add_theme_stylebox_override("pressed", down)
	b.add_theme_stylebox_override("hover_pressed", down)
	for state in ["normal", "hover", "pressed", "hover_pressed"]:
		b.add_theme_color_override("icon_%s_color" % state, ink)

# -- §5.2/5.3/5.5 The HUD scrim -----------------------------------------------
#
# `05-right-dock-and-bars.md` gives the viewport context chip (§5.2), the
# top-right projection/zoom readout (§5.3) and the bottom-right coordinate
# readout (§5.5) one shared box: `background:{{ scrimBg }}; padding:4px 9px;
# border-radius:6px`, ink `var(--dim)`. `scrimBg` was `UNSPECIFIED:` in that
# document and is supplied by the 2026-08-31 re-export (`Cartalith DCC
# Environment.dc.html`, `scrimBg:s.light?'rgba(244,242,238,.72)':'rgba(13,14,15,
# .62)'`) and confirmed deliberate in `BUILD_ANSWERS.md` §2.6. The token landed
# in stage 1 as `DccTheme.hud_scrim` with "nothing consumes it yet -- this port
# has no desktop viewport HUD"; this is the widget that consumes it.
#
# **The scale bar is deliberately excluded.** §5.4 gives it the same `--dim`
# ink and no background at all -- it is a rule and two ticks, not a pill.
#
# **Measured, because a consumed token's *relationships* are what a re-base
# breaks.** These pills sit over a live relief render, not the prototype's dark
# radial gradient, so the map is the real second term in every contrast ratio.
# WCAG 2.1 SC 1.4.3 needs 4.5:1 for text this size. Composited over the scrim,
# `--dim`:
#
#   dark  #8d9296  6.35:1 over a black map · 3.66:1 over mid grey · 1.73:1 over white
#   light #6b6f6a  2.31:1 over a black map · 3.39:1 over mid grey · 4.72:1 over white
#
# So the design's own pairing clears AA only at one end of the range in each
# theme. It is still a large improvement on what it replaces -- these three
# labels had **no** background, and `text_faint` straight on a mid-grey map
# measures **1.20:1** dark and **1.22:1** light, which is the "invisible over
# terrain" fault `_apply_touch_scale()` below already records paying for once on
# the Layers button. Shipped as specified rather than quietly darkened: raising
# the alpha is the lever, and `hud_scrim`'s own comment in `dcc_theme.gd`
# forbids deriving from it ("Paint with the token as it stands"). Reported to
# the owner rather than decided here.
const HUD_PAD_X := 9
## Vertical padding (px) of a readout's scrim pill; the design's HUD pill
## (`05-right-dock-and-bars.md` 5.2/5.3/5.5). Horizontal is `HUD_PAD_X` above.
const HUD_PAD_Y := 4
## Corner radius (px) of the readout scrim pill, from the same design pill as the padding.
const HUD_RADIUS := 6
## §5.2's top-left cluster `gap:8px`.
const VP_CONTEXT_GAP := 8
## §5.4's column gap, `gap:3px` at `ENV:914` and again at `TAB:449` -- the one
## figure of the scale bar the two canvases agree on, which is why it is a
## constant here and the width and tick are a `role_px` pair.
const SCALE_BAR_GAP := 3
## Segments in the phone scale bar (alternating fill). Four, because the round lengths (1, 2, 5 x 10^n) split into
## whole quarters of 25 / 50 / 125 of the bar's own unit often enough to read as a ruler; a labelled judgement, no
## source. Only the phone draws segments; the canvas's desktop and tablet bars are plain rules.
const SCALE_SEGMENTS := 4
## The phone scale bar's longest length in dp (it is multiplied by `_touch_scale`, the HD-03 device scale, and shrinks
## to the round number at or under it). 84: the touch bar of `Cartalith Tablet.dc.html` (`TAB:451`), the one touch
## figure the canvases give for this bar; `role_px("w_scale_bar")`'s pointer 120 would be 30 % of a 393 dp screen.
const PHONE_SCALE_BAR_DP := 84.0

## `ENV:916` / `TAB:451`, the ruled bar under the km label. **Neither the rule
## nor the ticks existed before 2026-09-07**; `_update_scale_bar()` wrote text
## and nothing drew a bar, so the corner carried a distance with no visual
## referent for it.
##
## The two canvases mirror each other and both are drawn: the pointer bar is
## `--sec` with the rule on the bottom row and 5 px ticks rising from it
## (`height:1px` box, ticks `bottom:0;height:5px`, so they overhang upward); the
## touch bar is `--dim` with the rule on the top row and 4 px ticks hanging
## below it (`height:4px` box drawn as `border-top`+`border-left`+`border-right`).
## Same shape, opposite side, different ink -- reproduced rather than averaged.
##
## **This is a SPLIT AUTHORITY, disclosed 2026-09-07 rather than left to read as
## a resolved choice, and the recommendation is to end it at `ENV:916`.**
## Measured 2026-09-07, not asserted: `grep -c 'TAB:' shell/dcc_theme.gd`
## returns **1** (line `:979`), and that one citation governs exactly the two
## rows below it, `w_scale_bar` and `h_scale_tick`. `grep -rl 'TAB:' shell/`
## returns **2 files** -- that one and this one. (A hit *count* is not quotable
## here: this paragraph is itself in the grep's path and moved it from 3 to 6
## the moment it was written. `dcc_theme.gd`'s 1 is the stable number.) So the
## scale bar is the only place in the shipping shell that reads
## `Cartalith Tablet.dc.html` at all,
## **in a table whose own header declines that canvas** pending an owner ruling
## and gives three reasons why one lane cannot make it. Two rows adopting one of
## its figures is that ruling being made by omission, in the row nobody reads.
##
## Why `ENV:916` should win both columns, and not just by default:
##
##   - `ENV` is not silent at touch here. `width:120px` is a **markup literal**,
##     and `densStr` (`ENV:1819`) overrides `--tool`, `--row`, `--btnH`, `--ctl`
##     and **seventeen more** (21 tokens, counted 2026-09-07 off `ENV:1819`'s
##     touch branch) while touching nothing about this box -- so the
##     governing canvas positively draws 120x1 in `--sec` at *both* densities.
##     That is the same argument `FAB_RADIUS` below already makes for
##     `border-radius:8px`, and it is a statement, not an absence.
##   - `TAB:451`'s 84x4 was drawn for a composition this shell does not build:
##     a 232/320 portrait-landscape dock split, a horizontal `--railH:56` rail,
##     and a palette where (per `dcc_theme.gd`'s own count) 12 of the 17 shared
##     tokens differ and three hairlines are opaque where this file's are white
##     alpha. Lifting one figure out of that drawing into a shell laid out at
##     `ENV`'s densities is a fragment, not conformance -- and `--dim` here is
##     `ENV`'s `--dim`, not the tablet canvas's.
##   - A future tablet ruling then moves *one* pair of rows deliberately,
##     instead of finding two already moved.
##
## Not made here, and deliberately not made by halves: the constants live in
## `dcc_theme.gd` (another lane's file this batch), and flipping only the ink and
## tick direction in this function would draw an 84x4 bar in `--sec` with ticks
## rising -- neither canvas. The whole edit is three files and lands together:
## `ROLE` rows to `[120, 120]` / `[5, 5]`; the `touch` branch and `ink` below
## deleted so both densities take the `--sec`, ticks-up form; and
## `_fixahud_probe.gd`'s `want_w` / `want_t` (which pin 84 / 4) moved with them.
## One consequence to state rather than discover: `_bar_km()` scales with
## `role_px("w_scale_bar")`, so a touch bar 120/84 = 1.43x wider names 1.43x
## more km. The label moves with the bar; that is the bar working, not a defect.
func _draw_scale_rule() -> void:
	var w := float(DccTheme.role_px("w_scale_bar"))
	var tick := float(DccTheme.role_px("h_scale_tick"))
	var touch := DccTheme.is_touch()
	var ink: Color = DccTheme.c("text_dim") if touch else DccTheme.c("text_secondary")
	if _scale_top:
		## The phone's form (owner, 2026-11-29): the lower part of one scrim pill whose head is the label. Vertical in
		## portrait (`_scale_vert`), horizontal in landscape; the horizontal description follows.
		## `_scale_rule` is as wide as the pill; the bar is `_scale_bar_px` long, flush to the screen-edge side at the
		## label's own text inset (`HUD_PAD_X`), `2 x tick` tall, in four alternating segments (filled `text_secondary`,
		## then the scrim showing through) inside a 2 px outline: a 1 px hairline is a fraction of a millimetre on a
		## 400 ppi panel and vanishes over mid-tone terrain (2026-11-17 phone frames), and a plain bar reads less
		## as a measure than a segmented one. Backing is the HUD scrim (flat top, rounded bottom: the label has the
		## other half), the same colour the label and its sibling readouts sit on.
		var k := maxf(1.0, _touch_scale)   ## the phone unit's HD-03 growth, as `_apply_safe_insets()` applies it
		var backing := DccTheme.flat(DccTheme.c("hud_scrim"), int(round(HUD_RADIUS * k)))
		backing.corner_radius_top_left = 0
		backing.corner_radius_top_right = 0
		_scale_rule.draw_style_box(backing, Rect2(Vector2.ZERO, _scale_rule.size))
		var bar_h := tick * 2.0 * k
		var ink_c: Color = DccTheme.c("text_secondary")
		var seg := _scale_bar_px / float(SCALE_SEGMENTS)
		if _scale_vert:
			## Portrait: the bar hangs from the label down the pill, flush to the screen-edge side at the text inset.
			var x1 := _scale_rule.size.x - HUD_PAD_X * k - bar_h if _scale_on_right else HUD_PAD_X * k
			for i in SCALE_SEGMENTS:
				if i % 2 == 0:
					_scale_rule.draw_rect(Rect2(x1, seg * i, bar_h, seg), ink_c)
			_scale_rule.draw_rect(Rect2(x1, 0.0, bar_h, _scale_bar_px), ink_c, false, 2.0 * k)
			return
		var x0 := _scale_rule.size.x - HUD_PAD_X * k - _scale_bar_px if _scale_on_right else HUD_PAD_X * k
		for i in SCALE_SEGMENTS:
			if i % 2 == 0:
				_scale_rule.draw_rect(Rect2(x0 + seg * i, 0.0, seg, bar_h), ink_c)
		_scale_rule.draw_rect(Rect2(x0, 0.0, _scale_bar_px, bar_h), ink_c, false, 2.0 * k)
		return
	_scale_rule.draw_rect(Rect2(0.0, 0.0 if touch else tick - 1.0, w, 1.0), ink)
	_scale_rule.draw_rect(Rect2(0.0, 0.0, 1.0, tick), ink)
	_scale_rule.draw_rect(Rect2(w - 1.0, 0.0, 1.0, tick), ink)

## `ENV:900`'s `border-radius:8px` on the Layers button. Written at both
## densities because the canvas writes it at both -- `densStr` (`ENV:1819`)
## overrides `--tool` and nothing else about this box.
const FAB_RADIUS := 8

## `ENV:1959`: `layersBtnBg: s.layersOpen ? 'var(--wash2)' : 'var(--pan)'`, over
## `border:1px solid var(--hair)`. `--wash2` is `accent_wash_2`, the armed
## weight `DccTheme`'s own token comment describes as "a control that is armed
## and will act on the next click, as against one that is merely current" --
## which is exactly what an open popover's trigger is.
func _layers_box(open: bool) -> StyleBoxFlat:
	var sb := DccTheme.flat(
		DccTheme.c("accent_wash_2") if open else DccTheme.c("panel"), FAB_RADIUS)
	sb.border_color = DccTheme.c("line")
	sb.set_border_width_all(1)
	return sb

## Called by `layers_popover.gd` on both edges of its own visibility, so the
## trigger carries the canvas's open state instead of looking identical whether
## the popover is up or not.
##
## Guarded on `_touch_scale > 1.0`, which is the exact question -- *has
## `_apply_touch_scale()` repainted this button?* -- rather than the near-miss
## `_touch`. That function repaints through `_navpad_paint()` for the handset
## legibility fix its own comment records, and writing a second `normal` box
## over that would undo it; but it opens `if is_equal_approx(scale,
## _touch_scale)` against a `_touch_scale` that starts at `1.0`, so **a tablet
## never reaches it** and keeps the box built above. Guarding on `_touch` would
## therefore have skipped the open weight on the one touch composition that can
## still show it. Same trap `icon_alignment` fell into six lines up.
func set_layers_open(open: bool) -> void:
	if _layers_btn == null or _touch_scale > 1.0:
		return
	_layers_btn.add_theme_stylebox_override("normal", _layers_box(open))

## The translucent `hud_scrim` StyleBox the top-left context chip and the top-right and
## bottom-right readouts sit on. Static and token-driven; must never be given an opaque colour (the
## map has to show through).
static func _hud_scrim_box() -> StyleBoxFlat:
	var sb := DccTheme.flat(DccTheme.c("hud_scrim"), HUD_RADIUS)
	sb.content_margin_left = HUD_PAD_X
	sb.content_margin_right = HUD_PAD_X
	sb.content_margin_top = HUD_PAD_Y
	sb.content_margin_bottom = HUD_PAD_Y
	return sb

## Phone only: `l`'s font, scrim padding and corner radius at the HD-03 device scale `k`, absolute and idempotent (set from the
## authored `FS_SMALL`/`HUD_*` figures every call, never multiplied from what is there, so a re-inset cannot compound it).
## The main viewport is not content-scaled, so a raw 11 px label on a 1080 px handset is 3 mm. Must never touch a label's text.
func _scale_hud_label(l: Label, k: float) -> void:
	if l == null:
		return
	l.add_theme_font_size_override("font_size", int(round(DccTheme.FS_SMALL * k)))
	_TextSize.apply(l, _TextSize.factor)
	var sb := l.get_theme_stylebox("normal")
	if sb is StyleBoxFlat:
		var f := sb as StyleBoxFlat
		f.content_margin_left = HUD_PAD_X * k
		f.content_margin_right = HUD_PAD_X * k
		f.content_margin_top = HUD_PAD_Y * k
		f.content_margin_bottom = HUD_PAD_Y * k
		f.set_corner_radius_all(int(round(HUD_RADIUS * k)))

## `scrim` follows §5.2/§5.3/§5.5; §5.4's scale bar passes `false`.
##
## Ink and family are the design's: `--dim` (`text_dim`) and Plex Mono, where
## this was prose in `text_faint`. **Size is not** -- §0.1's desktop `--m2` is
## 9 px and this keeps the 11 px it shipped with, which is that same token's
## touch figure. Shrinking a readout drawn over terrain is not a restyle, and
## the scrim above is already spending the legibility budget this pass has.
func _chrome(preset: int, align: int, scrim: bool = true) -> Label:
	## **The ink depends on whether there is a scrim, because the second term of
	## the contrast pair does.** A scrimmed label sits on a known colour and
	## `text_dim` was measured against it nine ways. An *un*-scrimmed one sits on
	## the **map**, which is any colour at all, and there `text_dim` fails AA at
	## the ends: 3.14:1 over a white/snow map on dark, 4.11:1 over a black/ocean
	## map on light. `text_faint` holds both (4.72 and 6.48).
	##
	## Only the scale bar is un-scrimmed -- §5.4 gives it none by design -- so it
	## was the one label whose ink changed without the background that change was
	## measured against. Found by a verifier 2026-09-03: the nine ratios computed
	## for the scrimmed siblings were all correct and none of them was this pair.
	var l := DccTheme.mono_label("", "text_dim" if scrim else "text_faint", DccTheme.FS_SMALL, 0)
	if scrim:
		l.add_theme_stylebox_override("normal", _hud_scrim_box())
	l.horizontal_alignment = align
	## PRESET_MODE_MINSIZE bakes offsets from the control's size at call time --
	## zero, during `_ready` -- and nothing recomputes them on resize, which put
	## the right-hand readouts off the edge of the viewport. Anchor without
	## baking, and grow away from the anchored edge.
	l.set_anchors_preset(preset, true)
	var right: bool = align == HORIZONTAL_ALIGNMENT_RIGHT
	var bottom: bool = preset in [Control.PRESET_BOTTOM_LEFT, Control.PRESET_BOTTOM_RIGHT]
	l.grow_horizontal = Control.GROW_DIRECTION_BEGIN if right else Control.GROW_DIRECTION_END
	l.grow_vertical = Control.GROW_DIRECTION_BEGIN if bottom else Control.GROW_DIRECTION_END
	## Positioned properly by `_apply_safe_insets()`, called once at the end of
	## `_ready()` (and again by `set_safe_insets()` on phone rotation) -- left
	## at the anchor's own baseline here rather than duplicating the inset math.
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(l)
	return l

# -- Refresh ------------------------------------------------------------------

## Queue item 2a (2026-11-30): the markers' table the live roads waited on has landed (`EngineBridge.roads_landed`):
## the drawn roads are read again, now finished at their towns' markets, the answer `get_roads` gives. Only the roads.
func _on_roads_landed() -> void:
	if _engine_readable():
		overlay.set_roads(_bridge.roads(false))

## Repaints the whole view from the engine after a world change: base, territory and province
## textures, debug layer, overlay data (settlements, roads, sea routes, rivers, faction colours, traits,
## manual routes, journey markers), map width and zoom limit. It frames the whole map only for a world it has not
## framed (`EngineBridge.world_epoch`: a generate, an open, an import, a resampled region); for the same world it
## leaves the camera where it is, and must never move it (a caller that moves the land under it frames by itself:
## `DccApp._do_center_landmasses`). Does nothing when the engine has no readable world.
## Connected to the bridge's world signals in `setup`.
var _framed_epoch := -1   ## `EngineBridge.world_epoch` at the last framing; -1 before the first.
func refresh() -> void:
	if not _engine_readable():
		return
	## Ruling EQ item 4: the live window, reported before the base texture is read (a resize made while a world
	## was generating was refused by the bridge's `generating` gate).
	if size.x > 0.0 and size.y > 0.0:
		_bridge.set_river_view_size(size)
	map_view.texture = _bridge.color_texture()
	territory_view.texture = _bridge.territory_texture()
	_religion.refresh(false)
	## A picked view survives a regenerate: same view id, new world's data.
	## `set_debug_layer` clears itself if the new world cannot answer it.
	set_debug_layer(_debug_view)
	var g := _bridge.grid_size()
	## `roads(false)`: queue item 2a (2026-11-30). Opening a world used to build the markers' table here, on the main
	## thread, to finish each road at its town's market (3.6 to 7.7 s at 2 048 cells); now the table is built on its
	## thread and the roads are read again when it lands (`_on_roads_landed`).
	overlay.set_civ_data(_bridge.settlements(), _bridge.roads(false),
		_bridge.sea_routes(), g.x, g.y)
	## Ruling GO's O4: the drawn border line rides with the territory wash.
	if overlay.has_method("set_border_lines"):
		overlay.set_border_lines(_bridge.border_lines())
	_refresh_province_lines()
	## Ruling HV: the coastline, after the borders it must not double.
	_refresh_coast_lines()
	refresh_urban_boxes()
	## A new river network makes a traced branch or a catchment from the old
	## one describe rivers that are no longer there. The rivers themselves are
	## drawn by the overlay from the engine (`map_overlay.gd::_draw_rivers`:
	## the vector stroke textured with the style's river colour) below the
	## deep-zoom switch, and rasterized into every tile above it.
	overlay.clear_river_highlight()
	overlay.set_river_source(_bridge)
	## Ruling IT item 2: river names along their runs and point-label candidates, behind `labels_follow_lines` (off for a
	## save without the key, so its map is drawn as before). Once per world: the rows cost one network trace.
	if overlay.has_method("set_line_labels"):
		var ll_on := _bridge.has_method("line_labels_on") and bool(_bridge.line_labels_on())
		overlay.set_line_labels(ll_on, _bridge.river_label_lines() if ll_on else [])
		## The Label tool's edits over those names (filed by the call above), as `refresh_annotations` re-reads them.
		overlay.set_river_names(_bridge.river_name_rows() if ll_on else [])
	refresh_faction_colors()
	refresh_settlement_traits()
	## A regenerate empties `InfraTools::routes`, so this also *clears* the
	## route layer rather than leaving the previous world's routes drawn over
	## the new one.
	overlay.set_manual_routes(manual_routes())
	## SP-2: a regenerate re-snaps saved journeys (or drops them), so their
	## party markers are re-read with everything else.
	refresh_journey_markers()
	## A town is sized in real metres, so the layout layer needs the map's own
	## km extent to know how many pixels 1.7 km is worth.
	overlay.set_map_width_km(_bridge.last_width_km)
	tool_overlay.set_grid(g.x, g.y)
	_width_km = _bridge.last_width_km
	## `lodMaxZoom()` -- see `ZOOM_MAX_FLOOR`'s own doc comment. Recomputed per
	## world because it is a function of the map's real width in km, which is a
	## generation parameter: an 800 km world reaches z160, a 4000 km one z800,
	## and both land on the same 5 km closest span.
	_zoom_max = maxf(ZOOM_MAX_FLOOR, ceilf(maxf(_width_km, 0.0) / ZOOM_TARGET_SPAN_KM))
	## Only a different world is framed. This same repaint draws a style, a look, a ramp, paint or a recompute over
	## the world already there, and each of those reset the user's zoom until 2026-12-28.
	if _bridge.world_epoch != _framed_epoch:
		_framed_epoch = _bridge.world_epoch
		_reset_view_2d()   ## `reset_view()`'s 2D half; also sets `_readout_label`'s text and the scale bar.
	else:
		_redraw_at_view()
	## 3D-2: the 3D view's tiles are of the old picture; it re-reads them.
	if _view3d != null:
		_view3d.world_changed()
	## Belt-and-suspenders after the two lines above change `_scale_label`'s
	## and `_readout_label`'s text (and so their minimum size): the fixed
	## edge each already has should carry Godot's own grow-direction resize
	## correctly on its own (see `_apply_safe_insets()`'s comment), but a full
	## recompute against the now-current size costs nothing and doesn't rely
	## on trusting that reasoning held.
	_apply_safe_insets()
	## The annotation layers, for the same reason the `set_manual_routes` line
	## above is here: a regenerate must *clear* what the previous world left
	## drawn, not leave it over the new terrain. `WorldGen::landmark_run`'s
	## store is invalidated by `generate`, `absorb`, the rotate path and the
	## project loader -- so `landmarks()` correctly answers `[]` here -- but
	## `MapOverlay._landmarks` is shell-side state and nothing was clearing it,
	## which left world A's rings drawn over world B while the Landmarks panel
	## reported no run. Subsumes the `set_manual_routes` call above; that one
	## stays because its comment is the reasoning for this one.
	refresh_annotations()
	## `reset_view()` and `set_debug_layer()` above already replayed everything a busy engine
	## made this file skip, so a later landmark finish owes nothing.
	_engine_skipped = false
	_debug_pick_deferred = false

## §4.5.5's Icon/Label tools (`UNIFIED_TOOL_PLAN.md` milestone F) -- lighter
## than `refresh()`: placing/editing one icon or label shouldn't re-fetch the
## terrain texture or civ data, only push the updated lists into `overlay`'s
## own annotation layers. See `map_overlay.gd`'s own `_manual_icons`/`_labels`
## doc comment, which already names this method.
func refresh_annotations() -> void:
	if not _engine_readable():
		return
	## Deliberately does NOT re-pull the faction swatches, unlike `refresh()`.
	## `cartography_workspace.gd` registers this as the *drag* handler's tail
	## for both the Icon and Label tools, so it runs once per mouse-motion
	## event; `get_factions()` scans the whole territory raster once per
	## faction (`claimed_cells`), which would put the first O(gw*gh) term into
	## a path whose existing work is all list marshalling. Nothing about a
	## faction's colour can change while a label is being dragged.
	overlay.set_manual_icons(_bridge.icon_list())
	## Ruling EW item 4 (CL-11): the user-placed points of interest, a fourth annotation store pushed the same way.
	## Ruling FP: the open world's own custom pins (its saved copies) first, so a point of a custom kind draws its picture, or the
	## missing marker when this world has none, in the same pass that hands the overlay the points.
	PinMarker.sync_world_pins(_bridge.poi_custom_pins())
	overlay.set_pois(_bridge.poi_list())
	## Generated landmarks (`LANDMARK_GENERATION_SCOPE.md`). Guarded on the
	## method rather than assumed: the landmark bridge is newer than this call
	## site, and an older cdylib must lose the overlay rather than the whole
	## annotation refresh — the same degrade `_has()` gives every other binding
	## in `engine_bridge.gd`.
	if _bridge.has_method("landmarks") and overlay.has_method("set_landmarks"):
		overlay.set_landmarks(_bridge.landmarks())
	## The rejected candidates beside them (`LARGE_ITEM_RULINGS.md`'s
	## Landmark-funnel ruling, second half). Same method guard, same reason.
	##
	## Pulled as three packed position buffers rather than one record list: this
	## runs on the Icon/Label drag path, once per mouse-motion event, and
	## `map_overlay.gd::_landmark_rejects`'s own doc carries the measurement
	## (3 216 rows, 6.0 ms as dictionaries against 0.41 ms packed, at the
	## shipping 2048x1311 default). The layer draws dots; nothing here reads a
	## field.
	if _bridge.has_method("landmark_reject_points") and overlay.has_method("set_landmark_rejects"):
		var rejects := {}
		for reason in ["spacing", "cap", "score"]:
			rejects[reason] = _bridge.landmark_reject_points(reason)
		overlay.set_landmark_rejects(rejects)
	## Generated labels ride the same list as hand-placed ones
	## (`labels_render_list()`, which concatenates them and stamps each row with
	## its class's type spec). Refreshed on the drag path along with everything
	## else here rather than cached separately: `landmarks()` a few lines up
	## already marshals a larger list on this same per-motion path, so a second
	## one is not a new cost shape, and a cached copy would go stale the moment
	## the CARTO panel re-ran the pass.
	## Ruling IF: the pins' names as the Label tool left them, pushed with the labels they are edited beside.
	overlay.set_settlement_names(_bridge.settlement_name_rows())
	## Ruling IT item 2 (rest): the river names as the Label tool left them (renamed, hidden), no network trace.
	if overlay.has_method("set_river_names"):
		overlay.set_river_names(_bridge.river_name_rows())
	overlay.set_labels(_bridge.labels_render_list())
	overlay.set_manual_routes(manual_routes())
	## SP-4 conflicts: a regenerate or project open empties/restores the
	## engine store, and this is the path both reach, so the map follows.
	if overlay.has_method("set_conflicts"):
		overlay.set_conflicts(_bridge.conflict_list())
	refresh_campaigns()

## CARTO ▸ Conflict (Ruling AW): re-pulls `conflict_campaigns()` for the
## Timeline cursor's year. Called after the engine call that changed its
## answer -- a conflict edit (`civilization_workspace.gd::refresh_conflicts`,
## which `timeline_changed` also reaches), a regenerate or project open (the
## refresh above), and turning the layer on. While the layer is off nothing is
## pulled: the whole-grid read is not paid for a layer nobody sees.
func refresh_campaigns() -> void:
	if not overlay.has_method("set_campaigns") or _bridge == null:
		return
	if not overlay.layer_visible("conflict"):
		overlay.set_campaigns([])
		return
	overlay.set_campaigns(_bridge.conflict_campaigns(_bridge.get_civ_year()))

## Push the engine's own faction swatches into `map_overlay.gd`, which drew
## its settlement pins from a frozen six-entry copy of them until
## 2026-09-01.
##
## `CivData::faction_rgb` is the single authority the territory wash, the
## Political-control analysis field and `get_factions()`'s roster/banner
## swatch all go through, and its whole reason for existing is that those
## surfaces "cannot disagree". The pins were the fourth surface and were not
## going through it: they indexed `FACTION_COLORS` with a `% 6` wrap, so a
## colour the user set in the Faction roster never reached them, and on a
## seven-faction world faction 7 got faction 1's colour on the pin while the
## wash under it drew `civ_faction_color`'s golden-angle hue -- the exact
## divergence `faction_rgb`'s own doc comment records having already fixed
## once, for the Political-control field.
##
## `color_r`/`color_g`/`color_b` are 0-255 and are documented as "the exact
## swatch `build_territory_texture` paints this faction's cells in", so the
## pin and the wash are now the same number rather than two derivations of
## it. `get_factions()` enumerates `1..=roster.len()`, so the array covers
## every faction that exists, including appended ones past the base six.
##
## Called from `refresh()` (generate, load, and every other full rebuild), and
## from `civilization_workspace.gd`'s two routes: `_refresh_civ_data`, which
## every roster and place edit, undo, redo and Timeline pill ends in, and
## `_on_faction_colour_dragged`, a picker's live tick. No other caller: one that
## edits the roster emits `roster_changed` or `place_changed` instead, so the
## pins, the wash, the lines and the docks move together (Ruling LC item 28).
## The trait keys `map_overlay.gd` draws its badge row from
## (`_civDrawTraitBadges`), keyed by `tid`, plus the `key -> glyph`
## vocabulary it labels them with.
##
## Assembled here rather than in the overlay because that control holds no
## `EngineBridge` and never fetches -- `map_overlay.gd::set_civ_data`'s own
## doc comment. It has to be assembled at all because `get_settlements()`
## carries no `traits` field: a settlement's traits live in
## `faction_roster::PlaceExtrasTable`, a side table keyed by `tid`, and
## `civ_settlement_details(index)` is the only accessor. So this walks the
## roster once and asks per settlement.
##
## Called on `refresh()` and after a place-editor trait toggle -- never per
## frame. N bridge calls at N settlements, against a roster of at most a few
## hundred entries.
##
## A settlement with no traits is left OUT of the dictionary rather than
## stored with an empty list: `map_overlay.gd` tests it with `has()`, and an
## absent key is the same answer with none of the storage.
##
## **Corrected 2026-09-04.** This used to claim that "an engine build older
## than either `#[func]` yields an empty map and an empty vocabulary". It does
## not: the guard below covers only `overlay.has_method(...)`, so
## `civ_settlement_details()` and `civ_trait_vocabulary()` are called
## unguarded and an older library would fail at the call, not return empty.
## The sentence described a degradation that was never implemented -- refuted
## by a verifier, and the sixth consecutive batch in which a lane shipped a
## false clause inside prose it wrote in the same pass.
##
## What IS true, and is the reference's own behaviour: a trait with no
## `CIV_TRAITS` entry draws nothing rather than a blank disc, because
## `_civDrawTraitBadges` guards on `const t = CIV_TRAITS.find(...); if (t)`.
##
## **The resolver install, released 2026-09-22 (owner ruling).** This was the
## one line `cartalith-assets::PACK_TRAIT_SLOTS`'s own doc comment named as
## withheld: `overlay.set_trait_art_resolver(Callable(_bridge,
## "civ_trait_badge_row"))`, installed here because this is where the trait
## keys and glyph vocabulary already come from. Before this line, no world
## -- packed or not -- ever installed a resolver, so `map_overlay.gd` always
## took the disc-and-glyph fallback; now a settlement whose pack has real art
## for one of its traits draws that art, and one that doesn't (no pack, or a
## pack missing that slot) still falls back exactly as before, per
## `civ_trait_badge_row`'s own contract. Re-installed on every call rather
## than once -- `set_trait_art_resolver` is an assignment plus a
## `queue_redraw()`, and this already runs only on `refresh()` and a
## place-editor trait toggle, never per frame.
func refresh_settlement_traits() -> void:
	if overlay == null or not overlay.has_method("set_settlement_traits"):
		return
	var by_tid: Dictionary = {}
	var glyphs: Dictionary = {}
	if _engine_readable():
		for i in _bridge.settlements().size():
			var d: Dictionary = _bridge.civ_settlement_details(i)
			var keys: PackedStringArray = d.get("traits", PackedStringArray())
			if not keys.is_empty() and d.has("tid"):
				by_tid[int(d["tid"])] = keys
		for e in _bridge.civ_trait_vocabulary():
			var v: Dictionary = e
			if v.has("key") and v.has("glyph"):
				glyphs[String(v["key"])] = String(v["glyph"])
	overlay.set_settlement_traits(by_tid, glyphs)
	if _bridge != null and overlay.has_method("set_trait_art_resolver"):
		overlay.set_trait_art_resolver(Callable(_bridge, "civ_trait_badge_row"))
	## AP-3 (Ruling CQ Q2): placed settlement / POI / sea-mark / custom icons
	## draw the loaded pack's art. Installed here, beside the trait resolver,
	## because this runs on every `refresh()` -- which a pack load
	## (`load_asset_pack`) and Apply to map (`as_apply_to_map`) both reach
	## through `world_loaded` -- so a new pack is picked up the same way.
	if _bridge != null and overlay.has_method("set_marker_art_resolver"):
		overlay.set_marker_art_resolver(Callable(_bridge, "icon_marker_art"), PACK_MARKER_ART)
	## AP-5 (Ruling CQ Q3): the scattered feature icons' source, installed on
	## the same refresh for the same reason. The overlay also polls the
	## engine's counter once a frame, which is what catches a repaint that
	## does not come through here (a sculpt commit, an undo).
	if _bridge != null and overlay.has_method("set_feature_icon_source"):
		overlay.set_feature_icon_source(Callable(_bridge, "feature_icon_draw_list"), Callable(_bridge, "feature_icon_gen"))


## Re-reads what the claim grid draws, after an edit that moved claimed cells, without `refresh()`'s camera reset: the
## wash, the national border lines, and the coast (whose runs along a border are left out of the stroke, so its trace is
## marked stale and made again when next drawn). The wash alone was refreshed until 2026-12-22, so after a faction was
## removed or the Timeline's year changed, the lines still ran round the claims of before. The province lines come too
## (FX-16d): they are the seams INSIDE a faction's land, so every claim edit can move them, and Recompute, a place that
## changes faction with its land, a sphere made a faction and Clear territory cut the provinces themselves anew.
func refresh_territory() -> void:
	if not _engine_readable():
		return
	territory_view.texture = _bridge.territory_texture()
	_religion.refresh(false)
	overlay.set_border_lines(_bridge.border_lines())
	_refresh_province_lines()
	_refresh_coast_lines()

## Ruling HR: reads the province line again, in the one of its two forms this world has: smoothed polylines, or the raster
## of a world whose provinces do not follow the terrain (`province_boundary_texture`, null for the others). The caller must
## have checked `_engine_readable()`.
func _refresh_province_lines() -> void:
	province_view.texture = _bridge.province_boundary_texture(overlay.layer_visible("coast"))
	if overlay.has_method("set_province_lines"):
		overlay.set_province_lines(_bridge.province_lines(), province_view.texture == null)

## Push the bridge's faction colours, and which of them the user picked by hand (Ruling BX item 2),
## into the overlay. The custom flags go first so the restyle `set_faction_colors()` runs already
## knows them. Does nothing without a bridge or on an overlay lacking the setters.
func refresh_faction_colors() -> void:
	if _bridge == null or not overlay.has_method("set_faction_colors"):
		return
	var out: Array[Color] = []
	var custom: Array = []
	for f in _bridge.get_factions():
		var d: Dictionary = f
		out.append(Color8(int(d.get("color_r", 128)), int(d.get("color_g", 128)),
			int(d.get("color_b", 128))))
		custom.append(bool(d.get("color_custom", false)))
	## The picked-colour flags first, so the restyle `set_faction_colors()` runs
	## already knows which swatches the user chose (Ruling BX item 2).
	if overlay.has_method("set_faction_custom"):
		overlay.set_faction_custom(custom)
	overlay.set_faction_colors(out)

## `STORY_PLANNING_SCOPE.md` SP-2: every saved journey's party at the cursor
## date (`journey_positions()`), pushed to `map_overlay.gd`. Connected to
## `DccShell.timeline_changed` by `app.gd`, so scrubbing the year -- or the
## day -- moves the markers; also run on `refresh()` and after a journey is
## saved or deleted. Each journey's plan is cached in the engine
## (`story_bridge.rs` `JourneyPlanCache`), so a day or year scrub re-plans
## nothing unless an input to the plan changed.
func refresh_journey_markers() -> void:
	if _bridge == null or overlay == null or not overlay.has_method("set_journey_markers"):
		return
	overlay.set_journey_markers(_bridge.journey_positions() if _engine_readable() else [])

## Every committed Route-tool route, in `route_get`'s own dictionary shape.
## `route_count`/`route_get` are the only readback the Route tool has (see
## `route_count`'s own doc comment in `lib.rs`) -- there is no bulk getter,
## so the loop lives here rather than in `map_overlay.gd`, which is handed
## finished data and never calls the bridge itself. Cheap: a session's routes
## number in the handful, and this runs only on a commit or a regenerate.
##
## **Guarded on `_engine_readable()`** (found-bug sweep 2026-10-11, G3): this is public and its
## callers (`refresh`, `refresh_annotations`, `infrastructure_workspace.gd::_refresh_map_routes`,
## `right_dock.gd::_on_plan_journey`) are not all behind a `generating` test, while `route_count`
## and `route_get` are `WorldGen` calls the worker thread owns for the whole run -- reaching them
## then is the `Gd<T>::bind() failed` panic. While a worker holds the engine it answers the
## LAST list it really read (`_manual_routes_cache`): the routes still drawn on the map are
## exactly those, and `refresh()` re-reads for real when the run lands. With no world it answers
## `[]` and forgets the cache -- never a route that belonged to a world that is gone.
func manual_routes() -> Array:
	var out: Array = []
	if _bridge == null:
		return out
	if not _bridge.has_world:
		_manual_routes_cache = []
		return out
	if _bridge.generating:
		return _manual_routes_cache.duplicate()
	for i in _bridge.route_count():
		var r := _bridge.route_get(i)
		if not r.is_empty():
			out.append(r)
	_manual_routes_cache = out.duplicate()
	return out

## The last list `manual_routes()` really read from the engine; served only while a worker holds
## it. Not state of its own and never written to by anything else.
var _manual_routes_cache: Array = []

## The current pan/zoom camera scale (`_zoom`, `_zoom_at`'s own factor) --
## read-only exposure for `label_handles(index, zoom)` and
## `label_hit_test(_mode)`/`label_pick_all` callers (`DCC_SHELL_SPEC.md` §4.5.5's
## Label tool), which need the real camera zoom so a selected label's on-canvas
## handles and its hit box track how large the label itself is currently drawn:
## a "fixed" label shrinks by `1 / max(zoom, 0.35)` in local space (Ruling AP,
## 2026-09-23), and the engine box must shrink with it.
func zoom() -> float:
	return _zoom

## `map_overlay.gd::label_px_per_cell()`, forwarded -- `label_handles(index,
## zoom, px_per_cell)`/`label_hit_test(_mode)` callers (`DCC_SHELL_SPEC.md`
## §4.5.5's Label tool) need this to size the engine's hit-test box and
## manipulation handles off the shell's own font model (`LARGE_ITEM_RULINGS.md`
## Ruling AG, 2026-09-23), the same way `zoom()` above already forwards what
## those calls need for the handles' own screen-constant radius.
func label_px_per_cell() -> float:
	return overlay.label_px_per_cell()

## The single write path for the Layers ids (`territory`, `provinces`, `coast`, `settlements`,
## `roads`, `sea_routes`, `landmarks`, `landmark_rejects`, urban layouts, `conflict`), reaching either a node's
## own `.visible` or one of the overlay's setters, then emitting `layer_visibility_changed`. Arms
## that call newer overlay methods are guarded so a stale overlay cannot break the others; an
## unknown id is ignored.
func set_layer_visible(layer: String, shown: bool) -> void:
	match layer:
		"territory":
			territory_view.visible = shown
			## Ruling GO's O4: the border line is part of the territory layer.
			if overlay.has_method("set_show_border_lines"):
				overlay.set_show_border_lines(shown)
		"provinces":
			province_view.visible = shown
			## Ruling HR: the province line is part of the provinces layer.
			if overlay.has_method("set_show_province_lines"):
				overlay.set_show_province_lines(shown)
		## Ruling HV: the coastline, its own layer.
		"coast":
			if overlay.has_method("set_show_coast_lines"):
				overlay.set_show_coast_lines(shown)
			## Ruling HV's leftover: a world whose provinces do not follow the terrain (`civ.border_friction` 0) has a RASTER
			## province line, which also outlines the coast; with the Coastline stroke on, that outline is dropped so the
			## coast is not drawn twice. Only such a world has a texture; the others have nothing to rebuild.
			if province_view.texture != null and _engine_readable():
				province_view.texture = _bridge.province_boundary_texture(shown)
		"religion":
			if _religion != null:
				_religion.set_shown(shown)
		"settlements": overlay.set_show_settlements(shown)
		"roads": overlay.set_show_roads(shown)
		"sea_routes": overlay.set_show_sea_routes(shown)
		## Guarded on the method, unlike its neighbours: this arm is newer than
		## `map_overlay.gd`'s own landmark block in some checkouts, and a match
		## arm that calls a method the overlay does not have takes the whole
		## `set_layer_visible` dispatch down with it -- including the five rows
		## that do work.
		"landmarks":
			if overlay.has_method("set_landmarks_visible"):
				overlay.set_landmarks_visible(shown)
		## The funnel's rejected candidates. Guarded on the method for the same
		## reason its neighbour above is, and newer still.
		"landmark_rejects":
			if overlay.has_method("set_landmark_rejects_visible"):
				overlay.set_landmark_rejects_visible(shown)
		## `civUrbanLayoutsChk` (`GUI_GAP_REGISTER.md` UM-01). `map_overlay.gd`'s
		## own "Urban layouts" block owns the reveal gate -- since 2026-08-24
		## that IS the reference's `_umLayoutAlpha` km-band crossfade again,
		## not a flat pixel-box test (that block's own comment has the
		## history: a `ZOOM_MAX`-clamped camera used to make the ported km
		## band unreachable).
		"urban_layouts": overlay.set_show_urban_layouts(shown)
		## There is no "rivers" layer: rivers always draw (F23, 2026-11-21; owner, 2026-12-15: "Rivers cant be
		## off"), so the id falls to the unknown-layer error below, as the assistant's layer list never offers it.
		## CARTO ▸ Conflict (Ruling AW). Guarded on the method like the
		## landmark arms. Off means not drawn *and* not pulled, so turning it
		## on re-reads the cursor's year rather than showing a stale one.
		"conflict":
			if overlay.has_method("set_show_conflict"):
				overlay.set_show_conflict(shown)
				if shown:
					refresh_campaigns()
		_:
			push_error("ViewportHost: unknown layer '%s'" % layer)
			return
	layer_visibility_changed.emit(layer, shown)

## Read-back for `set_layer_visible()` above -- `cartography_workspace.gd`'s
## CARTO ▸ Layers checkboxes call this on world change so a layer flipped by
## another panel (the landmark funnel's "Show rejected" chip) is not still
## showing its own const-default on/off forever. Two arms answer from a
## node's own `.visible`, matching `set_layer_visible`'s split above; the rest
## come from `overlay.layer_visible()`.
func layer_visible(layer: String) -> bool:
	match layer:
		"territory": return territory_view.visible
		"provinces": return province_view.visible
		"religion": return _religion != null and _religion.shown
		_: return overlay.layer_visible(layer)

## Answers `map_overlay.gd`'s one-batch-at-a-time request for town layouts.
## Synchronous, on the main thread: generating a town is a few milliseconds,
## the batch is capped by the overlay, and this port has no worker path from
## GDScript into a `#[func]` -- said plainly rather than hidden behind a
## thread that does not exist.
func _on_urban_layouts_needed(indices: PackedInt32Array) -> void:
	if not _engine_readable():
		overlay.set_urban_layouts(indices, [])
		return
	overlay.set_urban_layouts(indices, _bridge.urban_layouts(indices))

## One settlement's town plan changed (the City Viewer's Town plan section):
## drop that one cached layout so the map redraws it, and nothing else, and re-read the town boxes
## (`refresh_urban_boxes`, as `forget_all_urban_layouts` does): the new plan may have a different box, and the pin
## claim and the culling read `_urban_boxes`, not the layout that was just dropped.
func forget_urban_layout(index: int) -> void:
	overlay.forget_urban_layout(index)
	refresh_urban_boxes()

## The world-level town-generation rules changed (the Generation rules window):
## every cached town was laid out under the old rules, so drop them all and let
## the next draw re-request whatever is on screen. Without this a rules edit
## reached only towns not yet cached (`RC_ENGINE_CHANGES.md` §6r.2's hazard).
func forget_all_urban_layouts() -> void:
	overlay.clear_urban_layouts()
	refresh_urban_boxes()
	overlay.queue_redraw()

## Ruling FQ (owner, 2026-11-16): hands the overlay each stretched river town's layout box (the box it is drawn in
## since 2026-11-17)
## (`EngineBridge.urban_layout_boxes`), so its town layer claims pins and culls by each town's own extent, not the
## reference's 1.7 km box (`map_overlay.gd`, `_town_half_km`). Called wherever the roster or the layouts are dropped.
func refresh_urban_boxes() -> void:
	if not _engine_readable():
		overlay.set_urban_boxes({})
		return
	overlay.set_urban_boxes(_bridge.urban_layout_boxes())

## The per-class / per-way-type half of the reference's own layer filters
## (`#explSettlementFilterList`, and `#explShowRoads`'s by-way-type list --
## `design/Cartalith Menu Structure v2.dc.html`, MAP ▸ LAYERS). Passed
## straight through to `map_overlay.gd`, which owns the draw-time test; kept
## as separate entry points from `set_layer_visible` above because these take
## a *sub*-key, not a layer id, and folding them into one string namespace
## would make "settlements" and "settlements/hamlet" collide.
func set_settlement_kind_visible(kind: String, shown: bool) -> void:
	overlay.set_settlement_kind_visible(kind, shown)

## Show or hide one way type (road class) in the overlay. A way-type key, not a layer id, so it is
## kept out of `set_layer_visible()`'s namespace.
func set_way_type_visible(way_type: String, shown: bool) -> void:
	overlay.set_way_type_visible(way_type, shown)

## ── The landmark filter (owner, 2026-10-19) ─────────────────────────────────────
##
## *"In the layers I'd also like an option to turn landmarks off globally or
## filter per type. The landmarks themselves should also scale according to zoom
## level."* `map_overlay.gd` owns the draw-time state (its "landmark filter and
## landmark zoom law" block); this owns the WRITES, because these three choices
## persist and the overlay saves nothing. Persisted per install in `DccSettings`
## (`landmark_layer` section), not in the world `.zip`: like the theme and the
## units, which landmarks this user wants to look at says nothing about the
## world, and a project opened by someone else must not arrive with half its
## landmarks switched off. Persisting outside the world is also what makes the
## choice survive a regenerate and a project open without a second path: no
## world load touches it.
##
## **The master switch is persisted only through `set_landmarks_shown_by_user`**,
## never inside `set_layer_visible()`: `render_workspace.gd`'s Satellite relief
## preset hides the Landmarks layer temporarily through `set_layer_visible()`
## and restores it later, and persisting that would leave the next launch with
## landmarks hidden and no preset to explain it.
signal landmark_filter_changed()

## Reads the three persisted landmark choices and applies them to `overlay`.
## Absent keys keep the overlay's own defaults (all shown, law on), so a
## first-ever launch draws exactly what it drew before this existed.
func _apply_landmark_prefs() -> void:
	if overlay == null or not overlay.has_method("set_hidden_landmark_kinds"):
		return
	if DccSettings.has_landmarks_visible():
		overlay.set_landmarks_visible(DccSettings.landmarks_visible())
	overlay.set_hidden_landmark_kinds(DccSettings.hidden_landmark_kinds())
	if DccSettings.has_landmark_zoom_law():
		overlay.set_landmark_zoom_law(DccSettings.landmark_zoom_law())

## The master Landmarks switch as a USER choice (the Layers rows): applies it
## through `set_layer_visible()` -- so `layer_visibility_changed` reaches every
## mirror as before -- then persists it. See the block above for why the
## preset path must not come here.
func set_landmarks_shown_by_user(shown: bool) -> void:
	set_layer_visible("landmarks", shown)
	DccSettings.set_landmarks_visible(shown)
	landmark_filter_changed.emit()

## Shows or hides one landmark kind (or `map_overlay.gd::LANDMARK_MANUAL_POI`),
## persists the whole hidden set, and tells the mirrors.
func set_landmark_kind_visible(kind: String, shown: bool) -> void:
	overlay.set_landmark_kind_visible(kind, shown)
	DccSettings.set_hidden_landmark_kinds(overlay.hidden_landmark_kinds())
	landmark_filter_changed.emit()

## Show all / Hide all over `kinds` (the rows a filter UI lists). Hide all adds
## to the hidden set rather than replacing it, so a hidden kind this world has
## none of stays hidden; Show all clears every listed kind and keeps the rest.
func set_landmark_kinds_visible(kinds: Array, shown: bool) -> void:
	var hidden := {}
	for k in overlay.hidden_landmark_kinds():
		hidden[String(k)] = true
	for k in kinds:
		if shown:
			hidden.erase(String(k))
		else:
			hidden[String(k)] = true
	overlay.set_hidden_landmark_kinds(PackedStringArray(hidden.keys()))
	DccSettings.set_hidden_landmark_kinds(overlay.hidden_landmark_kinds())
	landmark_filter_changed.emit()

## Whether one kind's filter row is on (the master switch is `layer_visible`).
func landmark_kind_visible(kind: String) -> bool:
	return overlay.landmark_kind_visible(kind)

## Marks per filter row -- `map_overlay.gd::landmark_kind_counts()`, forwarded.
func landmark_kind_counts() -> Dictionary:
	return overlay.landmark_kind_counts()

## The zoom law switch: applies, persists, tells the mirrors.
func set_landmark_zoom_law(on: bool) -> void:
	overlay.set_landmark_zoom_law(on)
	DccSettings.set_landmark_zoom_law(on)
	landmark_filter_changed.emit()

## Whether the landmark zoom law is on.
func landmark_zoom_law() -> bool:
	return overlay.landmark_zoom_law()

## Sculpt/Paint's shared draft-preview raster (`_preview_layer`, built in
## `_ready()`). Pass `null` to clear it -- an armed tool's own disarm handler
## is expected to do this, the same way `GlobalTools` clears `tool_overlay`'s
## geometry on disarm, so a stale draft never lingers after switching tools.
##
## `patchable` opts this texture in as the base a later `set_preview_patch()`
## window may be composited onto. It is **not** a property of the texture but
## of the caller's intent: `_preview_layer` is shared with Sculpt, and a sculpt
## raster is the same grid at the same size, so it would read back as a
## perfectly plausible -- and completely wrong -- base for a paint window.
## Only paint's own full-raster call sites pass `true`.
##
## Today `build_sculpt_preview_texture` happens to be **RGB8** where paint's is
## RGBA8, so `set_preview_patch`'s format test would refuse a sculpt base even
## without this flag. That is a coincidence of two formats, not a decision, and
## it is not what this rests on: a sculpt preview that ever gains an alpha
## channel would silently become an acceptable base. The flag makes the
## refusal something a caller states rather than something the pixel layout
## happens to enforce.
func set_preview_texture(tex: Texture2D, patchable := false) -> void:
	_preview_layer.texture = tex
	_preview_image = null
	_preview_patchable = patchable and tex != null

## The bounded half of the pair: `WorldGen.build_paint_preview_patch()`'s
## `{texture, x, y, w, h}`, composited onto the raster already on screen
## instead of replacing it. Returns **false** when it could not, and a `false`
## is an instruction rather than an error -- the caller must take a full
## `build_paint_preview_texture()` and set it with `patchable = true`.
##
## **Why a CPU mirror and not a second, offset TextureRect.** Paint erases
## (`Brush.erase`, and Shift while dragging), and an erased cell comes back
## from the engine as alpha `0`. A window drawn *over* the previous raster
## would let the pixel it is supposed to have removed show through from
## underneath, so the window has to **replace** those texels, not blend with
## them. `Image.blit_rect` replaces; canvas blending does not.
##
## **The three answers the engine can give are kept distinct here**, because
## collapsing them is the one way this call can silently show the wrong map:
##
##   - **empty Dictionary** -- nothing committed and nothing pending, so
##     there is nothing to draw at all. Clears the preview and reports
##     success; this is not "upload everything" and not a failure.
##   - **a full-grid window** -- the draft touched nothing but the committed
##     layer is still the whole answer. Handled by the ordinary blit path, so
##     it needs no special case: a window covering the mirror overwrites it.
##   - **a sub-rectangle** -- only these cells can have changed.
##
## Measured 2026-09-04 by `_paintwire_bench.tscn`, this machine (RX 7800 XT,
## OpenGL Compatibility), **windowed** -- the bench refuses to run headless,
## because `ImageTexture.update()` is a **no-op** under the dummy driver
## `--headless` selects (measured: a 2x2 texture updated from a mutated source
## image reads back its original pixel headless and the new one windowed), so
## neither the upload this function does nor the readback that seeds it exists
## there at all. One dab of a 20-dab drag at the 40-cell brush ceiling, through this
## function and its caller rather than as engine calls in isolation; median of
## 20 dabs, with the range across three runs:
##
## | grid | full raster (before) | bounded patch (after) |
## |---|---:|---:|
## | 512² | 1.44 ms (1.42..1.48) | 0.85 ms (0.75..0.93) |
## | 1024² | 4.44 ms (4.41..4.47) | 1.12 ms (0.94..1.14) |
## | **2048², the shipped default** | **16.51 ms (16.31..27.89)** | **1.85 ms (1.83..2.55)** |
##
## The 2048² row is the one that matters: 16 ms is a dropped frame on every
## pointer-move sample, and this is what removes it. Those are timings on a
## noisy device, quoted with their spread rather than as a ratio -- the 2048²
## "before" was 27.9 ms on one of the three runs. The only stable number in
## the pair is the byte ratio the engine side already carries, which is
## arithmetic (`grid / window`) and not a measurement at all.
##
## **One dab in twenty still pays the full raster**, and the bench counts it:
## the first dab after a Commit has no base to composite onto, so it falls
## back and re-declares one.
##
## **Corrected 2026-09-04:** this used to add "That is the fallback showing up
## in the 'after' column's own maximum, not noise." A verifier re-ran the bench
## and the fallback dab measures **15.28 / 15.89 / 15.x ms** -- a full raster,
## which is what it is -- while the quoted "after" maximum is 2.55 ms. The
## fallback is nowhere near that maximum; it is an outlier the median deliberately
## excludes. Attributing a number to a cause without measuring the cause is the
## same error as quoting a single-sample timing, wearing an explanation.
func set_preview_patch(patch: Dictionary) -> bool:
	if not patch.has("texture"):
		set_preview_texture(null)
		return true
	var src: Texture2D = patch["texture"]
	if src == null:
		return false
	var win: Image = src.get_image()
	if win == null:
		return false

	## A world regenerated at a different resolution under a live stroke
	## leaves a mirror whose indices are still in range but no longer mean
	## the same cells. Size it against the grid the patch is addressed
	## against rather than trusting the bounds test below to catch it.
	var grid := _bridge.grid_size() if _bridge != null else Vector2i.ZERO
	if grid != Vector2i.ZERO:
		if _preview_image != null and _preview_image.get_size() != grid:
			_preview_image = null
		var t := _preview_layer.texture
		if t != null and (t.get_width() != grid.x or t.get_height() != grid.y):
			_preview_patchable = false

	if _preview_image == null:
		if not _preview_patchable or _preview_layer.texture == null:
			return false
		var base: Image = _preview_layer.texture.get_image()
		if base == null:
			return false
		## Ours from here: `update()` needs a texture whose size and format
		## are the mirror's, which the engine's own ImageTexture is, but only
		## by construction rather than by anything checked at this boundary.
		_preview_image = base
		_preview_layer.texture = ImageTexture.create_from_image(base)

	var x := int(patch.get("x", -1))
	var y := int(patch.get("y", -1))
	if x < 0 or y < 0 \
			or win.get_format() != _preview_image.get_format() \
			or x + win.get_width() > _preview_image.get_width() \
			or y + win.get_height() > _preview_image.get_height():
		_preview_image = null
		_preview_patchable = false
		return false

	_preview_image.blit_rect(win, Rect2i(Vector2i.ZERO, win.get_size()), Vector2i(x, y))
	(_preview_layer.texture as ImageTexture).update(_preview_image)
	return true

## The Layers popover's field raster. `"off"` (or a view this world has no
## input for) clears it -- the popover reads `debug_view()` back to keep its
## own selection honest, so a view that could not be drawn does not stay
## highlighted as though it had been.
##
## Also the single place `overlay.set_debug_active()` is called from --
## `map_overlay.gd::_debug_active`'s own doc comment -- so the base view's
## river stroke, which the overlay draws, stays under whichever field view is
## actually drawn, on every path through this function.
func set_debug_layer(view: String) -> void:
	## A pick made while a worker holds the engine cannot be built now (`debug_texture` is a
	## `#[func]` on `WorldGen`): remember it as the wanted view and let `refresh()` (good run) or
	## `_resume_after_engine_busy()` (failed run, landmark pass) apply it. `_debug_view` is the
	## intent here, which is what `refresh()` re-applies to the new world anyway.
	if _generating() and _bridge.has_world and view != "off":
		_debug_view = view
		_debug_pick_deferred = true
		_engine_skipped = true
		return
	if _bridge == null or view == "off" or not _bridge.has_world:
		_debug_view = "off"
		_debug_layer.texture = null
		_refresh_vp_field()
		overlay.set_debug_active(false)
		_apply_river_paint()
		_sync_info_tiles()
		return
	var tex := _bridge.debug_texture(view)
	_debug_layer.texture = tex
	_debug_view = view if tex != null else "off"
	_refresh_vp_field()
	overlay.set_debug_active(_debug_view != "off")
	_apply_river_paint()
	_sync_info_tiles()

## Ruling BR: show `tex` (the armed paint layer's as-generated raster, owned
## and freed by `paint_original.gd`) at opacity `a`, or hide the layer.
##
## `tex == null` or `a <= 0.0` hides the node outright rather than leaving a
## transparent texture drawing: a hidden `CanvasItem` costs the renderer
## nothing, so idle frames are unchanged while the aid is off. Drives only
## this node's `texture`, `modulate.a` and `visible`; it must never touch the
## base raster, the draft layer or the engine (a viewing aid, never data).
func set_paint_original(tex: Texture2D, a: float) -> void:
	var on := tex != null and a > 0.0
	_paint_orig_layer.texture = tex if on else null
	_paint_orig_layer.modulate.a = clampf(a, 0.0, 1.0)
	_paint_orig_layer.visible = on

## The paint-original layer's drawn state, for `paint_original.gd` and probes.
func paint_original_state() -> Dictionary:
	return {"visible": _paint_orig_layer.visible, "alpha": _paint_orig_layer.modulate.a,
		"has_texture": _paint_orig_layer.texture != null}

## The node itself, so a probe can read the pixels it actually draws.
func paint_original_node() -> TextureRect:
	return _paint_orig_layer

## Which view `set_debug_layer` actually managed to draw.
func debug_view() -> String:
	return _debug_view

## §5.3's `vpField` for the view that is actually drawn.
##
## **This port's layer set is not the prototype's, and the name comes from this
## port's own table rather than being mapped onto the prototype's eight.** The
## prototype's `LAYERS` is `relief · biome · political · elevation · slope · flow
## · temp · rain`; this shell's Layers popover is driven by `cartalith-render/src/sample.rs`'s
## `LAYER_GROUPS`, which is the *reference HTML's* own list (six groups, 20-odd
## views) and was ported that way deliberately -- `layers_popover.gd`'s header
## says so. Inventing a correspondence between the two lists is exactly what this
## project does not do, so this reads the label the popover itself shows.
##
## `off` is the one id that needs a word rather than a label: `LAYER_GROUPS`
## calls it "No overlay (base map)", which is a menu row's phrasing and not a
## readout's. The base map IS the relief render, so it takes the prototype's own
## string for that surface -- `relief`, which is also what the older
## `Cartalith DCC Shell.dc.html` draws in this corner.
func _refresh_vp_field() -> void:
	if _debug_view == "off" or _bridge == null:
		_vp_field = "relief"
		_update_zoom_readout()
		return
	## `debug_layers()` is a `#[func]` on `WorldGen`; the label is refreshed again by the
	## `set_debug_layer()` replay once the engine is free.
	if not _engine_readable():
		return
	## Lower-cased to match the design's own field names (`elevation field`,
	## `flow accumulation`) rather than the popover's sentence case.
	var found := ""
	for g in _bridge.debug_layers():
		for item in (g as Dictionary).get("items", []):
			var d: Dictionary = item
			if String(d.get("id", "")) == _debug_view and d.has("label"):
				found = String(d["label"]).to_lower()
				break
		if found != "":
			break
	## No label for a view that is nevertheless drawn means the two tables have
	## drifted; say the id rather than print an empty field.
	_vp_field = found if found != "" else _debug_view
	_update_zoom_readout()

## §5.2's viewport context chip. `text` is the chip's whole content; `tip` is the
## sentence explaining anything the string had to leave out. An empty `text`
## hides the chip, which is what a `DccShell` with no domain selected yet gets.
##
## Push-not-poll, matching `set_style_readout()` and `set_camera_zoom()` above:
## the string is composed from domain, mode and generation state, none of which
## this leaf node knows or should learn. `DccShell._refresh_viewport_context()`
## is the one writer.
func set_viewport_context(text: String, tip: String = "") -> void:
	if _vp_context == null:
		return
	_vp_context.text = text
	_vp_context.tooltip_text = tip
	## Ruling JH item 3 (owner, 2026-12-06): on the phone the chip passes taps through to the map (`IGNORE`), so a tap
	## on its area selects what is under it; it has no tooltip to show there. Elsewhere `PASS`, which keeps the
	## pointer's tooltip (see `_build_chrome`'s note). Decided here, the one writer the shell repeats after every mount.
	_vp_context.mouse_filter = Control.MOUSE_FILTER_IGNORE if DccTheme.is_phone() else Control.MOUSE_FILTER_PASS
	_vp_context.visible = text != ""
	_apply_safe_insets()

## The reference's own `#dbgOpacity` (0-100%): blends the active field
## raster over the base map so terrain reads through it.
func set_debug_opacity(a: float) -> void:
	_debug_layer.modulate.a = clampf(a, 0.0, 1.0)
	if _info != null:
		_info.set_opacity(_debug_layer.modulate.a)

## The field raster's current opacity (0..1); the getter for `set_debug_opacity()`.
func debug_opacity() -> float:
	return _debug_layer.modulate.a

## Screen-space rect of the layers button, so a popover can anchor itself to
## it rather than guessing at the viewport's corner inset (which changes with
## `set_safe_insets()` on phone).
func layers_button_rect() -> Rect2i:
	return Rect2i(Vector2i(_layers_btn.global_position), Vector2i(_layers_btn.size))

## `lodSpanKm()` (reference 10675) -- *"the real-world km currently spanned by
## the LOD viewport (full map width when off/zoom=1) -- the single source of
## truth for both the scale bar and any future 'current view width' readout"*,
## which is `mapWidthKm / max(1, _lodZoom)` there and the same divide here.
##
## This used to print `_width_km` flat at every zoom, so the deepest view the
## camera could reach still read "800 km across" -- the one readout that would
## have told the owner how deep they actually were, saying the same thing at
## z1 and at the cap. Called from `_zoom_at`/`reset_view` now, not only from
## `refresh()`.
## Both figures go through `DccUnits` since PR-15 (`OUTSTANDING_WORK.md`) --
## previously a private `_fmt_km` matching this exact three-tier ladder,
## folded into `DccUnits.format_adaptive()` so the scale bar and the
## Preferences ▸ Units setting cannot answer "is this small yet" two
## different ways. One cosmetic difference from the old per-cell text: that
## branch was its own flatter two-tier ladder (`%.2f` under 10, `%.0f` at or
## above) rather than this file's three-tier one, so a per-cell distance
## between 10 and 100 (km, or the equivalent span once converted) now prints
## one decimal instead of none -- more informative, for the same reason
## `format_adaptive()`'s own doc comment gives, and not a behaviour this
## label's few callers depend on.
## **The label's meaning changed on 2026-09-07, because a rule now exists for
## it to label.** `cartalith-dcc-parts.js:222` is the canvas's own writer --
## `scaleLabRef.textContent = fmtKm(120 / v.s * 2.5)` -- so the figure printed
## above the bar is *the distance the bar itself spans*, not the distance across
## the viewport. Printing "800 km across" over a 120 px rule would have asserted
## that 120 px is 800 km, which is the one thing a scale bar must not say.
##
## Two segments in, one out, and the drop is stated rather than left implied:
##
##   - **`… / cell` stays.** The canvas has no per-cell segment, so this is a
##     departure, kept because it has no other live home: `grep -rn "per cell"`
##     over the shell finds it only in `new_world_dialog.gd:889`, which a
##     *loaded* world never opens. It is also zoom-invariant, so it says
##     something the bar cannot.
##   - **`… across` goes.** It was this label's answer to "how deep am I", and
##     the paragraph above records it being added for exactly that. A ruled bar
##     answers the same question better -- its own label falls as you zoom in --
##     and the viewport span is what the bar is *for*. The `lodSpanKm()` divide
##     it was built on is still here; it is now one term of `_bar_km()`.
##
## `_bar_km()` does not reuse that divide directly. `_width_km / _zoom` treats
## the viewport width as the map width, which is only true when the map is not
## letterboxed; a scale bar has to be right in both cases, so it goes through
## the same fitted `drawn_w` / `px_per_cell` pair `right_dock.gd`'s
## `_river_pick_radius_cells()` already uses to turn screen px into cells.
func _update_scale_bar() -> void:
	if _scale_label == null or _scale_rule == null:
		return  ## Called from `reset_view()`, which `_ready()` reaches before
		        ## the chrome is built on at least one path.
	if _width_km <= 0.0:
		_scale_label.text = ""
		_scale_valid = false
		_scale_rule.visible = false   ## An unlabelled rule is a false scale.
		return
	var gw := _bridge.grid_size().x
	var bar := _bar_km()
	if gw <= 0 or bar <= 0.0:
		## No grid, so no px-per-cell and no bar: fall back to the pre-2026-09-07
		## viewport-span text, and hide the rule rather than draw one that
		## nothing has measured.
		_scale_label.text = "%s across" % DccUnits.format_adaptive(
			_width_km / maxf(1.0, _zoom))
		_scale_valid = false
		_scale_rule.visible = false
		return
	## Phone too since 2026-11-17; since 2026-11-29 as one top-edge unit (see `_apply_safe_insets()`), which hides
	## the bar if the band has no room.
	_scale_valid = true
	_scale_rule.visible = true
	## Cells are square in km, so one quotient describes both axes.
	var per_cell := _width_km / float(gw)
	_scale_cell_text = DccUnits.format_adaptive(per_cell) + " / cell"
	_scale_bar_px = float(DccTheme.role_px("w_scale_bar"))
	_scale_label.text = "%s  ·  %s" % [DccUnits.format_adaptive(bar), _scale_cell_text]
	if DccTheme.is_phone():
		## The phone names a ROUND distance (1, 2 or 5 x 10^n of the displayed unit) and draws the bar that long, so
		## the bar is between 0.4 x and 1 x `w_scale_bar` wide and its label never reads "30.8 km". The km/cell
		## figure is dropped from the label while the bar is drawn (it crowded a 393 dp screen; owner brief
		## 2026-11-29) and comes back alone when the bar is not (`_apply_safe_insets()`).
		var target_px := PHONE_SCALE_BAR_DP * maxf(1.0, _touch_scale)
		var shown := DccUnits.to_unit(bar * target_px / _scale_bar_px)
		var nice := _nice_length(shown)
		_scale_bar_px = target_px * nice / shown
		## `String.num(200.0)` is "200.0": a whole number prints bare ("200 km"), a fraction as is ("0.5 km").
		_scale_bar_text = "%s %s" % [String.num(nice).trim_suffix(".0"), DccUnits.suffix()]
	_apply_safe_insets()

## The largest 1, 2 or 5 x 10^n that is at most `v` (`v > 0`): the cartographer's round bar length. Never rounds up,
## so the bar it sizes is never longer than the `w_scale_bar` px the caller measured `v` over.
static func _nice_length(v: float) -> float:
	## `+ 1e-9`: log(1000)/log(10) is 2.9999999999999996, and an exact power of ten must stay itself, not drop to 5 x 10^(n-1).
	var e := floorf(log(v) / log(10.0) + 1e-9)
	var unit := pow(10.0, e)
	var m := v / unit
	return (1.0 if m < 2.0 else (2.0 if m < 5.0 else 5.0)) * unit

## The km spanned by `role_px("w_scale_bar")` screen pixels of map, at this
## zoom. Zero when there is no world, no grid or no laid-out viewport, which is
## the signal `_update_scale_bar()` uses to hide the rule instead of labelling
## it with a number it could not compute.
func _bar_km() -> float:
	var gs := _bridge.grid_size() if _bridge != null else Vector2i.ZERO
	if gs.x <= 0 or gs.y <= 0 or size.x <= 0.0 or size.y <= 0.0:
		return 0.0
	var drawn_w := minf(size.x, size.y * float(gs.x) / float(gs.y))
	var px_per_cell := drawn_w * maxf(0.01, _zoom) / float(gs.x)
	if px_per_cell <= 0.0:
		return 0.0
	return float(DccTheme.role_px("w_scale_bar")) * (_width_km / float(gs.x)) / px_per_cell

## Public so `menus.gd`'s Units radio can repaint this label the instant the
## setting changes. Zoom and pan already call `_update_scale_bar()` on their
## own, but a unit change is neither -- with no trigger of its own, the label
## would otherwise sit in the old unit until the next zoom.
func refresh_scale_bar() -> void:
	_update_scale_bar()

## Re-emit the overlay's settlement hover as `settlement_hovered`, unless a generate is running
## (the data would describe a world about to be replaced).
func _on_hovered(data: Variant, index: int) -> void:
	if _generating():
		return
	settlement_hovered.emit(data, index)

## Write the cursor's coordinate readout (always, so it never freezes) and then re-emit
## `cursor_sampled` unless a generate is running.
func _on_sampled(gx: float, gy: float, valid: bool) -> void:
	_coords_label.text = _coords_text(gx, gy) if valid else ""
	if _generating():
		return
	cursor_sampled.emit(gx, gy, valid)

## §10's bottom-right readout (`4 812 km E · 1 093 km N · 1 462 m`): a real
## world-space position from the same km-per-cell conversion
## `_update_scale_bar()` already trusts ("cells are square in km, so one
## quotient describes both axes"), plus the *committed* elevation at that
## cell (`EngineBridge.sample_cell()`'s `elevation_m`). Grid row 0 is the
## map's north edge (screen-up, same convention `map_overlay.gd` draws
## against), so "km N" counts up from the *south* edge -- `(gh - gy)`, not
## `gy` -- the way a real northing reads on a map, increasing northward.
## `""` before any world, matching this label's own previous behaviour.
##
## **The design's own `→ 1 582 m` draft-stamp suffix
## (`DCC_SHELL_SPEC.md` §10) is deliberately not built here.**
## `sample_cell()` reads only `WorldState::field` -- `cartalith-render/src/sample.rs`'s own
## `sample_refs()` wires `field: &ws.field` and nothing from `self.sculpt`'s
## draft `PassBuffer` -- so it can never see an uncommitted stroke.
## `build_sculpt_preview_texture()` does composite the draft, but only into a
## full-grid *colourised* RGB texture (`RenderCtx::with_appearance`'s
## hillshade/AO/appearance pipeline runs first); there is no `#[func]` that
## returns the draft's raw elevation at one cell, and reverse-engineering an
## elevation out of already-shaded pixel colour is not a real reading. This
## needs one new Rust entry point (something like `cartalith_render::sample::
## sample_cell` but reading `scratch` -- the sculpt draft's own
## `preview_into` output -- instead of `ws.field`); `GUI_GAP_REGISTER.md`
## classified SH-06 (A) on the premise that this call already existed. It
## doesn't -- corrected there and in `CHANGELOG.md`.
func _coords_text(gx: float, gy: float) -> String:
	if not _engine_readable():
		return ""
	var g := _bridge.grid_size()
	if g.x <= 0 or g.y <= 0 or _width_km <= 0.0:
		return ""
	var per_cell := _width_km / float(g.x)
	var east_km := gx * per_cell
	var north_km := float(g.y - gy) * per_cell
	## `DccUnits.format_thousands()` since PR-15 -- it appends its own unit
	## word, so only the direction letter is written here now, not a
	## hard-coded "km". Elevation stays metres unconditionally: SS2.5's Units
	## row is `#calUnitSeg`, a horizontal-distance toggle with no vertical-unit
	## half to honour, so it is only grouped.
	var text := "%s E  ·  %s N" % [DccUnits.format_thousands(east_km), DccUnits.format_thousands(north_km)]
	var cell := _bridge.sample_cell(int(round(gx)), int(round(gy)))
	if cell.has("elevation_m"):
		text += "  ·  %s m" % DccUnits.group_digits("%.0f" % float(cell["elevation_m"]))
	## Ruling LC item 56: the religion layer's reading at the cursor, only while that layer shows.
	var faith: String = _religion.readout(gx, gy)
	if faith != "":
		text += "  ·  " + faith
	return text

# -- Deep-zoom tile compositing (`LOD_TILING_INTEGRATION_SCOPE.md` M1) --------

## Recomputes which deep-zoom tiles belong on screen and asks
## `EngineBridge.lod_synthesize_tile` for any not already displayed. Called
## from every place the camera or the control's own size can change what's
## visible: `_zoom_at` (wheel/pinch), the pan branch of `_input`'s
## `MouseMotion` handling, `reset_view` (new/loaded world), and the
## `resized` signal (`_ready`).
##
## Deliberately **not** debounced to "once per frame" or "only on pan-end":
## the real cost here is the Rust synthesis call, and that only happens for
## a chunk this method has not already built a `Sprite2D` for
## (`_lod_tiles`, keyed by `(z, col, row)`) -- a pan or zoom that doesn't
## cross a chunk boundary touches no new chunks and makes no Rust call at all,
## so running this once per input event costs only the screen<->grid geometry
## below, not a synthesis pass. That stays true at every depth, which is the
## other half of what the pyramid buys: a chunk's *screen* size is roughly
## `lod_bridge::TILE_PX` at any level, so the number on screen is bounded and
## the cost of a viewful does not grow with zoom.
##
## Which tiles are "visible" is resolved with plain arithmetic here, in
## GDScript, rather than via a quadtree query (`cartalith_spatial::QuadTree`,
## retired 2026-09-22 with no caller) -- see `lod_bridge.rs`'s own module doc
## for why: building a quadtree over
## the live height field just to answer a pure index-range question would
## cost a real O(field size) scan for a query whose real cost, done
## directly, is O(tiles on screen). This file already owns the
## camera<->grid transform (`_zoom_at`, `map_overlay.gd`'s
## `_displayed_rect()`/`_cell_to_screen`) that the same arithmetic needs, so
## nothing new is invented here, only reused.
func _update_lod() -> void:
	## **The overlay culls against the view, so a camera move must redraw it.**
	## `map_overlay.gd` computes `_visible_local` once per `_draw()` and drops
	## every river, way and route run outside it (`_run_offscreen`,
	## `_segment_chains`), and urban layouts are requested from the same rect.
	## Godot does not re-run `_draw()` when an ANCESTOR (`_camera`) moves, and
	## only a zoom change queued a redraw (`set_camera_zoom`) -- so a pan, a
	## `move_view_to` or a reset at unchanged zoom kept the old frame's cull:
	## rivers and roads missing across the newly revealed ground, and a town
	## panned onto never requesting its layout. Measured 2026-09-23
	## (`_owner5_probe.gd --rivdbg`, z=32): 0 river/road pixels after a
	## zoom-then-move, all of them back after an explicit redraw. Every camera
	## move reaches this function, which is why the refresh lives here.
	##
	## `view_changed()`, not `queue_redraw()`, since the overlay's layer cache
	## (2026-09-28, `map_overlay.gd` "Layer cache"; Ruling BP's 16.7 ms bar): a
	## full redraw here re-ran every layer on every move -- 36 ms a frame
	## panning at x16. `view_changed()` redraws only the cheap per-move layers
	## and rebuilds a cached layer only when the move left its guard rect or
	## changed the zoom it was built for. A content change must still use
	## `queue_redraw()` (see `map_overlay.gd::_draw`).
	if overlay != null:
		overlay.view_changed()
	## 3D-3: parked while 3D shows (`set_3d()`); leaving 3D calls this again.
	if _lod_parked_3d:
		_set_lod_active(false)
		return
	if not _engine_readable():
		## A move made while a worker owns the engine is not lost, only late:
		## `_resume_after_engine_busy()` re-runs this once the engine is free.
		if _generating():
			_engine_skipped = true
		_set_lod_active(false)
		return

	## **LOD-D6.** The quality tier's tile budget, maximum level and cache
	## size, read once per call and never per tile. Asked of the engine for
	## the reason `lod_level_for_zoom` is: these were this file's own
	## constants, and two places deciding how deep the pyramid may go is the
	## drift `lod_max_level()` already exists to remove.
	_refresh_lod_budget()

	var g := _bridge.grid_size()
	if g.x <= 1 or g.y <= 1 or size.x <= 0.0 or size.y <= 0.0:
		_set_lod_active(false)
		return

	## The native (`_zoom == 1.0`) fit rect -- identical math to
	## `map_overlay.gd`'s own `_displayed_rect()`, computed against `size`
	## (this control's own, which `_camera`'s always equals -- see its own
	## doc comment above) since that is the space every tile is positioned
	## in: `_camera`'s `scale`/`position` transform is what pan/zoom
	## actually is, so a tile positioned once in native space tracks the
	## camera for free, the same way `map_view` itself already does.
	var native_scale := minf(size.x / float(g.x), size.y / float(g.y))
	if native_scale <= 0.0:
		_set_lod_active(false)
		return
	## **Physical px, not canvas units** (MS-1 S2, spec §2.6 and R3). Under a tablet's dp unit `size` is
	## in dp, so `native_scale * _zoom` is dp per cell and tiles would engage `density` times too late,
	## showing the base raster's nearest-neighbour cells first -- the blockiness the threshold exists to
	## prevent. The viewport's final transform is the content scale (1.0 on the PC and the phone, whose
	## root is never scaled), so this is byte-identical wherever no unit is applied.
	var screen_px_per_cell := native_scale * _zoom * get_viewport().get_final_transform().x.x
	if screen_px_per_cell <= LOD_PX_PER_CELL_THRESHOLD or _zoom <= LOD_AUTO_ZOOM:
		## Below the threshold the pyramid goes down in either mode, and the
		## manual request goes with it -- otherwise a request made once would
		## silently re-enter on every later zoom, which is auto by another name.
		_lod_manual_request = false
		_set_lod_active(false)
		return
	## Manual mode: past the threshold, but nobody asked. The reference's own
	## gate, one level up from the wheel handler because this file has no
	## single zoom entry point to hang it on.
	if not _lod_auto and not _lod_active and not _lod_manual_request:
		_set_lod_active(false)
		return

	## `pyramidLevelForZoom` against this world's own width, decided in Rust
	## (`lod_bridge::level_for_zoom`) so this file cannot pick a level the
	## synthesis would resolve differently. `<= 0` tiles per axis means a
	## binary built before this milestone: stay Z1-only, exactly as the
	## retired `lod_tile_cells() == 0` check did.
	var z: int = _bridge.lod_level_for_zoom(screen_px_per_cell)
	## `PARITY_AUDIT.md` §23 F14: `lod_level_for_zoom` already clamps to
	## this world's own depth internally (`lod_bridge::max_level_for_map`,
	## Ruling FG: 10, or deeper on a coarse-celled map under the kilometre
	## law), so this is a no-op in practice -- but nothing on this side enforced it, and the
	## engine's own ceiling (`lod_max_level()`, real and callable, just
	## unread until now) is the honest source of truth for it rather than a
	## number this file would otherwise have to assume. `> 0` guard: a
	## binary built before `lod_max_level` existed answers `0`, which would
	## otherwise clamp every level to Z0 forever.
	var max_z := _bridge.lod_max_level()
	if max_z > 0:
		z = mini(z, max_z)
	## **LOD-D6's per-tier ceiling**, on top of the engine's absolute one.
	## `lod_max_level()` is what the pyramid *can* reach; this is what this
	## device's tier is willing to pay for, and the scope's own example is
	## "Android Performance gets `MAX_LEVEL - 1`". `0` means a binary built
	## before LOD-D6, which leaves the absolute ceiling alone.
	var tier_max: int = _lod_budget_value("max_level", 0)
	if tier_max > 0:
		z = mini(z, tier_max)
	## **EF-9.4's I3 cap**: the deepest level the engine and this tier allow --
	## the two clamps just applied to `z`, as a ceiling a promotion may reach and
	## never pass. Read only on the EF-9 path below.
	var z_cap := max_z if max_z > 0 else z
	if tier_max > 0:
		z_cap = mini(z_cap, tier_max)
	var n: int = _bridge.lod_tiles_per_axis(z)
	if n <= 0:
		_set_lod_active(false)
		return

	## **LOD-D6.** Start, or confirm, the background context build.
	##
	## This is the only thing that ever starts it. It used to happen inside
	## the first `lod_synthesize_tile()` of a zoom notch, on this thread, and
	## LOD-D2 measured it at 201.5 ms + 278.2 ms at 2048x1311 -- LOD-D3
	## recorded the consequence as a 132 ms -> 225 ms worst camera step at LOD
	## entry and filed it as this milestone. Now it returns immediately and
	## the build runs on a worker.
	##
	## `2` (building) is not a failure and does not take the layer down: every
	## `lod_request_tile` below refuses while it is true, the whole wanted set
	## lands in the backlog, and `_process()` retries each frame until the
	## context arrives. What covers the screen meanwhile is LOD-D3's base-map
	## fallback, which is the state it was built for. `0` means there is
	## nothing to build a context from, which is what the guards above answer
	## the same way.
	if not _lod_sync and _bridge.lod_async_available():
		if _bridge.lod_prepare() == 0:
			_set_lod_active(false)
			return

	var displayed_size := Vector2(g.x, g.y) * native_scale
	var displayed_origin := (size - displayed_size) * 0.5

	## Screen rect -> `_camera`-local rect, inverting `_zoom_at`'s own
	## `screen = position + local * zoom` relation.
	var local_top_left := (Vector2.ZERO - _camera.position) / _zoom
	var local_bottom_right := (size - _camera.position) / _zoom

	## Local rect -> grid-cell rect: the inverse of `map_overlay.gd`'s
	## `_cell_to_screen` mapping, minus its marker-placement `+0.5`
	## centering (irrelevant to the cell/pixel correspondence itself).
	## Clamped to the real grid -- a non-square map's own letterbox bars,
	## and panning past the map's edge, both map outside `[0, gw] x [0, gh]`
	## otherwise.
	var gx0 := clampf((local_top_left.x - displayed_origin.x) / displayed_size.x * g.x, 0.0, float(g.x))
	var gy0 := clampf((local_top_left.y - displayed_origin.y) / displayed_size.y * g.y, 0.0, float(g.y))
	var gx1 := clampf((local_bottom_right.x - displayed_origin.x) / displayed_size.x * g.x, 0.0, float(g.x))
	var gy1 := clampf((local_bottom_right.y - displayed_origin.y) / displayed_size.y * g.y, 0.0, float(g.y))
	if gx1 <= gx0 or gy1 <= gy0:
		_set_lod_active(false)
		return

	## Which chunks of level `z` that rect touches. The pyramid splits the
	## *sample* range `[0, gw-1]` into `n` steps (`pyramid_tile_bounds`), and
	## a cell's sample coordinate is its texel centre, `cell - 0.5` in the
	## `[0, gw]` span the rect above is written in -- hence the shift, which
	## is a whole tile's worth at the deepest levels and cannot be dropped.
	var step := _lod_step(g, n)
	var c0 := clampi(int(floor((gx0 - 0.5) / step.x)), 0, n - 1)
	var c1 := clampi(int(floor((gx1 - 0.5) / step.x)), 0, n - 1)
	var r0 := clampi(int(floor((gy0 - 0.5) / step.y)), 0, n - 1)
	var r1 := clampi(int(floor((gy1 - 0.5) / step.y)), 0, n - 1)

	var wanted: Dictionary = {}   ## key -> Vector3i(z, col, row)
	for row in range(r0, r1 + 1):
		for col in range(c0, c1 + 1):
			wanted["%d,%d,%d" % [z, col, row]] = Vector3i(z, col, row)

	## **LOD-D3's parent fallback.** The level above, over the same ground,
	## wanted alongside the level being drawn -- `LOD_DETAIL_SCOPE.md`'s *"a
	## tile's parent (`chunk_parent`) stays alive until all four children are
	## built and draws under the missing ones. This removes holes."*
	##
	## `>> 1` is `chunk_parent` exactly and not an approximation of it: level
	## `z`'s tile grid is `2^z` per axis and level `z-1`'s is `2^(z-1)`, so
	## tile `(z-1, c, r)` covers precisely children `2c` and `2c+1` on each
	## axis (`pyramid_tile_bounds` splits the same sample span `2^z` and
	## `2^(z-1)` ways). The range therefore covers the child range exactly,
	## with no edge left uncovered and none wasted.
	##
	## The cost is about a **quarter** of the child set, which is the scope's
	## own budget: at the level `level_for_zoom` picks, a tile is roughly
	## `TILE_PX` on screen at any depth, so one level up each tile is twice as
	## wide and a quarter as many cover the view.
	##
	## Almost always free at a level change: zooming IN, the level just left
	## becomes the parent set and every one of its tiles is already live.
	## Zooming OUT, the old parent set becomes the child set and only the new
	## parents have to be synthesised -- a quarter of a viewful, where before
	## LOD-D3 a level change freed everything and rebuilt a whole one.
	##
	## **Not at LOD entry**, and that is the scope's own rule rather than an
	## optimisation: *"the entry level's parent is `map_view.texture`
	## sampled linearly. The 0.15 s layer tween is removed, and `t` supplies
	## the fade."* The pyramid coming up is the one transition whose parent is
	## the base map, so wanting a parent LEVEL here would defeat exactly the
	## fade this milestone is for -- the parent would arrive opaque and the
	## layer would appear at full strength again, with the morph only blending
	## the child against it.
	##
	## Measured, not reasoned: wanting the parent level unconditionally left
	## the LOD-entry `mean |dL*|` at 2.34 (512x384, seed 483920) against 2.25
	## before this milestone -- no better, because what the fade has to hide at
	## entry is the whole layer against the base map, not one level against
	## another.
	##
	## So the condition is `_lod_parents_due` -- *has the camera changed
	## pyramid level at all since the pyramid came up* -- and its own doc
	## comment carries the reasoning. It is false for the whole ENTRY BAND,
	## not merely for the entry frame: the layer has to fade in against the
	## base map across the entry level's own half-level band, and a parent
	## arriving on the second frame would end that fade on the second frame.
	##
	## Zooming in, the parent it then wants is already live (it is the level
	## the camera just left), so the common case costs no synthesis at all.
	## Zooming out is the one case that has to build: coming down from `z+1`,
	## level `z` is the retained set and `z-1` has never existed. It is needed
	## at the BOTTOM of the band and the camera arrives at the TOP (`t` is 1 at
	## a downward crossing), so there are many frames to fill it in before any
	## of it is visible -- and it is a quarter of a viewful, not a viewful.
	## **The flag is raised here, before `pz` is read, and that ordering is the
	## whole of it.** Raising it after would make the parent set start one call
	## LATE -- and the call it would be late for is the level change itself,
	## which is precisely the call whose parent set is free because it is the
	## level the camera is leaving. Getting it wrong frees the entry level on
	## the frame the camera steps past it and then synthesises it again from
	## scratch a frame later, so the layer thins out at the one transition the
	## morph exists to hide.
	##
	## Caught by `_d3morph_probe.gd`, which asserts that at the boundary frame
	## the outgoing level is still on screen at `morph` 1: it read **0 tiles**
	## at the outgoing level against 48 at the incoming one, and the boundary
	## `mean |dL*|` was 4.4619 against 4.2543 for the pre-LOD-D3 compositor --
	## i.e. the milestone was making its own target metric worse. That is the
	## assertion earning its place; the pop rule and the level-boundary ratio
	## both passed straight through it.
	var level_changed := _lod_child_level >= 0 and z != _lod_child_level
	## **Jump entry** (`LOD_JUMP_ENTRY_RATIO`'s own comment): an entry call
	## (`_lod_child_level < 0`) that lands a whole level or more past where the
	## layer comes up is not the gradual entry the rule above is for. Its parents
	## are due at once, so level `z - 1` (morph 1, drawn whole over the base map)
	## is built under the deep level; before 2026-12-08 such a view drew the
	## smooth base map (89-96 % flat on the planet lowland) until the next level
	## change. Must never fire inside the entry band itself, or the layer pops in
	## opaque at a gradual entry (the `_d3morph_probe.gd` regression above).
	var px_entry := maxf(LOD_PX_PER_CELL_THRESHOLD, native_scale * LOD_AUTO_ZOOM * get_viewport().get_final_transform().x.x)
	var jumped_in := _lod_child_level < 0 and screen_px_per_cell >= LOD_JUMP_ENTRY_RATIO * px_entry
	if level_changed or jumped_in:
		_lod_parents_due = true
	var pz := -1
	if z >= 1 and _lod_parents_due:
		pz = z - 1
		for row in range(r0 >> 1, (r1 >> 1) + 1):
			for col in range(c0 >> 1, (c1 >> 1) + 1):
				wanted["%d,%d,%d" % [pz, col, row]] = Vector3i(pz, col, row)

	## **EF-9.4 -- importance-driven refinement, the continuous model**
	## (`ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §8.5), behind `_ef9_enabled()`.
	## Off (Performance tier, or forced off), nothing below runs, `_ef9_on` stays false and
	## every later step takes today's branch. On, the `z0` and `z0 - 1` sets above
	## are unchanged and `_ef9_plan()` adds the `z0 + 1` tiles whose per-pixel
	## weight is (or is about to be) above 0; every tile then fades by its own
	## level's weight at the pixel's effective level, in the shader.
	_ef9_roles.clear()
	_ef9_last = {}
	_ef9_on = false
	_ef9_wait = false
	_ef9_wanted = {}
	if _ef9_enabled():
		_ef9_plan(z, z_cap, screen_px_per_cell, native_scale, Vector4(gx0, gx1, gy0, gy1), g, wanted)
		if _ef9_on:
			_ef9_wanted = wanted

	## The morph table for the levels now on screen (`_lod_morph`'s own doc
	## comment): asked of the engine, once per level, never per tile.
	##
	## The parent's own morph is `1.0` by construction rather than by
	## assumption -- `smoothstep(0, 1, log2(px/level_px(z-1)) + 0.5)` with
	## `log2(px/level_px(z)) >= -0.5` (which is what `js_round` choosing `z`
	## means) is `smoothstep` of at least `1.5` -- so a parent draws whole and
	## the child fades in over it. It is read from the table anyway, so that
	## the one place the rule lives is the engine and not this sentence.
	_lod_morph.clear()
	_lod_morph[z] = _bridge.lod_morph(screen_px_per_cell, z)
	if pz >= 0:
		_lod_morph[pz] = _bridge.lod_morph(screen_px_per_cell, pz)
	## A level change re-sorts the layer, and it is done here -- before
	## anything is built -- so `_build_lod_tile`'s own "a tile built as a
	## parent goes to the back" rule is the only other thing that ever touches
	## the order.
	_lod_parent_level = pz
	if z != _lod_child_level:
		_lod_child_level = z
		## The tiles that were children a moment ago are parents now, so they
		## have to fall behind the new ones. `_lod_child_level` is already the
		## new level here, which is what `_sink_lod_parents()` compares against.
		_sink_lod_parents()

	## Only the tiles this call would actually have to *synthesize* --
	## already-built ones cost nothing but a reposition below, so they stay
	## in `wanted` (and so never get freed) regardless of whether they'd have
	## made the closest-`N` cut; only the genuinely-missing set below competes
	## for the per-call budget.
	##
	## The parked tiles this view wants are taken back here, before `_apply_lod_tiles()` parks the ones it leaves. Until
	## 2026-12-29 it was the other way round: the tiles being parked pushed the wanted ones out of the full cache, and
	## panning back drew them again (`_d6async_probe.gd`, section 6).
	var missing: Dictionary = {}
	for key in wanted.keys():
		if not _lod_tiles.has(key) and not _restore_lod_tile(key, wanted[key], g, displayed_origin, displayed_size):
			missing[key] = wanted[key]

	var build_keys: Dictionary = missing
	var trimmed := false
	if missing.size() > _lod_budget_value("tiles_per_update", MAX_LOD_TILES_PER_UPDATE):
		## **Build what the viewer can see first.** With two levels wanted at
		## once, "closest to the centre" is no longer the whole priority: which
		## LEVEL a missing tile belongs to decides whether its absence is
		## visible at all. Below half-fade the parent is most of the picture
		## and a missing child contributes almost nothing; above it the child
		## is most of the picture and the parent is nearly hidden behind it.
		## So the morph itself picks the level to satisfy first, and distance
		## orders within it.
		var prefer := z
		if pz >= 0 and float(_lod_morph[z]) < 0.5:
			prefer = pz
		if _ef9_roles.is_empty():
			build_keys = _nearest_tiles(missing, Vector2((c0 + c1) * 0.5, (r0 + r1) * 0.5), z, prefer, _lod_budget_value("tiles_per_update", MAX_LOD_TILES_PER_UPDATE))
		else:
			## EF-9.4: the same level-group rule, with the `z0 + 1` tiles as a
			## third group after both of today's.
			build_keys = _ef9_nearest(missing, Vector2((c0 + c1) * 0.5, (r0 + r1) * 0.5), z, prefer, _lod_budget_value("tiles_per_update", MAX_LOD_TILES_PER_UPDATE))
		trimmed = true

	## Whatever didn't make this call's budget -- replaces the previous
	## backlog wholesale rather than merging into it, so a tile that scrolled
	## back out of `wanted` since the last call is dropped here for free
	## instead of `_process()` wastefully building it later. See
	## `_lod_backlog`'s own doc comment.
	_lod_backlog.clear()
	if trimmed:
		for key in missing.keys():
			if not build_keys.has(key):
				_lod_backlog[key] = missing[key]
	_lod_backlog_grid = g
	_lod_backlog_origin = displayed_origin
	_lod_backlog_size = displayed_size
	## **Always on here; `_process()` turns itself off** once nothing is owed (no backlog, nothing pending, no info
	## tiles, no EF-9 boost wait). Until 2026-12-15 this was `set_process(not _lod_backlog.is_empty())`, which ignored
	## `_lod_pending`: a call that requested nothing new (every missing tile already in flight, the common case on the
	## last frame of a pan) switched `_process()` off with tiles in flight, so `_drain_lod_tiles()` never collected them.
	## They sat in the worker's ready list until the next camera move, the base map showing in their place (tablet
	## 1280x800 pan at x16: 4 tiles, worker `waiting 4`, for 900 frames, `_zoomcost_probe --shots`). It also cancelled
	## `_ef9_plan()`'s own `set_process(true)` for a boost still building. Must never turn processing off.
	set_process(true)

	_apply_lod_tiles(wanted, build_keys, g, displayed_origin, displayed_size)
	_set_lod_active(true)
	## LOD-D7: the info view's tiles for the DRAWN level only, over the same
	## tile range. Nearest the centre first, so the middle of the view lands
	## before its edges.
	_update_info_tiles(z, c0, c1, r0, r1, g, displayed_origin, displayed_size)

## `pyramid_tile_bounds`' own step: the *sample* range `[0, gw-1] x [0, gh-1]`
## divided `n` ways per axis. Stated once because four call sites need it and
## the `- 1` is the whole reason adjacent chunks share an edge sample.
func _lod_step(g: Vector2i, n: int) -> Vector2:
	return Vector2(float(g.x - 1) / float(n), float(g.y - 1) / float(n))

## Trims a candidate set (key -> `Vector3i` chunk id -- `_update_lod()`'s own
## `missing`) to `MAX_LOD_TILES_PER_UPDATE` entries closest to `centre`
## (in chunk-index space) -- see `MAX_LOD_TILES_PER_UPDATE`'s own doc comment
## for why this bound exists at all rather than synthesizing every candidate
## unconditionally.
## `centre` and the ranking are in **level `child_level`'s index space**, and
## `prefer_level` is satisfied first -- see the call site for why the morph,
## not the distance, decides which level that is.
##
## A parent index is mapped into the child level's space rather than compared
## raw: tile `(z-1, c, r)` covers children `2c`/`2c+1`, so its centre there is
## `2c + 0.5`. Comparing `c` against a child's `2c` directly would rank every
## parent as twice as close to the origin as it is, which at a screen edge is
## the difference between queueing the parent that is on screen and the one
## that is not.
## `budget` is the quality tier's `tiles_per_update` (LOD-D6); it was the
## constant `MAX_LOD_TILES_PER_UPDATE` until then, which is still what the
## caller passes against a binary that cannot answer `lod_budget()`.
func _nearest_tiles(wanted: Dictionary, centre: Vector2, child_level: int, prefer_level: int, budget: int) -> Dictionary:
	var rank := func(idx: Vector3i) -> Vector2:
		var f := float(1 << maxi(0, child_level - idx.x))
		var group := 0.0 if idx.x == prefer_level else 1.0
		var pos := Vector2(idx.y, idx.z) * f + Vector2(f - 1.0, f - 1.0) * 0.5
		return Vector2(group, pos.distance_squared_to(centre))
	var keys: Array = wanted.keys()
	keys.sort_custom(func(a, b) -> bool:
		var ra: Vector2 = rank.call(wanted[a])
		var rb: Vector2 = rank.call(wanted[b])
		if ra.x != rb.x:
			return ra.x < rb.x
		return ra.y < rb.y)
	var trimmed: Dictionary = {}
	for i in range(mini(budget, keys.size())):
		trimmed[keys[i]] = wanted[keys[i]]
	return trimmed

# -- EF-9.4: importance-driven refinement, the continuous model ---------------

## Whether EF-9.4 drives this view: the session override when set, else the
## quality tier's `ef9_refine` (absent against an older `.dll`, which reads as
## off).
func _ef9_enabled() -> bool:
	if _ef9_override >= 0:
		return _ef9_override == 1
	return bool(_lod_budget.get("ef9_refine", false))

## Turn EF-9.4 on (`1`), off (`0`) or back to the tier default (`-1`) for this
## session, and redraw the view under the new setting. Live tiles are the same
## plain tiles in both modes; only their materials' weight changes, and the
## next blend pass sets it (`_refresh_lod_blend()`).
func set_ef9_refine(mode: int) -> void:
	_ef9_override = clampi(mode, -1, 1)
	_update_lod()

## EF-9.4's state for probes: whether it is enabled, the last plan's `basis`
## (`"continuous"` when the continuous model drew; `"flat"` when the world's
## boost field boosts nothing; absent when it did not run), `promoted` (the
## `z0 + 1` tiles wanted), `live_promoted` (those live and drawn), and the
## per-call effective-level inputs `lam` and `gain`.
func ef9_state() -> Dictionary:
	var out := {"enabled": _ef9_enabled(), "roles": _ef9_roles.size()}
	if _ef9_last.has("basis"):
		out["basis"] = _ef9_last["basis"]
		out["promoted"] = int(_ef9_last.get("promoted", 0))
	var live := 0
	for key in _ef9_roles.keys():
		if _lod_tiles.has(key):
			live += 1
	out["live_promoted"] = live
	if _ef9_on:
		out["lam"] = _ef9_lam
		out["gain"] = _ef9_gain
	return out

## **The continuous model's plan for one `_update_lod()`**
## (`ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §8.5;
## `cartalith_engine::continuous_lod`). Sets `_ef9_on`, the two per-call
## uniforms, and adds to `wanted` the level `z + 1` tiles in view whose boost
## can lift their weight above 0 within `PREFETCH_LEVELS` of the current zoom
## (`lod_ef9_plus_one_threshold`, `lod_ef9_boost_tiles`), each marked
## `EF9_ROLE_PROMOTED`. It never removes a tile from `wanted`: the `z` and
## `z - 1` sets are today's, so the `z` layer is always complete under the
## `z + 1` one, and a `z + 1` tile fades to weight 0 at its own edge wherever
## its neighbour is not wanted (the neighbour's boost is below the threshold
## everywhere, so it is below it on the shared edge too).
##
## `view` is the visible grid-cell rect `(gx0, gx1, gy0, gy1)`, the same one
## `_update_lod()` derived the `z` range from. Never synthesises anything
## itself; never asks for a level past `z_cap` (I3, enforced again in Rust).
func _ef9_plan(z: int, z_cap: int, px_per_cell: float, native_scale: float, view: Vector4, g: Vector2i, wanted: Dictionary) -> void:
	var info: Dictionary = _bridge.lod_ef9_boost()
	if bool(info.get("pending", false)):
		## The first build per world (and after a sculpt) runs off the main
		## thread, 191 ms at 4096x2621 (`ef9_bridge.rs::BoostSlot`). Draw
		## today's picture meanwhile and let `_process()` redraw when it lands.
		_ef9_wait = true
		set_process(true)
		return
	if info.is_empty():
		return
	if not bool(info.get("any", false)):
		_ef9_last = {"basis": "flat", "promoted": 0}
		return
	var key := String(info.get("key", ""))
	if key != _ef9_boost_key or _ef9_boost_tex == null:
		_ef9_boost_tex = _bridge.lod_ef9_boost_texture()
		_ef9_boost_n = int(info.get("n", 0))
		_ef9_boost_key = key
	var lam: float = _bridge.lod_continuous_level(px_per_cell)
	if _ef9_boost_tex == null or _ef9_boost_n <= 0 or lam < 0.0:
		return
	_ef9_on = true
	_ef9_lam = lam
	## The LOD entry zoom is `_update_lod()`'s own pair of gates, the larger of
	## the camera gate and the zoom at which one screen pixel spans one cell.
	var zoom_entry := maxf(LOD_AUTO_ZOOM, LOD_PX_PER_CELL_THRESHOLD / native_scale)
	_ef9_gain = _bridge.lod_ef9_gain(_zoom, zoom_entry)
	var thr = _bridge.lod_ef9_plus_one_threshold(lam, _ef9_gain, z, z_cap)
	if thr != null:
		var z1 := z + 1
		var n1: int = _bridge.lod_tiles_per_axis(z1)
		if n1 > 0:
			var step1 := _lod_step(g, n1)
			var c0 := clampi(int(floor((view.x - 0.5) / step1.x)), 0, n1 - 1)
			var c1 := clampi(int(floor((view.y - 0.5) / step1.x)), 0, n1 - 1)
			var r0 := clampi(int(floor((view.z - 0.5) / step1.y)), 0, n1 - 1)
			var r1 := clampi(int(floor((view.w - 0.5) / step1.y)), 0, n1 - 1)
			var pairs: PackedInt32Array = _bridge.lod_ef9_boost_tiles(z1, c0, c1, r0, r1, float(thr))
			for k in range(0, pairs.size() - 1, 2):
				var tk := "%d,%d,%d" % [z1, pairs[k], pairs[k + 1]]
				wanted[tk] = Vector3i(z1, pairs[k], pairs[k + 1])
				_ef9_roles[tk] = EF9_ROLE_PROMOTED
	_ef9_last = {"basis": "continuous", "promoted": _ef9_roles.size()}

## `_nearest_tiles()` with the continuous model's `z + 1` tiles as a third group:
## today's `prefer_level` first, then the other of today's two levels, then the
## `z + 1` tiles; nearest the centre within each group, then by key, so the cut
## is deterministic. Distances are taken in level `child_level`'s index space,
## a tile's centre mapped there by its level's scale (a parent's `2c + 0.5` is
## `_nearest_tiles()`'s own mapping; a `z + 1` tile's is `(c + 0.5) / 2 - 0.5`).
##
## Why the `z + 1` tiles go last: the `z` layer under them is what keeps the
## picture whole, and a missing `z + 1` tile only withholds the boost's share of
## its ground (`PREFETCH_LEVELS` asks for it before that share leaves 0).
func _ef9_nearest(missing: Dictionary, centre: Vector2, child_level: int, prefer_level: int, budget: int) -> Dictionary:
	var rank := func(idx: Vector3i) -> Vector2:
		var group := 0.0 if idx.x == prefer_level else (2.0 if idx.x > child_level else 1.0)
		var f := pow(2.0, float(child_level - idx.x))
		var pos := (Vector2(idx.y, idx.z) + Vector2(0.5, 0.5)) * f - Vector2(0.5, 0.5)
		return Vector2(group, pos.distance_squared_to(centre))
	var keys: Array = missing.keys()
	keys.sort_custom(func(a, b) -> bool:
		var ra: Vector2 = rank.call(missing[a])
		var rb: Vector2 = rank.call(missing[b])
		if ra.x != rb.x:
			return ra.x < rb.x
		if ra.y != rb.y:
			return ra.y < rb.y
		return String(a) < String(b))
	var trimmed: Dictionary = {}
	for i in range(mini(budget, keys.size())):
		trimmed[keys[i]] = missing[keys[i]]
	return trimmed

## Reconciles `_lod_tiles` against `wanted` (key -> `Vector3i` chunk id):
## frees what is no longer visible, repositions what is, and only calls
## `EngineBridge.lod_synthesize_tile` for a key in `build_keys` -- everything
## else missing from `wanted` was already queued in `_lod_backlog` by
## `_update_lod()`, and `_process()` builds it shortly.
##
## A tile at a level nobody wants needs no special handling since 2026-08-24:
## the level is part of the key, so it is simply a key absent from `wanted`
## and the free loop below collects it. Since LOD-D3 `wanted` names **two**
## levels -- the one being drawn and its parent fallback -- so a level change
## frees only what is now two levels off, and the tiles of the level just left
## carry straight over as parents with no synthesis at all.
func _apply_lod_tiles(wanted: Dictionary, build_keys: Dictionary, g: Vector2i, displayed_origin: Vector2, displayed_size: Vector2) -> void:
	for key in _lod_tiles.keys().duplicate():
		if not wanted.has(key):
			## **LOD-D6**: parked, not freed. A chunk that scrolled out is
			## very often the chunk that scrolls back in, and re-synthesising
			## it costs a worker job and a frame of absence. `_park_lod_tile`
			## falls back to freeing when the tier authorises no cache.
			_park_lod_tile(key)

	for key in wanted.keys():
		var idx: Vector3i = wanted[key]
		if _lod_tiles.has(key):
			var existing := _lod_tiles[key] as Sprite2D
			var rect = _lod_tile_rect(idx, existing.texture, g, displayed_origin, displayed_size)
			if rect != null:
				_place_lod_tile(existing, rect)
			continue
		if build_keys.has(key):
			_build_lod_tile(key, idx, g, displayed_origin, displayed_size)
		## else: outside this call's synthesis budget, already queued in
		## `_lod_backlog` by `_update_lod()`, built by `_process()` shortly.
	_refresh_lod_blend()
	_lod_debug_dirty()

## **LOD-D3's morph, applied.** Re-reads `_lod_morph` and the live parent set
## onto every tile's material.
##
## Both values change without the tile itself changing, which is why this is a
## pass over the whole set rather than something `_build_lod_tile` does once:
## `morph` moves on every zoom notch, and `under_parent` flips the moment a
## tile's own parent finishes synthesising -- which happens in `_process()`'s
## backlog drain, frames after the child was built. A child whose
## `under_parent` went stale at `false` would keep blending against the base
## map with a much finer parent sitting unused underneath it.
##
## Called from the two places that can change either: `_apply_lod_tiles()` and
## the backlog drain. About sixty `set_shader_parameter` calls, and only while
## the camera is moving or the backlog is draining.
## **All of the level's children blend against parents, or none of them do**,
## and that is a seam rule rather than a convenience. A child whose own parent
## (`chunk_parent` = `(z-1, col >> 1, row >> 1)`) has landed blends against a
## tile of the level above; one whose parent has not blends against the base
## map. Those are two different pictures at the same ground resolution -- the
## measured disagreement between the tile coloriser and the map raster is the
## `mean |dL*|` LOD entry reads, 1.5 to 2.3 -- so letting the two modes meet
## along a tile edge would paint a seam of half that, mid-fade, exactly where
## the pyramid is already hardest to get right. It is also a seam that only
## exists while a parent set is filling in, which is the worst kind: it moves.
##
## So completeness is decided once for the whole level, then applied.
func _refresh_lod_blend() -> void:
	var parents_ready := _lod_parent_level >= 0 and _lod_child_level == _lod_parent_level + 1
	if parents_ready:
		for key in _lod_tiles.keys():
			var idx: Vector3i = (_lod_tiles[key] as Sprite2D).get_meta("lod_idx", Vector3i(-1, 0, 0))
			var pk := "%d,%d,%d" % [_lod_parent_level, idx.y >> 1, idx.z >> 1]
			if idx.x == _lod_child_level and not _lod_tiles.has(pk):
				parents_ready = false
				break
	if _ef9_on:
		_refresh_ef9_blend(parents_ready)
		return
	## EF-9.4's continuous model may have switched materials to the per-pixel
	## weight on an earlier call; switch every one back, live and parked, before
	## today's pass. Never true while EF-9 is off, so today's path is untouched
	## by control flow.
	if _ef9_pp_used:
		_ef9_pp_used = false
		for d in [_lod_tiles, _lod_cache]:
			for key in (d as Dictionary).keys():
				var ps := (d as Dictionary)[key] as Sprite2D
				if ps != null and is_instance_valid(ps) and ps.material is ShaderMaterial:
					(ps.material as ShaderMaterial).set_shader_parameter("per_pixel", false)
					ps.remove_meta("ef9_pp")
	for key in _lod_tiles.keys():
		var s := _lod_tiles[key] as Sprite2D
		var mat := s.material as ShaderMaterial
		if mat == null:
			continue
		var idx: Vector3i = s.get_meta("lod_idx", Vector3i(-1, 0, 0))
		mat.set_shader_parameter("morph", float(_lod_morph.get(idx.x, 1.0)))
		mat.set_shader_parameter("under_parent", parents_ready and idx.x == _lod_child_level)

## **EF-9.4's half of `_refresh_lod_blend()`, the continuous model**, reached
## only while `_ef9_on`. Every live tile gets the per-pixel weight
## (`lod_tile.gdshader`'s `per_pixel`): its own level, its index-space footprint
## and the boost texture once per sprite and boost key (meta `ef9_pp`), and the
## two per-call uniforms (`lam_zoom`, `boost_gain`) every pass. The blend MODE
## is today's for the `z` and `z - 1` tiles -- alpha over the parent level only
## when the whole level's parents are live (`parents_ready`, the all-or-none
## seam rule above), otherwise mixed with the base map in the shader -- and a
## `z + 1` tile is always alpha over the `z` layer, which is complete under it
## by construction (`_ef9_plan()` removes nothing from `wanted`). `morph` is set
## too, for a reader of the material, though `per_pixel` overrides it.
##
## Then every `z + 1` tile is moved to the end of `_lod_layer` so it draws over
## the `z` tiles that may have landed after it; the debug layer keeps its
## `z_index` and stays on top.
func _refresh_ef9_blend(parents_ready: bool) -> void:
	_ef9_pp_used = true
	var front: Array[Sprite2D] = []
	for key in _lod_tiles.keys():
		var s := _lod_tiles[key] as Sprite2D
		var mat := s.material as ShaderMaterial
		if mat == null:
			continue
		var idx: Vector3i = s.get_meta("lod_idx", Vector3i(-1, 0, 0))
		if s.get_meta("ef9_pp", "") != _ef9_boost_key:
			var n := float(1 << maxi(idx.x, 0))
			mat.set_shader_parameter("per_pixel", true)
			mat.set_shader_parameter("tile_level", float(idx.x))
			mat.set_shader_parameter("index_uv0", Vector2(idx.y, idx.z) / n)
			mat.set_shader_parameter("index_uv1", Vector2(idx.y + 1, idx.z + 1) / n)
			mat.set_shader_parameter("boost_tex", _ef9_boost_tex)
			mat.set_shader_parameter("boost_n", _ef9_boost_n)
			s.set_meta("ef9_pp", _ef9_boost_key)
		mat.set_shader_parameter("lam_zoom", _ef9_lam)
		mat.set_shader_parameter("boost_gain", _ef9_gain)
		mat.set_shader_parameter("morph", float(_lod_morph.get(idx.x, 1.0)))
		if idx.x > _lod_child_level:
			mat.set_shader_parameter("under_parent", true)
			front.append(s)
		else:
			mat.set_shader_parameter("under_parent", parents_ready and idx.x == _lod_child_level)
	for s in front:
		_lod_layer.move_child(s, -1)

## Pushes every tile shallower than `_lod_child_level` to the back of
## `_lod_layer`, so a parent draws *under* its children.
##
## Ordering is by sibling index, not `z_index`: `z_as_relative` accumulates a
## `CanvasItem`'s z against its ancestors and the result is resolved across the
## whole canvas rather than among siblings, so a tile given `z_index = level`
## would also rise above `_lod_layer`'s own siblings -- `overlay` among them.
## This project has already paid for that lesson once in the other direction:
## `journey_planner_view.gd`'s route backdrop tried a NEGATIVE `z_index` on
## exactly this kind of sprite and every one of them vanished behind a panel
## background several levels up. `_lod_debug_layer` keeps its `z_index = 1` and
## stays on top of every tile regardless of where this moves things.
##
## Only needed when the chosen level *changes*, because that is the only event
## that turns an existing tile into a parent; a tile built as a parent is sunk
## by `_build_lod_tile` as it is added.
func _sink_lod_parents() -> void:
	for key in _lod_tiles.keys():
		var s := _lod_tiles[key] as Sprite2D
		var idx: Vector3i = s.get_meta("lod_idx", Vector3i(-1, 0, 0))
		if idx.x >= 0 and idx.x < _lod_child_level:
			_lod_layer.move_child(s, 0)

## The screen rect one chunk occupies, in `_camera`-local space: **exactly the
## chunk's sample span**, first sample centre to last, with
## `lod_tile.gdshader` pulling its UVs in by half a texel so texel `0`'s centre
## lands on the rect's left edge and texel `tw-1`'s on its right.
##
## The two grids use different conventions. `amplify_region` maps output texel
## `ox` to sample coordinate `b.x + ox/(tw-1) * b.w` -- endpoints inclusive,
## texel *centres* on sample coordinates -- while the base raster's own texel
## `i` covers `[i, i+1)` cells, so sample coordinate `c` sits at cell `c + 0.5`.
## Hence the `+ 0.5` below. Neighbouring chunks share their edge sample
## (`pyramid_tile_bounds`, `w = (gw-1)/n`), so the rects **abut** on that
## shared sample, and a level is tiled with no overlap and no gap; a parent's
## rect is exactly the union of its four children's.
##
## **Why not the half-texel-outset rect this used until 2026-09-27.** That rect
## put the texel centres on the same ground with no shader help, but it made
## neighbours overlap by one texel and left half a texel at each edge
## clamp-flat. Both were harmless while tiles were opaque; since LOD-D3 a child
## mid-morph is drawn at alpha `t` over its parent, so the overlap column was
## blended TWICE -- a one-pixel stripe at every tile edge with the parent's
## weight `(1-t)^2` instead of `1-t`. Measured on `_lodsweep_probe.gd`'s
## constant-zoom pan (seed 71077345, 512x384, zoom 16.1, child morph 0.356):
## child-only boundary columns scored seam ratios up to 2.04 against about 1.2
## with the parent level hidden. The parent was also laid out by its CHILD's
## half texel to hide the same overlap, which squeezed it by `1/(2tw)`;
## abutting rects need neither.
##
## `null` (not a `Rect2`) for a degenerate texture, the same "no tile" answer
## `_build_lod_tile` gives for a `null` synthesis result.
## Since LOD-D3 the tiles-per-axis comes from the chunk's **own** level rather
## than from the caller's: `_lod_tiles` holds two levels at once (the drawn
## level and its parent fallback), so one `n` for the whole set would place
## every parent at a quarter of its real footprint.
func _lod_tile_rect(idx: Vector3i, tex: Texture2D, g: Vector2i, displayed_origin: Vector2, displayed_size: Vector2) -> Variant:
	if tex == null:
		return null
	if tex.get_width() < 2 or tex.get_height() < 2:
		return null
	## Mid-generation (2026-10-12): `lod_tiles_per_axis` is an ungated `#[func]`; `null` is
	## already this function's "place nothing".
	if not _engine_readable():
		return null
	var n: int = _bridge.lod_tiles_per_axis(idx.x)
	if n <= 0:
		return null
	var step := _lod_step(g, n)
	var b := Vector2(idx.y * step.x, idx.z * step.y)
	var scale_v := displayed_size / Vector2(g)
	return Rect2(displayed_origin + (b + Vector2(0.5, 0.5)) * scale_v, step * scale_v)

## Puts one tile sprite over `rect`, which is in `_camera`-local space.
##
## **A `Sprite2D`, not the `TextureRect` this layer used until 2026-08-24**, and
## the reason is the whole difference between deep zoom working and not.
## `gui/common/snap_controls_to_pixels` is on by default and rounds a
## `Control`'s position and size to whole *local* pixels -- and `_camera`'s
## local pixel is `_zoom` screen pixels, so at the depths this camera now
## reaches (z160: the map is 5.5 local px wide) a tile 1.74 local px across was
## snapped to 1 or 2, i.e. 160 or 320 screen px instead of 278. Measured, not
## guessed: a diff of the same frame with the layer shown and hidden came back
## with 40 px vertical and 120 px horizontal bands that the layer changed not
## at all, in a set of tiles whose own arithmetic covered the screen with a
## one-pixel overlap. `Node2D` carries a float transform and is never snapped.
## Nothing else about the tile changes: `Sprite2D` is a `CanvasItem` like the
## `TextureRect` was, sits under the same `_lod_layer` `modulate` fade, takes
## the same `texture_filter`, and hands the shader the same `UV`.
##
## The old code got away with it because a tile was then a fixed 64 coarse
## cells -- several hundred local px at `ZOOM_MAX = 8` -- where one pixel of
## snapping is invisible.
func _place_lod_tile(sprite: Sprite2D, rect: Rect2) -> void:
	var tex_size := sprite.texture.get_size()
	sprite.position = rect.position
	sprite.scale = rect.size / Vector2(maxf(tex_size.x, 1.0), maxf(tex_size.y, 1.0))

## Synthesizes one chunk and adds its `Sprite2D` to `_lod_layer`, recording
## it in `_lod_tiles`. Shared by `_apply_lod_tiles`'s own build loop and
## `_process()`'s backlog drain, which reach it from two different budgets
## (`MAX_LOD_TILES_PER_UPDATE` per input event, or
## `MAX_LOD_TILES_PER_CATCHUP` per idle frame).
func _build_lod_tile(key: String, idx: Vector3i, g: Vector2i, displayed_origin: Vector2, displayed_size: Vector2) -> void:
	## **LOD-D6, first**: a parked tile for this chunk is already the finished
	## article. Nothing is synthesised, on either thread. `_update_lod()` has
	## taken back the parked tiles it wants; this finds one parked since.
	if _restore_lod_tile(key, idx, g, displayed_origin, displayed_size):
		return
	## **LOD-D6, second**: hand it to the background synthesiser and return.
	## `_drain_lod_tiles()` installs it when it lands, some frames later.
	##
	## `lod_async_available()` and NOT `_bridge.has_method(...)`: the bridge
	## forwarders are shipped GDScript and always exist, so `has_method` on
	## the bridge answers a question about that file rather than about the
	## loaded `.dll`. A `.dll` built before this milestone falls back to the
	## synchronous path below -- the same bytes through the same coloriser,
	## only on this thread.
	if not _lod_sync and _bridge.lod_async_available():
		if _lod_pending.has(key):
			return
		var asked: bool = _bridge.lod_request_tile(idx.x, idx.y, idx.z)
		if asked:
			_lod_pending[key] = idx
		else:
			## Refused. Not an error and not a drop: the tier's in-flight cap
			## is full, or the context is still building. It goes back into
			## the backlog and `_process()` asks again next frame, which is
			## the mechanism that already existed for a tile that missed the
			## per-call budget.
			_lod_backlog[key] = idx
		set_process(true)
		return
	var tex := _bridge.lod_synthesize_tile(idx.x, idx.y, idx.z)
	if tex == null:
		return
	_install_lod_tile(key, idx, tex, g, displayed_origin, displayed_size)

## The Godot half of `_build_lod_tile`, reached from both paths: a finished
## texture becomes a positioned, blended `Sprite2D` in `_lod_layer`.
##
## Split out by LOD-D6 because the synchronous path has the texture in hand
## the moment it asks for it and the asynchronous one gets it frames later,
## from `lod_take_ready_tiles()` -- and everything after "there is a texture"
## is identical for the two. A second copy of this is how a tile built on a
## worker would come to be laid out or blended differently from one built
## here, which is the failure this milestone must not have.
func _install_lod_tile(key: String, idx: Vector3i, tex: Texture2D, g: Vector2i, displayed_origin: Vector2, displayed_size: Vector2) -> void:
	if tex == null:
		return
	## After synthesis, not before: the rect is derived from the texture's own
	## texel count (`_lod_tile_rect`), which for a non-square map is not
	## `TILE_PX` on both axes.
	var rect = _lod_tile_rect(idx, tex, g, displayed_origin, displayed_size)
	if rect == null:
		return
	var tile_node := Sprite2D.new()
	tile_node.texture = tex
	tile_node.centered = false
	## Its own chunk address, kept on the node so `_refresh_lod_blend()` and
	## `_sink_lod_parents()` can read a tile's level without parsing the
	## dictionary key back out of a string every frame.
	tile_node.set_meta("lod_idx", idx)
	## `LINEAR`, not `_raster()`'s `NEAREST` -- the entire reason this
	## milestone exists is to stop showing blocky single-cell squares at
	## deep zoom, so the tile that replaces them must not reintroduce
	## the same artifact at its own, finer texel size.
	tile_node.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	_place_lod_tile(tile_node, rect)
	## `tex` is the map's own biome colour at tile resolution
	## (`LOD_DETAIL_SCOPE.md` LOD-D2 -- `render::render_biome_tile_rgba`,
	## the reference's `renderBiomeTileRGBA`), so the shader draws it
	## directly. It carried a relief-detail *shade ratio* from 2026-08-23
	## until then, which the shader multiplied into `base_tex`; the two
	## paths agreed by construction and a deeper level could not show
	## anything the base raster did not already have.
	##
	## `base_tex` and its UVs are **LOD-D3's fallback partner**, live since
	## this milestone: the base map at this tile's own ground position, which
	## is what a tile blends against when it has no parent TILE underneath --
	## the scope's *"the entry level's parent is `map_view.texture` sampled
	## linearly"*, reached by every tile whose parent has not been synthesised
	## yet as well as by the entry level itself. The UVs are the same rect in
	## `[0,1]` map space. LOD-D2 wired the sampler with no consumer and said
	## in as many words that it was reserved for this; it was, and re-deriving
	## the mapping here instead would have meant getting a camera transform
	## right whose errors read as seams rather than as bugs.
	var mat := ShaderMaterial.new()
	mat.shader = LOD_TILE_SHADER
	mat.set_shader_parameter("base_tex", map_view.texture)
	mat.set_shader_parameter("base_uv0", (rect.position - displayed_origin) / displayed_size)
	mat.set_shader_parameter("base_uv1", (rect.end - displayed_origin) / displayed_size)
	tile_node.material = mat
	_lod_layer.add_child(tile_node)
	## A parent goes behind its children (`_sink_lod_parents()`'s own note on
	## why this is sibling order and not `z_index`). Done at add time for a
	## tile BUILT as a parent; `_update_lod()` handles the other case, an
	## existing tile that becomes a parent when the level changes under it.
	if idx.x < _lod_child_level:
		_lod_layer.move_child(tile_node, 0)
	_lod_tiles[key] = tile_node
	## Its blend is set by the caller's own `_refresh_lod_blend()` pass, which
	## runs after the whole batch: a tile built before its parent in the same
	## batch would otherwise be stamped `under_parent = false` and keep it.

## Backlog catch-up (`_lod_backlog`'s own doc comment): drains up to
## `MAX_LOD_TILES_PER_CATCHUP` entries per frame, reusing the geometry the
## `_update_lod()` call that filled the backlog already computed -- safe to
## reuse because any camera motion that would make it stale also triggers a
## fresh `_update_lod()` call first, which replaces the whole backlog (and
## this geometry) before `_process()` next runs. Disables its own per-frame
## processing the moment the backlog empties, so this costs nothing once
## everything wanted is on screen.
func _process(_delta: float) -> void:
	## **Never reach the engine while a worker holds it.** `_drain_lod_tiles()`,
	## `_build_lod_tile()` (`lod_request_tile`) and the info tiles' `process_frame()` all end in a
	## `#[func]` on `WorldGen`. `EngineBridge` sets `generating` BEFORE it emits
	## `generation_started` and before `Thread.start()`, but the worker only takes its mutable
	## borrow a moment AFTER that: a frame in that gap that asked the engine anything held a
	## shared borrow, and `generate_sized` then panicked `cannot borrow mutable while shared
	## borrow exists` (the world was not regenerated); a frame after it panicked `already bound`.
	## ~1 000 such calls per run were measured. Process stays ON, so whatever was owed is picked
	## up on the first frame after `generating` clears; `_resume_after_engine_busy()` also
	## re-runs `_update_lod()`, which refills the backlog if a regenerate emptied it.
	## Must never be reordered below the engine calls it guards.
	if _generating():
		return
	## EF-9's boost field was still building when the last `_update_lod()` ran:
	## poll it (no blocking, one dictionary) and redraw once it has landed.
	if _ef9_wait and not bool(_bridge.lod_ef9_boost().get("pending", false)):
		_ef9_wait = false
		_update_lod()
	## LOD-D7: the info tiles' drain and retry run on the same frame loop and
	## keep it alive while any are outstanding.
	var info_busy := false
	if _info != null and _info.view() != "":
		if _info.process_frame(_lod_budget):
			_sync_info_raster()
		info_busy = _info.busy()
	if _lod_backlog.is_empty() and _lod_pending.is_empty():
		if not info_busy and not _ef9_wait:
			set_process(false)
		return
	## **LOD-D6**: collect what the background synthesiser finished, first.
	## Before asking for more, so a frame's `tiles_per_catchup` is spent on
	## tiles that exist rather than on queueing against a full in-flight cap.
	var landed := _drain_lod_tiles()
	var per_frame: int = _lod_budget_value("tiles_per_catchup", MAX_LOD_TILES_PER_CATCHUP)
	var n := 0
	for key in _lod_backlog.keys().duplicate():
		if n >= per_frame:
			break
		var idx: Vector3i = _lod_backlog[key]
		_lod_backlog.erase(key)
		if not _lod_tiles.has(key):   ## Not already built by a call in between.
			_build_lod_tile(key, idx, _lod_backlog_grid,
				_lod_backlog_origin, _lod_backlog_size)
		n += 1
	## A tile arriving here can be some other tile's parent, which flips that
	## tile's blend partner from the base map to this one -- see
	## `_refresh_lod_blend()`.
	if landed or n > 0:
		_refresh_lod_blend()
		_lod_debug_dirty()
	if _lod_backlog.is_empty() and _lod_pending.is_empty() and not info_busy:
		set_process(false)

## Replays what was skipped while a worker held the engine (generate, import, region, landmark
## or viewshed refine), once `bridge.generating` is false again. Connected to the four finish
## signals in `setup()`; a good generate reaches the same state through `refresh()` instead.
##
## Does: re-applies a Layers pick deferred by `set_debug_layer()`; re-runs `_update_lod()` for
## any camera move it dropped (which re-queues the tiles `_process` could not request or
## collect); wakes `_process`; redraws the LOD debug overlay. Must never run while
## `generating` (it asks the engine) and must never clear tiles (the world did not change).
func _resume_after_engine_busy() -> void:
	if not _engine_skipped or not _engine_readable():
		return
	_engine_skipped = false
	if _debug_pick_deferred:
		_debug_pick_deferred = false
		set_debug_layer(_debug_view)
	_update_lod()
	if not _lod_pending.is_empty() or not _lod_backlog.is_empty():
		set_process(true)
	_lod_debug_dirty()

## **LOD-D6.** Installs every tile the background synthesiser has finished,
## up to the tier's per-frame budget. Returns whether anything landed, which
## is what decides whether the blend pass and the debug overlay are worth
## re-running this frame.
##
## The geometry is `_update_lod()`'s own, the same values `_process()`'s
## backlog drain already reuses and safe for the same reason: any camera
## motion that would stale it runs `_update_lod()` first, which replaces both
## the backlog and this geometry before `_process()` next runs.
##
## **Three kinds of arrival are dropped rather than drawn**, and none is an
## error. A chunk already live was built by a path in between. A chunk whose
## level is neither the level being drawn nor its parent fallback belongs to a
## pyramid level the camera has left; `_apply_lod_tiles()` would free it on
## the next call anyway, and drawing it for those frames is a wrong-resolution
## flash at exactly the transition LOD-D3's morph exists to hide. And a tile
## that lands before any `_update_lod()` has recorded a geometry has nowhere
## to be placed.
func _drain_lod_tiles() -> bool:
	if _lod_pending.is_empty() or not _bridge.lod_async_available():
		return false
	var per_frame: int = _lod_budget_value("tiles_per_catchup", MAX_LOD_TILES_PER_CATCHUP)
	var ready: Array = _bridge.lod_take_ready_tiles(per_frame)
	if ready.is_empty():
		_reconcile_lod_pending()
		return false
	var installed := false
	for entry in ready:
		var d: Dictionary = entry
		var idx := Vector3i(int(d.get("z", -1)), int(d.get("col", 0)), int(d.get("row", 0)))
		## Plain keys only: the shell asks for no conformed tile since the
		## continuous model (EF-9.4, 2026-10-18), so a ready entry's `conform` is 0.
		var key := "%d,%d,%d" % [idx.x, idx.y, idx.z]
		_lod_pending.erase(key)
		_lod_redrops.erase(key)
		if _lod_tiles.has(key):
			continue
		## EF-9.4's `z + 1` tiles sit one level below the drawn one and are
		## wanted by role, not by level.
		if idx.x != _lod_child_level and idx.x != _lod_parent_level and not _ef9_roles.has(key):
			continue
		## EF-9: only what the last plan wanted (`_ef9_wanted`'s note).
		if _ef9_on and not _ef9_wanted.has(key):
			continue
		if _lod_backlog_grid.x <= 1 or _lod_backlog_size.x <= 0.0:
			continue
		_install_lod_tile(key, idx, d.get("tex", null) as Texture2D, _lod_backlog_grid, _lod_backlog_origin, _lod_backlog_size)
		installed = true
	_reconcile_lod_pending()
	return installed

## **A chunk this side is waiting for and the engine is not working on.**
##
## `lod_request_tile()` is accepted for a chunk the coloriser then refuses --
## an index outside its level, or a world that stopped being buildable while
## the job was queued. The engine counts those as dropped and they are never
## handed back, so without this the key would sit in `_lod_pending` for the
## rest of the session: `lod_pending()` would never reach zero, `_process()`
## would never turn itself off, and a probe waiting to settle would wait for
## ever. The symptom is quiet, which is what makes it worth a function.
##
## The condition is the engine's own book-keeping, not a timeout: nothing in
## flight **and** nothing waiting to be collected means every request this
## side is holding has already been answered, one way or the other. A chunk
## dropped here is simply re-requested by the next `_update_lod()` if it is
## still wanted, and is forgotten if it is not.
func _reconcile_lod_pending() -> void:
	if _lod_pending.is_empty():
		return
	var st: Dictionary = _bridge.lod_worker_stats()
	if st.is_empty():
		return
	if int(st.get("in_flight", 1)) == 0 and int(st.get("waiting", 1)) == 0:
		## **A dropped chunk is re-requested, not forgotten** (planet-look item 5, 2026-12-01).
		## This used to clear the set and rely on "the next `_update_lod()`", which runs only on
		## camera motion -- so a chunk the engine dropped (a re-render superseding its
		## generation mid-request, a coloriser refusal) left the base raster's NEAREST-filtered
		## cells showing at that spot until the user panned: on a 19.6 km-per-cell world, the
		## ~5 px blocks of the owner's 866 % frame. A chunk that is not live is counted, and while
		## it is under `LOD_REDROP_MAX` one `_update_lod()` is run, which rebuilds exactly the
		## chunks still wanted. Must never loop: the count is what ends it.
		var again := false
		for key in _lod_pending.keys():
			if _lod_tiles.has(key):
				continue
			var n := int(_lod_redrops.get(key, 0))
			if n < LOD_REDROP_MAX:
				_lod_redrops[key] = n + 1
				again = true
		_lod_pending.clear()
		if again:
			_update_lod()

## **LOD-D6's tile cache, the taking side.** Re-attaches a parked `Sprite2D`
## for `key` and returns whether it did.
##
## The material parameters are re-set rather than trusted: `base_tex` is
## `map_view.texture`, which a re-render replaces, and the two UV corners are
## a function of the fit rect, which a resize moves. The tile's own pixels are
## keyed by the engine's cache key and are invalidated by
## `_clear_lod_tiles()`; these three are not, and re-setting them costs three
## calls against a whole synthesis.
func _restore_lod_tile(key: String, idx: Vector3i, g: Vector2i, displayed_origin: Vector2, displayed_size: Vector2) -> bool:
	if not _lod_cache.has(key):
		return false
	var s := _lod_cache[key] as Sprite2D
	_lod_cache.erase(key)
	_lod_cache_order.erase(key)
	if s == null or not is_instance_valid(s):
		return false
	var rect = _lod_tile_rect(idx, s.texture, g, displayed_origin, displayed_size)
	if rect == null:
		s.queue_free()
		return false
	_place_lod_tile(s, rect)
	var mat := s.material as ShaderMaterial
	if mat != null:
		mat.set_shader_parameter("base_tex", map_view.texture)
		mat.set_shader_parameter("base_uv0", (rect.position - displayed_origin) / displayed_size)
		mat.set_shader_parameter("base_uv1", (rect.end - displayed_origin) / displayed_size)
	_lod_layer.add_child(s)
	if idx.x < _lod_child_level:
		_lod_layer.move_child(s, 0)
	_lod_tiles[key] = s
	return true

## **LOD-D6's tile cache, the giving side.** Detaches the live tile for `key`
## and parks it, evicting the least recently used entry when the tier's
## `cache_tiles` is full.
##
## `remove_child` rather than `visible = false`: a hidden child still costs a
## canvas item every frame, and the point of parking is that it costs nothing
## until it is wanted. A tier authorising no cache frees outright, which is
## exactly what this call site did before this function existed.
func _park_lod_tile(key: String) -> void:
	var s := _lod_tiles[key] as Sprite2D
	_lod_tiles.erase(key)
	if s == null or not is_instance_valid(s):
		return
	var cap: int = _lod_budget_value("cache_tiles", 0)
	if cap <= 0:
		s.queue_free()
		return
	_lod_layer.remove_child(s)
	_lod_cache[key] = s
	_lod_cache_order.erase(key)
	_lod_cache_order.append(key)
	while _lod_cache_order.size() > cap:
		var oldest: String = _lod_cache_order.pop_front()
		var victim := _lod_cache.get(oldest, null) as Sprite2D
		_lod_cache.erase(oldest)
		if victim != null and is_instance_valid(victim):
			victim.queue_free()

## Frees every parked tile. Called from `_clear_lod_tiles()` and from nowhere
## else: a parked tile belongs to the world, size and appearance that built
## it, and the one place that knows all three have stopped being current is
## the clear.
func _drop_lod_cache() -> void:
	for key in _lod_cache.keys():
		var s := _lod_cache[key] as Sprite2D
		if s != null and is_instance_valid(s):
			s.queue_free()
	_lod_cache.clear()
	_lod_cache_order.clear()

## **LOD-D6.** Re-reads the quality tier's budget from the engine. One call
## per `_update_lod()`. `EngineBridge.lod_budget()` answers `{}` against a
## binary built before the milestone, which is what makes every
## `_lod_budget_value()` fall back to this file's own pre-D6 constants
## rather than to a budget of zero -- an empty pyramid, and a silent one.
func _refresh_lod_budget() -> void:
	_lod_budget = _bridge.lod_budget()

## One number out of the tier budget, with the pre-LOD-D6 constant as the
## fallback. A missing key and an old binary are the same answer deliberately:
## both mean "this file decides", and both are the behaviour that shipped.
func _lod_budget_value(key: String, fallback: int) -> int:
	if _lod_budget.has(key):
		return int(_lod_budget[key])
	return fallback

## **LOD-D6.** How many chunks are wanted and not yet on screen: queued for a
## worker, plus waiting for a per-call budget. `0` means the pyramid has
## caught up with the camera.
##
## Public because a probe cannot otherwise tell a still-filling pyramid from
## a finished one, and a fixed frame count is a claim about how fast the
## machine is rather than about the work (`MISTAKES.md`'s rule for a timing
## applies to a wait as much as to a measurement).
func lod_pending() -> int:
	return _lod_pending.size() + _lod_backlog.size()

## Frees every live tile (they belong to whatever world/size was live before)
## and whenever `_set_lod_active(false)` turns the layer off.
func _clear_lod_tiles() -> void:
	for key in _lod_tiles.keys():
		(_lod_tiles[key] as Sprite2D).queue_free()
	_lod_tiles.clear()
	_lod_backlog.clear()
	## **LOD-D6.** The parked set belongs to the same world and appearance the
	## live set did, so it goes with it -- and the pending set is forgotten
	## here rather than cancelled, because nothing can cancel a job already
	## running. Those tiles still land; the engine drops anything built for a
	## superseded generation on its own (`lod_worker::LodWorker`'s generation
	## counter), and `_drain_lod_tiles()` returns at its first line while
	## `_lod_pending` is empty, so a late arrival for the world just cleared is
	## never installed.
	_drop_lod_cache()
	_lod_pending.clear()
	_lod_redrops.clear()
	## LOD-D7: the info tiles and their parked cache belong to the same world
	## and snapshot as the terrain tiles just freed, so they go with them.
	if _info != null:
		_info.clear()
		_info.drop_cache()
		_sync_info_raster()
	## Nothing is live, so no level is drawn and no morph applies. `-1` rather
	## than a stale level: `_update_lod()` compares against `_lod_child_level`
	## to decide whether the layer needs re-sorting, and a level that survived
	## a clear would make the first rebuild at that same level skip the sort.
	_lod_child_level = -1
	_lod_parent_level = -1
	## The next `_update_lod()` is an entry again, so the entry rule applies
	## again: the layer fades in against the base map before any parent level
	## is wanted -- within one level of the threshold only; an entry deeper than
	## that (an invalidate at a deep zoom) wants its parents at once
	## (`LOD_JUMP_ENTRY_RATIO`).
	_lod_parents_due = false
	_lod_morph.clear()
	set_process(false)
	_lod_debug_dirty()

## Forces every live deep-zoom tile to be rebuilt at the CURRENT camera
## position, and re-reads nothing else. For a caller that just wrote `map_view.texture`
## directly instead of going through `refresh()` (`world_workspace.gd`'s
## `_on_sculpt_commit()`, and `_run_erode()` beside it): an already-built
## tile `Sprite2D` holds its own synthesized colour texture AND a
## shader `base_tex` parameter captured from the OLD `map_view.texture`
## (`_build_lod_tile`), and `_apply_lod_tiles`'s reconciliation only rebuilds
## a key that is MISSING from `_lod_tiles` -- so with the camera unmoved,
## every tile that was already on screen stays exactly as it was, silently
## compositing pre-change relief. Clearing `_lod_tiles` first makes every
## visible key "missing" again, so the very next `_update_lod()` call
## rebuilds all of them through the normal incremental machinery
## (`MAX_LOD_TILES_PER_UPDATE` per call, the rest via `_lod_backlog`/
## `_process()`), each one re-reading the live field AND capturing the new
## `map_view.texture` reference fresh. `OUTSTANDING_WORK.md`, "the
## in-session tile cache is not invalidated by a sculpt".
##
## Cheap no-op when the pyramid has nothing live: `_lod_tiles` and
## `_lod_backlog` both empty means there is nothing to free or rebuild, so
## this returns before paying even `_update_lod()`'s own guard checks.
## Ruling EQ item 4: report the map view's size to the engine (`EngineBridge.set_river_view_size`); when the
## river law's fit moved, re-apply the shader's river parameters (`_apply_shore_field`) and rebuild the live tiles.
func _on_river_view_resized() -> void:
	if _bridge == null or size.x <= 0.0 or size.y <= 0.0:
		return
	if _bridge.set_river_view_size(size):
		_apply_shore_field()
		invalidate_lod_tiles()

## Counts the changes `_on_drawing_params_changed` was told of, so only the last of a burst draws.
var _drawing_change := 0

## A parameter the finished map is drawn from was written without a Generate (`EngineBridge.drawing_params_changed`): the
## map and its tiles are drawn again, with the camera where it is. Waits until 0.25 s after the last change and until no
## mouse button is down, because a dragged slider writes on every step and a whole-map drawing takes about two seconds.
## A Generate that starts meanwhile draws the map itself (`refresh`), so nothing is done then.
func _on_drawing_params_changed() -> void:
	_drawing_change += 1
	var mine := _drawing_change
	await get_tree().create_timer(0.25).timeout
	while mine == _drawing_change and Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):
		await get_tree().process_frame
	if mine != _drawing_change or not _engine_readable():
		return
	map_view.texture = _bridge.color_texture()
	invalidate_lod_tiles()

## Drops every live LOD tile and re-requests the view's tiles, for when what they were built from changed. Does nothing
## when there are none, so calling it needlessly costs nothing.
func invalidate_lod_tiles() -> void:
	if _lod_tiles.is_empty() and _lod_backlog.is_empty():
		return
	_clear_lod_tiles()
	_update_lod()

## **LOD-D7.** A view switch (or the view being turned off) reaches here from
## `set_debug_layer()`. The live info tiles belong to the view just left, so
## they are freed -- the whole of "a view switch never shows another view's
## tile" on the live side; parked tiles stay and are keyed on a tag that holds
## the view id, so they cannot come back as the wrong view either. A same-view
## call (`refresh()` re-applying the picked view to a new world) is a no-op
## here: `_clear_lod_tiles()` right after it handles the world change.
func _sync_info_tiles() -> void:
	if _info == null:
		return
	if _info.view() == _debug_view:
		_sync_info_raster()
		return
	_info.clear()
	_sync_info_raster()
	if _lod_active and _debug_view != "off":
		_update_lod()

## The map-resolution raster is the info tiles' fallback and goes away only
## once they have covered the wanted set (`info_tiles.gd`'s header says why).
## Driven from every place that can change that: an update, a landed tile, a
## clear and a view switch.
func _sync_info_raster() -> void:
	var covered: bool = _info != null and _debug_view != "off" and _info.view() == _debug_view and _info.engaged()
	_debug_layer.visible = not covered

## **LOD-D7.** Hands the info layer this call's wanted set: the DRAWN level's
## tile range `[c0..c1] x [r0..r1]`, nearest the view centre first. Never the
## parent level -- the fallback under a missing info tile is the debug raster.
## A view with no tile form (`_info.update` answers false) leaves the raster
## alone, which is the pre-D7 behaviour for every deferred view.
func _update_info_tiles(z: int, c0: int, c1: int, r0: int, r1: int, g: Vector2i, origin: Vector2, disp_size: Vector2) -> void:
	if _info == null:
		return
	if _debug_view == "off" or not _info.available():
		if _info.view() != "":
			_info.clear()
			_sync_info_raster()
		return
	var centre := Vector2((c0 + c1) * 0.5, (r0 + r1) * 0.5)
	var list: Array[Vector3i] = []
	for row in range(r0, r1 + 1):
		for col in range(c0, c1 + 1):
			list.append(Vector3i(z, col, row))
	list.sort_custom(func(a: Vector3i, b: Vector3i) -> bool:
		return Vector2(a.y, a.z).distance_squared_to(centre) < Vector2(b.y, b.z).distance_squared_to(centre))
	var wanted: Dictionary = {}
	for idx in list:
		wanted["%d,%d,%d" % [idx.x, idx.y, idx.z]] = idx
	_info.set_opacity(_debug_layer.modulate.a)
	_info.update(_debug_view, wanted, z, g, origin, disp_size, _lod_budget)
	_sync_info_raster()
	if _info.busy():
		set_process(true)

## The info layer's counters (live/parked tiles, bytes, stale drops), for
## probes and the diagnostics. `{}` before the layer exists.
func info_tile_stats() -> Dictionary:
	return _info.stats() if _info != null else {}

## The info layer node and the manager, so a probe can read the pixels it
## actually draws.
func info_tiles_manager():
	return _info

## `_draw_lod_debug()` reads `_lod_tiles` -- which chunks are live, and where
## each one's `Sprite2D` sits -- and a `CanvasItem` re-runs `_draw()` only when
## something asks it to. Until 2026-09-08 the only thing that ever did was
## `set_lod_debug()`, i.e. the toggle itself, so the overlay drew the tile set
## as it stood the moment it was switched on and never again.
##
## Owner report, 2026-09-07: *"the debug layer for the LOD/Atlas tiles doesn't
## seem to render properly on pc."* Measured before this call existed
## (`_mapsharp_probe.gd`, windowed, seed 483920): toggling the three layers on
## over 36 live tiles drew **212 968 px**, so the overlay was never mute -- but
## a 140x90 px pan followed by a bare `queue_redraw()` with nothing else
## touched moved **3 282 px**, twice, deterministically. Those are boxes drawn
## round chunks that had been freed and chunks arriving unannotated: a picture
## of where the tiles used to be.
##
## Zooming happened to look right and that is why this survived: crossing the
## deep-zoom threshold then ran a 0.15 s `modulate:a` tween in
## `_set_lod_active()`, which redrew the subtree as a side effect. A pan at a
## steady zoom ran no tween, and `_apply_lod_tiles()` reconciled the tile set
## underneath a picture that nothing re-issued.
##
## **That accidental redraw is gone** -- LOD-D3 removed the tween (the fade is
## per-tile now), so nothing at all re-issues the overlay for free and the
## explicit calls below are the only thing keeping it current. The 2026-09-08
## fix stopped being a fix for a pan and became the whole mechanism.
##
## Called from the three places that mutate `_lod_tiles`: `_apply_lod_tiles()`
## (frees, repositions and the builds it drives), `_process()`'s backlog drain
## (which reaches `_build_lod_tile` without passing through the first), and
## `_clear_lod_tiles()`. Batch granularity rather than per tile -- 48 of them
## can land in one call and `queue_redraw()` collapses to one draw per frame
## regardless. Costs nothing while the overlay is off: `queue_redraw()` on a
## hidden `Control` queues no draw.
func _lod_debug_dirty() -> void:
	if _lod_debug_layer != null and _lod_debug_layer.visible:
		_lod_debug_layer.queue_redraw()

## Fades `_lod_layer` in or out and frees its tiles on the way out. A no-op
## when `active` already matches `_lod_active` -- called from several
## early-return paths in `_update_lod()`, most of which run on every camera
## move.
## The grid-cell rectangle the viewport is currently showing, plus the pyramid
## level that rectangle resolves to -- everything `EngineBridge.bake_visible(z,
## x0, y0, x1, y1)` wants and nothing it does not.
##
## That binding is real, callable and, until now, called by nothing: the rect it
## needs was computed inside `_update_lod()` and published nowhere, so
## `Preferences > Tiles & LOD > Atlas cache > Refine detail for the current
## view` (the reference's `#lodRefineBtn`) had no way to say *which* view.
## `UNWIRED_FUNCTIONS.md` called that "the cheapest remaining win in this
## group"; this is it.
##
## The math is `_update_lod()`'s, deliberately duplicated rather than cached
## off it: a cache would be stale for exactly one frame after every pan, which
## is the frame a user who just moved the camera is most likely to press the
## button in. Returns `ok: false` with nothing else when there is no world, a
## degenerate grid, or the camera is off the map entirely.
func visible_grid_rect() -> Dictionary:
	## Mid-generation (2026-10-12): `lod_level_for_zoom` / `lod_max_level` below are `#[func]`s
	## the worker's `WorldGen` borrow turns into a panic. `grid_size()` already answers a zero
	## grid then (so the rect check below fails first), but that is an accident of ordering --
	## refuse here, explicitly, with the same `ok: false` every caller reads as "nothing on screen".
	if not _engine_readable():
		return {"ok": false}
	var disp := _map_display_rect()
	if disp.size.x <= 0.0 or disp.size.y <= 0.0:
		return {"ok": false}
	var g := _bridge.grid_size()
	var local_tl := (Vector2.ZERO - _camera.position) / _zoom
	var local_br := (size - _camera.position) / _zoom
	var x0 := clampf((local_tl.x - disp.position.x) / disp.size.x * g.x, 0.0, float(g.x))
	var y0 := clampf((local_tl.y - disp.position.y) / disp.size.y * g.y, 0.0, float(g.y))
	var x1 := clampf((local_br.x - disp.position.x) / disp.size.x * g.x, 0.0, float(g.x))
	var y1 := clampf((local_br.y - disp.position.y) / disp.size.y * g.y, 0.0, float(g.y))
	if x1 <= x0 or y1 <= y0:
		return {"ok": false}
	## Same level `_update_lod()` would pick for this camera, through the same
	## engine call, clamped by the same `lod_max_level()` guard -- so Refine
	## bakes the level the view is about to ask for rather than one it will not
	## read. `screen_px_per_cell` is the native fit scale times the zoom.
	var px_per_cell := (disp.size.x / float(g.x)) * _zoom
	var z: int = _bridge.lod_level_for_zoom(px_per_cell)
	var max_z := _bridge.lod_max_level()
	if max_z > 0:
		z = mini(z, max_z)
	## **LOD-D6's per-tier ceiling**, on top of the engine's absolute one.
	## `lod_max_level()` is what the pyramid *can* reach; this is what this
	## device's tier is willing to pay for, and the scope's own example is
	## "Android Performance gets `MAX_LEVEL - 1`". `0` means a binary built
	## before LOD-D6, which leaves the absolute ceiling alone.
	var tier_max: int = _lod_budget_value("max_level", 0)
	if tier_max > 0:
		z = mini(z, tier_max)
	return {"ok": true, "z": z, "x0": x0, "y0": y0, "x1": x1, "y1": y1,
		"px_per_cell": px_per_cell, "lod_active": _lod_active}

## §2.5's Tiled LOD mode. `true` is "auto on zoom" (the default and the
## reference's own); `false` is "manual", where the pyramid is entered only
## through `request_lod_entry()`.
func set_lod_auto(on: bool) -> void:
	if on == _lod_auto:
		return
	_lod_auto = on
	if on:
		_lod_manual_request = false
	_update_lod()

## Whether deep-zoom LOD engages by itself on zoom; the getter for `set_lod_auto()`.
func lod_auto() -> bool:
	return _lod_auto

## Enter the deep-detail view now, if the camera is far enough in for there to
## be one. The reference's `enterLodFromView`. Returns whether the pyramid is
## up afterwards, so a caller can say "you are not zoomed in far enough" rather
## than appear to do nothing -- the failure mode this repository keeps finding.
func request_lod_entry() -> bool:
	_lod_manual_request = true
	_update_lod()
	if not _lod_active:
		## Nothing came up, so the request was against a camera that has no
		## deep detail to show. Drop it rather than leaving it armed to fire on
		## some later zoom the user did not connect to this.
		_lod_manual_request = false
	return _lod_active

## Leave the deep-detail view without moving the camera. Only meaningful in
## manual mode: in auto the next `_update_lod()` would bring it straight back,
## and saying so is better than a control that undoes itself.
func release_lod_entry() -> void:
	_lod_manual_request = false
	if not _lod_auto:
		_set_lod_active(false)

## Whether the deep-zoom tile layer is currently up (pyramid built), as opposed to merely allowed
## by `lod_auto()`.
func lod_active() -> bool:
	return _lod_active

## **The 0.15 s `modulate:a` tween was removed by LOD-D3** -- the scope's *"the
## 0.15 s layer tween is removed, and `t` supplies the fade."*
##
## The tween existed because the layer used to arrive all at once: every tile
## appeared at full strength on one frame, and a fade over the whole layer was
## the only thing standing between that and a visible switch. The morph is a
## better answer to the same problem and it is a *different* answer, not a
## faster one. The tween faded the layer in over time regardless of the
## camera, so zooming in and stopping mid-fade showed an arbitrary alpha, and
## zooming straight back out faded a layer that was already being freed. `t`
## is a function of the zoom alone: at the entry threshold the level the
## pyramid comes up at is barely into its own band, so the tiles arrive at a
## few per cent and deepen as the camera keeps going in. Reverse the camera
## and they thin out again along exactly the same curve, because it is the
## same function of the same zoom.
##
## What is lost is worth naming: a MANUAL entry (`request_lod_entry()`) at a
## zoom well inside a level's band now appears at that band's `t` immediately
## rather than fading up over 0.15 s. That is the honest picture -- the layer
## really is that far faded in at that zoom -- and it is the same frame an
## auto entry would have reached a sixth of a second later.
func _set_lod_active(active: bool) -> void:
	if active == _lod_active:
		return
	_lod_active = active
	## The overlay draws the base view's river stroke only while the
	## deep-zoom tiles are down: above the switch every tile draws its own.
	overlay.set_lod_active(active)
	if not active:
		_clear_lod_tiles()
	_lod_layer.modulate.a = 1.0 if active else 0.0
	## The export preview is of the full-resolution split and hides while the
	## pyramid is up (reference line 8658's `&& !_lodOn`), so it has to be
	## re-evaluated here and not only when the checkbox moves.
	if _export_grid_layer != null:
		_export_grid_layer.visible = _export_grid_on and not active

# -- Chunk-debug overlay ------------------------------------------------------
#
# The reference's `drawLODChunkDebug` (line 10946) and its three toggles
# (`_lodGrid`/`_lodChunkCol`/`_lodLabels`, line 10933), driven there by the
# `lodDbgSeg` segmented control (line 1266) under an "Atlas cache ▸ Chunk debug
# overlay" accordion. This port hangs them on `Help ▸ LOD debug` instead --
# the shell has no Atlas panel, and a developer overlay is what Help's own
# `Generation info…` row already is.
#
# **Two of the reference's four chunk states are not reachable here, and are
# omitted rather than faked.** `CHUNK_STATE_COL` there is
# `baked / edited / cached / unexplored`. This overlay can only annotate chunks
# that exist as live tiles, so `unexplored` can never be drawn; and `edited`
# reads the reference's `_lodEdits` store, which this port has no equivalent of
# (`composeTileEdits`/`composeEditInto` are unported).
#
# **What the third state measures was corrected on 2026-08-31.** It used to be
# labelled `baked` / `cached`, and described here as "is this chunk served from
# the baked atlas, or synthesized" -- a distinction this port cannot draw,
# because `_build_lod_tile()` calls `lod_synthesize_tile()` unconditionally and
# no shell file calls `atlas_tile_png()`. *Every* drawn tile is synthesized, so
# a legend answering that question had one correct answer and was reading the
# wrong flag to give it. What `atlas_is_covered()` actually answers is store
# coverage -- is this chunk, or an ancestor of it, in the on-disk atlas -- which
# is a real thing to want to see while baking, and is what the two labels now
# say. Restore the provenance wording in the same commit that makes
# `_build_lod_tile` try the atlas first; `menus.gd`'s `_build_atlas_cache_menu`
# header carries the shader constraint that stops that being a one-line branch.

## Reference `LOD_LEVEL_COLS` (line 10934), verbatim -- red/blue/green/yellow/
## cyan/magenta, indexed `z % 6`, so adjacent pyramid levels never share a
## grid colour.
const LOD_LEVEL_COLS: Array[Color] = [
	Color8(235, 80, 80), Color8(80, 140, 235), Color8(80, 205, 120),
	Color8(235, 205, 72), Color8(80, 215, 225), Color8(215, 90, 215),
]

## Reference `CHUNK_STATE_COL` (line 10935), the two entries this port can
## actually answer for. See the note above on the two that are omitted, and on
## what these two now mean: atlas *coverage*, not the drawn tile's provenance.
const CHUNK_COL_IN_ATLAS := Color8(80, 200, 110)
## Label colour for a chunk with no atlas coverage (the second of the two states this port can
## draw); the in-atlas colour is above. Both are the reference's `CHUNK_STATE_COL` hues, not tuned
## here.
const CHUNK_COL_NOT_IN_ATLAS := Color8(90, 140, 210)

## Turn one chunk-debug layer on or off. `which` is `"grid"`, `"colors"` or
## `"labels"` -- the reference's own `data-g` values (`grid`/`col`/`lbl`),
## spelled out here because a menu row is not a three-character dataset key.
func set_lod_debug(which: String, on: bool) -> void:
	match which:
		"grid": _lod_dbg_grid = on
		"colors": _lod_dbg_colors = on
		"labels": _lod_dbg_labels = on
		_: return
	## The reference re-renders only when the LOD view is up (`if(_lodOn)
	## renderNow()`); here the layer is a child of `_lod_layer`, so an
	## inactive LOD view draws nothing regardless -- and hiding the node when
	## every toggle is off is what makes `_lod_debug_dirty()` free, since a
	## `queue_redraw()` on a hidden `Control` queues no draw.
	##
	## **This is no longer the only `queue_redraw()` on this layer**, and it
	## being the only one was the 2026-09-07 report -- see `_lod_debug_dirty()`
	## for the measurement. It stays because a toggle is a change to what the
	## overlay draws, which is not a change to the tile set.
	_lod_debug_layer.visible = _lod_dbg_grid or _lod_dbg_colors or _lod_dbg_labels
	_lod_debug_layer.queue_redraw()

## Whether one chunk-debug layer (`grid`, `colors`, `labels`) is on; unknown names read false. The
## getter for `set_lod_debug()`.
func lod_debug_enabled(which: String) -> bool:
	match which:
		"grid": return _lod_dbg_grid
		"colors": return _lod_dbg_colors
		"labels": return _lod_dbg_labels
	return false

## Stable per-chunk hue -- the reference's `chunkColorHash` (line 10938),
## `hsl(hash(col,row,z+1), 0.5, 0.55)`. The hash itself is *not* ported
## bit-for-bit: this is a debug tint, `DECISIONS.md` §7d's contract is
## behaviour rather than pixels, and no golden covers it. What is preserved is
## the property the overlay is *for* -- that the tint is stable per chunk and
## uncorrelated between neighbours, so a duplicated or misindexed chunk shows
## up as a repeated colour.
func _chunk_hue(z: int, col: int, row: int) -> Color:
	var h := int(col) * 73856093 ^ int(row) * 19349663 ^ int(z + 1) * 83492791
	return Color.from_hsv(float(absi(h) % 3600) / 3600.0, 0.5, 0.55)

## The rect a live tile actually occupies, read back off the `Sprite2D` rather
## than recomputed from `_lod_tile_rect()`'s inputs. Deliberate: a
## recomputation is a second implementation of the sample-span layout that
## function's own comment exists to justify, and a debug overlay that
## disagrees with the tiles it annotates is worse than no overlay.
func _lod_sprite_rect(sprite: Sprite2D) -> Rect2:
	var tex_size := sprite.texture.get_size() if sprite.texture != null else Vector2.ONE
	return Rect2(sprite.position, tex_size * sprite.scale)

## The map's own rect in `_camera`-local space -- `_update_lod()`'s own
## `native_scale` / `displayed_size` / `displayed_origin` math, lifted out so
## the export-grid overlay and `visible_grid_rect()` cannot drift from the
## tiles. Returns a zero-size rect when there is no world to measure.
func _map_display_rect() -> Rect2:
	if not _engine_readable():
		return Rect2()
	var g := _bridge.grid_size()
	if g.x <= 1 or g.y <= 1 or size.x <= 0.0 or size.y <= 0.0:
		return Rect2()
	var native_scale := minf(size.x / float(g.x), size.y / float(g.y))
	if native_scale <= 0.0:
		return Rect2()
	var displayed_size := Vector2(g.x, g.y) * native_scale
	return Rect2((size - displayed_size) * 0.5, displayed_size)

## Turn the export tile-border preview on or off, and tell it the split to
## draw. `data_manager_window.gd` owns `cols`/`rows`; this only caches them.
func set_export_tile_grid(on: bool, cols: int = -1, rows: int = -1) -> void:
	if cols > 0:
		_export_grid_cols = cols
	if rows > 0:
		_export_grid_rows = rows
	_export_grid_on = on
	## `if(_showExportGrid && !_lodOn)` (reference line 8658) -- the preview is
	## of the *export* split, which is taken off the full-resolution grid, so
	## drawing it over deep-zoom pyramid tiles would annotate the wrong thing.
	_export_grid_layer.visible = on and not _lod_active
	_export_grid_layer.queue_redraw()

## Whether the export tile-grid preview is switched on (it only draws while the LOD view is down).
func export_tile_grid_enabled() -> bool:
	return _export_grid_on

## `drawExportTileGrid` (reference line 9602), in this space rather than the
## reference's grid-pixel canvas: a dashed border around the whole map plus
## `cols - 1` verticals and `rows - 1` horizontals at the even split. Colour
## and the dash cadence are the reference's own -- `rgba(255,210,60,0.6)`, dash
## `max(3, GW/120)` -- with `GW` reading as the drawn width here, since this
## overlay is measured in screen-space pixels and the reference's was measured
## in grid cells at 1:1.
func _draw_export_tile_grid() -> void:
	var r := _map_display_rect()
	if r.size.x <= 0.0 or r.size.y <= 0.0:
		return
	var col := Color(1.0, 0.824, 0.235, 0.6)
	var lw := maxf(1.0, r.size.x / 640.0)
	var dash := maxf(3.0, r.size.x / 120.0)
	_dashed_rect(r, col, lw, dash)
	for c in range(1, maxi(1, _export_grid_cols)):
		var x := r.position.x + roundf(r.size.x * float(c) / float(_export_grid_cols))
		_dashed_line(Vector2(x, r.position.y), Vector2(x, r.end.y), col, lw, dash)
	for rw in range(1, maxi(1, _export_grid_rows)):
		var y := r.position.y + roundf(r.size.y * float(rw) / float(_export_grid_rows))
		_dashed_line(Vector2(r.position.x, y), Vector2(r.end.x, y), col, lw, dash)

## Godot's `draw_line` has no dash pattern, so the dashes are drawn. Kept
## private and used only by the overlay above; `draw_dashed_line` exists in
## Godot 4.7 but takes an *aligned* dash length that snaps the last segment,
## which visibly shortens one edge of a rect at these lengths.
func _dashed_line(a: Vector2, b: Vector2, col: Color, width: float, dash: float) -> void:
	var span := a.distance_to(b)
	if span <= 0.0 or dash <= 0.0:
		return
	var dir := (b - a) / span
	var t := 0.0
	while t < span:
		var seg := minf(dash, span - t)
		_export_grid_layer.draw_line(a + dir * t, a + dir * (t + seg), col, width)
		t += dash * 2.0

## Draw a dashed rectangle outline on `_export_grid_layer` as four `_dashed_line()` edges.
## Drawing-only; must be called from that layer's draw callback.
func _dashed_rect(r: Rect2, col: Color, width: float, dash: float) -> void:
	_dashed_line(r.position, Vector2(r.end.x, r.position.y), col, width, dash)
	_dashed_line(Vector2(r.end.x, r.position.y), r.end, col, width, dash)
	_dashed_line(r.end, Vector2(r.position.x, r.end.y), col, width, dash)
	_dashed_line(Vector2(r.position.x, r.end.y), r.position, col, width, dash)

## The chunk-debug overlay's draw callback: per live tile, an optional hashed tint (`colors`), grid
## edge plus faint child-quadrant guides in the level colour (`grid`) and a three-line label of
## level, parent and atlas coverage (`labels`, skipped when the tile is under about eight glyphs
## wide). Reads `_lod_tiles` only; must never create or free tiles.
func _draw_lod_debug() -> void:
	if _lod_tiles.is_empty():
		return
	var font := ThemeDB.fallback_font
	var fs := maxi(9, int(round(float(_lod_debug_layer.size.x) / 110.0)))
	var lh := float(fs) * 1.25
	var lw := maxf(1.5, float(_lod_debug_layer.size.x) / 360.0)
	## The atlas-coverage label asks `WorldGen` (`atlas_is_covered`), so it is omitted while a
	## worker holds the engine; `_resume_after_engine_busy()` redraws the overlay afterwards.
	var engine_free := _engine_readable()

	for key in _lod_tiles.keys():
		var sprite := _lod_tiles[key] as Sprite2D
		if sprite == null or not is_instance_valid(sprite):
			continue
		## The chunk address from the sprite itself rather than from parsing
		## the key, so the overlay never depends on the key's spelling.
		var lod_idx: Vector3i = sprite.get_meta("lod_idx", Vector3i(-1, 0, 0))
		if lod_idx.x < 0:
			continue
		var z := lod_idx.x
		var col := lod_idx.y
		var row := lod_idx.z
		var r := _lod_sprite_rect(sprite)
		var lc: Color = LOD_LEVEL_COLS[z % LOD_LEVEL_COLS.size()]

		if _lod_dbg_colors:
			var c := _chunk_hue(z, col, row)
			c.a = 0.32
			_lod_debug_layer.draw_rect(r, c, true)

		if _lod_dbg_grid:
			## Faint child-quadrant guides first -- the next level's split, so
			## the tiling still reads when one chunk fills the whole view.
			var faint := lc
			faint.a = 0.30
			var mid := r.position + r.size * 0.5
			_lod_debug_layer.draw_line(
				Vector2(mid.x, r.position.y), Vector2(mid.x, r.end.y), faint, maxf(1.0, lw * 0.5))
			_lod_debug_layer.draw_line(
				Vector2(r.position.x, mid.y), Vector2(r.end.x, mid.y), faint, maxf(1.0, lw * 0.5))
			var edge := lc
			edge.a = 0.95
			_lod_debug_layer.draw_rect(r, edge, false, lw)

		## The reference's own legibility gate: a chunk narrower than about
		## eight glyphs gets no label rather than an unreadable smear.
		if _lod_dbg_labels and engine_free and r.size.x > float(fs) * 7.0:
			## Store coverage, not provenance: the tile drawn under this
			## label was synthesized either way (see the header note).
			var in_atlas := _bridge.atlas_is_covered(z, col, row)
			var state_txt := "in atlas" if in_atlas else "not in atlas"
			var state_col := CHUNK_COL_IN_ATLAS if in_atlas else CHUNK_COL_NOT_IN_ATLAS
			var box := Rect2(r.position + Vector2(2, 2), Vector2(float(fs) * 8.5, lh * 3.0 + 6.0))
			_lod_debug_layer.draw_rect(box, Color(0.031, 0.039, 0.063, 0.62), true)
			var tp := r.position + Vector2(5, 5 + float(fs))
			_lod_debug_layer.draw_string(font, tp,
				"LOD%d %d,%d" % [z, col, row], HORIZONTAL_ALIGNMENT_LEFT, -1, fs, Color8(221, 255, 238))
			var par := "root" if z <= 0 else "par %d,%d" % [col >> 1, row >> 1]
			_lod_debug_layer.draw_string(font, tp + Vector2(0, lh),
				par, HORIZONTAL_ALIGNMENT_LEFT, -1, fs, Color8(153, 187, 221))
			_lod_debug_layer.draw_string(font, tp + Vector2(0, lh * 2.0),
				state_txt, HORIZONTAL_ALIGNMENT_LEFT, -1, fs, state_col)
