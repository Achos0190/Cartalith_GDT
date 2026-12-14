extends PopupPanel
## `MAP_CONTEXT_SCOPE.md` §4 and §9.1 -- **the context card**, CM-2. The
## desktop and tablet presenter for `context_broker.gd`'s merged rows; it
## replaced CX-01's `PopupMenu` there. The phone keeps that `PopupMenu`,
## re-presented as its L4 sheet (`phone_present_popup`) -- the phone's own
## noun surface is CM-5.
##
## **Why a `PopupPanel` and not a `PopupMenu`** (§9.1): a `PopupMenu` cannot
## hold a header readout, a disabled row's reason on the row itself, or an
## inline parameter row. Every one of those is a §4.1 requirement.
##
## ## Structure, top to bottom (§4.1's order, which never changes)
##
##   header    the object the verbs act on (`Vhal Serai · town`), or `Here`;
##             second line: elevation · biome · cell → km (`sample_cell`)
##   filter    only while the user is typing: the text, and nothing else
##   Select ▸  when two or more things are under the pointer; opens the hit
##             list (the nearest `SELECT_CAP`) in place of the sections
##   sections  DRAFT · TOOL · OBJECT · PLACE HERE · GO / MEASURE · INFO,
##             each only when it has a row. Within a section a provider's
##             order is kept, except that `danger` rows sort last behind a
##             rule (§3's `danger`)
##
## A row with `children` opens **one** submenu in place: the card's body is
## replaced by a `‹ BACK · <title>` band and the children (§4.2, "no sixth
## level"). Select ▸ is the same mechanism with the hit list as children.
##
## ## Rows
##
##   action    label left, hint right (`▸` for a submenu, or the row's
##             `shortcut`). Click, or Enter on the highlighted row
##   disabled  label in `text_dim`, the reason on its own line under it in
##             `accent_hover` -- always drawn, never only a tooltip (§4.2).
##             Not reachable by the keyboard: there is nothing to run
##   param     label, `−`, value, `+` (§4.1's Tool section, inline). The
##             action's `param` is `{"value": Callable -> String, "step":
##             Callable(dir: int)}`; Left / Right step the highlighted one
##
## ## Keyboard (§4.2)
##
## Up / Down move the highlight over the rows that can act; Enter runs it
## (or opens its submenu); Right opens a submenu; Left goes back from one
## (also clearing the filter), as does Backspace on an empty filter; Left /
## Right step a param row; any printable character filters the rows by label (a submenu row also matches on its
## children's labels); Backspace edits the filter; Esc closes (the `Popup`'s
## own `ui_cancel`). Handled on `window_input`, the event path an embedded
## popup actually receives.
##
## ## Palette
##
## Built fresh on every `open()` from `DccTheme.c()`, so it always matches the
## palette at the moment it is seen (the reason `style_popup()` restyles on
## `about_to_popup`). The design canvas (`design/map-context-2026-09-25/
## Main.dc.html`, the card's `<div ... width: 286px; background: #16181a`)
## is dark-only; the token for each of its literals is chosen for the pair
## that matters, text against the card's own ground, and measured in both
## palettes by `_ctxcard_probe.gd`:
##
##   canvas             token           why
##   #16181a ground     `raised`        #17191a dark -- one step from the canvas
##   #555b60 border     `text_ghost`    #5f6468; `border` (16 % white) is the
##                                      dimmer outline the owner's contrast
##                                      pass replaced
##   #e8ebec / #eef0f1  `text_bright`   title and row labels
##   #b8bdc1 / #b0b5b9  `text_secondary` subtitle, section bands, hints
##   #a0a6aa disabled   `text_dim`      still >= 4.5 : 1 on the ground
##   #ebc080 reason     `accent_hover`
##   #f29c8c danger     `block`
##   #e0a34a Select/BACK `accent` on dark, `accent_hover` on light
##                                      (`_accent_ink()` has the measurement)
##   #3a3e42 rules      `line`

## §9.1's cap on the Select ▸ list: "nearest first, capped at 8".
const SELECT_CAP := 8

## Band title for each broker section id (§4.1's order is the broker's, not this
## table's). An unknown id falls back to its upper-cased name in
## `_section_title()`; the TOOL and CARTO PLACE variants are applied there.
const SECTION_TITLES := {
	"draft": "DRAFT", "tool": "TOOL", "object": "OBJECT", "note": "NOTE",
	"place": "PLACE HERE", "go": "GO / MEASURE", "info": "INFO",
}

## The shell (`DccApp`) passed to `setup()`; the popup's `about_to_popup` handler calls its
## `pause_for_context_surface()`. Required, as the `setup` doc says.
var app
## What `open()` was given. `_all_hits` is every hit under the pointer, which
## Select ▸ lists even after a pick narrowed the request's own `hits` to one.
var _req: Dictionary = {}
## The action list `open()` was given; `_build_main` draws a row per entry.
var _actions: Array = []
## Every hit under the pointer (`all_hits`, falling back to `hits`, from the request in `open`);
## `_build_main` offers Select only when there are two or more and no filter.
var _all_hits: Array = []
## Called with the chosen hit when a Select ▸ entry is run; the broker
## re-resolves for that object and calls `open()` again.
var _on_select: Callable = Callable()
## Screen point the card opens at, from `open`; `_target_rect` places the card relative to it.
var _anchor := Vector2.ZERO
## CM-4 (`MAP_CONTEXT_SCOPE.md` §7.1): `""` (default) keeps `_target_rect()`'s
## plain pointer-relative placement (right of the anchor, flipped only at a
## screen edge) -- every presentation except the tablet's touch-hold. `"left"`
## / `"right"` is the side away from the dominant hand for that one gesture;
## still flips to the other side rather than clipping if THAT side does not
## fit either, so the edge-flip guarantee holds regardless of hand.
var _dock_side := ""
## Coordinator review, 2026-09-27 -- see `open()`'s own doc. 0.0 outside the
## ring+card-together presentations.
var _ring_clear := 0.0
## CQ-5: how far BELOW `_anchor` the ring's footprint reaches, the ring dock included (the dock hangs under the disc,
## further down than `_ring_clear`). 0.0 outside a ring+card presentation. Read only by `_target_rect()`'s vertical
## fallback, for a pane too narrow to put the card beside the ring.
var _ring_down := 0.0
## Coordinator review, 2026-09-27 (overlap follow-up) -- see `set_ring_clear()`'s
## own doc. `_sub_x` is the open SUB-ring's own centre-x, in the same space as
## `_anchor`; `_sub_clear` is its `radius + slot * 0.5`. Both 0.0 whenever no
## sub-ring is open beside this card.
var _sub_x := 0.0
## The open sub-ring's `radius + slot * 0.5` (see the comment above); set by `open` and
## `set_ring_clear`, 0.0 when no sub-ring is open.
var _sub_clear := 0.0
## `{}` for the sections; else `{"title": String, "rows": Array}` -- the one
## submenu level §4.2 allows.
var _sub: Dictionary = {}
## The card's search-filter text; reset to "" by `open`, and `_rebuild` branches on whether it is
## empty.
var _filter := ""
## The rows the keyboard can reach, in drawn order: `{node, kind, action}`.
var _nav: Array = []
## Index into `_nav` of the keyboard-focused row, -1 for none; reset by `_rebuild`, read by
## `focused_row`.
var _focus := -1
## The `VBoxContainer` the card's sections are rebuilt into, created in `setup` inside `_scroll`.
var _body: VBoxContainer
## The card's `ScrollContainer` (horizontal scrolling disabled), created in `setup`.
var _scroll: ScrollContainer


