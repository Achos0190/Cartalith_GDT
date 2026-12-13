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

## **Ruling CT (owner, 2026-10-19):** the 3D view's vertical exaggeration
## defaults to true scale, 1.0x, not 2D's 3.4x relief default, which draws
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

var _box: SubViewportContainer
var _sv: SubViewport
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
## 3D-5: the picker for the quadtree tiers, made with the quadtree.
var _picker: View3DPick = null
var _picker_q: Object = null
## The measure marks' layer: a child control above the terrain that draws `_marks_source`'s cells projected onto it.
var _marks: Control = null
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

	_gate = View3DGate.new()
	add_child(_gate)
	## 3D-5: the measure marks' layer (above the terrain, below the card) and the touch hold's timer.
	_marks = Control.new()
	_marks.name = "Marks"
	_marks.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_marks.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_marks.draw.connect(_draw_marks)
	add_child(_marks)
	_hold = Timer.new()
	_hold.one_shot = true
	_hold.timeout.connect(_on_hold)
	add_child(_hold)
	_build_card()
	_refresh()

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
## drape is the 2D picture exactly; moving it relights the drape for the new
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

## The node-level debug view (§5, 3D-3): 0 off, 1 tint each node by its level,
## 2 the per-pixel level index (the B1 probe's).
func set_debug_levels(mode: int) -> void:
	if _quad != null:
		_quad.debug_levels = mode
	_refresh()

## The surface the camera clamps against: the quadtree's or Basic's.
func _surface_bound(x: float, z: float) -> float:
	return _quad.surface_bound(x, z) if uses_quadtree() and _quad != null else _terrain.surface_bound(x, z)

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
		return
	if not (_readable.is_valid() and bool(_readable.call())):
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
	var ppc := _vcam.cell_m / maxf(_vcam.metres_per_px(float(_sv.size.y)), 1e-9)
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
	if changed:
		_refresh()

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
	if _quad.tier_key() != quad_key() or not _quad_bound:
		_quad.bind(wg, _readable, quad_key())
		_quad_bound = true
	if _terrain.window().size() > 0 or _terrain.world_known():
		_terrain.clear("this tier draws the quadtree")
	_quad.set_boost(bool(_entry.get("ef9", false)), float(_entry.get("lod_entry_ppc", 0.0)))
	var vh := float(_sv.size.y)
	if not _quad.world_known() or not _vcam.has_world():
		_quad.update([0.0, 0.0, 0.0], [], 1.0, 0.0, _bridge)
		if not _quad.world_known():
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
	last_clamp_steps = _vcam.clamp_to_ground(_surface_bound)
	var pos := _vcam.position()
	var hag: float = float(pos[1]) - _quad.surface_bound(pos[0], pos[2])
	last_hag = hag
	_cam.rotation = _vcam.rotation()
	_cam.projection = Camera3D.PROJECTION_ORTHOGONAL if _vcam.ortho else Camera3D.PROJECTION_PERSPECTIVE
	if _vcam.ortho:
		_cam.size = _vcam.ortho_size
	var near := View3DCamera.near_for(hag)
	_cam.near = near
	_cam.far = maxf(_vcam.far_for(pos), near * 2.0)
	var f_px := vh / (2.0 * tan(deg_to_rad(View3DCamera.FOV_DEG) * 0.5))
	var ortho_ppc := _vcam.cell_m / maxf(_vcam.metres_per_px(vh), 1e-9) if _vcam.ortho else 0.0
	if _quad.update(pos, _cam.get_frustum(), f_px, ortho_ppc, _bridge):
		_refresh()
	## 3D-5: the measure marks follow the camera, so they are re-projected every frame they exist.
	if _marks != null and _marks_source.is_valid():
		var mk: Dictionary = _marks_source.call()
		if not (mk.get("points", PackedVector2Array()) as PackedVector2Array).is_empty() or _marks_drawn:
			_marks_drawn = not (mk.get("points", PackedVector2Array()) as PackedVector2Array).is_empty()
			_marks.queue_redraw()

## §3.9's input, on this node (it is `MOUSE_FILTER_STOP` and covers the map;
## the card and the navpad sit above it and take their own events first).
func _gui_input(event: InputEvent) -> void:
	if not draws_terrain():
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
			_two_finger()
		accept_event()
	elif event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		## A finger's emulated mouse events (device -1, `ViewportHost._is_touch_mouse`'s
		## test): the touch branch above already handled the finger.
		if mb.device < 0:
			return
		if mb.pressed and mb.button_index == MOUSE_BUTTON_WHEEL_UP:
			_vcam.zoom(ViewportHost.ZOOM_WHEEL_STEP)
		elif mb.pressed and mb.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			_vcam.zoom(1.0 / ViewportHost.ZOOM_WHEEL_STEP)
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
	if _picker == null or _picker_q != _quad:
		return NAN
	return _picker.height_at(x, z)

