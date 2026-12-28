class_name StylusTester
extends Control
## SH-9 (`STYLUS_HAPTICS_RESEARCH.md` section 8.1), in the spirit of Krita's tablet tester: a diagnostic that shows what
## the pointer actually reports -- pressure, tilt, tilt angle, the eraser flag, hover, buttons, report rate, the device
## id, the pressure span seen, and the last key and pan/magnify gesture. It is the owner's way to SEE what the Stylo 2
## sends on the Pad 3 (SH-0's "what does the pen report", without adb). Transplanted from
## `drafts/stylus-input/00_stylus_tester.gd` (Ruling EE: standard pointer input only).
##
## WHAT IT MUST NEVER DO: talk to the engine, the map or any world; write a `DccSettings` value; or show "no value" as
## a plausible number. A field the event class does not carry, or that Android's port never fills, reads "—"; a
## mouse's flat 1.0 is labelled as a mouse-like reading, never as a pen's pressure.
##
## HOW A POINTER REACHES HERE (`STYLUS_HAPTICS_RESEARCH.md` section 4.2, `StylusInput`): a pen and a mouse arrive as
## `InputEventMouseMotion` / `Button` with device >= 0; a finger as touch emulation (device -1) and as
## `InputEventScreenTouch/Drag`. Pressure, tilt (each axis the sine of the tilt angle) and `pen_inverted` live on the
## motion events; Android's port never sets `pen_inverted` and gives hover no fields, so those rows staying "no" and
## "—" on the Pad 3 is itself the measurement.

## Readout rows in display order. Each is a Label in `_rows`, keyed by name so a caller never pokes the tree.
const FIELDS := ["event", "source", "device", "pressure", "pressure span", "tilt", "tilt angle", "eraser flag",
	"hover", "contact", "rate Hz", "rate max", "last key", "gestures", "pen link", "pen battery", "pen firmware",
	"pen last", "sculpt maps", "paint maps", "colour maps"]

## Width over height above which the phone's tester is "landscape" and lays its rows in two columns. 1.3 is a judgement: the
## 6T's 569 x 341 dp landscape is 1.67 and its portrait 0.46, so anything between would do; a near-square window stays one column.
const LANDSCAPE_RATIO := 1.3

## Clear space around the readout column, in units. The figure the column has stood at since the tester was written.
const PAD := 16

## The tilt dial's radius on desktop and tablet (the size it has had since the tester was written), and on the phone, where
## it sits beside the title and buttons and is sized to their height (a judgement) so the column grows by nothing.
const DIAL_R := 48.0
const PHONE_DIAL_R := 32.0

## The strip at the right the text column keeps clear on desktop and tablet: the tilt dial (96) with 12 to the window's edge
## and 4 of air, the pressure bar centred above it (judgements). It was 64, for the bar alone, and the dial, 168 from the
## edge, lay under Reset and under the pen rows at 130 % and 150 % text.
const BAR_STRIP := 112

var _rows: Dictionary = {}
var _values: Dictionary = {}          ## field -> its current text; what `snapshot()` returns
var _event_times: Array[int] = []     ## ms timestamps within the last second: the rate is the count
var _p_min := 2.0                     ## pressure extremes seen while in contact; 2 / -1 are "none yet", never shown
var _p_max := -1.0
var _rate_max := 0
var _pen_link: PenLink = null         ## Ruling EK: the facade whose state the "pen ..." rows show; null when not bound
var _hover_seen := false
var _eraser_seen := false
var _pan_n := 0
var _mag_n := 0
## The live sample for `_draw`: position, pressure (-1 = none, never drawn as a bar), tilt, contact.
var _pos := Vector2.ZERO
var _has_pos := false
var _pressure := -1.0
var _tilt := Vector2.ZERO
var _down := false
var _ink := Color.WHITE
var _dim := Color.GRAY
var _accent := Color.ORANGE
var _panel := Color.BLACK
## The scroller around the readout column on desktop and tablet; null on the phone, whose column fits its screen.
var _scroll: ScrollContainer = null
## The phone's tilt dial, a control in the column's header so no readout lies on it; null on desktop and tablet, which
## draw it in the strip at the right (`BAR_STRIP`).
var _dial: Control = null

