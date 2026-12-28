extends Control
## No `class_name`, deliberately: `viewport_host.gd` preloads this file as
## `View3DScene`, so it works in a tree whose `.godot` class cache predates 3D-1.

## **The 3D view mode** (`3D_VIEWPORT_SCOPE.md` §5, milestones 3D-1 and 3D-2).
##
## What it is: the viewport mode `Window ▸ 3D view` and MAP's "2D / 3D" button
## switch to (§3.14; the navpad's own 3D pill left the row in MS-5). A `SubViewport` holding a `Camera3D` over an empty
## world, plus a status card that says which 3D tier this device runs and why,
## with the numbers the capability gate (`view3d_gate.gd`) measured (§4.3).
## 3D-1 built it before any terrain, so "3D unavailable, here is why" worked
## first (research §D, Milestone 0). **3D-2 draws the Basic tier's terrain**
## (`view3d_terrain.gd`: one displaced patch over tiles at the camera's level,
## draped with the 2D picture, unlit) under an orbit or top-down camera
## (`view3d_camera.gd`), wherever the tier is Basic. **3D-3 draws Standard and
## Full as a quadtree** (`view3d_quadtree.gd`: the pyramid's tiles from the LOD
## worker, one patch instance per node, the `L_3d` level choice, skirts, frustum
## culling, prefetch and a node-level debug view), at the tier's patch size.
## **3D-4 lights it**: the drape keeps the map's own shading at the map's sun,
## and the card's LIGHT row (the phone's MAP sheet) turns the sun, relighting
## the drape (`view3d_quadtree.gdshader`'s header says how, and why not a
## second shade over the baked one); Basic stays map-shaded (§3.4).
##
## Input (§3.9): on a mouse, left or middle drag pans, right drag orbits and
## tilts, the wheel zooms about the pivot. On touch, one finger pans, two
## fingers pinch to zoom, twist to turn and move up or down together to tilt
## (the 2D map's one-finger pan, Ruling EE). The map's − | + and ⌖ drive this
## camera through `ViewportHost.zoom_step()` and `reset_view()` (Ruling EB
## item 4).
##
## Why it covers the map rather than replacing it: in 3D-1 nothing 3D reads
## the 2D map, so the 2D view is left exactly as it was underneath, and leaving
## 3D shows it again. Since 3D-3 the 2D view's deep-zoom tiles are parked
## while 3D shows (§3.12, `ViewportHost.set_3d()`), so 3D's layers replace
## them rather than adding to them, and leaving 3D rebuilds the same picture.
##
## What it must never do:
## - **Change anything 2D draws.** It is created only on first entry
##   (`ViewportHost.set_3d()`), so a session that never opens 3D never builds
##   this node; and while it is shown it takes the pointer (`MOUSE_FILTER_STOP`)
##   so no 2D tool receives a click meant for the 3D view.
## - **Run the gate during a generate or without being visible.** The gate draws
##   into this node's own `SubViewport`, which must be on screen to be timed.
## - **Raise a tier on its own.** A tier above the measured one is only ever the
##   user's choice through `Force tier…`, behind a warning (§4.4).

## The gate, preloaded rather than reached by its `class_name` (see
## `menus.gd`'s `View3DGate` constant for why).
const View3DGate := preload("res://shell/view3d_gate.gd")
## 3D-2's camera state and terrain, preloaded for the same reason.
const View3DCamera := preload("res://shell/view3d_camera.gd")
const View3DTerrain := preload("res://shell/view3d_terrain.gd")
## 3D-3's quadtree terrain for Standard and Full, preloaded for the same reason.
const View3DQuadtree := preload("res://shell/view3d_quadtree.gd")
## 3D-5's ray-terrain picker (Standard and Full), preloaded for the same reason.
const View3DPick := preload("res://shell/view3d_pick.gd")
## 3D-5's leftover: the Basic tier's picker (`view3d_pick_basic.gd`), preloaded for the same reason.
const View3DPickBasic := preload("res://shell/view3d_pick_basic.gd")

## The user asked to go back to the 2D map (the card's own button).
signal exit_requested()
## The tier, the forced tier or the disclosure changed (a test finished, a
## force was applied or dropped). Menus and the navpad re-read their text here.
signal state_changed()
## 3D-5: a click on the terrain (a left press and release that travelled less than `CLICK_SLOP_PX`, or a touch tap), as the
## map cell it landed on: the same `(gx, gy)` `map_overlay.gd`'s `map_clicked` carries (cell `s` is centred at `s + 0.5`),
## so the armed tool's click handler needs no 3D knowledge. `ViewportHost` re-emits it as its own `map_clicked`.
signal map_clicked(gx: float, gy: float)
## 3D-5: the context gesture (a right click, a touch hold, the keyboard's Menu key) on the terrain, as the raw request
## `{gx, gy, screen_pos, anchor, source, ppc}` that `ViewportHost` completes with the engine's picks and hands to the
## context broker, which opens the same card the 2D map does.
signal context_asked(req: Dictionary)
## 3D-5's leftover, the hover read-out: the mouse rests over the terrain at map cell `(gx, gy)` (`valid`), or left it
## (`valid` false). Emitted at most once a frame, after the frame's pose, from a pick under the pointer. `ViewportHost`
## routes it to its own `cursor_sampled` path (the bottom-right coordinate read-out and the dock's Sample section), the
## 2D map's hover. Never from a finger: a touch has no hover.
signal hovered(gx: float, gy: float, valid: bool)

## **Ruling CT (owner, 2026-10-19):** the 3D view's vertical exaggeration
## defaults to true scale, 1.0x, not 2D's relief default of the time, 3.4x, which draws
## needles (`3D_VIEWPORT_SCOPE.md` §8.3, captures 07-08). 3D-2's mesh opens at
## `DccSettings.view3d_exaggeration()`, which is this value until the user sets
## one (Ruling EB item 5); the live slider that sets it is its own backlog row.
const VERTICAL_EXAGGERATION_DEFAULT := 1.0
## Orbit rate for a right-button drag or a two-finger vertical drag, in degrees
## per physical pixel. A labelled judgement: a drag across a 1 600-px desktop
## view turns the camera 400 degrees, a phone-width drag about 270.
const ORBIT_DEG_PER_PX := 0.25
## The HEIGHT row's range and step: Ruling EB item 6 (*"Up to 4×"*), from Ruling
## CT's true-scale floor (below 1x would flatten real relief, so it is not
## offered), in the 0.25 steps of the slider's design (§7 Q4).
const HEIGHT_MIN := 1.0
const HEIGHT_MAX := 4.0
const HEIGHT_STEP := 0.25
## 3D-4's LIGHT row: the sun's azimuth in degrees, 0..360 in steps of 5, as the
## reference's own `#v3dLightAz` (`DCC_SHELL_SPEC.md` §2.5 "light"; v2.71's
## `<input type="range" id="v3dLightAz" min="0" max="360" step="5">`).
const LIGHT_MIN := 0.0
const LIGHT_MAX := 360.0
const LIGHT_STEP := 5.0
## A press that travels less than this many physical px by its release is a click, not a drag (labelled judgement:
## `map_overlay.gd`'s own `_RMB_CLICK_SLOP`, 8 px, so the card opens on the same hand-tremor the 2D map forgives).
const CLICK_SLOP_PX := 8.0
## A touch that travels farther than this before it lifts is a pan, not a tap or a hold: `MapOverlay.TOUCH_SLOP`,
## the 2D map's slop (28 px), which the host's one-finger pan test uses too.
const TOUCH_SLOP_PX := 28.0
## The touch hold's length, as the 2D map's (`map_overlay.gd`'s `_TOUCH_HOLD_MS` 500 on a tablet and
## `_PHONE_TOUCH_HOLD_MS` 480 on a phone); a labelled copy because those are private there.
const HOLD_MS_TABLET := 500
const HOLD_MS_PHONE := 480

## Card geometry in dp (multiplied by `_unit` on touch). Labelled judgements
## read off the shell's own floating chips: a 12 dp inset (`NAVPAD_EDGE`'s
## figure) and a card no wider than 460 dp so a sentence stays readable.
const CARD_INSET := 12
const CARD_MAX_W := 460
const CARD_PAD := 12
const CARD_GAP := 8
## The smallest SubViewport side the gate will time (labelled judgement): any
## real map area is hundreds of pixels; below this the layout has not run and
## a timing would not describe what the user sees.
const MIN_PROBE_PX := 64

## **3D-4 (a): the atmosphere** (`3D_VIEWPORT_SCOPE.md` §5 "3D-4": "`WorldEnvironment` fog"). Depth fog, so distant
## ground fades toward a sky haze (aerial perspective) and an oblique view has a horizon instead of a hard edge
## against the card background. Every figure is a labelled judgement, read off frames at x4, x16 and x64
## (`_view3d_light_probe.gd` leg F): the fog starts at `FOG_BEGIN` times the camera's distance to its pivot, so the
## ground the user is looking at (the pivot and everything nearer) is never touched, and is full at `FOG_END` times
## it; `FOG_MAX` caps it, so far relief still reads through the haze; `FOG_CURVE` 1 is Godot's plain smoothstep ramp.
## (A first cut, 1.5 / 10 / curve 1.6, hazed the sky and almost none of the ground: at x16 the world's far edge is
## about 3 x the pivot distance, where it gave under 2 %; a second, 1.2 / 6, moved x4's far edge 5 %.)
## Scaling with the pivot distance rather than in fixed kilometres keeps the same look at every zoom: a fixed
## visibility would hide a continent's far side at x1 and do nothing at x64.
## Never in the top-down view (`_vcam.ortho`), which bar B1 compares with the 2D map pixel for pixel, and never in a
## debug mode (`View3DQuadtree.debug_levels`), whose pixels are data (3D-5's picking truth, B7's factor). The haze is a
## pale blue-grey near a clear sky's horizon, and the perspective background takes it too, so the far edge of the
## world meets sky rather than the panel colour.
const FOG_HAZE := Color(0.74, 0.80, 0.87)
const FOG_BEGIN := 1.0
const FOG_END := 4.0
const FOG_MAX := 0.6
const FOG_CURVE := 1.0