## One-time construction: names the popup, builds the scroll + body container the
## card is drawn into, and hooks the pause/resume of the world to the popup's own
## show/hide signals (§9.4). The scroll's `panel` box is emptied on purpose, or
## the shell theme paints over the card's ground. Must be called once, before
## `open()`; `app` is required (the signal handlers dereference it).
func setup(p_app) -> void:
	app = p_app
	name = "ContextCard"
	window_input.connect(_on_card_window_input)
	wrap_controls = true
	transparent_bg = true
	_scroll = ScrollContainer.new()
	## Horizontal off, so the body's width IS the card's width (MISTAKES.md:
	## a disabled axis folds the child's minimum into the container's -- here
	## that is wanted); vertical on, so a long card scrolls inside the screen.
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO
	## Empty, or the shell theme's own `ScrollContainer` box paints over the
	## card's ground (measured: the card drew `bg` #0d0e0f, not `raised`).
	_scroll.add_theme_stylebox_override("panel", DccTheme.empty())
	add_child(_scroll)
	_body = VBoxContainer.new()
	_body.add_theme_constant_override("separation", 0)
	_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_scroll.add_child(_body)
	window_input.connect(_on_window_input)
	## CM-2 residual (`MAP_CONTEXT_SCOPE.md` §9.4): "The world pauses under an
	## open surface." `about_to_popup`/`popup_hide` are `Window`'s own signals
	## (this is a `PopupPanel`), so they fire for every path that shows or
	## hides the card -- `_place()`'s `popup()` call and whatever closes it
	## (Esc via the `Popup`'s own `ui_cancel`, a row's `callable`, tap-outside,
	## `context_broker.gd::present()` reopening it for Select ▸) -- with no
	## second bookkeeping var needed here.
	about_to_popup.connect(func(): app.pause_for_context_surface())
	popup_hide.connect(func(): app.resume_from_context_surface())


## Accent-coloured TEXT (Select ▸, BACK, a param's value). `accent` itself
## on dark -- the canvas's #e0a34a, 8.7 : 1 on the card -- but `accent_hover`
## on light, because the light `accent` #a4650f measured **4.22 : 1** on the
## light card (`_ctxcard_probe.gd` leg P), under the 4.5 floor. The light
## `accent_hover` #8a5309 is the same hue a step darker.
static func _accent_ink() -> String:
	return "accent" if DccTheme.is_dark() else "accent_hover"


## Whether the tablet/touch density applies (`DccTheme.is_tablet()`); selects
## the per-density figures in `_m()`.
func _touch() -> bool:
	return DccTheme.is_tablet()


## The figures the canvas authors per density: `Main.dc.html` (CW 286, ROWH
## 28, 12 px rows, 12 px padding) and `Tablet.dc.html` (CW 320, ROWH 44, 14 px
## rows, 14 px padding).
func _m(key: String) -> int:
	var t := _touch()
	match key:
		"w": return 320 if t else 286
		"row": return 44 if t else 28
		"param_row": return 48 if t else 28
		"pad": return 14 if t else 12
		"fs_row": return 14 if t else 12
		"fs_title": return 16 if t else 13
		"fs_sub": return 13 if t else 11
		"fs_band": return 11 if t else 9
		"fs_hint": return 13 if t else 10
		"step_btn": return 36 if t else 22
	return 0


## `anchor` is in the space of the viewport this card pops into (the one
## `app` is in). `actions` is the broker's merge, already in §4.1's order.
## `ring_clear` (coordinator review, 2026-09-27): how far, in px, `_target_rect()`
## must additionally clear `anchor` before it starts offsetting the card --
## `context_broker.gd::present()`'s own header has the full reasoning. 0.0
## (default) is the plain-click case with no ring open beside this card,
## which keeps `_target_rect()`'s original 10/6 px offset exactly as it was.
func open(req: Dictionary, actions: Array, anchor: Vector2, on_select: Callable,
		dock_side: String = "", ring_clear: float = 0.0, sub_x: float = 0.0,
		sub_clear: float = 0.0, ring_down: float = 0.0) -> void:
	_req = req
	_actions = actions
	_all_hits = req.get("all_hits", req.get("hits", []))
	_on_select = on_select
	_anchor = anchor
	_dock_side = dock_side
	_ring_clear = ring_clear
	_ring_down = ring_down
	_sub_x = sub_x
	_sub_clear = sub_clear
	_sub = {}
	_filter = ""
	_rebuild()
	_hook_click_through()
	_place()


## The frame a press last closed this card from `_on_root_window_input`, or -1. A card opened again in that very
## frame (the next marker's card, opened by the same press) is popped up one idle step later: measured, Godot
## closes a popup that is shown while its own press is still being routed, so the new card was gone again in
## the same frame (hide, popup, hide in frame 174 of the probe's trace) unless it waited.
var _through_frame := -1


## **Click-through** (owner choice "Click-through", 2026-11-14; `OUTSTANDING_WORK.md` row "Marker card click-through").
## An embedded `PopupPanel` closes on a press outside it AND consumes that press, so with CL-3's card open
## (`d2a8b6a3`) the next map click only closed the card: a select, a pan start or a wheel notch was lost (measured:
## the press is gone, the release still arrives, so a settlement click selected without opening its card and a
## wheel or middle-drag did nothing). The owner's rule is that the click closes the card AND does what it
## would otherwise do, so this closes the card from the root window's `window_input`, which Godot emits BEFORE it
## routes the event to its embedded sub-windows: the card is already hidden when the popup logic looks, nothing
## is consumed here, and the press reaches the map, a dock or a menu as if no card had been open.
## Hooked once, at the first `open()` (the card is not in the tree during `setup()`), on the root window. It
## never handles the event, and a press inside the card's own window (shadow margin included) is left alone, so
## the card's rows work as before; Esc still closes it through the `Popup`'s own `ui_cancel`.
func _hook_click_through() -> void:
	if not is_inside_tree():
		return
	var root := get_tree().root
	var cb := Callable(self, "_on_root_window_input")
	if not root.window_input.is_connected(cb):
		root.window_input.connect(cb)
	## A card under a native pop-out has its own embedder, and a press in THAT window never reaches the root's
	## `window_input`; it is hooked the same way, so a click in the popped viewer closes the card and goes on to the
	## viewer (the rule the main window follows). Bound with the window so a press in a window the card has left is ignored.
	var pw := get_parent() as Window
	if pw != null and pw != root:
		var cb2 := Callable(self, "_on_host_window_input").bind(pw)
		if not pw.window_input.is_connected(cb2):
			pw.window_input.connect(cb2)


## Whether `k` is a shortcut chord: a fresh press (not an echo) with Ctrl, Alt or Meta held, on a key that is not
## itself a modifier. A bare key, Shift+letter included, is never one: those are the card's own (its filter typing).
func _is_shortcut(k: InputEventKey) -> bool:
	if not k.pressed or k.echo:
		return false
	if k.keycode in [KEY_CTRL, KEY_ALT, KEY_META, KEY_SHIFT]:
		return false
	return k.ctrl_pressed or k.alt_pressed or k.meta_pressed