## Names the tester, makes it full-rect and focusable, reads its colours from the theme tokens and builds its UI.
func _ready() -> void:
	name = "StylusTester"
	mouse_filter = Control.MOUSE_FILTER_STOP
	focus_mode = Control.FOCUS_ALL
	## Anchors AND offsets: the anchors alone keep the 0 x 0 rect a new control has, whatever the window's size. The tester was
	## 0 x 0 on desktop and tablet until 2026-12-22, so only input over the text column reached it and nothing was drawn.
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_ink = DccTheme.c("text")
	_dim = DccTheme.c("text_secondary")
	_accent = DccTheme.c("accent")
	_panel = DccTheme.c("panel")
	_build_ui()

## A column of labelled readouts and a Reset button (on the phone, Reset and a Close under the title); plain Controls,
## so the tester has no dependency on any panel.
func _build_ui() -> void:
	var root := VBoxContainer.new()
	root.add_theme_constant_override("separation", 4)
	if DccTheme.is_phone():
		root.position = Vector2(PAD, PAD)
		add_child(root)
	else:
		_build_scroll().add_child(root)
	var title := Label.new()
	title.text = "STYLUS TESTER"
	title.add_theme_color_override("font_color", _accent)
	## The phone's header: title and buttons at the left, the tilt dial at the right.
	var head: Container = root
	if DccTheme.is_phone():
		var row := HBoxContainer.new()
		root.add_child(row)
		head = VBoxContainer.new()
		head.add_theme_constant_override("separation", 4)
		head.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(head)
		_dial = Control.new()
		_dial.name = "TiltDial"
		_dial.mouse_filter = Control.MOUSE_FILTER_IGNORE   ## a pen over it still reaches the tester
		_dial.custom_minimum_size = Vector2.ONE * (PHONE_DIAL_R * 2.0 + 2.0)
		_dial.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		_dial.draw.connect(func() -> void: _draw_dial(_dial, _dial.size * 0.5, PHONE_DIAL_R))
		row.add_child(_dial)
	head.add_child(title)
	## The phone's buttons sit under the title, not at the foot: the window is the screen, and in landscape
	## (341 units tall) the 24 rows run past its bottom edge, which put Reset and Close out of reach.
	var buttons: Container = HBoxContainer.new() if DccTheme.is_phone() else root
	if buttons != root:
		buttons.add_theme_constant_override("separation", 8)
		head.add_child(buttons)
	var hint := Label.new()
	hint.text = "Write and hover with the pen. A mouse reads a flat 1.0 held and no tilt; a finger is device -1."
	hint.add_theme_color_override("font_color", _dim)
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	if DccTheme.is_phone():
		## The phone's window is the screen (384-412 units wide), narrower than the 420 below plus the 16 margin, so the
		## column fills the window instead and the hint wraps to it (measured 2026-11-30: Reset ran 1 101 px wide on a
		## 1080 px handset). Desktop and tablet take the scroller's width.
		root.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 16)
	else:
		hint.custom_minimum_size = Vector2(420, 0)
	root.add_child(hint)
	## The phone's readout rows go in a grid: one column in portrait, TWO in landscape (569 x 341 dp, where the 21 single-column
	## rows ran 130 px past the bottom edge, measured 2026-12-01 by `tools/stylus_landscape_drive.gd`). The grid follows the
	## window's shape live (`resized`), so a rotation re-flows it. Long values (a pen link's reason) wrap inside their column
	## rather than widening it past the window. Desktop and tablet keep their single column, which scrolls in the 560 x 600 window (`_build_scroll`).
	var rows_parent: Container = root
	if DccTheme.is_phone():
		var grid := GridContainer.new()
		grid.columns = 1
		grid.add_theme_constant_override("h_separation", 12)
		grid.add_theme_constant_override("v_separation", 4)
		grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		root.add_child(grid)
		rows_parent = grid
		resized.connect(func() -> void: grid.columns = 2 if size.x > size.y * LANDSCAPE_RATIO else 1)
	for f in FIELDS:
		var line := Label.new()
		line.add_theme_color_override("font_color", _ink)
		## A long value wraps inside the column on every form. On desktop and tablet it used to run past the window's right
		## edge, and in a scroller with no sideways axis it would push the scrollbar out there with it.
		line.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		line.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_rows[f] = line
		rows_parent.add_child(line)
		_put(f, "—")
	for k in ["sculpt", "paint", "colour"]:
		_put(k + " maps", DccSettings.pressure_effect_text(k, -1.0))
	var reset := Button.new()
	reset.text = "Reset observed span"
	reset.pressed.connect(reset_observed)
	buttons.add_child(reset)
	if DccTheme.is_phone():
		## The phone shows the window full screen, where an embedded window's title bar (and its X) sits above the
		## screen's top edge, so the tester carries its own Close; it asks the window to close, which frees it
		## (`open_in_window`'s `close_requested` hook), exactly as the X does elsewhere.
		var close := Button.new()
		close.text = "Close"
		close.pressed.connect(func(): get_window().close_requested.emit())
		buttons.add_child(close)