var _box: SubViewportContainer
var _sv: SubViewport
## The 3D world's environment (background and 3D-4's fog, `_sync_fog`).
var _env: Environment
## §2.5's 3D detail (`DccSettings.view3d_detail`), applied when the quadtree binds; `set_detail` changes it live.
var _detail := DccSettings.VIEW3D_DETAIL_DEFAULT
## 3D-4 (a)'s test seam: false keeps the fog off whatever the camera does (the acceptance probe's control frame).
var fog_allowed := true
var _cam: Camera3D
var _gate: View3DGate
var _card: PanelContainer
var _title: Label
var _status: Label
var _info: Label
var _back_btn: Button
var _retest_btn: Button
var _force_btn: Button
## 3D-2: switches between Orbit and Top-down (§3.9's two modes of this milestone).
var _mode_btn: Button
## 3D-8: "Screenshot…" (`_ask_screenshot`).
var _shot_btn: Button
## 3D-8: true while `screenshot_3d` renders (camera input is ignored and the button is disabled), and the factor the
## terrain's level choice is scaled by meanwhile (the shot's pixels are `_shot_scale` times the view's, so the levels
## must be the ones a view that many times larger would draw: zoom gains detail in a screenshot too).
var _shooting := false
var _shot_scale := 1.0
## The HEIGHT row (`_build_height_row()`); all null on the phone.
var _height_box: VBoxContainer
var _height_slider: HSlider
var _height_value: Label
## 3D-4's LIGHT row (`_build_light_row()`); all null on the phone.
var _light_box: VBoxContainer
var _light_slider: HSlider
var _light_value: Label
var _light_note: Label
var _light_map_btn: Button
var _force_menu: PopupMenu
## The open force warning, if any (kept so the acceptance probe can answer it).
var _warn: ConfirmationDialog
## Device-pixel multiplier for every dp figure here: the SAME scale
## `ViewportHost._apply_touch_scale()` gave the navpad (`set_frame()`), so the
## card and the pills agree on every composition. A first cut read
## `DccTheme.phone_scale()` on any touch device and drew 110 px buttons on a
## tablet composition whose navpad runs at 1.0 (`_view3d_probe.gd`, 1080 x 2340
## `--force-touch`, which composes as tablet).
var _unit := 1.0
## The host's safe insets (`ViewportHost._safe_insets`): on the phone the map
## runs edge to edge behind the app bar and the bottom sheet, and a card placed
## at a bare 12 px sat under the app bar in the first phone capture.
var _insets := {"left": 0.0, "top": 0.0, "right": 0.0, "bottom": 0.0}
## True while the gate is rendering; every button is disabled meanwhile.
var _busy := false
## The last forced-tier drop message (§4.4), shown before the disclosure until
## the next test or force replaces it. Not persisted: it describes this
## session's failure, not the device.
var _note := ""

## 3D-2: the camera state and the terrain node (the node is null until `_ready()`).
var _vcam: View3DCamera = View3DCamera.new()
var _terrain: View3DTerrain
## 3D-3: the Standard and Full tiers' quadtree (null until such a tier draws).
var _quad: View3DQuadtree = null
## The "Tile levels" toggle on the card (the node-level debug view), shown on
## Standard and Full only.
var _levels_btn: Button
## Whether `_quad` has been bound to the engine for its tier.
var _quad_bound := false
## The engine, bound by `ViewportHost.ensure_view3d()`: the `EngineBridge`, a
## `Callable() -> bool` false while a generate holds `WorldGen`, and a
## `Callable() -> Texture2D` answering the 2D base map texture.
var _bridge: Object = null
var _readable := Callable()
var _base_tex := Callable()
## The 2D view to open on (`ViewportHost.view_for_3d()`): `{centre: Vector2
## (cells), px_per_cell: float}`, or `{}` when 2D had no world on screen.
var _entry := {}
## True when the camera must be placed on the next frame that has a world: at
## `_entry` (tilting) after an entry, or framing the world after a new one.
var _place_pending := false
var _frame_world_pending := false
## Set by `world_changed()`: on the next bind, frame the world if its grid
## differs from the one the camera was set for (`_vcam.has_world()`).
var _rebind_check_grid := false
## Touch points by index (physical pixels) and the two-finger gesture's last
## distance, angle and centroid.
var _touches := {}
var _pinch := {}
## The last platform pinch and two-finger drag applied, `[process frame, position, factor or delta]`: the repeat guard
## for Godot 4.7.2's double delivery of a gesture (see the `InputEventMagnifyGesture` arm of `_gui_input`).
var _last_magnify_sig := []
var _last_pan_sig := []
## True once a two-finger `InputEventScreenDrag` has moved `_two_finger()` in the current touch, false when fewer than
## two fingers are down. It, not the number of fingers held, is what stops a platform gesture applying on top of the
## raw pair: Android delivers both fingers' `InputEventScreenTouch` presses (`ACTION_DOWN`, `ACTION_POINTER_DOWN`) and
## then, while its scale detector has the pair, only `InputEventMagnifyGesture` / `InputEventPanGesture`, no drags. The
## 2026-12-14 guard `_touches.size() < 2` therefore dropped every gesture on the phone (6T glass re-check, 2026-12-15,
## `device-6t-2026-12-15/README.md`: the spread left 3D unchanged and zoomed 2D, whose `_input` has no such guard).
var _raw_pair := false
## The mouse drag in progress: the button held, or 0.
var _drag_button := 0
## 3D-5's click state. A mouse press is a click (or, on the right button, a context request) only if it travelled less
## than `CLICK_SLOP_PX` physical px by its release; a one-finger touch is a tap if it did the same in under the hold time,
## and a hold if it stayed put for `hold_ms()`. `_press_local` is the press in this control's own space.
var _press_local := Vector2.ZERO
var _press_travel := 0.0
var _tap_ok := false
var _tap_ms := 0
var _hold: Timer = null
## The pointer's last place in this control's space (a keyboard-opened card goes there), and whether it was ever seen.
var _pointer := Vector2.ZERO
var _pointer_seen := false
## A hover pick is owed: the mouse moved with no button held, or the wheel zoomed under it (`_hover_step`).
var _hover_due := false
## Whether the last hover emitted a cell (so leaving the terrain emits one `valid` false, not one a frame).
var _hover_on := false
## 3D-5: the picker for the quadtree tiers, made with the quadtree.
var _picker: View3DPick = null
var _picker_q: Object = null
## The Basic tier's picker (made on the first Basic pick).
var _bpicker: View3DPickBasic = null
## The measure marks' layer: a child control above the terrain that draws `_marks_source`'s cells projected onto it.
var _marks: Control = null
## The waiting list's ring, a layer of its own as `ToolOverlay.ring_layer` is.
var ring_layer := Control.new()
var _marks_source := Callable()
var _marks_drawn := false
## The camera's height above the drawn ground at the last frame, and how many
## clamp steps the last frame took: the acceptance probe's B4 readings.
var last_hag := 0.0
var last_clamp_steps := 0
## Builds the 3D view: a full-rect container with its own SubViewport and World3D (so nothing else in the main viewport
## can meet it), a background colour environment, a camera at the origin looking straight down (the view starts top-down
## at the 2D view, §3.9; the world moves under the camera, §3.11), the terrain node, the capability gate and the status
## card. It fits the physical size once now and on every resize.
func _ready() -> void:
	## `..._and_offsets_`, not `set_anchors_preset()`: this node is added to an
	## already-laid-out `ViewportHost`, and anchors alone left it at 0 x 0 with
	## its `SubViewport` at 2 x 2 (measured by `_view3d_probe.gd`'s first run,
	## whose gate then timed a 2 x 2 frame).
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP

	_box = SubViewportContainer.new()
	_box.stretch = true
	_box.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_box)
	resized.connect(_fit_physical)
	get_viewport().size_changed.connect(_fit_physical)
	## Once now as well: this node is laid out before `_ready()` connects, so neither signal fires for the
	## size it already has (measured: without this call a 692 x 1268 px view kept a 346 x 634 SubViewport).
	_fit_physical.call_deferred()
	_sv = SubViewport.new()
	## Its own World3D, so nothing 3D this mode adds can meet any other 3D
	## content a probe or a later milestone puts in the main viewport.
	_sv.own_world_3d = true
	_sv.render_target_update_mode = SubViewport.UPDATE_WHEN_VISIBLE
	_box.add_child(_sv)
	var env := WorldEnvironment.new()
	env.environment = Environment.new()
	env.environment.background_mode = Environment.BG_COLOR
	env.environment.background_color = DccTheme.c("bg")
	## 3D-4 (a): the atmosphere, depth fog toward a haze colour (`_sync_fog` sets it per frame; off until then).
	env.environment.fog_mode = Environment.FOG_MODE_DEPTH
	env.environment.fog_light_color = FOG_HAZE
	env.environment.fog_light_energy = 1.0
	env.environment.fog_sun_scatter = 0.0
	env.environment.fog_density = FOG_MAX
	env.environment.fog_depth_curve = FOG_CURVE
	env.environment.fog_enabled = false
	_env = env.environment
	_sv.add_child(env)
	## Camera-relative from the start (§3.11): the camera stays at the origin
	## and the world will move under it. Top-down, because entering 3D starts
	## top-down at the 2D view (§3.9, owner question Q9's default).
	_cam = Camera3D.new()
	_cam.rotation = Vector3(-PI * 0.5, 0.0, 0.0)
	_cam.fov = View3DCamera.FOV_DEG
	_cam.keep_aspect = Camera3D.KEEP_HEIGHT
	_sv.add_child(_cam)
	_cam.current = true
	_terrain = View3DTerrain.new()
	_sv.add_child(_terrain)
	_vcam.min_span_m = ViewportHost.ZOOM_TARGET_SPAN_KM * 1000.0
	_terrain.set_exaggeration(DccSettings.view3d_exaggeration(VERTICAL_EXAGGERATION_DEFAULT))
	_detail = DccSettings.view3d_detail()

	_gate = View3DGate.new()
	add_child(_gate)
	## 3D-5: the measure marks' layer (above the terrain, below the card) and the touch hold's timer.
	_marks = Control.new()
	_marks.name = "Marks"
	_marks.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_marks.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_marks.draw.connect(_draw_marks)
	add_child(_marks)
	ring_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ring_layer.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	ring_layer.draw.connect(_draw_place_ring)
	_marks.add_child(ring_layer)
	_marks.draw.connect(ring_layer.queue_redraw)
	_hold = Timer.new()
	_hold.one_shot = true
	_hold.timeout.connect(_on_hold)
	add_child(_hold)
	_build_card()
	_refresh()

## The status card was laid out or moved, so `card_rect()` answers anew. Before the card's first layout its rect is not the
## card's (a wrapped label reports its height for no width), so whoever asked then must ask again (the waiting list).
signal card_rect_changed

## The status card: title, the tier disclosure, the terrain line
## (`_terrain_line()`) and four actions. Built once; `_refresh()` rewrites its text.
func _build_card() -> void:
	_card = PanelContainer.new()
	var sb := DccTheme.panel("panel")
	sb.set_corner_radius_all(int(8 * _unit))
	sb.set_border_width_all(1)
	sb.border_color = DccTheme.c("line")
	sb.content_margin_left = CARD_PAD * _unit
	sb.content_margin_right = CARD_PAD * _unit
	sb.content_margin_top = CARD_PAD * _unit
	sb.content_margin_bottom = CARD_PAD * _unit
	_card.add_theme_stylebox_override("panel", sb)
	_card.mouse_filter = Control.MOUSE_FILTER_STOP
	_card.item_rect_changed.connect(card_rect_changed.emit)
	add_child(_card)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", int(CARD_GAP * _unit))
	_card.add_child(col)
	_title = DccTheme.mono_label("3D VIEW", "text_dim", _fs(DccTheme.FS_SMALL), 2)
	col.add_child(_title)
	_status = DccTheme.label("", "text", _fs(DccTheme.FS_BODY))
	_status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	col.add_child(_status)
	_info = DccTheme.label("", "text_dim", _fs(DccTheme.FS_SMALL))
	_info.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	col.add_child(_info)
	_build_height_row(col)
	_build_light_row(col)
	var row := HFlowContainer.new()
	row.add_theme_constant_override("h_separation", int(CARD_GAP * _unit))
	row.add_theme_constant_override("v_separation", int(CARD_GAP * _unit))
	col.add_child(row)
	_back_btn = _button(row, "Back to 2D", func(): exit_requested.emit(), true)
	_mode_btn = _button(row, "Top-down", func(): set_top_down(not is_top_down()))
	## 3D-8: the 3D screenshot (`screenshot_3d`), saved where the user picks.
	_shot_btn = _button(row, "Screenshot…", _ask_screenshot)
	_levels_btn = _button(row, "Tile levels", func(): set_debug_levels(1 if _quad == null or _quad.debug_levels == 0 else 0))
	_levels_btn.toggle_mode = true
	_retest_btn = _button(row, "Re-test 3D", retest)
	_force_btn = _button(row, "Force tier…", _open_force_menu)
	_force_menu = PopupMenu.new()
	_force_menu.add_radio_check_item("Automatic (as measured)", 100)
	for t in View3DGate.TIER_NAMES.size():
		_force_menu.add_radio_check_item(View3DGate.TIER_NAMES[t], t)
	_force_menu.id_pressed.connect(func(id: int): request_force(-1 if id == 100 else id))
	if DccTheme.is_touch():
		_force_menu.add_theme_font_size_override("font_size", _fs(DccTheme.FS_MENU_ITEM))
	add_child(_force_menu)
	resized.connect(_place_card)
	_place_card()