## The root window's pre-routing look at every event (see `_hook_click_through`): a press (mouse button, wheel
## included, or a finger's touch) outside this card's window hides the card and is otherwise ignored; so does a
## shortcut chord (below).
## Does nothing while the card is hidden or when it is a native window (it then has its own pointer
## routing, and its screen position is not the root's).
func _on_root_window_input(ev: InputEvent) -> void:
	_press_outside(ev, get_parent() == null or get_parent().get_viewport() == get_tree().root)


## The same look at a press in the pop-out window this card sits under (see `_hook_click_through`); `pw` is the window
## whose signal fired, ignored once the card has moved to another window. Its coordinates are the card's own.
func _on_host_window_input(ev: InputEvent, pw: Window) -> void:
	if get_parent() == pw:
		_press_outside(ev, true)


## The shared body of both hooks. `same_space` is whether `ev.position` is in the space the card's `position` is in
## (the root's events for a card under the app, the pop-out's own for a card under it). A press from the OTHER window
## is never inside this card, so it always closes it.
func _press_outside(ev: InputEvent, same_space: bool) -> void:
	if not visible or not is_embedded():
		return
	var at := Vector2.ZERO
	if ev is InputEventMouseButton and (ev as InputEventMouseButton).pressed:
		at = (ev as InputEventMouseButton).position
	elif ev is InputEventScreenTouch and (ev as InputEventScreenTouch).pressed:
		at = (ev as InputEventScreenTouch).position
	elif ev is InputEventKey and _is_shortcut(ev as InputEventKey):
		## A SHORTCUT (a chord with Ctrl, Alt or Meta; never a bare key, which is the card's own: arrows, Enter, its
		## filter typing). The card is the focused window, so a shortcut pressed while it is open reached the card and
		## nothing else (measured: Ctrl+J, Ctrl+F and Ctrl+Z all dead with a card up). It closes the card and goes on
		## to the shell, the same click-through rule for the keyboard. Esc keeps closing the card by itself.
		hide()
		return
	else:
		return
	if same_space and Rect2(Vector2(position), Vector2(size)).has_point(at):
		return
	_through_frame = Engine.get_process_frames()
	hide()


## **CQ-5: the card must not swallow the finger that opened it.** On a tablet the hold that opens the ring opens
## this card in the same frame, and the finger is still down: it is tracked, a slide selects a slot or a dock chip
## and the lift decides (`map_overlay.gd::_touch_ring_active`). An embedded `PopupPanel` is the focused window the
## moment it shows, and the viewport hands a focused embedded window every mouse event, so the finger's motion and its
## lift reached this card and never the map (measured by `_quickbar_tablet_probe.gd` at the Pad's class: after the
## hold, a slide left `_last_mouse_local` at (0, 0) and no slot or dock chip was ever hovered; with the card hidden
## the same slide hovered). Every hold, slide and lift of the ring on a touch screen was dead for that reason.
## This hands the motion and the lift back to the map, in its own coordinates, and marks them handled here so a
## card row under the finger does not also fire. Only while the map says the ring gesture is tracking a finger, only
## for an emulated (touch) mouse event or on a handset, and only motion and the left button's release; after the lift
## the card is an ordinary window again.
## **The desktop's right button, the same way (2026-12-13).** A still right-button hold opens the card beside the ring
## while the button is down (`radial_ring.gd`'s `hold_fired`), and the card swallowed the right-button drag and release
## exactly as it did the finger: no slot or dock chip lit and the release left the ring open (`ringdock_repaint_drive.gd`
## on the desktop, real mouse events through `Input.parse_input_event`). So, while the map says a right-button press is
## outstanding (`MapOverlay.rmb_ring_active`), motion with the right button held and the right button's release are
## handed back too. A real mouse (device 0) is accepted here; the right-button mask on motion keeps a stale press from
## stealing plain hover over the card's rows.
func _on_card_window_input(ev: InputEvent) -> void:
	if not visible or not is_embedded() or app == null:
		return
	var mm := ev as InputEventMouseMotion
	var mb := ev as InputEventMouseButton
	if (mm == null and mb == null) or (mb != null and mb.pressed):
		return
	var ov = app.viewport.overlay if app.viewport != null else null
	if ov == null:
		return
	var device: int = mm.device if mm != null else mb.device
	var touch: bool = ov.touch_ring_active() and (device < 0 or OS.has_feature("mobile")) \
		and (mm != null or mb.button_index == MOUSE_BUTTON_LEFT)
	var rmb: bool = ov.rmb_ring_active() and (
		(mm != null and (mm.button_mask & MOUSE_BUTTON_MASK_RIGHT) != 0)
		or (mb != null and mb.button_index == MOUSE_BUTTON_RIGHT))
	if not touch and not rmb:
		return
	## The event arrives in this window's own canvas; the map wants its local space. The window sits at `position` in
	## the viewport it is embedded in and draws through its content scale (`get_final_transform()`).
	var host := Vector2(position) + get_final_transform() * (mm.position if mm != null else mb.position)
	var e := ev.duplicate() as InputEventMouse
	e.position = ov.get_global_transform_with_canvas().affine_inverse() * host
	e.global_position = host
	ov.ring_touch_feed(e)
	get_viewport().set_input_as_handled()


## Coordinator review, 2026-09-27 (overlap follow-up). A sub-ring re-centres
## on its own parent slot (`radial_ring.gd::_open_sub()`), which can reach
## past the top-level ring's own footprint toward this card -- `open()`'s
## `ring_clear` alone only ever widened the dock offset for the MAIN ring,
## centred at `_anchor`. `context_broker.gd` calls this the moment a sub-ring
## opens while the card is already showing (the only transition that matters:
## `radial_ring.gd` never closes a sub-ring without closing the whole ring, so
## there is no "sub closed, ring still open" case to react to). `_reclamp()`
## re-targets the ALREADY-OPEN card at its own current size -- a translate,
## not a rebuild -- so a call that does not actually need to move the card
## (the sub landed on a side the card was never near) is a no-op in practice,
## not just skipped by this early-return on an unchanged input.
func set_ring_clear(ring_clear: float, sub_x: float, sub_clear: float, ring_down: float = 0.0) -> void:
	if _ring_clear == ring_clear and _sub_x == sub_x and _sub_clear == sub_clear and _ring_down == ring_down:
		return
	_ring_clear = ring_clear
	_ring_down = ring_down
	_sub_x = sub_x
	_sub_clear = sub_clear
	if visible:
		_reclamp()


# -- Probe-facing readouts ----------------------------------------------------

## The drawn rows, top to bottom, as `{kind, text, ...}` -- read off the
## nodes themselves, not off `_actions`, so a row that was dropped or
## mis-drawn is visible here. `kind` is `title`, `subtitle`, `filter`,
## `select`, `back`, `band`, `rule`, `action`, `disabled` (with `reason`) or
## `param` (with `value`).
func drawn_rows() -> Array:
	var out: Array = []
	for n in _body.get_children():
		var d: Dictionary = n.get_meta("card_row", {})
		if d.is_empty():
			continue
		var e := d.duplicate()
		e["node"] = n
		out.append(e)
	return out