## Desktop and tablet: the scroller that keeps every readout and Reset reachable in the fixed 560 x 600 window (Ruling LC
## item 17: the window keeps its size, its content scrolls). Fills the tester, and returns the padded box the column goes in.
## The column used to sit in the bare `Control`, which neither grows a window nor scrolls, so with the
## rows added on 2026-11-09 a larger text size put the last ones and Reset past the bottom edge (Reset ends at y 748 at 150 %). `follow_focus` brings Reset into view when Tab reaches it. Every pointer event still bubbles
## from here to the tester's own `_gui_input` (a container's mouse filter is PASS). A finger drag scrolls and is still read; a
## pen or mouse stroke only reads, because Godot 4.8's `ScrollContainer` drags its content for touch events alone
## (`_fx12p_probe.gd` holds both, so an engine change that lets a pen drag the rows turns it red).
func _build_scroll() -> MarginContainer:
	_scroll = ScrollContainer.new()
	_scroll.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_scroll.add_theme_stylebox_override("panel", StyleBoxEmpty.new())   ## the theme's 10 x 6 inset would shift the column off PAD
	_scroll.follow_focus = true
	_scroll.gui_input.connect(_keep_pan)
	add_child(_scroll)
	var pad := MarginContainer.new()
	pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for side in ["left", "top", "right", "bottom"]:
		pad.add_theme_constant_override("margin_" + side, BAR_STRIP if side == "right" else PAD)
	_scroll.add_child(pad)
	return pad

## Counts a pan gesture and stops it before the scroller handles it (`gui_input` is emitted first): a scroller that moves on
## one accepts it, and the "gestures" row this window exists to show would miss it. Must leave every other event alone.
func _keep_pan(event: InputEvent) -> void:
	if event is InputEventPanGesture:
		_gui_input(event)
		_scroll.accept_event()

## Page Up/Down and Home/End move the readouts while the tester has the focus, which it takes on opening and gets back with
## Shift+Tab from Reset. The key is still shown under "last key": this only adds the movement.
func _scroll_by_key(k: InputEventKey) -> void:
	if _scroll == null:
		return
	var page := int(_scroll.size.y)
	match k.keycode:
		KEY_PAGEDOWN: _scroll.scroll_vertical += page
		KEY_PAGEUP: _scroll.scroll_vertical -= page
		KEY_HOME: _scroll.scroll_vertical = 0
		KEY_END: _scroll.scroll_vertical = int(_scroll.get_v_scroll_bar().max_value)