## **The HEIGHT row** (`3D_VIEWPORT_SCOPE.md` §7 Q4, the slider's design;
## Rulings CT and EB items 5 and 6): between the info line and the actions, on
## the PC and the tablet. 1x to 4x in steps of 0.25, opening at the remembered
## value; dragging rescales the drawn mesh live (a shader uniform, §3.1) and
## writes `Preferences ▸ Graphics ▸ 3D viewport defaults ▸ relief exaggeration`
## as it moves, so the last value is the next session's default. Never the
## world, its save or `WorldState`. **Not on the phone's card**: its home there is
## the MAP sheet's "3D height" section (`dcc_shell.gd::_rebuild_phone_map_body()`),
## which writes through `set_height()` below; the card stays small.
## Touch: 44 dp tall, as every touch target.
func _build_height_row(col: VBoxContainer) -> void:
	if DccTheme.is_phone():
		_height_box = null
		return
	_height_box = VBoxContainer.new()
	_height_box.add_theme_constant_override("separation", int(4 * _unit))
	col.add_child(_height_box)
	var head := HBoxContainer.new()
	_height_box.add_child(head)
	head.add_child(DccTheme.mono_label("HEIGHT · 1× IS TRUE SCALE", "text_dim", _fs(DccTheme.FS_SMALL), 1))
	head.add_child(DccTheme.spacer())
	_height_value = DccTheme.mono_label("", "text", _fs(DccTheme.FS_SMALL), 0)
	head.add_child(_height_value)
	_height_slider = HSlider.new()
	_height_slider.min_value = HEIGHT_MIN
	_height_slider.max_value = HEIGHT_MAX
	_height_slider.step = HEIGHT_STEP
	_height_slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_height_slider.focus_mode = Control.FOCUS_NONE
	_height_slider.custom_minimum_size.y = maxf(14.0, 44.0 * _unit) if DccTheme.is_touch() else 14.0
	DccWidgets._style_slider(_height_slider)
	var x := _terrain.exaggeration() if _terrain != null else DccSettings.view3d_exaggeration(VERTICAL_EXAGGERATION_DEFAULT)
	_height_slider.set_value_no_signal(x)
	_height_value.text = "×%.2f" % x
	_height_slider.value_changed.connect(set_height)
	_height_box.add_child(_height_slider)
	var note := DccTheme.label("Remembered in Preferences ▸ 3D height for the next session · never saved with the world", "text_dim", _fs(DccTheme.FS_SMALL))
	note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_height_box.add_child(note)

## Sets the drawn vertical scale and remembers it (the HEIGHT row's handler;
## also the acceptance probe's seam). Clamped to the row's range.
func set_height(v: float) -> void:
	var x := clampf(v, HEIGHT_MIN, HEIGHT_MAX)
	if _terrain != null:
		_terrain.set_exaggeration(x)
	if _quad != null:
		_quad.set_exaggeration(x)
	DccSettings.set_view3d_exaggeration(x)
	if _height_value != null:
		_height_value.text = "×%.2f" % x
	if _height_slider != null and not is_equal_approx(_height_slider.value, x):
		_height_slider.set_value_no_signal(x)
	_refresh()

## **3D-4's LIGHT row** (`DCC_SHELL_SPEC.md` §2.5, "3D viewport defaults ▸
## light"; `3D_VIEWPORT_SCOPE.md` §3.4): under HEIGHT on the PC and the tablet,
## the 3D sun's azimuth, 0..360 in steps of 5. It opens at the map's own sun
## (the look's `sun_az_deg`, the light the 2D tiles were shaded with), where the
## drape is the 2D picture (its snow kept below white, the shader's snow shoulder); moving it relights the drape for the new
## azimuth (`View3DQuadtree.set_light_az`) and remembers it per install
## (`DccSettings.set_view3d_light_az`); "Map sun" forgets it, so the 3D sun
## follows the map again. Standard and Full only: Basic draws the map's own
## shading (§3.4), and the row says so rather than moving nothing. Never the
## world, its save or the look. **Not on the phone's card**: its home there is
## the MAP sheet's 3D section (`dcc_shell.gd`), through `set_light_az()`.
func _build_light_row(col: VBoxContainer) -> void:
	if DccTheme.is_phone():
		_light_box = null
		return
	_light_box = VBoxContainer.new()
	_light_box.add_theme_constant_override("separation", int(4 * _unit))
	col.add_child(_light_box)
	var head := HBoxContainer.new()
	_light_box.add_child(head)
	head.add_child(DccTheme.mono_label("LIGHT · SUN AZIMUTH", "text_dim", _fs(DccTheme.FS_SMALL), 1))
	head.add_child(DccTheme.spacer())
	_light_value = DccTheme.mono_label("", "text", _fs(DccTheme.FS_SMALL), 0)
	head.add_child(_light_value)
	var line := HBoxContainer.new()
	line.add_theme_constant_override("separation", int(CARD_GAP * _unit))
	_light_box.add_child(line)
	_light_slider = HSlider.new()
	_light_slider.min_value = LIGHT_MIN
	_light_slider.max_value = LIGHT_MAX
	_light_slider.step = LIGHT_STEP
	_light_slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_light_slider.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_light_slider.focus_mode = Control.FOCUS_NONE
	_light_slider.custom_minimum_size.y = maxf(14.0, 44.0 * _unit) if DccTheme.is_touch() else 14.0
	DccWidgets._style_slider(_light_slider)
	_light_slider.value_changed.connect(set_light_az)
	line.add_child(_light_slider)
	_light_map_btn = _button(line, "Map sun", follow_map_light)
	_light_note = DccTheme.label("", "text_dim", _fs(DccTheme.FS_SMALL))
	_light_note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_light_box.add_child(_light_note)
	_sync_light_row()

## Sets the 3D sun's azimuth and remembers it (the LIGHT row's handler and the phone's; the probe's seam too).
func set_light_az(v: float) -> void:
	var az := fposmod(v, 360.0)
	DccSettings.set_view3d_light_az(az)
	if _quad != null:
		_quad.set_light_az(az)
	_sync_light_row()

## The LIGHT row's "Map sun": forgets the stored azimuth, so the 3D sun is the map's and the drape the 2D picture.
func follow_map_light() -> void:
	DccSettings.clear_view3d_light_az()
	if _quad != null:
		_quad.follow_map_light()
	_sync_light_row()

## The 3D sun's azimuth now: the quadtree's (the stored one, else the map's) once it knows the map's sun; else the
## stored one, else the reference's default 315 (`DCC_SHELL_SPEC.md` §2.5, the look's own default sun azimuth too).
func current_light_az() -> float:
	if _quad != null and _quad.map_sun_known():
		return _quad.light_az()
	return DccSettings.view3d_light_az(315.0)

## Whether the drape is relit now (a 3D sun that is not the map's), for the card and the probe.
func light_relit() -> bool:
	return _quad != null and _quad.relit()

## Re-seeds the LIGHT row from the state (no signal, so it does not echo into `set_light_az()`).
func _sync_light_row() -> void:
	if _light_box == null:
		return
	var az := current_light_az()
	if not is_equal_approx(_light_slider.value, az):
		_light_slider.set_value_no_signal(az)
	_light_value.text = "%d°" % int(round(az))
	var quad := uses_quadtree()
	_light_slider.editable = quad and not _busy
	_light_map_btn.disabled = not quad or _busy or not DccSettings.has_view3d_light_az()
	if not quad:
		_light_note.text = "Basic draws the map's own shading; the light turns in Standard and Full."
	elif _quad != null and _quad.map_sun_known():
		_light_note.text = ("Map sun %d° · relit for %d°" % [int(round(_quad.map_sun_az())), int(round(az))]) if _quad.relit() \
			else "The map's own sun (%d°): the 3D drape is the 2D picture." % int(round(_quad.map_sun_az()))
	else:
		_light_note.text = "Remembered for the next session · never saved with the world"

## The drawn vertical scale now (the terrain's when it exists, else the remembered default): what the phone's MAP
## HEIGHT slider seeds from, so it and the PC/tablet row read one value.
func current_height() -> float:
	return _terrain.exaggeration() if _terrain != null else DccSettings.view3d_exaggeration(VERTICAL_EXAGGERATION_DEFAULT)

## A dp font size in device pixels.
func _fs(dp: int) -> int:
	return int(round(dp * _unit))

## One card button: `DccWidgets.action()`'s look, floored on BOTH axes to the
## touch target on touch devices at the call site, because this node is built
## after the shell's own fitters ran (`MISTAKES.md`, "Floor a control that a
## rebuild creates").
func _button(parent: Control, text: String, cb: Callable, primary := false) -> Button:
	var b := DccWidgets.action(parent, text, cb, primary)
	if DccTheme.is_touch():
		var hit := maxi(DccTheme.PHONE_TAP_MIN, int(round(44.0 * _unit)))
		b.add_theme_font_size_override("font_size", _fs(DccTheme.FS_BODY))
		b.custom_minimum_size = Vector2(hit, hit)
	return b

## The host's safe insets and touch scale (`ViewportHost.set_safe_insets()`
## and `ensure_view3d()` call this). A scale change after the card exists
## rebuilds the card, since its fonts and floors are baked from `_unit`.
func set_frame(insets: Dictionary, unit: float) -> void:
	_insets = insets.duplicate()
	var u := maxf(1.0, unit)
	if not is_equal_approx(u, _unit):
		_unit = u
		if _card != null:
			_card.queue_free()
			_card = null
			_build_card()
			_refresh()
	_place_card()

## Top-left inside the host's safe insets, as wide as the content allows up
## to `CARD_MAX_W`.
func _place_card() -> void:
	if _card == null:
		return
	var inset := CARD_INSET * _unit
	var l := maxf(float(_insets.get("left", 0.0)), inset)
	var t := maxf(float(_insets.get("top", 0.0)), inset)
	var r := maxf(float(_insets.get("right", 0.0)), inset)
	var w := minf(CARD_MAX_W * _unit, maxf(size.x - l - r, 0.0))
	_card.position = Vector2(l, t)
	_card.custom_minimum_size.x = w
	_card.size = Vector2(w, 0.0)
	_card.reset_size()