## Probe seam: the highlighted row's node, or null when nothing is focused.
## Read-only.
func focused_row() -> Control:
	return _nav[_focus]["node"] if _focus >= 0 and _focus < _nav.size() else null


## Probe seam: whether the card is showing a submenu (or the Select list)
## instead of the sections. Read-only.
func in_submenu() -> bool:
	return not _sub.is_empty()


# -- Build --------------------------------------------------------------------

## Throws away the drawn rows and rebuilds the whole card from `_actions`,
## `_sub` and `_filter`: panel box (`raised` ground, `text_ghost` border,
## palette read fresh so a theme switch shows on the next open), header, filter
## line, then the sections or the submenu, then focus on the first reachable row.
## Cheap enough to call on every keystroke. Never changes the placement; callers
## follow it with `_place()` because the size may have changed.
func _rebuild() -> void:
	for c in _body.get_children():
		_body.remove_child(c)
		c.queue_free()
	_nav.clear()
	_focus = -1
	var sb := StyleBoxFlat.new()
	sb.bg_color = DccTheme.c("raised")
	sb.border_color = DccTheme.c("text_ghost")
	sb.set_border_width_all(1)
	sb.shadow_color = Color(0, 0, 0, 0.5) if DccTheme.is_dark() else Color(0.137, 0.141, 0.122, 0.16)
	sb.shadow_size = 18
	sb.shadow_offset = Vector2(0, 10)
	sb.content_margin_left = 1
	sb.content_margin_right = 1
	sb.content_margin_top = 1
	sb.content_margin_bottom = 1
	add_theme_stylebox_override("panel", sb)
	_body.custom_minimum_size.x = _m("w") - 2

	_build_header()
	if not _filter.is_empty():
		var f := _text_row("filter", "filter · %s" % _filter, "text_bright", _m("fs_hint"), true)
		f.set_meta("card_row", {"kind": "filter", "text": _filter})
	if _sub.is_empty():
		_build_main()
	else:
		_build_sub()
	if not _nav.is_empty():
		_set_focus(0)


## Draws the header: the object title and the `_readout()` lines. The subtitle
## is one label per line, not one long line, because the cell + two distances
## measured 452 px wide and set the card's width (canvas: 286). Margins 10/8 and
## separation 4 are layout judgements taken from the canvas's header block.
func _build_header() -> void:
	var head := _header()
	var box := MarginContainer.new()
	box.add_theme_constant_override("margin_left", _m("pad"))
	box.add_theme_constant_override("margin_right", _m("pad"))
	box.add_theme_constant_override("margin_top", 10)
	box.add_theme_constant_override("margin_bottom", 8)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 4)
	box.add_child(col)
	var t := DccTheme.label(String(head["title"]), "text_bright", _m("fs_title"))
	t.name = "Title"
	col.add_child(t)
	## Two lines, not one: the canvas's readout is a single line because its
	## numbers are short; this one carries a grid cell and two distances, and
	## on one line it set the card's width (measured 452 px against 286).
	var lines: Array = head["subtitle"]
	for i in lines.size():
		var s := DccTheme.mono_label(String(lines[i]), "text_secondary", _m("fs_sub"))
		s.name = "Subtitle" if i == 0 else "Subtitle%d" % (i + 1)
		col.add_child(s)
	box.set_meta("card_row", {"kind": "header", "text": head["title"], "subtitle": " · ".join(lines)})
	_body.add_child(box)


## Draws the top-level body: the Select entry when two or more objects are under
## the pointer (hidden while filtering), then each section that has at least one
## row matching the filter, with `danger` rows moved after the others behind a
## soft rule (§3: they sort last, stably). Section order is the order the
## broker's rows first mention each section.
func _build_main() -> void:
	if _all_hits.size() >= 2 and _filter.is_empty():
		_rule()
		var n := _all_hits.size()
		var sel := _action_row("Select — %d objects here" % n, DccIcons.SYMBOLS["submenu"], _accent_ink(), true)
		sel.set_meta("card_row", {"kind": "select", "text": "Select — %d objects here" % n})
		_nav.append({"node": sel, "kind": "select"})
	var by_section: Dictionary = {}
	var order: Array = []
	for a in _actions:
		var sec := String((a as Dictionary).get("section", ""))
		if not by_section.has(sec):
			by_section[sec] = []
			order.append(sec)
		by_section[sec].append(a)
	for sec in order:
		var rows: Array = []
		for a in by_section[sec]:
			if _matches(a):
				rows.append(a)
		if rows.is_empty():
			continue
		## Danger last, stably: §3's `danger` "sort last in their section".
		var safe: Array = rows.filter(func(a): return not bool(a.get("danger", false)))
		var risky: Array = rows.filter(func(a): return bool(a.get("danger", false)))
		_rule()
		_band(_section_title(sec))
		for a in safe:
			_row_for(a)
		if not risky.is_empty():
			if not safe.is_empty():
				_rule(true)
			for a in risky:
				_row_for(a)


## Draws the open submenu: the `BACK` band (always the first reachable row) and
## the submenu's rows, indented, filtered by `_matches()`. One level only
## (§4.2, no sixth level).
func _build_sub() -> void:
	_rule()
	var back := _action_row("‹ BACK  ·  %s" % String(_sub["title"]), "", _accent_ink(), true, true)
	back.set_meta("card_row", {"kind": "back", "text": String(_sub["title"])})
	_nav.append({"node": back, "kind": "back"})
	for a in _sub["rows"]:
		if _matches(a):
			_row_for(a, true)


## The band text for a section id. TOOL carries the armed tool's name; in the
## CARTO domain the `place` band reads `PLACE & SHOW` because there "place"
## means "show" (the canvas's own CARTO band).
func _section_title(sec: String) -> String:
	var t := String(SECTION_TITLES.get(sec, sec.to_upper()))
	if sec == "tool":
		t += " · " + String(_req.get("armed_tool", "")).to_upper()
	## The canvas's own CARTO band: its View field ▸ and Style preset ▸ sit
	## with the place-here rows, because in CARTO "place" means "show".
	if sec == "place" and String(_req.get("domain", "")) == "cartography":
		t = "PLACE & SHOW"
	return t


## Whether an action survives the type-to-filter: its label contains the filter
## (case-insensitive), or, for a submenu row, any child's label does. An empty
## filter matches everything.
func _matches(a: Dictionary) -> bool:
	if _filter.is_empty():
		return true
	var needle := _filter.to_lower()
	if String(a.get("label", "")).to_lower().contains(needle):
		return true
	for c in a.get("children", []):
		if String((c as Dictionary).get("label", "")).to_lower().contains(needle):
			return true
	return false