## Ruling EK: shows the Stylo 2 Pen link in the four "pen ..." rows. A value the link does not have reads "—" followed
## by the reason (never `0 %`). Reads the facade only; it never starts the link or changes a setting.
func bind_pen_link(link: PenLink) -> void:
	_pen_link = link
	if link == null:
		for f in ["pen link", "pen battery", "pen firmware"]:
			_put(f, "— (no Pen link in this window)")
		return
	link.state_changed.connect(func(_s): _show_pen_link())
	link.info_changed.connect(_show_pen_link)
	link.pen_event.connect(func(_k, _d): _put("pen last", link.last_action() if link.last_action() != "" else _d))
	_show_pen_link()

## Puts the pen link's state, battery and firmware into the readout. A figure the link does not have is shown as a dash
## with its reason, never as 0 or an empty string.
func _show_pen_link() -> void:
	var link := _pen_link
	if link == null:
		return
	var why := link.reason()
	_put("pen link", link.state() if why == "" else "%s (%s)" % [link.state(), why])
	_put("pen battery", "%d %%" % link.battery() if link.battery() >= 0 else "— (%s)" % (why if why != "" else "not reported"))
	_put("pen firmware", link.firmware() if link.firmware() != "" else "— (%s)" % (why if why != "" else "not reported"))

## Writes one readout row and records it for `snapshot()`.
func _put(field: String, value: String) -> void:
	_values[field] = value
	if _rows.has(field):
		(_rows[field] as Label).text = "%s: %s" % [field, value]

## The readouts as text, by field; what a probe (or a bug report) reads instead of the Labels.
func snapshot() -> Dictionary:
	return _values.duplicate()

## Clears the observed extremes; the live readouts keep updating.
func reset_observed() -> void:
	_p_min = 2.0
	_p_max = -1.0
	_rate_max = 0
	_hover_seen = false
	_eraser_seen = false
	_pan_n = 0
	_mag_n = 0
	_put("pressure span", "—")
	_put("rate max", "—")
	_put("gestures", "—")

## Every input event this control sees. It reads the pointer classes a pen can arrive as and the gestures and keys
## that matter to pen work, never assuming a field exists on the wrong class.
func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		var mm := event as InputEventMouseMotion
		feed("MouseMotion", mm.device, mm.position, mm.pressure, mm.tilt, mm.pen_inverted,
			(mm.button_mask & MOUSE_BUTTON_MASK_LEFT) != 0, true)
	elif event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		## A button event carries no pressure or tilt: a press is contact, a release is not.
		feed("MouseButton", mb.device, mb.position, 0.0, Vector2.ZERO, false, mb.pressed, false)
	elif event is InputEventScreenDrag:
		var sd := event as InputEventScreenDrag
		feed("ScreenDrag#%d" % sd.index, sd.device, sd.position, sd.pressure, sd.tilt, sd.pen_inverted, true, true)
	elif event is InputEventScreenTouch:
		var st := event as InputEventScreenTouch
		feed("ScreenTouch#%d" % st.index, st.device, st.position, 0.0, Vector2.ZERO, false, st.pressed, false)
	elif event is InputEventPanGesture:
		_pan_n += 1
		_put("gestures", "pan %d, magnify %d" % [_pan_n, _mag_n])
	elif event is InputEventMagnifyGesture:
		_mag_n += 1
		_put("gestures", "pan %d, magnify %d" % [_pan_n, _mag_n])
	elif event is InputEventKey and (event as InputEventKey).pressed:
		var k := event as InputEventKey
		_put("last key", "keycode %d, physical %d%s" % [k.keycode, k.physical_keycode,
			"  (KEY_UNKNOWN: a key Godot's table has no name for)" if k.keycode == KEY_UNKNOWN else ""])
		_scroll_by_key(k)