# -- state --------------------------------------------------------------------

## The stored result, or `{}` when never tested.
func result() -> Dictionary:
	return DccSettings.view3d_result()

## The forced tier (-1 = automatic).
func forced_tier() -> int:
	return DccSettings.view3d_forced_tier()

## The tier this view runs at now (`View3DGate.effective_tier`).
func tier() -> int:
	return View3DGate.effective_tier(result(), forced_tier())

## Why the stored result must be re-measured, or "" if it stands (§4.2's
## adapter / driver / version triggers).
func stale_reason() -> String:
	return View3DGate.stale_reason(result(), View3DGate.device_identity())

## The §4.3 sentence for the current state, with its measured numbers.
func disclosure() -> String:
	return View3DGate.disclosure(result(), forced_tier(), _note)

## Whether the gate is rendering right now.
func busy() -> bool:
	return _busy

## The gate node, for the acceptance probe's test seams only.
func gate() -> View3DGate:
	return _gate

## **The 3D image at physical resolution under a content scale** (MS-1 S2, spec §2.6 and R4). A
## `SubViewportContainer` with `stretch` sizes its `SubViewport` in canvas units, so under a tablet's dp
## unit the 3D view rendered at dp resolution and was magnified (S0: a 400 x 300 container at a factor of 2
## got a 400 x 300 `SubViewport` for an 800 x 600 physical rect). Above a factor of 1 the container is
## therefore laid out at `size x factor` canvas units and drawn at `1 / factor`, which makes its
## `SubViewport` exactly the physical rect. At a factor of 1 (the PC, the phone) it keeps the full-rect
## anchors it always had, so nothing there changes. The container ignores the mouse, so no input passes
## through the scaled node.
func _fit_physical() -> void:
	if _box == null or not is_inside_tree():
		return
	var f := get_viewport().get_final_transform().x.x
	if f <= 1.0001:
		_box.scale = Vector2.ONE
		_box.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		return
	_box.set_anchors_preset(Control.PRESET_TOP_LEFT)
	_box.position = Vector2.ZERO
	_box.scale = Vector2.ONE / f
	_box.size = size * f

## The `SubViewport` this mode draws into.
func subviewport() -> SubViewport:
	return _sv

## Rewrites the card from the stored state and tells listeners.
func _refresh() -> void:
	if _status == null:
		return
	_status.text = "Testing 3D on this device… about 3 seconds." if _busy else disclosure()
	if _busy:
		_info.text = "The test draws a few views and times them. The map is untouched."
	elif tier() == View3DGate.TIER_OFF:
		_info.text = "The 2D map is unaffected. You can re-test, or force a tier at your own risk."
	else:
		_info.text = _terrain_line()
	for b in [_back_btn, _retest_btn, _force_btn, _mode_btn]:
		b.disabled = _busy
	_mode_btn.visible = tier() != View3DGate.TIER_OFF
	_shot_btn.visible = tier() != View3DGate.TIER_OFF
	_shot_btn.disabled = _busy or _shooting
	_levels_btn.visible = tier() >= View3DGate.TIER_STANDARD
	_levels_btn.disabled = _busy
	_levels_btn.set_pressed_no_signal(_quad != null and _quad.debug_levels == 1)
	if _height_box != null:
		_height_box.visible = tier() != View3DGate.TIER_OFF
		_height_slider.editable = not _busy
	if _light_box != null:
		_light_box.visible = tier() != View3DGate.TIER_OFF
		_sync_light_row()
	_mode_btn.text = "Orbit" if is_top_down() else "Top-down"
	_place_card()
	state_changed.emit()

## Called when the view becomes visible: runs the gate first if this device was
## never tested or its stored result is stale (§4.2: "on first entry to 3D,
## not at boot").
func entered() -> void:
	if not _busy and stale_reason() != "":
		await retest()
	else:
		_refresh()
	## A re-entry starts from the 2D view again, with fresh tiles: the look,
	## the world or a sculpt may have changed while 3D was hidden, and neither
	## Basic nor the quadtree keeps a tile across that (the quadtree keeps its
	## layer arrays allocated, not their contents).
	if _terrain != null:
		_terrain.clear("waiting for the first tile")
	if _quad != null:
		_quad.clear("waiting for the first tile")
		_quad_bound = false   ## The layer count is chosen again for the view as it is now (`quad_layers`).
	_place_pending = true

# -- 3D-2: terrain and camera ---------------------------------------------------

## Binds the engine (`ViewportHost.ensure_view3d()`); see `_bridge`'s comment.
func bind_engine(bridge: Object, readable: Callable, base_tex: Callable) -> void:
	_bridge = bridge
	_readable = readable
	_base_tex = base_tex

## The 2D view the next entry opens on (`ViewportHost.set_3d()`).
func set_entry_view(v: Dictionary) -> void:
	_entry = v.duplicate()

## The map was repainted (`ViewportHost.refresh()`: a new or reopened world, a
## look change, a colour-paint commit): forget every tile so the next ones are
## the new picture. The camera stays where it is unless the grid itself
## changed (a different world), which frames the new world instead.
func world_changed() -> void:
	if _terrain != null:
		_terrain.clear("waiting for the first tile")
	if _quad != null:
		_quad.clear("waiting for the first tile")
	_rebind_check_grid = true

## Whether terrain is drawn at the current tier (Basic and above).
func draws_terrain() -> bool:
	return tier() != View3DGate.TIER_OFF and not _busy

## The camera state and terrain node, for the acceptance probe.
func camera_state() -> View3DCamera:
	return _vcam

## The 3D terrain node (the Basic tier's window mosaic), for probes.
func terrain() -> View3DTerrain:
	return _terrain

## 3D-3's quadtree (null until Standard or Full has drawn), for the probe.
func quadtree() -> View3DQuadtree:
	return _quad

## Whether this tier draws the quadtree (Standard and Full) rather than
## Basic's single patch.
func uses_quadtree() -> bool:
	return tier() >= View3DGate.TIER_STANDARD

## The gate's workload key for the quadtree at this tier (§3.12's rows):
## "full", or Standard's phone or desktop row by `View3DGate.phone_class`.
func quad_key() -> String:
	if tier() >= View3DGate.TIER_FULL:
		return "full"
	return View3DGate.standard_key(View3DGate.phone_class(OS.get_name()))

## The tile layers this view needs at its size now (`View3DGate.layers_for`), with Full's only where this device's stored
## test held them.
func quad_layers() -> int:
	var full: Dictionary = (result().get("memory", {}) as Dictionary).get("full", {})
	return View3DGate.layers_for(quad_key(), _sv.size.x * _sv.size.y, bool(full.get("ok", false)))

## The node-level debug view (§5, 3D-3): 0 off, 1 tint each node by its level,
## 2 the per-pixel level index (the B1 probe's).
func set_debug_levels(mode: int) -> void:
	if _quad != null:
		_quad.debug_levels = mode
	## Basic draws the picking truth (modes 7 to 10) too, since 2026-12-13; its other modes do not exist.
	if _terrain != null:
		_terrain.set_debug(mode if mode >= 7 and mode <= 10 else 0)
	_refresh()

## The quadtree tiers' picker, made on first use and again for a new quadtree.
func _quad_picker() -> View3DPick:
	if _picker == null or _picker_q != _quad:
		_picker = View3DPick.new(_quad)
		_picker_q = _quad
	return _picker

## The quadtree tiers' ground at world (`x`, `z`) metres for the camera (`View3DCamera.clamp_to_ground`): as the last frame
## drew it, or the bound (`View3DQuadtree.surface_bound`) before the first frame and where no drawn node covers the point.
## The bound alone must not be used where the ground is drawn: over a deep valley it is thousands of metres above it.
func _ground_at(x: float, z: float) -> float:
	var y := NAN if int(_quad.pose_serial) == 0 or _quad.drawn.is_empty() else _quad_picker().height_at(x, z)
	return _quad.surface_bound(x, z) if is_nan(y) else y

## The fog state `_sync_fog` last set the background for: -1 none yet, 0 off, 1 on.
var _fog_state := -1

## **3D-4 (a)**: the fog and background for this frame's camera (`FOG_*` says why each figure). On in perspective at
## `FOG_BEGIN`..`FOG_END` x the pivot distance; off, with the panel background, top-down, in a debug mode `dbg` != 0,
## or when `fog_allowed` is false. Never touches the 2D map: the environment belongs to this view's own World3D.
## The background is set only when the fog turns on or off (`_fog_state`), and never in a debug mode: the picking drive
## paints the background magenta for its data frames (`tools/view3d_pick_drive.gd` `_is_bg`) and then sets the mode, and
## a write here put the panel colour back under it, which the drive read as terrain (measured 2026-12-13: B8 fell to
## 0-87 %).
func _sync_fog(dbg: int) -> void:
	if _env == null:
		return
	if dbg != 0:
		_env.fog_enabled = false
		return
	var on := fog_allowed and not _vcam.ortho
	_env.fog_enabled = on
	if int(on) != _fog_state:
		_fog_state = int(on)
		_env.background_color = FOG_HAZE if on else DccTheme.c("bg")
	if on:
		_env.fog_depth_begin = _vcam.dist * FOG_BEGIN
		_env.fog_depth_end = _vcam.dist * FOG_END

## The environment, for the acceptance probe.
func environment() -> Environment:
	return _env

## **§2.5's 3D detail** (Standard 0 / High 1 / Ultra 2): stores it (`DccSettings.view3d_detail`) and rebinds the
## quadtree at the new patch size on the next frame; the tiles are asked again at the new vertex grid. Basic's single
## patch is the gate's fixed workload and does not take it.
func set_detail(d: int) -> void:
	_detail = clampi(d, 0, 2)
	DccSettings.set_view3d_detail(_detail)

## The 3D detail in force (0..2).
func current_detail() -> int:
	return _detail

## Where this view's own card lies, on the screen: it hides the terrain and its marks.
func card_rect() -> Rect2:
	return _card.get_global_rect()

## Moves the camera over the ground, at its own height and angle, so that the point `cell` lies at `at` (this node's
## coordinates): what `ViewportHost.move_view_to` is in 2D (the waiting list, FX-08c). The sight line through `at` meets the
## ground's height at `cell` somewhere; the camera moves by what lies between the two. The ground under the camera and its
## clearance change with it, so the caller asks again a frame later. The camera may look past the world's edge for it: a place at
## that edge has nothing beyond it to move over. Nothing without a world, or when `at` lies above the horizon.
func move_view_to(cell: Vector2, at: Vector2) -> void:
	if not _vcam.has_world():
		return
	var to := (cell - Vector2(0.5, 0.5)) * _vcam.cell_m   # sample and cell: `View3DCamera.enter_from_2d`
	var y := picker_height(to.x, to.y)
	var px := at * Vector2(_sv.size) / size
	var eye: Array = _vcam.position()   # the camera itself stands at the origin of its own world
	var from := Vector3(eye[0], eye[1], eye[2]) + _cam.project_ray_origin(px)
	var way := _cam.project_ray_normal(px)
	if way.y > -0.01:
		return
	var hit := from + way * (((_vcam.pivot_y if is_nan(y) else y) - from.y) / way.y)
	_vcam.pivot_x += to.x - hit.x
	_vcam.pivot_z += to.y - hit.z