## Draws one action in the form its data calls for: a `param` row, a disabled
## row with its reason, or a plain action (hint is its `shortcut`, or the submenu
## glyph when it has `children`; `danger` uses the `block` ink). Plain actions
## join `_nav`, the keyboard's reachable list; disabled rows never do.
func _row_for(a: Dictionary, indent: bool = false) -> void:
	var label := String(a.get("label", ""))
	if a.has("param"):
		_param_row(a)
		return
	if not bool(a.get("enabled", true)):
		_disabled_row(a)
		return
	var hint := String(a.get("shortcut", ""))
	if a.has("children"):
		hint = DccIcons.SYMBOLS["submenu"]
	var ink := "block" if bool(a.get("danger", false)) else "text_bright"
	var row := _action_row(label, hint, ink, false, false, indent)
	## CL-3: a row may carry a `detail` (the Note section's note snippet), drawn as a wrapped dim line inside it. It is part
	## of the same row (a press anywhere on it runs the action), never a separate target.
	if a.has("detail") and String(a["detail"]) != "":
		_detail_in(row, String(a["detail"]))
	## `tip` (SM-4): an enabled row's hover text, for a verb whose limits must
	## be on the row itself -- Add event's "only the four conflict kinds"
	## (`STORY_MENUS_PROPOSAL.md` Q7). A disabled row's `reason` is drawn
	## inline instead (`_disabled_row`), never only as a tooltip (§4.2).
	row.tooltip_text = String(a.get("tip", ""))
	row.set_meta("card_row", {"kind": "action", "text": label, "id": String(a.get("id", "")),
		"submenu": a.has("children")})
	_nav.append({"node": row, "kind": "action", "action": a})


## CL-3: adds `text` as a dim wrapped second line inside action row `row` (which `_action_row` built as a `PanelContainer`
## holding a margin holding an `HBoxContainer`): the row's label becomes the first line of a column. Mouse-transparent, so
## the press reaches the row. Named `Detail` for probes.
func _detail_in(row: PanelContainer, text: String) -> void:
	var h: HBoxContainer = row.get_child(0).get_child(0)
	var lbl: Control = h.get_node("Text")
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 1)
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	col.mouse_filter = Control.MOUSE_FILTER_IGNORE
	h.add_child(col)
	h.move_child(col, lbl.get_index())
	h.remove_child(lbl)
	col.add_child(lbl)
	var d := DccTheme.label(text, "text_secondary", _m("fs_hint"))
	d.name = "Detail"
	d.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	d.custom_minimum_size.x = 120
	d.mouse_filter = Control.MOUSE_FILTER_IGNORE
	col.add_child(d)
	row.custom_minimum_size.y = 0


## Adds a 1 px divider line; `soft` uses the dimmer `line_soft` (used between a
## section's safe and danger rows).
func _rule(soft: bool = false) -> void:
	var r := ColorRect.new()
	r.color = DccTheme.c("line_soft" if soft else "line")
	r.custom_minimum_size = Vector2(0, 1)
	r.mouse_filter = Control.MOUSE_FILTER_IGNORE
	r.set_meta("card_row", {"kind": "rule", "text": ""})
	_body.add_child(r)


## Adds a section band: a small spaced-out upper-case mono title (margins 6/3
## are canvas-derived layout judgements).
func _band(text: String) -> void:
	var m := MarginContainer.new()
	m.add_theme_constant_override("margin_left", _m("pad"))
	m.add_theme_constant_override("margin_top", 6)
	m.add_theme_constant_override("margin_bottom", 3)
	var l := DccTheme.mono_label(text, "text_secondary", _m("fs_band"), 2, true)
	m.add_child(l)
	m.set_meta("card_row", {"kind": "band", "text": text})
	_body.add_child(m)


## Adds a plain one-line text row (used for the filter readout) and returns its
## container so the caller can tag it. `_kind` is unused; it only documents the
## call site.
func _text_row(_kind: String, text: String, token: String, fs: int, mono: bool) -> Control:
	var m := MarginContainer.new()
	m.add_theme_constant_override("margin_left", _m("pad"))
	m.add_theme_constant_override("margin_right", _m("pad"))
	m.add_theme_constant_override("margin_top", 4)
	m.add_theme_constant_override("margin_bottom", 4)
	m.add_child(DccTheme.mono_label(text, token, fs) if mono else DccTheme.label(text, token, fs))
	_body.add_child(m)
	return m


## One clickable row. A `PanelContainer` whose `panel` box is swapped for the
## highlight: the row is a hit area and a ground, not a `Button` -- a Button
## cannot right-align a hint, and `flat` would void the box (MISTAKES.md).
func _action_row(text: String, hint: String, ink: String, mono: bool,
		band: bool = false, indent: bool = false) -> PanelContainer:
	var row := PanelContainer.new()
	row.custom_minimum_size.y = _m("row")
	row.mouse_filter = Control.MOUSE_FILTER_STOP
	row.set_meta("rest", DccTheme.flat(DccTheme.c("sunken")) if band else DccTheme.empty())
	row.add_theme_stylebox_override("panel", row.get_meta("rest"))
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 8)
	var m := MarginContainer.new()
	m.add_theme_constant_override("margin_left", _m("pad") + (10 if indent else 0))
	m.add_theme_constant_override("margin_right", _m("pad"))
	m.mouse_filter = Control.MOUSE_FILTER_IGNORE
	m.add_child(h)
	row.add_child(m)
	var l: Label = DccTheme.mono_label(text, ink, _m("fs_hint") + 1, 0, true) if mono \
		else DccTheme.label(text, ink, _m("fs_row"))
	l.name = "Text"
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	h.add_child(l)
	if hint != "":
		var hl := DccTheme.mono_label(hint, _accent_ink() if mono else "text_secondary", _m("fs_hint"))
		hl.name = "Hint"
		hl.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		hl.mouse_filter = Control.MOUSE_FILTER_IGNORE
		h.add_child(hl)
	row.mouse_entered.connect(func() -> void: _hover(row))
	row.gui_input.connect(func(ev: InputEvent) -> void:
		var mb := ev as InputEventMouseButton
		if mb != null and mb.button_index == MOUSE_BUTTON_LEFT and not mb.pressed:
			## Accepted first: activating can rebuild the card, which frees
			## this very row.
			row.accept_event()
			_hover(row)
			_activate_focused())
	_body.add_child(row)
	return row


## Draws a disabled action: label in `text_dim`, its reason on its own wrapped
## line in `accent_hover`, always visible (§4.2: never tooltip-only; the tooltip
## repeats it). A missing reason is a provider bug and is drawn as one
## ("(no reason given -- provider bug)") rather than hidden. Not added to
## `_nav`: there is nothing to run.
func _disabled_row(a: Dictionary) -> void:
	var m := MarginContainer.new()
	m.add_theme_constant_override("margin_left", _m("pad"))
	m.add_theme_constant_override("margin_right", _m("pad"))
	m.add_theme_constant_override("margin_top", 5)
	m.add_theme_constant_override("margin_bottom", 5)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 2)
	m.add_child(col)
	var l := DccTheme.label(String(a.get("label", "")), "text_dim", _m("fs_row"))
	l.name = "Text"
	col.add_child(l)
	## §4.2: the reason is **required** when a row is disabled. An empty one is
	## a provider bug, and is drawn as one rather than as a blank line.
	var why := String(a.get("reason", ""))
	var r := DccTheme.mono_label(why if why != "" else "(no reason given -- provider bug)",
		"accent_hover", _m("fs_hint"))
	r.name = "Reason"
	r.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	r.custom_minimum_size.x = _m("w") - 2 * _m("pad") - 2
	col.add_child(r)
	m.tooltip_text = why
	m.set_meta("card_row", {"kind": "disabled", "text": String(a.get("label", "")),
		"reason": why, "id": String(a.get("id", ""))})
	_body.add_child(m)