## Folds one pointer sample into the readouts. `has_fields` is false for an event class that carries no pressure or
## tilt (a button, a touch), whose pressure and tilt are then "—" -- not 0 and not 1. Public so a probe can feed it.
func feed(klass: String, device: int, pos: Vector2, pressure: float, tilt: Vector2, inverted: bool, down: bool,
		has_fields: bool) -> void:
	_pos = pos
	_has_pos = true
	_down = down
	var now := Time.get_ticks_msec()
	_event_times.append(now)
	while _event_times.size() > 0 and now - _event_times[0] > 1000:
		_event_times.remove_at(0)
	var rate := _event_times.size()
	_rate_max = maxi(_rate_max, rate)

	var finger := StylusInput.is_finger(device)
	var signature := has_fields and StylusInput.has_pen_signature(pressure, tilt, inverted)
	var source := "—"
	if finger:
		source = "finger (device -1, touch emulation)"
	elif signature:
		source = "pen (pressure strictly between 0 and 1, tilt or eraser flag)"
	elif has_fields and down:
		source = "mouse-like (a flat 1.0 held, no tilt) -- or a pen pressed to exactly 1.0 with no tilt"
	elif has_fields:
		source = "pointer hovering (Android gives hover no fields)"
	else:
		source = "button or touch event (carries no pen fields)"

	# pressure: only where the event class carries one, and labelled for what it is
	_pressure = -1.0
	if not has_fields:
		_put("pressure", "—")
	elif finger:
		_pressure = pressure
		_put("pressure", "%.4f  (the finger's own, not a pen's)" % pressure)
	elif signature:
		_pressure = pressure
		_put("pressure", "%.4f" % pressure)
		if down:
			_p_min = minf(_p_min, pressure)
			_p_max = maxf(_p_max, pressure)
	elif down:
		_put("pressure", "%.4f  (mouse-like, not a pen reading)" % pressure)
	else:
		_put("pressure", "—  (hover: none reported)")

	# Ruling EM item 3: what this reading does on each tool under the stored Pressure controls choice. Only a pen
	# reading counts as pressure; everything else is "no pen pressure", so the tester never invents a multiplier.
	var pen_p := pressure if (signature and not finger) else -1.0
	_put("sculpt maps", DccSettings.pressure_effect_text("sculpt", pen_p))
	_put("paint maps", DccSettings.pressure_effect_text("paint", pen_p))
	_put("colour maps", DccSettings.pressure_effect_text("colour", pen_p))

	# tilt: each axis is sin(angle from vertical)
	_tilt = Vector2.ZERO
	if has_fields and not finger and tilt != Vector2.ZERO:
		_tilt = tilt
		_put("tilt", "(%.3f, %.3f)" % [tilt.x, tilt.y])
		_put("tilt angle", "%.1f deg from vertical" % rad_to_deg(asin(clampf(tilt.length(), 0.0, 1.0))))
	elif has_fields and not finger and signature:
		_put("tilt", "(0, 0)  (none reported)")
		_put("tilt angle", "—")
	else:
		_put("tilt", "—")
		_put("tilt angle", "—")

	var hovering := has_fields and not down and not finger
	if hovering:
		_hover_seen = true
	if inverted and not finger:
		_eraser_seen = true
	_put("event", klass)
	_put("source", source)
	_put("device", str(device))
	_put("pressure span", ("%.4f .. %.4f" % [_p_min, _p_max]) if _p_max >= 0.0 else "—")
	_put("eraser flag", ("yes" if inverted else "no") + ("  (seen this session)" if _eraser_seen
		else "  (Android's port never sets it)"))
	_put("hover", ("hovering" if hovering else "no") + ("  (hover seen this session)" if _hover_seen else ""))
	_put("contact", "down" if down else "up")
	_put("rate Hz", str(rate))
	_put("rate max", str(_rate_max))
	queue_redraw()