## The 3D camera, for probes.
func camera3d() -> Camera3D:
	return _cam

## **− and + in 3D** (Ruling EB item 4): the camera in by `factor`, or out.
func zoom_step(factor: float) -> void:
	_vcam.zoom(factor)

## **⌖ in 3D**: the whole world in frame (Ruling EB item 4).
func frame_world() -> void:
	_vcam.frame_world(float(_sv.size.x) / maxf(float(_sv.size.y), 1.0))

## True while the camera is the orthographic, straight-down one; false in Orbit.
func is_top_down() -> bool:
	return _vcam.ortho

## Top-down (orthographic, straight down, at the current ground scale) or
## Orbit (§3.9).
func set_top_down(on: bool) -> void:
	_vcam.set_ortho(on)
	_refresh()

## The info line under the disclosure: what is drawn, at which level, and why
## when nothing is. Never a level for a window that is not drawn.
func _terrain_line() -> String:
	if uses_quadtree():
		var tn: String = View3DGate.TIER_NAMES[tier()]
		var qx := _quad.exaggeration() if _quad != null else VERTICAL_EXAGGERATION_DEFAULT
		if _quad == null or _quad.drawn_count == 0:
			var qwhy: String = _quad.reason if _quad != null else "not started"
			return "%s terrain: %s. Heights at %.2f× (1× is true scale)." % [tn, qwhy, qx]
		var lv := "level %d" % _quad.level_min if _quad.level_min == _quad.level_max else "levels %d–%d" % [_quad.level_min, _quad.level_max]
		return "%s terrain, %d tiles at %s. Heights at %.2f× (1× is true scale)." % [tn, _quad.drawn_count, lv, qx]
	var t := "Basic"
	var x := _terrain.exaggeration() if _terrain != null else VERTICAL_EXAGGERATION_DEFAULT
	var w: Dictionary = _terrain.window() if _terrain != null else {}
	if w.is_empty():
		var why: String = _terrain.reason if _terrain != null else "not started"
		return "%s terrain: %s. Heights at %.2f× (1× is true scale)." % [t, why, x]
	return "%s terrain, tile level %d. Heights at %.2f× (1× is true scale)." % [t, int(w["z"]), x]

## Physical pixels per canvas unit (the tablet's content scale; 1 elsewhere).
func _phys() -> float:
	return get_viewport().get_final_transform().x.x if is_inside_tree() else 1.0

## The per-frame step while terrain is drawn: bind and size the world once,
## place the camera after an entry or a new world, run the entry tilt, clamp
## to the ground (B4), pick and fill the tile window, then place everything
## camera-relative and set the depth range (§3.11).
func _process(delta: float) -> void:
	if not visible or _terrain == null or _bridge == null or not draws_terrain():
		_render_mode(true)
		return
	if not (_readable.is_valid() and bool(_readable.call())):
		_render_mode(true)
		return
	if uses_quadtree():
		_process_quad(delta)
		return
	if _quad != null and _quad.drawn_count > 0:
		_quad.clear("this tier draws Basic's patch")
	if not _terrain.world_known():
		var bt: Texture2D = _base_tex.call() if _base_tex.is_valid() else null
		_terrain.bind(_bridge.get("world_gen"), _readable, bt)
		## `update()` reads the world's size off the level-0 tile.
		_terrain.update(0, 0, Vector2.ZERO)
		if not _terrain.world_known():
			_render_mode(true)
			_refresh()
			return
		var g := _terrain.grid()
		var same := _vcam.has_world() and is_equal_approx(_vcam.world_w_m, g.x * _terrain.cell_m()) 			and is_equal_approx(_vcam.world_h_m, g.y * _terrain.cell_m())
		if _rebind_check_grid and not same:
			_frame_world_pending = true
		_rebind_check_grid = false
		_vcam.set_world(g.x, g.y, _terrain.cell_m())
	if _frame_world_pending:
		_frame_world_pending = false
		_place_pending = false
		frame_world()
	elif _place_pending:
		_place_pending = false
		if _entry.has("centre") and _entry.has("px_per_cell"):
			_vcam.enter_from_2d(_entry["centre"], float(_entry["px_per_cell"]), float(_sv.size.y), true)
		else:
			frame_world()
	_vcam.step(delta)
	last_clamp_steps = _vcam.clamp_to_ground(_terrain.surface_bound)
	## The level 2D would draw at this ground scale, through the engine's own
	## rule (`lod_level_for_zoom`), capped by the engine and the quality tier
	## exactly as `ViewportHost._update_lod()` caps 2D's.
	var ppc := _vcam.cell_m / maxf(_vcam.metres_per_px(float(_sv.size.y)), 1e-9) * _shot_scale
	var z2d: int = _bridge.lod_level_for_zoom(ppc)
	var max_z: int = _bridge.lod_max_level()
	var b: Dictionary = _bridge.lod_budget()
	if int(b.get("max_level", 0)) > 0:
		max_z = mini(max_z, int(b["max_level"]))
	var changed := _terrain.update(z2d, max_z, Vector2(_vcam.pivot_x, _vcam.pivot_z) / _vcam.cell_m)
	var pos := _vcam.position()
	var hag: float = float(pos[1]) - _terrain.surface_bound(pos[0], pos[2])
	last_hag = hag
	_terrain.place(pos, hag)
	_cam.rotation = _vcam.rotation()
	_cam.projection = Camera3D.PROJECTION_ORTHOGONAL if _vcam.ortho else Camera3D.PROJECTION_PERSPECTIVE
	if _vcam.ortho:
		_cam.size = _vcam.ortho_size
	var near := View3DCamera.near_for(hag)
	_cam.near = near
	_cam.far = maxf(_vcam.far_for(pos), near * 2.0)
	_sync_fog(_terrain.debug_mode)
	_redraw_marks()
	_hover_step()
	if changed:
		_refresh()
	_render_policy(changed or _terrain.filling(), [_terrain.debug_mode, _terrain.exaggeration()])

## **3D-3's per-frame step for Standard and Full**: the same camera steps as
## Basic's (entry pose, tilt, ground clamp, §3.11's depth range), then the
## quadtree's selection against the camera's frustum. Basic's patch is hidden
## while the quadtree draws, so the two never draw over each other.
func _process_quad(delta: float) -> void:
	var wg: Object = _bridge.get("world_gen")
	if _quad == null:
		_quad = View3DQuadtree.new()
		_sv.add_child(_quad)
		_quad.set_exaggeration(_terrain.exaggeration())
		## 3D-4: the remembered LIGHT azimuth, if the user ever set one; otherwise the 3D sun is the map's.
		if DccSettings.has_view3d_light_az():
			_quad.set_light_az(DccSettings.view3d_light_az(0.0))
	## A view that outgrows its layers (a dock closed, the window enlarged) rebinds with more and reloads its tiles; one
	## that shrinks keeps them until 3D is entered again, so a dock opened and closed reloads nothing.
	var layers := quad_layers()
	if _quad.tier_key() != quad_key() or _quad.detail() != _detail or not _quad_bound or layers > _quad.layer_cap():
		_quad.bind(wg, _readable, quad_key(), _detail, layers)
		_quad_bound = true
	if _terrain.window().size() > 0 or _terrain.world_known():
		_terrain.clear("this tier draws the quadtree")
	_quad.set_boost(bool(_entry.get("ef9", false)), float(_entry.get("lod_entry_ppc", 0.0)))
	var vh := float(_sv.size.y)
	if not _quad.world_known() or not _vcam.has_world():
		_quad.update([0.0, 0.0, 0.0], [], 1.0, 0.0, _bridge)
		if not _quad.world_known():
			_render_mode(true)
			_refresh()
			return
		var g := _quad.grid()
		var same := _vcam.has_world() and is_equal_approx(_vcam.world_w_m, g.x * _quad.cell_m()) and is_equal_approx(_vcam.world_h_m, g.y * _quad.cell_m())
		if _rebind_check_grid and not same:
			_frame_world_pending = true
		_rebind_check_grid = false
		_vcam.set_world(g.x, g.y, _quad.cell_m())
	if _frame_world_pending:
		_frame_world_pending = false
		_place_pending = false
		frame_world()
	elif _place_pending:
		_place_pending = false
		if _entry.has("centre") and _entry.has("px_per_cell"):
			_vcam.enter_from_2d(_entry["centre"], float(_entry["px_per_cell"]), vh, true)
		else:
			frame_world()
	_vcam.step(delta)
	last_clamp_steps = _vcam.clamp_to_ground(_ground_at)
	var pos := _vcam.position()
	var hag: float = float(pos[1]) - _ground_at(pos[0], pos[2])
	last_hag = hag
	_cam.rotation = _vcam.rotation()
	_cam.projection = Camera3D.PROJECTION_ORTHOGONAL if _vcam.ortho else Camera3D.PROJECTION_PERSPECTIVE
	if _vcam.ortho:
		_cam.size = _vcam.ortho_size
	var near := View3DCamera.near_for(hag)
	_cam.near = near
	_cam.far = maxf(_vcam.far_for(pos), near * 2.0)
	_sync_fog(_quad.debug_levels)
	var f_px := vh / (2.0 * tan(deg_to_rad(View3DCamera.FOV_DEG) * 0.5)) * _shot_scale
	var ortho_ppc := _vcam.cell_m / maxf(_vcam.metres_per_px(vh), 1e-9) * _shot_scale if _vcam.ortho else 0.0
	var quad_changed: bool = _quad.update(pos, _cam.get_frustum(), f_px, ortho_ppc, _bridge)
	if quad_changed:
		_refresh()
	_redraw_marks()
	_hover_step()
	_render_policy(quad_changed or not _quad._asked.is_empty(), [_quad.tiles_uploaded, _quad.drawn_count, _quad.debug_levels,
		_quad.light_az(), _quad.relit(), _quad.exaggeration()])

## **Render on change, not every frame** (6T 2026-12-14, `device-6t-2026-12-14/README.md` finding 4b: the 3D view drew every
## frame while still, 18 to 22 fps of GPU work on a handset for a picture that was not moving; the 2D map draws nothing
## when idle). The SubViewport renders while `_render_hold` is above 0 and is `UPDATE_DISABLED` once it has run out; the
## SubViewportContainer keeps showing its last texture. `_render_policy()` re-arms the hold whenever the frame's
## signature changed. Every input to the picture is in that signature or in the caller's `extra` list: the camera's
## transform, projection, size and depth range, this view's pixel size, the fog switch, the quadtree's tile and level
## counters, the light, the exaggeration and the debug mode; and a tile in flight keeps it rendering. A change made
## behind this view's back (a probe writing a shader parameter) sets `render_always`; the heartbeat below bounds any
## other miss. Never drop an input from the signature to "save" a render: a missing one is a stale frame.
const RENDER_HOLD_FRAMES := 8
## A frame is drawn anyway after this long still: a safety net for any picture input outside the signature (a labelled
## judgement: 2 s is half a frame in 120 at 60 fps and keeps a stale picture short-lived).
const RENDER_HEARTBEAT_MS := 2000
var _render_hold := RENDER_HOLD_FRAMES
var _render_sig := 0
var _render_active := true
var _render_beat_ms := 0
## Frames the SubViewport was asked to draw (the count `tools/sixt3_drive.gd` reads to show a still view stopped drawing).
var render_requests := 0
## **Probe seam only**: true draws every frame, as before the render-on-change policy. A probe that writes a shader
## parameter or the camera behind this view's back sets it; nothing in the shell does.
var render_always := false