## Draws an inline parameter row: label, `-`, value, `+` (§4.1's Tool section).
## The row's `param` supplies `value` (Callable returning the text) and `step`
## (Callable taking -1/+1). Added to `_nav` so Left/Right step it from the
## keyboard. The 64 px value width is a layout judgement wide enough for the
## longest current value.
func _param_row(a: Dictionary) -> void:
	var row := PanelContainer.new()
	row.custom_minimum_size.y = _m("param_row")
	row.mouse_filter = Control.MOUSE_FILTER_STOP
	row.set_meta("rest", DccTheme.empty())
	row.add_theme_stylebox_override("panel", row.get_meta("rest"))
	var m := MarginContainer.new()
	m.add_theme_constant_override("margin_left", _m("pad"))
	m.add_theme_constant_override("margin_right", _m("pad"))
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 6)
	m.add_child(h)
	row.add_child(m)
	var l := DccTheme.label(String(a.get("label", "")), "text", _m("fs_row"))
	l.name = "Text"
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	h.add_child(l)
	var v := DccTheme.mono_label("", _accent_ink(), _m("fs_hint") + 1)
	v.name = "Value"
	v.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	v.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	v.custom_minimum_size.x = 64
	var minus := _step_button("−", "Decrease")
	var plus := _step_button("+", "Increase")
	h.add_child(minus)
	h.add_child(v)
	h.add_child(plus)
	var entry := {"node": row, "kind": "param", "action": a, "value_label": v}
	minus.pressed.connect(func() -> void: _step(entry, -1))
	plus.pressed.connect(func() -> void: _step(entry, 1))
	row.mouse_entered.connect(func() -> void: _hover(row))
	_body.add_child(row)
	_nav.append(entry)
	_refresh_param(entry)


## Builds one `-`/`+` button: not focusable (the card owns keyboard focus),
## sized by density (`step_btn`), outlined in `border` and in `accent` while
## hovered or pressed.
func _step_button(glyph: String, tip: String) -> Button:
	var b := Button.new()
	b.text = glyph
	b.tooltip_text = tip
	b.focus_mode = Control.FOCUS_NONE
	var s := _m("step_btn")
	b.custom_minimum_size = Vector2(s, s)
	b.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	b.add_theme_font_size_override("font_size", _m("fs_row"))
	for st in ["normal", "hover", "pressed", "focus"]:
		var box := DccTheme.outline("border", "sunken")
		if st == "hover" or st == "pressed":
			box = DccTheme.outline("accent", "sunken")
		b.add_theme_stylebox_override(st, box)
	b.add_theme_color_override("font_color", DccTheme.c("text_bright"))
	b.add_theme_color_override("font_hover_color", DccTheme.c("text_bright"))
	return b


## Re-reads a param row's value text and updates both the label and the probe
## metadata. Must run after anything that can change the value.
func _refresh_param(entry: Dictionary) -> void:
	var p: Dictionary = entry["action"]["param"]
	var text := String((p["value"] as Callable).call())
	(entry["value_label"] as Label).text = text
	(entry["node"] as Control).set_meta("card_row", {"kind": "param",
		"text": String(entry["action"].get("label", "")), "value": text,
		"id": String(entry["action"].get("id", ""))})


## Steps a param row by `dir` (-1 or +1) through the action's own `step`
## callable, then refreshes the displayed value. Never writes the value itself.
func _step(entry: Dictionary, dir: int) -> void:
	((entry["action"]["param"] as Dictionary)["step"] as Callable).call(dir)
	_refresh_param(entry)


# -- The header ---------------------------------------------------------------

## §4.1 row 0. Title: the object the rows act on -- the first hit a row names
## in its `header` (CIVIL's rows name their settlement; that is the object the
## verbs are about even when a label sits nearer the pointer), else the
## nearest hit, else `Here`. Kind: a settlement's class, else the hit kind.
## Subtitle: what `sample_cell` knows here, each part omitted when the cell
## does not carry it (never zero-filled -- `sample_cell`'s own contract).
func _header() -> Dictionary:
	var hits: Array = _req.get("hits", [])
	var named := ""
	for a in _actions:
		if (a as Dictionary).has("header"):
			named = String(a["header"])
			break
	var primary: Dictionary = {}
	if named != "":
		for h in hits:
			if String((h as Dictionary).get("label", "")) == named:
				primary = h
				break
	if primary.is_empty() and not hits.is_empty():
		primary = hits[0]
	var title := "Here"
	if not primary.is_empty():
		title = "%s · %s" % [String(primary.get("label", "(unnamed)")), _kind_text(primary)]
	elif named != "":
		title = named
	var sub := _readout()
	if String(primary.get("kind", "")) == "settlement":
		var line := sphere_line(app, int(primary.get("id", -1)))
		if line != "":
			sub.push_front(line)
	return {"title": title, "subtitle": sub}


## F26 / Ruling GL: the settlement card's sphere line -- `Aligned to <city>` for a place inside a
## city-state's sphere, `City-state · N aligned` for the city-state itself, `""` for a place in none or a
## world with city-states off (`civ_settlement_sphere` answers `{}`), so the line is omitted, not dashed.
static func sphere_line(a, index: int) -> String:
	if a == null or a.bridge == null or index < 0:
		return ""
	var sp: Dictionary = a.bridge.civ_settlement_sphere(index)
	if sp.is_empty():
		return ""
	var seat: Dictionary = sp.get("seat", {})
	if String(sp.get("role", "")) == "seat":
		return "City-state · %d aligned" % (seat.get("members", PackedInt64Array()) as PackedInt64Array).size()
	return "Aligned to %s" % String(seat.get("name", "?"))


## The kind word shown after a hit's name: a settlement's own class (town, city,
## ...) looked up from the bridge, otherwise the hit's `kind`. Falls back to
## `kind` when the bridge or the entry is missing.
func _kind_text(h: Dictionary) -> String:
	var kind := String(h.get("kind", ""))
	if kind == "settlement" and app != null and app.bridge != null:
		var ss: Array = app.bridge.settlements()
		var i := int(h.get("id", -1))
		if i >= 0 and i < ss.size() and (ss[i] as Dictionary).has("kind"):
			return String(ss[i]["kind"])
	return kind


## `[what is here, where it is]` -- either line omitted when empty.
func _readout() -> Array:
	if app == null or app.bridge == null or not app.bridge.has_world:
		return []
	var gx := float(_req.get("gx", 0.0))
	var gy := float(_req.get("gy", 0.0))
	var parts: Array = []
	var cell: Dictionary = app.bridge.sample_cell(int(gx), int(gy))
	if cell.has("elevation_m"):
		var w := String(cell.get("water", ""))
		parts.append("%.0f m%s" % [float(cell["elevation_m"]), (" · " + w) if w == "ocean" or w == "lake" else ""])
	if cell.has("biome") and String(cell["biome"]) != "":
		parts.append(String(cell["biome"]).capitalize())
	var crs: Dictionary = app.bridge.world_crs()
	var where := "cell %d, %d" % [int(gx), int(gy)]
	if crs.has("cell_km") and float(crs["cell_km"]) > 0.0:
		var k := float(crs["cell_km"])
		where += " → %s E · %s S" % [DccUnits.format(gx * k), DccUnits.format(gy * k)]
	var out: Array = []
	if not parts.is_empty():
		out.append(" · ".join(parts))
	out.append(where)
	return out