## **Ray-terrain picking** (§3.10, bar B8). `local` is a point in this control's own space (a mouse or touch position).
## Casts the camera's ray through it onto the surface the last frame drew (`View3DPick`, the vertex shader's own
## height law on the CPU) and answers `{gx, gy, x, y, z, t, ppc}`: the map cell coordinates (cell `s` centred at
## `s + 0.5`, the 2D map's `gx`/`gy`), the point in metres, the distance along the ray, and the ground scale there
## in screen px per cell. `{}` when nothing is drawn, the tier draws no quadtree (Basic: see `pick_note()`), or the
## ray meets no terrain; never a made-up cell.
func pick(local: Vector2) -> Dictionary:
	if not draws_terrain() or not uses_quadtree() or _quad == null or int(_quad.pose_serial) == 0 or _sv == null:
		return {}
	if size.x <= 0.0 or size.y <= 0.0 or _sv.size.x <= 0:
		return {}
	if _picker == null or _picker_q != _quad:
		_picker = View3DPick.new(_quad)
		_picker_q = _quad
	var spx := local * Vector2(_sv.size) / size
	var o_rel := _cam.project_ray_origin(spx)
	var d := _cam.project_ray_normal(spx)
	var c: Array = _quad.last_cam
	var hit := _picker.pick([float(c[0]) + o_rel.x, float(c[1]) + o_rel.y, float(c[2]) + o_rel.z], d)
	if hit.is_empty():
		return {}
	var cell: float = _quad.cell_m()
	var ppc: float = _quad.last_ortho_ppc
	if ppc <= 0.0:
		ppc = cell * _quad.last_f_px / maxf(cell, float(hit["t"]))
	return {"gx": float(hit["x"]) / cell + 0.5, "gy": float(hit["z"]) / cell + 0.5, "x": hit["x"], "y": hit["y"],
		"z": hit["z"], "t": hit["t"], "ppc": ppc}

## Why `pick()` answers nothing at the current tier, for a status line; "" when it can. Basic's single displaced patch
## (`view3d_terrain.gd`) mixes mip-filtered window and backdrop heights through a rim blend that has no CPU twin yet.
func pick_note() -> String:
	if not draws_terrain():
		return "3D is not drawing terrain"
	if not uses_quadtree():
		return "Picking in 3D needs the Standard or Full tier; this device draws Basic"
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
	if _quad == null or _picker == null or _picker_q != _quad or int(_quad.pose_serial) == 0 or _cam == null:
		return Vector2.INF
	var cm: float = _quad.cell_m()
	var x := (cell.x - 0.5) * cm
	var z := (cell.y - 0.5) * cm
	var y := _picker.height_at(x, z)
	if is_nan(y):
		return Vector2.INF
	var c: Array = _quad.last_cam
	var rel := Vector3(x - float(c[0]), y - float(c[1]), z - float(c[2]))
	if _cam.is_position_behind(rel):
		return Vector2.INF
	return _cam.unproject_position(rel) * size / Vector2(_sv.size)

func _draw_marks() -> void:
	if not _marks_source.is_valid() or _quad == null:
		return
	var m: Dictionary = _marks_source.call()
	var pts: PackedVector2Array = m.get("points", PackedVector2Array())
	if pts.is_empty():
		return
	if _picker == null or _picker_q != _quad:
		_picker = View3DPick.new(_quad)
		_picker_q = _quad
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

## Two fingers: pinch zooms about the pivot, twist turns, and the pair's
## centroid moving up or down tilts. Each reading is against the last event's.
func _two_finger() -> void:
	var keys := _touches.keys()
	var a: Vector2 = _touches[keys[0]]
	var b: Vector2 = _touches[keys[1]]
	var dist := a.distance_to(b)
	var ang := (b - a).angle()
	var mid := (a + b) * 0.5
	if not _pinch.is_empty() and dist > 1.0 and float(_pinch["dist"]) > 1.0:
		_vcam.zoom(dist / float(_pinch["dist"]))
		_vcam.orbit(-wrapf(ang - float(_pinch["ang"]), -PI, PI), deg_to_rad((mid.y - (_pinch["mid"] as Vector2).y) * ORBIT_DEG_PER_PX))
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