## Sets the SubViewport's update mode, writing only on a change. `true` draws every frame.
func _render_mode(active: bool) -> void:
	if active:
		_render_hold = RENDER_HOLD_FRAMES
	if active == _render_active:
		return
	_render_active = active
	_sv.render_target_update_mode = SubViewport.UPDATE_WHEN_VISIBLE if active else SubViewport.UPDATE_DISABLED

## The end of a frame: arm the hold when the signature moved (or `busy`: tiles still arriving), count it down
## otherwise, and let the SubViewport sleep when it ran out. While the gate's probe or a 3D screenshot has the
## SubViewport (`_busy`, `_shooting`) it is left drawing.
func _render_policy(busy: bool, extra: Array) -> void:
	var sig := hash([_cam.global_transform, _cam.projection, _cam.size, _cam.near, _cam.far, _sv.size, fog_allowed, extra])
	var now := Time.get_ticks_msec()
	var beat := now - _render_beat_ms >= RENDER_HEARTBEAT_MS
	if sig != _render_sig or busy or _busy or _shooting or render_always or beat:
		_render_sig = sig
		_render_beat_ms = now
		_render_mode(true)
		## The heartbeat is one frame, not a whole hold: with nothing changed it must not cost nine.
		if beat and not busy and not _busy and not _shooting and not render_always:
			_render_hold = 1
	elif _render_hold > 0:
		_render_hold -= 1
	else:
		_render_mode(false)
	if _render_active:
		render_requests += 1

## The hover read-out's pick, once a frame after the frame's pose was written (so it picks what is on screen), when one
## is owed. Off the terrain it emits `valid` false once.
func _hover_step() -> void:
	if not _hover_due:
		return
	_hover_due = false
	var h := pick(_pointer)
	if not h.is_empty():
		_hover_on = true
		hovered.emit(float(h["gx"]), float(h["gy"]), true)
	elif _hover_on:
		_hover_on = false
		hovered.emit(0.0, 0.0, false)

## The pointer left the view: the read-out clears, as the 2D map's does off the map.
func _notification(what: int) -> void:
	## A texture that slept through a pause, a resume, a focus change or a hide may have been dropped by the GPU
	## context: draw again (the render-on-change policy, `_render_policy()`).
	if what in [NOTIFICATION_VISIBILITY_CHANGED, NOTIFICATION_APPLICATION_RESUMED, NOTIFICATION_APPLICATION_FOCUS_IN,
			NOTIFICATION_WM_WINDOW_FOCUS_IN, NOTIFICATION_RESIZED] and _sv != null:
		_render_mode(true)
	if what == NOTIFICATION_MOUSE_EXIT and _hover_on:
		_hover_on = false
		_hover_due = false
		hovered.emit(0.0, 0.0, false)

## 3D-5: the measure marks and the waiting list's ring follow the camera, so they are re-projected every frame they exist
## (both tiers).
func _redraw_marks() -> void:
	if _marks != null and _marks_source.is_valid():
		var mk: Dictionary = _marks_source.call()
		var any: bool = not (mk.get("points", PackedVector2Array()) as PackedVector2Array).is_empty() or mk.get("ring", Vector2.INF) != Vector2.INF
		if any or _marks_drawn:
			_marks_drawn = any
			_marks.queue_redraw()

## §3.9's input, on this node (it is `MOUSE_FILTER_STOP` and covers the map;
## the card and the navpad sit above it and take their own events first).
func _gui_input(event: InputEvent) -> void:
	if not draws_terrain() or _shooting:
		return
	var f := _phys()
	var vh := float(_sv.size.y)
	if event is InputEventScreenTouch:
		var t := event as InputEventScreenTouch
		if t.pressed:
			_touches[t.index] = t.position * f
		else:
			## A lone finger that lifts without having panned or waited out the hold is a tap (3D-5).
			var tapped := _tap_ok and _touches.size() == 1 and _touches.has(t.index) and _hold != null and not _hold.is_stopped()
			_touches.erase(t.index)
			_hold.stop()
			if tapped:
				_emit_click(t.position)
			_tap_ok = false
		if t.pressed:
			## The first finger starts a tap/hold; a second one ends it (it is a pinch, twist or tilt).
			_tap_ok = _touches.size() == 1
			_press_local = t.position
			_press_travel = 0.0
			_pointer = t.position
			_pointer_seen = true
			if _tap_ok:
				_hold.start(float(hold_ms()) / 1000.0)
			else:
				_hold.stop()
		## The two-finger baseline is taken as the second finger lands, not on
		## the first drag after it: a first cut reset it here and lost the
		## first event's share of a twist (17.5° of 20° in the tablet probe,
		## 2026-11-12), because that event moves one finger before the other.
		_pinch = {}
		if _touches.size() >= 2:
			_two_finger()
		else:
			_raw_pair = false
		accept_event()
	elif event is InputEventScreenDrag:
		var d := event as InputEventScreenDrag
		if not _touches.has(d.index):
			return
		var prev: Vector2 = _touches[d.index]
		_touches[d.index] = d.position * f
		if _touches.size() == 1:
			_vcam.pan_px(d.position * f - prev, vh)
			_press_travel += (d.position * f - prev).length()
			if _press_travel > TOUCH_SLOP_PX:
				_tap_ok = false
				_hold.stop()
		else:
			_raw_pair = true
			_two_finger()
		accept_event()
	elif event is InputEventMagnifyGesture:
		## **The phone's pinch.** On Android, with `input_devices/pointing/android/enable_pan_and_scale_gestures` on
		## (`project.godot`), the platform's gesture detector consumes the two-pointer case: two `InputEventScreenTouch`
		## fingers never reach `_two_finger()`, and the pair arrives as one `InputEventMagnifyGesture` (factor) plus an
		## `InputEventPanGesture` (the centroid's move), exactly what `ViewportHost._input` zooms and pans the 2D map by.
		## The 6T's paced two-finger injections did nothing here for want of these two arms (`device-6t-2026-12-14/
		## README.md` finding 4e; the same injection zoomed the 2D map). One pinch of factor f is zoom x f once: the
		## 2D arm's repeat guard (Godot 4.7.2 hands a gesture sent through `Input.parse_input_event` to every handler
		## twice in one frame as two equal events, `tools/pinch_drive.gd`) is applied here for the same reason.
		## Never both: once the raw pair has moved by ScreenDrag in this touch (`_raw_pair`: a desktop touch screen,
		## or Android when one finger was already dragging as the second landed) `_two_finger()` has the gesture,
		## and a gesture on top of it would zoom twice. Fingers merely held do not block it: Android holds both
		## presses while it sends the gesture (`_raw_pair`'s doc).
		var mg := event as InputEventMagnifyGesture
		var msig := [Engine.get_process_frames(), mg.position, mg.factor]
		if msig != _last_magnify_sig and not _raw_pair:
			_last_magnify_sig = msig
			_vcam.zoom(mg.factor)
			_hover_due = true
		accept_event()
	elif event is InputEventPanGesture:
		## The two-finger drag. The detector reports `delta` as old focus minus new, so it points against the fingers
		## (`ViewportHost`'s pan arm subtracts it for the same reason). A drag UP lowers the camera toward the horizon
		## and a drag DOWN raises it, as `_two_finger()`'s centroid does, and a drag sideways turns the view: the
		## detector gives no twist angle, so on the phone the sideways drag is the rotate (the same turn the right-button
		## drag makes with x). A labelled judgement: the same ORBIT_DEG_PER_PX as the mouse and the touch screen's pair.
		var pg := event as InputEventPanGesture
		var psig := [Engine.get_process_frames(), pg.position, pg.delta]
		if psig != _last_pan_sig and not _raw_pair:
			_last_pan_sig = psig
			_vcam.orbit(deg_to_rad(pg.delta.x * ORBIT_DEG_PER_PX), -deg_to_rad(pg.delta.y * ORBIT_DEG_PER_PX))
		accept_event()
	elif event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		## A finger's emulated mouse events (device -1, `ViewportHost._is_touch_mouse`'s
		## test): the touch branch above already handled the finger.
		if mb.device < 0:
			return
		if mb.pressed and mb.button_index == MOUSE_BUTTON_WHEEL_UP:
			_vcam.zoom(ViewportHost.ZOOM_WHEEL_STEP)
			_hover_due = true
		elif mb.pressed and mb.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			_vcam.zoom(1.0 / ViewportHost.ZOOM_WHEEL_STEP)
			_hover_due = true
		elif mb.button_index in [MOUSE_BUTTON_LEFT, MOUSE_BUTTON_MIDDLE, MOUSE_BUTTON_RIGHT]:
			_pointer = mb.position
			_pointer_seen = true
			if mb.pressed:
				_press_local = mb.position
				_press_travel = 0.0
			elif mb.button_index == _drag_button and _press_travel < CLICK_SLOP_PX:
				## 3D-5: a press and release that did not drag is a click: the left button's is the armed tool's
				## (Measure places a point), the right button's the context card. Whatever the 2D map's RMB-hold does
				## (the cartwheel) has no 3D form; a held right click is still a card, never silence.
				if mb.button_index == MOUSE_BUTTON_LEFT:
					_emit_click(mb.position)
				elif mb.button_index == MOUSE_BUTTON_RIGHT:
					_emit_context(mb.position, "mouse")
			_drag_button = mb.button_index if mb.pressed else 0
		accept_event()
	elif event is InputEventMouseMotion:
		var mm := event as InputEventMouseMotion
		if mm.device >= 0:
			_pointer = mm.position
			_pointer_seen = true
			if _drag_button == 0:
				_hover_due = true
		if mm.device < 0 or _drag_button == 0:
			return
		var rel := mm.relative * f
		_press_travel += rel.length()
		if _drag_button == MOUSE_BUTTON_RIGHT:
			_vcam.orbit(-deg_to_rad(rel.x * ORBIT_DEG_PER_PX), deg_to_rad(rel.y * ORBIT_DEG_PER_PX))
		else:
			_vcam.pan_px(rel, vh)
		accept_event()

# -- 3D-5: picking and the read-only tools ----------------------------------------

## The picker's own surface height at world (`x`, `z`) metres (NAN where no drawn node covers it). A probe seam for
## `tools/view3d_pick_drive.gd`'s diagnostics; nothing in the shell calls it.
func picker_height(x: float, z: float) -> float:
	if not uses_quadtree():
		return _basic_picker().height_at(x, z) if _terrain != null and int(_terrain.pose_serial) > 0 else NAN
	if _picker == null or _picker_q != _quad:
		return NAN
	return _picker.height_at(x, z)

## The Basic tier's picker, made on first use.
func _basic_picker() -> View3DPickBasic:
	if _bpicker == null:
		_bpicker = View3DPickBasic.new(_terrain)
	return _bpicker

## The camera's world position `[x, y, z]` in metres that the frame on screen was drawn with (the quadtree's or Basic's
## last placement): picking and projecting use it, never a camera input that arrived after the frame.
func drawn_cam() -> Array:
	return _quad.last_cam if uses_quadtree() and _quad != null else (_terrain.last_cam if _terrain != null else [0.0, 0.0, 0.0])