# -- Interaction --------------------------------------------------------------

## Moves the keyboard highlight to the hovered row (mouse and keyboard share one
## focus). A node not in `_nav` (a disabled row) is ignored.
func _hover(row: Control) -> void:
	for i in _nav.size():
		if _nav[i]["node"] == row:
			_set_focus(i)
			return


## Highlights `_nav[i]` (restoring the previous row's resting box first) and
## scrolls it into view; an out-of-range `i` just clears the highlight. The
## `is_instance_valid` guard covers a row freed by a rebuild.
func _set_focus(i: int) -> void:
	if _focus >= 0 and _focus < _nav.size():
		var old: Control = _nav[_focus]["node"]
		if is_instance_valid(old):
			old.add_theme_stylebox_override("panel", old.get_meta("rest"))
	_focus = i
	if i < 0 or i >= _nav.size():
		return
	var n: Control = _nav[i]["node"]
	n.add_theme_stylebox_override("panel", DccTheme.flat(DccTheme.menu_highlight()))
	if _scroll != null and n.is_inside_tree():
		_scroll.ensure_control_visible(n)


## Runs the highlighted row. Select opens the "Objects here" list (the nearest
## `SELECT_CAP`, with a disabled "... and N more" row past it and the primary
## hit marked); BACK returns to the sections and clears the filter; a param row
## does nothing (it is stepped, not run); a submenu row opens its children; a
## Select entry hands its hit to `_on_select`; any other enabled row hides the
## card FIRST and then calls its `callable`, so an action that opens another
## surface is not racing this popup.
func _activate_focused() -> void:
	if _focus < 0 or _focus >= _nav.size():
		return
	var e: Dictionary = _nav[_focus]
	match String(e["kind"]):
		"select":
			var rows: Array = []
			var primary := _primary_hit()
			for n in mini(_all_hits.size(), SELECT_CAP):
				var h: Dictionary = _all_hits[n]
				rows.append({"id": "select.%s.%d" % [h.get("kind", ""), int(h.get("id", -1))],
					"label": "%s · %s" % [String(h.get("label", "(unnamed)")), _kind_text(h)],
					"enabled": true, "shortcut": DccIcons.SYMBOLS["on"] if _same_hit(h, primary) else "",
					"select_hit": h})
			if _all_hits.size() > SELECT_CAP:
				rows.append({"id": "select.more", "label": "… and %d more" % (_all_hits.size() - SELECT_CAP),
					"enabled": false, "reason": "the list shows the %d nearest — zoom in to separate the rest" % SELECT_CAP})
			_open_sub("Objects here", rows)
		"back":
			_sub = {}
			_filter = ""
			_rebuild()
			_place()
		"param":
			pass
		_:
			var a: Dictionary = e["action"]
			if a.has("children"):
				_open_sub(String(a.get("label", "")), a["children"])
				return
			if a.has("select_hit"):
				if _on_select.is_valid():
					_on_select.call(a["select_hit"])
				return
			if not bool(a.get("enabled", true)):
				return
			hide()
			## A row chosen answers the hold: the ring opened beside this card (a touch hold or a still right-button hold) closes
			## with it. On the Pad 2026-12-14 (`i01_window_menu`, `i02_3d_enter`) the ring and its hint "ring . centre cancels"
			## stayed over the Window menu and the 3D view after "Label manager..." was chosen and its window closed, until a
			## tap on the ring's CLOSE. Before the callable runs, so a callable that opens a window or a mode finds no ring.
			## `ring_close()` is a no-op when no ring is open (a plain click's card has none).
			if app != null and app.get("context_broker") != null:
				app.context_broker.ring_close()
			(a["callable"] as Callable).call()


## The request's first hit (the nearest), or `{}` when there is none.
func _primary_hit() -> Dictionary:
	var hits: Array = _req.get("hits", [])
	return hits[0] if not hits.is_empty() else {}


## Whether two hits are the same object (same `kind` and `id`). The missing-id
## defaults differ (-1 vs -2) so two hits that both lack an id never compare
## equal; an empty `b` is never equal.
static func _same_hit(a: Dictionary, b: Dictionary) -> bool:
	return not b.is_empty() and a.get("kind") == b.get("kind") and int(a.get("id", -1)) == int(b.get("id", -2))


## Switches to a submenu (`title`, `rows`): clears the filter, rebuilds and
## re-places, since the size usually changes.
func _open_sub(title: String, rows: Array) -> void:
	_sub = {"title": title, "rows": rows}
	_filter = ""
	_rebuild()
	_place()


## The card's keyboard entry: key presses on the popup window are passed to
## `_key()` and marked handled when it used them. `window_input` is the path an
## embedded popup actually receives; releases and non-key events are ignored.
func _on_window_input(event: InputEvent) -> void:
	var k := event as InputEventKey
	if k == null or not k.pressed:
		return
	if _key(k):
		set_input_as_handled()


## One key, returns whether it was used. Esc is not here: the `Popup` closes
## itself on `ui_cancel`, which is exactly §4.2's "Esc closes" and §9.4's
## "never commits or discards a draft by being dismissed".
func _key(k: InputEventKey) -> bool:
	match k.keycode:
		KEY_DOWN:
			if not _nav.is_empty():
				_set_focus((_focus + 1) % _nav.size())
			return true
		KEY_UP:
			if not _nav.is_empty():
				_set_focus((_focus - 1 + _nav.size()) % _nav.size())
			return true
		KEY_ENTER, KEY_KP_ENTER:
			_activate_focused()
			return true
		KEY_RIGHT, KEY_LEFT:
			var right := k.keycode == KEY_RIGHT
			if _focus >= 0 and _focus < _nav.size():
				var e: Dictionary = _nav[_focus]
				if e["kind"] == "param":
					_step(e, 1 if right else -1)
					return true
				if right and (e["kind"] == "select" or (e.has("action") and e["action"].has("children"))):
					_activate_focused()
					return true
			if not right and not _sub.is_empty():
				_sub = {}
				_filter = ""
				_rebuild()
				_place()
			return true
		KEY_BACKSPACE:
			if not _filter.is_empty():
				_filter = _filter.left(_filter.length() - 1)
				_rebuild()
				_place()
			elif not _sub.is_empty():
				_sub = {}
				_rebuild()
				_place()
			return true
	if k.unicode >= 32 and not k.ctrl_pressed and not k.alt_pressed and not k.meta_pressed:
		_filter += char(k.unicode)
		_rebuild()
		_place()
		return true
	return false


# -- Placement ----------------------------------------------------------------

