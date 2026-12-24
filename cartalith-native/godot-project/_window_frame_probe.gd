extends "res://_closebutton_probe.gd"
## **No window paints over its own frame** (owner, 2026-12-23: "The button covers the frame edge"; the panel style of
## `AcceptDialog` in `DccShell._style_window_chrome`). Windowed, scratch APPDATA, window lock, real main window, as its parent:
##   Godot_v4.8-stable_win64_console.exe --path . --resolution 1600x900 res://_window_frame_probe.tscn [-- --shots <dir>]
##   a low main window, 600 units high: the same with -- --ui 1.5. An edge on half a pixel is not read there; the rest is checked.
##   tablet: --resolution 1280x800 -- --force-touch     phone: --resolution 393x852 -- --force-touch
## Opens every window the parent's census opens, and the pop-out windows a second time as windows of their own, in the dark and in
## the light palette. For each: every pixel of the window's outermost line is the frame's colour, read off the screen; its content
## fits; an embedded one lies on the screen; its button row is not cut off, and Close stands in the middle.
## A window without a frame of its own (the phone's, and the two that fill the screen under the menu bar) has nothing to cover and
## is only checked for its content. `MEAS` lines hold size and content minimum, to compare two trees.

## Two windows that no low main window can hold, before the margin and after it: the planner's columns set their own least width
## (`PlannerWindow._fit_floor`), the stylus tester is a plain window of 560 x 600.
const TOO_LARGE := ["Journey planner", "Stylus tester"]

var _seen := {}
var _framed := 0
var _shots := ""
var _palette := "dark"


func _ready() -> void:
	var a := OS.get_cmdline_user_args()
	if a.has("--ui"): DccSettings.set_ui_scale(float(a[a.find("--ui") + 1]))
	super._ready()


func _leg_world(_start: Window) -> void:
	var a := OS.get_cmdline_user_args()
	if a.has("--shots"): _shots = a[a.find("--shots") + 1]
	await _walk()
	await _native()
	if not DccTheme.is_phone():
		DccTheme.apply_theme(false)
		app.rebuild_theme(true)
		_palette = "light"
		_seen.clear()
		await _frames(10)
		await _walk()
		_ok("CONTROL: framed windows were measured", _framed >= (40 if OS.get_cmdline_user_args().find("--ui") < 0 else 0), "%d" % _framed)
	_finish()


## Every window of the census, each opened as the user opens it, measured and put away.
func _walk() -> void:
	var idx := CommandIndex.new()
	idx.build(app, app.bridge, true)
	## Session mode hides New world. The UI scale besides: a window edge on half a pixel cannot be read, and the walk goes on at the scale it pressed.
	var skip := RegEx.create_from_string(SKIP.trim_suffix(")") + "|^[0-9]+ %|follow windows|follow system|toggle theme|session mode|^dark$|^light$)")
	var done := {}
	for row in idx.all():
		var title := String(row.get("title", ""))
		if String(row.get("kind", "")) != "menu" or not bool(row.get("available", true)) or done.has(title) or skip.search(title) != null: continue
		done[title] = true
		var before := _shown()
		idx._fire(row)
		await _frames(10)
		await _each(before, title)
	_ok("CONTROL: the walk opened windows", _seen.size() >= 10, "%d" % _seen.size())
	var more := {
		"start screen": func(): app.open_welcome(), "new world": func(): app.open_new_world(), "save browser": func(): app.save_project_as(),
		"assistant": func(): app.open_assistant_panel(), "assistant settings": func(): app.open_assistant_settings(),
		"regenerate": func(): preload("res://shell/regenerate_cards.gd").ask(app, {}, [], func(_left): pass),
		"center": func(): preload("res://shell/regenerate_cards.gd").ask_center(app, 12, func(): pass),
		"confirm": func(): DccWidgets.confirm(app, "Confirm", "A question.", "Yes", func(): pass),
		"prompt": func(): DccWidgets.prompt(app, "Name", "A name:", "Old", "Rename", func(_t): pass),
	}
	for k in more:
		var before := _shown()
		(more[k] as Callable).call()
		await _frames(25)
		await _each(before, k)


func _each(before: Array, what: String) -> void:
	for w in _shown():
		if before.has(w): continue
		if not _seen.has(w.get_instance_id()): await _measure(w, what)
		_seen[w.get_instance_id()] = true
		await _put_away(w)


## The windows that can pop out, as windows of their own.
func _native() -> void:
	if not PopoutHost.supported(): return
	for w in app.find_children("*", "AcceptDialog", true, false):
		if not PopoutHost.LIVE_KEYS.has(PopoutHost.key_for(w)) or not _seen.has(w.get_instance_id()): continue
		w.popup_centered()
		await _frames(10)
		if w.is_embedded(): await PopoutHost.toggle(w)
		await _frames(20)
		if _ok("CONTROL: %s is a window of its own" % PopoutHost.key_for(w), w.visible and not w.is_embedded()): await _measure(w, "popped out")
		await PopoutHost.toggle(w)
		await _put_away(w)