## **Ray-terrain picking** (§3.10, bar B8). `local` is a point in this control's own space (a mouse or touch position).
## Casts the camera's ray through it onto the surface the last frame drew (`View3DPick`, the vertex shader's own
## height law on the CPU) and answers `{gx, gy, x, y, z, t, ppc}`: the map cell coordinates (cell `s` centred at
## `s + 0.5`, the 2D map's `gx`/`gy`), the point in metres, the distance along the ray, and the ground scale there
## in screen px per cell. `{}` when nothing is drawn, the tier draws no quadtree (Basic: see `pick_note()`), or the
## ray meets no terrain; never a made-up cell.
func pick(local: Vector2) -> Dictionary:
	if not draws_terrain() or _sv == null or size.x <= 0.0 or size.y <= 0.0 or _sv.size.x <= 0:
		return {}
	var spx := local * Vector2(_sv.size) / size
	var o_rel := _cam.project_ray_origin(spx)
	var d := _cam.project_ray_normal(spx)
	var hit := {}
	var cell := 0.0
	var ppc := 0.0
	if uses_quadtree():
		if _quad == null or int(_quad.pose_serial) == 0:
			return {}
		var c: Array = _quad.last_cam
		hit = _quad_picker().pick([float(c[0]) + o_rel.x, float(c[1]) + o_rel.y, float(c[2]) + o_rel.z], d)
		if hit.is_empty():
			return {}
		cell = _quad.cell_m()
		ppc = _quad.last_ortho_ppc
		if ppc <= 0.0:
			ppc = cell * _quad.last_f_px / maxf(cell, float(hit["t"]))
	else:
		## Basic (3D-5's leftover): the same ray onto Basic's patch and backdrop, as drawn (`view3d_pick_basic.gd`).
		if _terrain == null or int(_terrain.pose_serial) == 0 or not _terrain.world_known():
			return {}
		var cb: Array = _terrain.last_cam
		hit = _basic_picker().pick([float(cb[0]) + o_rel.x, float(cb[1]) + o_rel.y, float(cb[2]) + o_rel.z], d)
		if hit.is_empty():
			return {}
		cell = _terrain.cell_m()
		var vh := float(_sv.size.y)
		if _vcam.ortho:
			ppc = cell / maxf(_vcam.metres_per_px(vh), 1e-9)
		else:
			ppc = cell * (vh / (2.0 * tan(deg_to_rad(View3DCamera.FOV_DEG) * 0.5))) / maxf(cell, float(hit["t"]))
	return {"gx": float(hit["x"]) / cell + 0.5, "gy": float(hit["z"]) / cell + 0.5, "x": hit["x"], "y": hit["y"],
		"z": hit["z"], "t": hit["t"], "ppc": ppc}

## Why `pick()` answers nothing, for a status line; "" when it can. Every tier that draws terrain picks since 2026-12-13
## (Basic through `view3d_pick_basic.gd`, the CPU twin of its mip-filtered window, backdrop and rim blend).
func pick_note() -> String:
	if not draws_terrain():
		return "3D is not drawing terrain"
	return ""

## The hold that opens the card on a touch, in ms (the 2D map's: 500 on a tablet, 480 on a phone).
func hold_ms() -> int:
	return HOLD_MS_TABLET if DccTheme.is_tablet() else HOLD_MS_PHONE

## A left click or tap at `local`: the armed tool's click on the cell under it. Off the terrain (no cell) nothing is sent,
## the 2D map's "no world coordinate, no click".
func _emit_click(local: Vector2) -> void:
	var h := pick(local)
	if not h.is_empty():
		map_clicked.emit(float(h["gx"]), float(h["gy"]))

## A context gesture at `local` (`source`: "mouse", "touch" or "keyboard").
func _emit_context(local: Vector2, source: String) -> void:
	var req := context_request_at(local, source)
	if not req.is_empty():
		context_asked.emit(req)

## The raw request for a context gesture at `local`, or `{}` where the ray meets no terrain. `anchor` is the point in
## the viewport's own canvas space, where the card is placed.
func context_request_at(local: Vector2, source: String) -> Dictionary:
	var h := pick(local)
	if h.is_empty():
		return {}
	return {"gx": h["gx"], "gy": h["gy"], "screen_pos": local, "anchor": get_global_transform_with_canvas() * local,
		"source": source, "ppc": h["ppc"]}

## The touch hold fired: still one finger, still within the slop. Opens the card there and consumes the finger's tap.
func _on_hold() -> void:
	if _tap_ok and _touches.size() == 1:
		_tap_ok = false
		_emit_context(_press_local, "touch")

## The pointer's last place in this control's space, or the centre when it was never seen (the keyboard's card).
func pointer_local() -> Vector2:
	return _pointer if _pointer_seen else size * 0.5

## The measure marks: `source` is a `Callable() -> {points: PackedVector2Array (cell coordinates), closed: bool}`, read
## each frame; `{}` or no points draws nothing. Set by `ViewportHost.ensure_view3d()`, so this node knows no tool.
func set_marks_source(source: Callable) -> void:
	_marks_source = source

## Where a point of the map is on this control, or `Vector2.INF` when it is off the frame, behind the camera or not
## covered by a drawn node. `cell` is `(gx, gy)`; the point sits on the drawn surface (`View3DPick.height_at`).
func project_cell(cell: Vector2) -> Vector2:
	if _cam == null:
		return Vector2.INF
	var cm := 0.0
	if uses_quadtree():
		if _quad == null or _picker == null or _picker_q != _quad or int(_quad.pose_serial) == 0:
			return Vector2.INF
		cm = _quad.cell_m()
	else:
		if _terrain == null or int(_terrain.pose_serial) == 0:
			return Vector2.INF
		cm = _terrain.cell_m()
	var x := (cell.x - 0.5) * cm
	var z := (cell.y - 0.5) * cm
	var y := picker_height(x, z)
	if is_nan(y):
		return Vector2.INF
	var c: Array = drawn_cam()
	var rel := Vector3(x - float(c[0]), y - float(c[1]), z - float(c[2]))
	if _cam.is_position_behind(rel):
		return Vector2.INF
	return _cam.unproject_position(rel) * size / Vector2(_sv.size)

## `ring_layer`'s drawing. After `_draw_marks`, which has made the picker ready.
func _draw_place_ring() -> void:
	var ring: Vector2 = _marks_source.call().get("ring", Vector2.INF) if _marks_source.is_valid() else Vector2.INF
	var at := project_cell(ring) if ring != Vector2.INF else Vector2.INF
	if at != Vector2.INF:
		ToolOverlay.draw_ring(ring_layer, at, ToolOverlay.PLACE_RING_R * _unit)

func _draw_marks() -> void:
	if not _marks_source.is_valid() or (uses_quadtree() and _quad == null):
		return
	var m: Dictionary = _marks_source.call()
	var pts: PackedVector2Array = m.get("points", PackedVector2Array())
	var ring: Vector2 = m.get("ring", Vector2.INF)
	if pts.is_empty() and ring == Vector2.INF:
		return
	if uses_quadtree():
		_quad_picker()
	var ink := DccTheme.c("accent")
	var screen := PackedVector2Array()
	for p in pts:
		var s := project_cell(p)
		screen.append(s)
	var r := 5.0 * _unit
	for i in screen.size():
		if screen[i] == Vector2.INF:
			continue
		var j := i + 1
		if j < screen.size() and screen[j] != Vector2.INF:
			_marks.draw_line(screen[i], screen[j], ink, maxf(2.0, 2.0 * _unit))
		_marks.draw_circle(screen[i], r + 1.5, Color(0, 0, 0, 0.6))
		_marks.draw_circle(screen[i], r, ink)
	if bool(m.get("closed", false)) and screen.size() > 2 and screen[0] != Vector2.INF and screen[-1] != Vector2.INF:
		_marks.draw_line(screen[-1], screen[0], ink, maxf(2.0, 2.0 * _unit))

# -- 3D-8: the 3D screenshot -------------------------------------------------------

## The screenshot's size as a multiple of the view's (labelled judgement: twice the view, so a desktop view of
## 1 600 x 900 px gives 3 200 x 1 800, a print-sized picture that still fits one tile).
const SHOT_SCALE := 2
## The largest tile rendered in one pass, in px (`3D_VIEWPORT_SCOPE.md` §3.14: Compatibility has no texture-limit query,
## so "tiles of at most 4 096 px are used", a labelled judgement there). A larger shot is cut into tiles of at most this
## size and stitched.
const SHOT_TILE_MAX := 4096
## How long the shot waits for the terrain to settle at the shot's levels before it renders anyway (labelled judgement:
## a level step over a whole view took under 10 s on this desktop; the shot says when it did not settle).
const SHOT_SETTLE_S := 30.0
## Frames with no tile arriving after which the shot stops waiting (labelled judgement: two seconds at 60 fps, against a
## worker that delivers a tile every frame or two while it has work).
const SHOT_STALL_FRAMES := 120

## Opens the save picker for the card's "Screenshot…" and renders to the chosen path.
func _ask_screenshot() -> void:
	var start := OS.get_system_dir(OS.SYSTEM_DIR_PICTURES)
	DccBrowseDialog.choose_save_path(self, "Save 3D screenshot", "png", start,
		"%d x the view: %d x %d px" % [SHOT_SCALE, _sv.size.x * SHOT_SCALE, _sv.size.y * SHOT_SCALE], "cartalith_3d.png",
		func(path: String):
			var r := await screenshot_3d(path)
			var app := _app_host()
			if app != null and app.has_method("set_status"):
				if bool(r.get("ok", false)):
					app.set_status("hint", "3D screenshot saved: %s (%d x %d px%s)" % [path.get_file(), int(r["w"]), int(r["h"]),
						"" if bool(r.get("settled", true)) else "; some tiles were still loading"], "text_dim")
				else:
					app.set_status("hint", "3D screenshot not saved: %s" % String(r.get("why", "")), "warn"))