## At the pointer, offset as the canvas offsets it (`cx=x+10, cy=y+6`),
## **flipped** to the other side of the pointer when it would cross the right
## or bottom edge, then clamped inside the viewport's visible rect with an 8 px
## margin -- so it stays on screen at all four edges. Taller than the screen:
## the body scrolls inside a card capped at the visible height.
##
## **The window is not the card.** An embedded `PopupPanel` whose box casts a
## shadow grows its window by the shadow on every side (measured: 18 px left,
## 8 px above for an 18 px shadow offset 10 down), and draws the panel inset
## by that much. So the placement is solved for the *panel* -- `panel_rect()`,
## measured off the drawn content -- and the window is moved by whatever
## separates the two, once now and once after layout settles.
func _place() -> void:
	var bounds := _bounds()
	var margin := 8.0
	_scroll.custom_minimum_size = Vector2.ZERO
	var content: Vector2 = _body.get_combined_minimum_size()
	var avail_h := bounds.size.y - 2.0 * margin - 2.0
	_scroll.custom_minimum_size = Vector2(0.0, minf(content.y, avail_h))
	var want := Vector2(minf(content.x + 2.0, bounds.size.x - 2.0 * margin), minf(content.y, avail_h) + 2.0)
	var t := _target_rect(want)
	if not visible:
		if _through_frame == Engine.get_process_frames():
			popup.call_deferred(Rect2i(Vector2i(t.position), Vector2i(t.size.ceil())))
		else:
			popup(Rect2i(Vector2i(t.position), Vector2i(t.size.ceil())))
	_reclamp()
	_reclamp.call_deferred()


## The visible rect of the viewport the card pops into (the host's, not the
## popup's own), in the space `_anchor` uses.
func _bounds() -> Rect2:
	## The viewport this card is embedded in: its parent's. That is the app's for every ordinary card, and a native
	## pop-out's own window when `context_broker.gd::present` put the card under one (the popped-out City Viewer).
	var p := get_parent()
	var host_vp: Viewport = p.get_viewport() if p != null else (app.get_viewport() if app != null else get_viewport())
	return host_vp.get_visible_rect()


## Where a panel of `panel_size` goes: the canvas's offset, flipped, clamped.
## `_dock_side` (CM-4, §7.1) picks which side is tried FIRST -- "left"/"right"
## for the tablet's away-from-the-hand dock, "" for every other presenter's
## plain pointer-relative offset (unchanged from CM-2). Either way the other
## side is the fallback when the preferred one does not fit, so the on-screen
## guarantee is the same regardless of hand.
##
## `gap` (coordinator review, 2026-09-27) replaces the bare `10.0` the canvas's
## own offset names: `_ring_clear` widens it whenever a ring is open beside
## this card (`open()`'s own doc), so the card starts clear of the ring's own
## footprint instead of overlapping its lower slots. **X alone is enough**:
## `radius + slot * 0.5` (what `_ring_clear` carries) is the farthest any of
## the ring's 8 slot squares reaches from the anchor in ANY direction -- the
## ring's own bounding shape is therefore fully inside the square
## `anchor ± _ring_clear` on both axes. Once the card's entire x-range sits
## outside `anchor.x ± gap`, every point in the card is farther than `gap`
## from `anchor` (distance >= |dx| >= gap) for ANY y, so the y offset below
## (unchanged since CM-2) never needs its own widening.
##
## Overlap follow-up, same review: a SUB-ring re-centres on its own parent
## slot (`radial_ring.gd::_open_sub()`), a different point up to the ring's
## own radius away from `_anchor` -- `_sub_x`/`_sub_clear` (`set_ring_clear()`'s
## own doc) are ITS centre-x and `radius + slot * 0.5`, zero whenever none is
## open. `left_edge`/`right_edge` below are the widest either obstacle's own
## `x ± (10 + clear)` square reaches; two rectangles can only overlap if BOTH
## their x-ranges and y-ranges intersect, so keeping the card's entire x-range
## outside `[left_edge, right_edge]` clears BOTH obstacles' shapes for any y --
## the same proof above, generalised from one obstacle to the union of two.
func _target_rect(panel_size: Vector2) -> Rect2:
	var bounds := _bounds()
	var margin := 8.0
	var w := panel_size.x
	var h := panel_size.y
	var left_edge := _anchor.x - 10.0 - _ring_clear
	var right_edge := _anchor.x + 10.0 + _ring_clear
	if _sub_clear > 0.0:
		left_edge = minf(left_edge, _sub_x - 10.0 - _sub_clear)
		right_edge = maxf(right_edge, _sub_x + 10.0 + _sub_clear)
	var x: float
	if _dock_side == "left":
		x = left_edge - w
		if x < bounds.position.x + margin:
			x = right_edge
	elif _dock_side == "right":
		x = right_edge
		if x + w > bounds.end.x - margin:
			x = left_edge - w
	else:
		x = right_edge
		if x + w > bounds.end.x - margin:
			x = left_edge - w
	var y := _anchor.y + 6.0
	if y + h > bounds.end.y - margin:
		y = _anchor.y - 6.0 - h
	x = clampf(x, bounds.position.x + margin, maxf(bounds.position.x + margin, bounds.end.x - margin - w))
	## **CQ-5, a pane too narrow for the card beside the ring.** The proof above holds only while the card's x-range
	## really lies outside `[left_edge, right_edge]`; the clamp just before can pull a card that fits neither side
	## back over the ring (measured at the Pad's portrait class, a 594 dp pane: the card, 415 to 520 dp wide, covered the
	## dock chips and a slot at every hold but one, with either hand). In that case it goes above the ring's footprint,
	## or below it (dock included) when above does not fit, centred on the anchor and clamped to the screen; only when
	## neither fits does it stay where the clamp left it. A wide screen never reaches this branch (the card fits beside
	## the ring), so desktop and landscape placement are unchanged.
	if _ring_clear > 0.0 and x < right_edge and x + w > left_edge:
		var above := _anchor.y - 10.0 - _ring_clear - h
		var below := _anchor.y + 10.0 + maxf(_ring_clear, _ring_down)
		if above >= bounds.position.y + margin:
			y = above
		elif below + h <= bounds.end.y - margin:
			y = below
		else:
			return Rect2(Vector2(x, clampf(y, bounds.position.y + margin, maxf(bounds.position.y + margin, bounds.end.y - margin - h))), panel_size)
		x = clampf(_anchor.x - w * 0.5, bounds.position.x + margin, maxf(bounds.position.x + margin, bounds.end.x - margin - w))
		return Rect2(Vector2(x, y), panel_size)
	y = clampf(y, bounds.position.y + margin, maxf(bounds.position.y + margin, bounds.end.y - margin - h))
	return Rect2(Vector2(x, y), panel_size)


## The drawn card -- its border included -- in the space the window is
## positioned in. Public: the probe measures THIS against the screen, not the
## window, whose shadow margin may hang off an edge harmlessly.
func panel_rect() -> Rect2:
	var r := _scroll.get_global_rect()
	return Rect2(Vector2(position) + r.position - Vector2.ONE, r.size + Vector2(2, 2))


## Moves the already-shown window so the DRAWN panel (`panel_rect()`, not the
## window, which the shadow margin enlarges) lands on `_target_rect()`. A pure
## translate, never a rebuild; a no-op when hidden or already in place. Called
## twice from `_place()` (now, and deferred once layout has settled) and from
## `set_ring_clear()`.
func _reclamp() -> void:
	if not visible or not is_instance_valid(_scroll):
		return
	var pr := panel_rect()
	var t := _target_rect(pr.size)
	var delta := (t.position - pr.position).round()
	if delta != Vector2.ZERO:
		position += Vector2i(delta)