## A pressure bar, a tilt needle and a ring at the pointer that fills with pressure. Pure drawing from the live state;
## no bar is drawn for "no pressure".
func _draw() -> void:
	var r := size
	if r.x <= 0.0 or r.y <= 0.0:
		return
	## Desktop and tablet: the dial at the foot of the clear strip. The phone's dial is `_dial`.
	var dial := dial_rect()
	var bar := bar_rect()
	draw_rect(bar, _panel)
	draw_rect(bar, _dim, false, 1.0)
	if _pressure >= 0.0:
		var h := bar.size.y * clampf(_pressure, 0.0, 1.0)
		draw_rect(Rect2(bar.position.x, bar.end.y - h, bar.size.x, h), _accent)
	if _dial == null:
		_draw_dial(self, dial.get_center(), DIAL_R)
	else:
		_dial.queue_redraw()
	if _has_pos:
		draw_arc(_pos, 18.0, 0.0, TAU, 32, _ink, 1.5)
		if _pressure > 0.0:
			draw_arc(_pos, 18.0, -PI * 0.5, -PI * 0.5 + TAU * clampf(_pressure, 0.0, 1.0), 24, _accent, 3.0)

## Where the pressure bar is drawn, in the tester's own units: on desktop and tablet in the clear strip above the dial
## (`BAR_STRIP`); on the phone inside the column's `PAD` margin at the right, 8 wide, where no readout reaches (it was
## 56 to 32 units in, over the rows). Public, as `dial_rect()`.
func bar_rect() -> Rect2:
	if _dial != null:
		return Rect2(size.x - 12.0, 80.0, 8.0, maxf(size.y - 160.0, 10.0))
	var dial := dial_rect()
	return Rect2(dial.get_center().x - 12.0, 80.0, 24.0, maxf(dial.position.y - 8.0 - 80.0, 10.0))

## Where the tilt dial is drawn, in the tester's own units. Public so a probe can hold that no readout lies on it.
func dial_rect() -> Rect2:
	if _dial != null:
		return get_global_transform().affine_inverse() * _dial.get_global_rect()
	var r := Vector2.ONE * DIAL_R
	return Rect2(size - r - Vector2(12.0, 16.0) - r, r * 2.0)

## The tilt dial on `on` (the tester, or the phone's `_dial` control): a circle of `radius` about `at` and, when a tilt
## is reported, a needle towards it. Must be called from `on`'s own draw.
func _draw_dial(on: CanvasItem, at: Vector2, radius: float) -> void:
	on.draw_circle(at, radius, _panel)
	on.draw_arc(at, radius, 0.0, TAU, 48, _dim, 1.0)
	if _tilt != Vector2.ZERO:
		on.draw_line(at, at + _tilt * radius, _accent, 2.0)

## Opens the tester in its own window under `parent`. Used by `Preferences > Stylus > Stylus tester...`; the window
## frees itself on close. Returns the tester so a caller can read `snapshot()`.
static func open_in_window(parent: Node) -> StylusTester:
	var w := Window.new()
	w.title = "Stylus tester"
	w.size = Vector2i(560, 600)
	w.transient = true
	w.close_requested.connect(w.queue_free)
	var t := StylusTester.new()
	w.add_child(t)
	parent.add_child(w)
	## Bound AFTER the window is in the tree: `_ready` builds the rows and writes their dashes, which would
	## otherwise overwrite what the binding just showed.
	t.bind_pen_link(parent.get("pen_link") as PenLink)
	## On a phone, the shell's own window path (as every other free-floating window): full screen, content-scaled
	## by the phone unit, then the 44-unit tap floor. A bare `popup_centered()` drew it at the desktop's 560 x 600
	## px with 13 px text on a 1080 px handset (`tools/phscale_audit_drive.gd`, 2026-11-30). Must never scale the
	## tester twice: `phone_fit(w, 1.0)` adds only the floor, the content scale carries the unit.
	if DccWidgets.phone_present(w, parent):
		if parent.has_method("phone_fit"):
			parent.phone_fit(w, 1.0)
		## `_ready()` anchored the tester full-rect while the window was still its 560 x 600 default, and a window popped up
		## at the screen's size afterwards left it 127 x 0 dp (measured 2026-12-01, landscape 1600 x 960 at density 2.8125):
		## the column inside took its own minimum size, wrapped narrow, and the canvas the pen draws on was a zero-height strip.
		## Anchoring again now that the window has its size makes the tester the whole screen.
		t.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	else:
		w.popup_centered()
	t.grab_focus()
	return t