## **3D-8: a 3D screenshot** (`3D_VIEWPORT_SCOPE.md` §3.14, §5 "3D-8"). Renders the view as it stands at `scale` times its
## pixel size and writes it to `path` as an sRGB-tagged PNG (`WorldGen.encode_png_srgb`, `cartalith-assets`'s
## `PngColour::Srgb`); `path` "" renders without writing (the acceptance probe reads `image`). How:
## - the terrain first settles at the levels a view `scale` times larger would draw (`_shot_scale` scales the level
##   choice's focal length), so the picture gains detail with its size rather than enlarging the screen's tiles;
## - a second `SubViewport` on the same World3D (the same terrain, environment and fog) renders the picture in tiles of
##   at most `tile_max` px: each tile's camera is the view's, with an OFF-AXIS frustum (`Camera3D.PROJECTION_FRUSTUM`,
##   `frustum_offset`) covering exactly its rectangle of the whole picture's near plane (top-down: the orthographic
##   camera's `h_offset` / `v_offset`), so the tiles meet with no overlap and no gap;
## - the tiles are blitted into one image.
## Returns `{ok, w, h, tiles, settled, image}` or `{ok: false, why}`. Never writes a partial file: the PNG is encoded
## whole, then written. Camera input is ignored while it runs.
## `deeper` false keeps the screen's levels (a test seam: `_view3d_light_probe.gd` leg X's reference for "gains detail").
func screenshot_3d(path: String, scale: int = SHOT_SCALE, tile_max: int = SHOT_TILE_MAX, deeper := true) -> Dictionary:
	if _shooting:
		return {"ok": false, "why": "a screenshot is already rendering"}
	if not draws_terrain() or _sv == null or _sv.size.x <= 0 or _sv.size.y <= 0:
		return {"ok": false, "why": "3D is not drawing terrain"}
	var wg: Object = _bridge.get("world_gen") if _bridge != null else null
	if path != "" and (wg == null or not wg.has_method("encode_png_srgb")):
		return {"ok": false, "why": "not available in this version of the app"}
	_shooting = true
	_refresh()
	var full := Vector2i(_sv.size) * maxi(scale, 1)
	_shot_scale = float(maxi(scale, 1)) if deeper else 1.0
	var settled := await _await_terrain_settled(SHOT_SETTLE_S)
	var tsv := SubViewport.new()
	tsv.world_3d = _sv.find_world_3d()
	tsv.render_target_update_mode = SubViewport.UPDATE_DISABLED
	var tcam := Camera3D.new()
	tsv.add_child(tcam)
	add_child(tsv)
	tcam.current = true
	var nx := ceili(float(full.x) / float(tile_max))
	var ny := ceili(float(full.y) / float(tile_max))
	var img := Image.create_empty(full.x, full.y, false, Image.FORMAT_RGB8)
	## The whole picture's near-plane height (perspective) or ground span (top-down), in the camera's units.
	var span := _cam.size if _vcam.ortho else 2.0 * _cam.near * tan(deg_to_rad(_cam.fov) * 0.5)
	for ty in ny:
		for tx in nx:
			var x0 := full.x * tx / nx
			var x1 := full.x * (tx + 1) / nx
			var y0 := full.y * ty / ny
			var y1 := full.y * (ty + 1) / ny
			tsv.size = Vector2i(x1 - x0, y1 - y0)
			tcam.transform = _cam.transform
			tcam.near = _cam.near
			tcam.far = _cam.far
			tcam.keep_aspect = Camera3D.KEEP_HEIGHT
			## The tile's centre against the picture's, in units of the picture's height, y up.
			var off := Vector2((0.5 * (x0 + x1) - 0.5 * full.x) / float(full.y), -(0.5 * (y0 + y1) - 0.5 * full.y) / float(full.y)) * span
			var size := span * float(y1 - y0) / float(full.y)
			if _vcam.ortho:
				tcam.projection = Camera3D.PROJECTION_ORTHOGONAL
				tcam.size = size
				tcam.h_offset = off.x
				tcam.v_offset = off.y
			else:
				tcam.projection = Camera3D.PROJECTION_FRUSTUM
				tcam.size = size
				tcam.frustum_offset = off
			tsv.render_target_update_mode = SubViewport.UPDATE_ONCE
			await RenderingServer.frame_post_draw
			await RenderingServer.frame_post_draw
			var t := tsv.get_texture().get_image()
			t.convert(Image.FORMAT_RGB8)
			img.blit_rect(t, Rect2i(Vector2i.ZERO, t.get_size()), Vector2i(x0, y0))
	tsv.queue_free()
	_shot_scale = 1.0
	_shooting = false
	_refresh()
	var out := {"ok": true, "w": full.x, "h": full.y, "tiles": nx * ny, "settled": settled, "image": img}
	if path == "":
		return out
	var png: PackedByteArray = wg.encode_png_srgb(full.x, full.y, img.get_data())
	if png.is_empty():
		return {"ok": false, "why": "the PNG encoder refused the picture"}
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null:
		return {"ok": false, "why": "could not open %s for writing" % path.get_file()}
	f.store_buffer(png)
	f.close()
	return out

## Waits until the terrain has nothing outstanding at the current levels (the quadtree asked for no tile for a dozen
## frames running, or Basic's window is filled), up to `limit_s`. True when it settled. It also stops, false, when no
## tile has arrived for `SHOT_STALL_FRAMES` while some are still asked: measured 2026-12-13, a 2 x shot at x16 asks for
## more tiles than the quadtree's layer budget holds, so its queue never empties and the wait would run to `limit_s`
## for nothing (the picture is then drawn with the coarser parents of the nodes that did not fit, as the screen would).
func _await_terrain_settled(limit_s: float) -> bool:
	var t0 := Time.get_ticks_msec()
	var quiet := 0
	var idle := 0
	var seen := -1
	while Time.get_ticks_msec() - t0 < limit_s * 1000.0:
		await get_tree().process_frame
		var busy_t := (_quad != null and not _quad._asked.is_empty()) if uses_quadtree() else (_terrain != null and _terrain.filling())
		quiet = 0 if busy_t else quiet + 1
		if quiet >= 12:
			return true
		var up: int = _quad.tiles_uploaded if uses_quadtree() and _quad != null else -1
		idle = idle + 1 if up == seen else 0
		seen = up
		if uses_quadtree() and idle >= SHOT_STALL_FRAMES:
			return false
	return false

## Two fingers: pinch zooms about the pivot, twist turns, the pair's centroid
## moving up or down tilts and moving sideways turns (the phone's `InputEventPanGesture` arm's sideways rotate, same
## sign and rate, 2026-12-15: a twist keeps the centroid still, so the two turns never count one motion twice).
## Each reading is against the last event's.
func _two_finger() -> void:
	var keys := _touches.keys()
	var a: Vector2 = _touches[keys[0]]
	var b: Vector2 = _touches[keys[1]]
	var dist := a.distance_to(b)
	var ang := (b - a).angle()
	var mid := (a + b) * 0.5
	if not _pinch.is_empty() and dist > 1.0 and float(_pinch["dist"]) > 1.0:
		var dm: Vector2 = mid - (_pinch["mid"] as Vector2)
		_vcam.zoom(dist / float(_pinch["dist"]))
		_vcam.orbit(-wrapf(ang - float(_pinch["ang"]), -PI, PI) - deg_to_rad(dm.x * ORBIT_DEG_PER_PX), deg_to_rad(dm.y * ORBIT_DEG_PER_PX))
	_pinch = {"dist": dist, "ang": ang, "mid": mid}

## Runs the §4.2 probe now and stores what it measured. The user's forced tier
## is kept (§4.4 forcing is a choice the user made, not a measurement).
func retest() -> void:
	if _busy:
		return
	_busy = true
	_note = ""
	_refresh()
	## Two frames so the "Testing" card is on screen before the probe's first
	## readback stalls the pipeline.
	await get_tree().process_frame
	await get_tree().process_frame
	_sv.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	## Never time a frame the user cannot see: if layout has not given the
	## SubViewport a real size yet, the result would describe a 2 x 2 render.
	if _sv.size.x < MIN_PROBE_PX or _sv.size.y < MIN_PROBE_PX:
		_sv.render_target_update_mode = SubViewport.UPDATE_WHEN_VISIBLE
		_busy = false
		_note = "The 3D test did not run: the 3D view had no size on screen (%d x %d px)." % [_sv.size.x, _sv.size.y]
		_refresh()
		return
	var r := await _gate.run(_sv)
	_sv.render_target_update_mode = SubViewport.UPDATE_WHEN_VISIBLE
	DccSettings.set_view3d_result(r)
	_busy = false
	_refresh()

## Opens the "Force tier" menu under its button, ticking the forced tier (Automatic when none is forced).
func _open_force_menu() -> void:
	var f := forced_tier()
	_force_menu.set_item_checked(0, f < 0)
	for t in View3DGate.TIER_NAMES.size():
		_force_menu.set_item_checked(t + 1, f == t)
	var r := _force_btn.get_global_rect()
	_force_menu.popup(Rect2i(Vector2i(r.position + Vector2(0, r.size.y)), Vector2i.ZERO))

## §4.4's "Force tier…". Automatic (-1) or a tier at or below the measured one
## applies at once; a tier above it asks first, with the failure classes this
## project has already hit, then runs that tier's check.
func request_force(t: int) -> void:
	var measured := View3DGate.effective_tier(result(), -1)
	if t < 0 or t <= measured:
		DccSettings.set_view3d_forced_tier(t)
		_note = ""
		_refresh()
		return
	## A fresh dialog each time: `DccWidgets.confirm()` frees it on either
	## answer. Hosted on the app (found by capability, as
	## `ViewportHost._announce_pan_mode` finds the shell) so the phone gets
	## its own dialog form; a probe hosting this node alone gets the desktop one.
	_warn = DccWidgets.confirm(_app_host(), "Force 3D %s?" % View3DGate.TIER_NAMES[t],
		force_warning(t, measured), "Force %s" % View3DGate.TIER_NAMES[t],
		func(): apply_force(t))
	## Desktop path only (the phone form is borderless and already wraps its
	## prose): `confirm()` sets `dialog_text` unwrapped, which clipped this
	## three-sentence warning to one line in the first capture
	## (`05_force_warning.png`). Wrap it and re-centre at a readable width.
	## An explicit height, because an autowrapped label asked to size itself
	## from width 0 collapses the body to nothing (second capture: only the
	## title bar drew). 460 x 220 holds the three sentences at the desktop font
	## (labelled judgement, checked in `_view3d_probe.gd` capture 05).
	## `dialog_autowrap` alone did not wrap here (the third capture still drew
	## one clipped line: `confirm()` turns `wrap_controls` off), so the label is
	## given its own width to wrap against.
	if not _warn.borderless:
		_warn.dialog_autowrap = true
		var lbl := _warn.get_label()
		lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		lbl.custom_minimum_size.x = 430
		_warn.min_size = Vector2i(460, 220)
		_warn.popup_centered(Vector2i(460, 220))

## The nearest ancestor that can present a phone dialog (`DccApp`), else self.
func _app_host() -> Node:
	var n: Node = get_parent()
	while n != null:
		if n.has_method("phone_fit") and n.has_method("is_phone"):
			return n
		n = n.get_parent()
	return self

## The warning §4.4 asks for: not only "may be slow", but the two failure
## classes already seen on test hardware, and what happens if it fails.
static func force_warning(t: int, measured: int) -> String:
	return ("This device passed the test for %s, not %s. Forcing a higher tier can freeze the app or reset the graphics driver; "
		+ "both have happened on test hardware (a Vulkan device loss, and a crash on an AMD card under this renderer). "
		+ "If %s fails here, 3D drops one tier and tells you why.") % [
		View3DGate.TIER_NAMES[measured], View3DGate.TIER_NAMES[t], View3DGate.TIER_NAMES[t]]

## Applies a forced tier above the measured one: runs `View3DGate.check_forced()`
## and stores the tier that held, which is lower than asked when the check
## failed, with the drop named in the card (§4.4). Never crashes on a failure:
## the gate reports it as data.
func apply_force(t: int) -> void:
	if _busy:
		return
	_busy = true
	_refresh()
	await get_tree().process_frame
	var measured := View3DGate.effective_tier(result(), -1)
	_sv.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	var c := await _gate.check_forced(_sv, t, measured)
	_sv.render_target_update_mode = SubViewport.UPDATE_WHEN_VISIBLE
	var held: int = c["tier"]
	## A force that dropped all the way to the measured tier is no longer a
	## force; storing it as one would print "forced" over a measured state.
	DccSettings.set_view3d_forced_tier(held if held > measured else -1)
	_note = String(c["note"])
	_busy = false
	_refresh()