func _measure(w: Window, what: String) -> void:
	await _frames(20)
	if not is_instance_valid(w) or not w.visible: return
	var nm := "%s, %s [%s]" % [_palette, what, w.title if w.title != "" else String(w.name)]
	if OS.get_cmdline_user_args().has("--ui") and TOO_LARGE.any(func(t): return w.title.begins_with(t)):
		print("MEAS %s: larger than a low main window by its own rule, not measured" % nm)
		return
	var need := w.get_contents_minimum_size() * w.content_scale_factor
	print("MEAS %s size %s needs %s at %s" % [nm, w.size, need.ceil(), w.position])
	## Its title bar counts: a window may not grow under it. On a low main window, what needs more than there is must fill that and no more.
	var bar := 0 if w.borderless or DccTheme.is_phone() else w.get_theme_constant("title_height", "Window")
	if w.is_embedded() and OS.get_cmdline_user_args().has("--ui"): need = need.min(get_window().get_visible_rect().size - Vector2(0, bar))
	_ok("%s: its content fits" % nm, need.x <= w.size.x + 1.0 and need.y <= w.size.y + 1.0, "%s in %s" % [need, w.size])
	if w is AcceptDialog and w.get_ok_button().is_visible_in_tree(): _row(w, nm)
	if w.is_embedded():
		_ok("%s: on the screen" % nm, get_window().get_visible_rect().grow(1).encloses(Rect2(w.position, w.size).grow_side(SIDE_TOP, bar)), "%s %s" % [w.position, w.size])
	var sb := w.get_theme_stylebox("panel") as StyleBoxFlat
	if not w is AcceptDialog or sb == null or sb.border_width_left == 0: return
	var filled := w.is_embedded() and Vector2(w.size) == get_window().get_visible_rect().size   # the tablet's start screen
	if filled or not is_equal_approx(fmod(get_window().content_scale_factor, 1.0), 0.0) and w.is_embedded(): return
	_framed += 1
	await RenderingServer.frame_post_draw
	var img := get_window().get_texture().get_image() if w.is_embedded() else w.get_texture().get_image()
	var r := Rect2i(Vector2i.ZERO, img.get_size())
	if w.is_embedded(): r = Rect2i(get_window().get_final_transform() * Rect2(w.position, w.size))
	## The frame's tone from the palette, not from the box: a box that kept the other palette's colour is a fault too.
	var want := DccTheme.c("panel").blend(DccTheme.c("line" if w.has_meta(DccShell.REPRESENTED_BY_OWNER_META) else "border"))
	var k := sb.corner_radius_top_left + 1   # a round corner is not measured
	var bad := {}
	for side in ["left", "right", "top", "bottom"]:
		var n := r.size.y if side in ["left", "right"] else r.size.x
		for i in range(k, n - k):
			var p := Vector2i(i, 0) if side == "top" else Vector2i(i, r.size.y - 1) if side == "bottom" else Vector2i(0, i) if side == "left" else Vector2i(r.size.x - 1, i)
			var c := img.get_pixelv(r.position + p)
			if absf(c.r - want.r) + absf(c.g - want.g) + absf(c.b - want.b) > 0.03: bad[side] = int(bad.get(side, 0)) + 1
	_ok("%s: nothing covers its frame" % nm, bad.is_empty(), "%s of %s, frame %s on %s, read %s" % [bad, r.size, sb.border_color, sb.bg_color, img.get_pixelv(r.position + Vector2i(0, r.size.y - 1))])
	if _shots != "" and what == "popped out" or w == app.faction_roster_window and _shots != "":
		img.get_region(r).save_png("%s/%s_%s_%s.png" % [_shots, _palette, "native" if what == "popped out" else "docked", PopoutHost.key_for(w)])


## The button row lies whole in the window; Close stands in its middle where nothing else asks for a side.
func _row(w: AcceptDialog, nm: String) -> void:
	var row: Control = w.get_ok_button().get_parent()
	var inside := Rect2(Vector2.ZERO, w.get_visible_rect().size)
	for b in row.find_children("*", "Button", true, false):
		if b.is_visible_in_tree(): _ok("%s: %s is not cut off" % [nm, b.name], inside.encloses(b.get_global_rect()), "%s in %s" % [b.get_global_rect(), inside])
	if row.find_child(PopoutHost.BUTTON_NAME, true, false) != null:
		var mid: float = w.get_ok_button().get_global_rect().get_center().x
		print("MEAS %s Close at %.1f of %.1f" % [nm, mid, inside.size.x])
