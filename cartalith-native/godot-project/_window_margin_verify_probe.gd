extends "res://_window_frame_probe.gd"
## The verifier's look at the window margin (2026-12-23): `_window_frame_probe.gd`'s census at other sizes, opened again and again,
## dragged small, popped out and back, with the palette changed while open. Windowed, scratch APPDATA, window lock.
##   --path . --resolution WxH res://_window_margin_verify_probe.tscn -- --wleg <leg> [--force-touch] [--ui 1.5] [--win WxH] [--sizes old|huge]
## Legs: opens | pops | grip | palette | newworld | popups | card. `--win` sizes a window without a frame, larger than the display if need be.
## `--sizes`: remembered window sizes put into the settings before the shell boots: `old` = what the tree before left behind, `huge`.
## `MEAS` lines compare two trees; it runs on the tree before the change too. No `RESULT` line = no result.

## Openings of each window; `--rounds N` for fewer.
var ROUNDS := int(_arg("--rounds", "4"))

func _arg(k: String, d := "") -> String:
	var a := OS.get_cmdline_user_args()
	return a[a.find(k) + 1] if a.has(k) else d


func _ready() -> void:
	if _arg("--ui") != "": DccSettings.set_ui_scale(float(_arg("--ui")))
	if _arg("--win") != "":
		var p := _arg("--win").split("x")
		get_window().borderless = true
		get_window().size = Vector2i(int(p[0]), int(p[1]))
		get_window().position = Vector2i.ZERO
		await _frames(4)
	if _arg("--sizes") != "":
		var f := FileAccess.open(_arg("--sizefile"), FileAccess.READ)
		for line in f.get_as_text().split("\n", false):
			var q := line.strip_edges().split(" ")
			var v := Vector2i(int(q[1]), int(q[2])) if _arg("--sizes") == "old" else Vector2i(6000, 5000)
			DccSettings.set_window_size(q[0], v)
	super._ready()


func _leg_world(_start: Window) -> void:
	print("MEAS form touch=%s phone=%s tablet=%s window %s units %s scale %s" % [DccTheme.is_touch(), DccTheme.is_phone(), DccTheme.is_tablet(), get_window().size, get_window().get_visible_rect().size, get_window().content_scale_factor])
	await call("_w_" + _arg("--wleg"))
	_finish()


## Every way to a window, by name.
func _census() -> Dictionary:
	var out := {}
	var idx := CommandIndex.new()
	idx.build(app, app.bridge, true)
	var skip := RegEx.create_from_string(SKIP.trim_suffix(")") + "|^[0-9]+ %|follow windows|follow system|toggle theme|session mode|^dark$|^light$)")
	for row in idx.all():
		var title := String(row.get("title", ""))
		if String(row.get("kind", "")) != "menu" or not bool(row.get("available", true)) or out.has(title) or skip.search(title) != null: continue
		out[title] = func(): idx._fire(row)
	out.merge({
		"start screen": func(): app.open_welcome(), "new world": func(): app.open_new_world(), "save browser": func(): app.save_project_as(),
		"assistant": func(): app.assistant_window.open_window(), "assistant settings": func(): app.open_assistant_settings(),
		"regenerate": func(): preload("res://shell/regenerate_cards.gd").ask(app, {}, [], func(_left): pass),
		"center": func(): preload("res://shell/regenerate_cards.gd").ask_center(app, 12, func(): pass),
		"confirm": func(): DccWidgets.confirm(app, "Confirm", "A question.", "Yes", func(): pass),
		"long confirm": func(): DccWidgets.confirm(app, "Confirm", "A long question that goes on. ".repeat(14), "Yes", func(): pass),
		"prompt": func(): DccWidgets.prompt(app, "Name", "A name:", "Old", "Rename", func(_t): pass),
		"place editor": func(): app.open_place_editor(0), "city viewer": func(): app.open_city_viewer(0),
	})
	return out


func _new_one(before: Array) -> Window:
	for w in _shown():
		if not before.has(w): return w
	return null


func _title_h(w: Window) -> int:
	return 0 if w.borderless or not w.is_embedded() else w.get_theme_constant("title_height", "Window")


## What is wrong with an open window's layout, as words; empty when nothing is.
func _faults(w: Window) -> PackedStringArray:
	var out := PackedStringArray()
	var need := Vector2(w.get_contents_minimum_size() * w.content_scale_factor)
	if need.x > w.size.x + 1.0 or need.y > w.size.y + 1.0: out.append("content needs %s in %s" % [need.ceil(), w.size])
	if w.is_embedded():
		var r := Rect2(w.position, w.size)
		r.position.y -= _title_h(w)
		r.size.y += _title_h(w)
		if not get_window().get_visible_rect().grow(1).encloses(r): out.append("off the screen: %s with its title bar in %s" % [r, get_window().get_visible_rect().size])
	if not w is AcceptDialog: return out
	var row: Control = w.get_ok_button().get_parent()
	var inside := Rect2(Vector2.ZERO, w.get_visible_rect().size)
	var any := false
	for b in row.find_children("*", "Button", true, false):
		if not b.is_visible_in_tree(): continue
		any = true
		if not inside.encloses(b.get_global_rect()): out.append("button '%s' cut: %s in %s" % [b.text, b.get_global_rect(), inside.size])
	if any:
		for c in w.get_children():
			if c is Control and c.visible and c != row and not c.name.begins_with("BusyOverlay"):
				var over: float = c.get_global_rect().end.y - row.get_global_rect().position.y
				if over > 1.0: out.append("body lies %.0f px over the button row" % over)
	return out


## Opens each window ROUNDS times: every step its rectangle takes, its faults, its size each time.
func _w_opens() -> void:
	var c := _census()
	var n := 0
	## `--only a|b`: these ways alone, for a mutant.
	var only := _arg("--only").split("|", false)
	for name_ in c:
		if not only.is_empty() and not only.has(name_): continue
		var sizes := PackedStringArray()
		var first := ""
		for round_ in ROUNDS:
			var before := _shown()
			(c[name_] as Callable).call()
			var w: Window = null
			var steps: Array = []
			for i in 30:
				await _frames(1)
				if w == null: w = _new_one(before)
				if not is_instance_valid(w) or not w.visible: continue
				var r := Rect2i(w.position, w.size)
				if steps.is_empty() or steps[-1][1] != r: steps.append([i, r])
			if not is_instance_valid(w) or not w.visible: break
			n += 1
			sizes.append("%dx%d" % [w.size.x, w.size.y])
			if round_ == 0 or round_ == ROUNDS - 1:
				for f in _faults(w): _ok("open %d %s [%s]: %s" % [round_ + 1, name_, w.title, f], false)
			if round_ == 0:
				var s := PackedStringArray()
				for q in steps: s.append("%d:%s" % [q[0], q[1]])
				first = " steps " + " ".join(s)
				print("MEAS jump %s [%s]%s%s" % [name_, w.title, " MOVES" if steps.size() > 1 else "", first])
			elif steps.size() > 1:
				print("MEAS jump again %s [%s] opening %d: %s -> %s" % [name_, w.title, round_ + 1, steps[0][1], steps[-1][1]])
			for x in _shown():
				if not before.has(x): await _put_away(x)
		if not sizes.is_empty():
			var grows := sizes[0] != sizes[-1] or sizes[1 % sizes.size()] != sizes[-1]
			print("MEAS sizes %s: %s%s" % [name_, " ".join(sizes), "  CHANGES" if grows else ""])
	_ok("CONTROL: windows were opened", n >= (30 if only.is_empty() else ROUNDS * only.size()), str(n))
	var cfg := ConfigFile.new()
	if cfg.load(DccSettings.CONFIG_PATH if OS.get_environment("CARTALITH_CONFIG_PATH") == "" else OS.get_environment("CARTALITH_CONFIG_PATH")) == OK:
		for sec in cfg.get_sections():
			for k in cfg.get_section_keys(sec):
				if String(k).contains("@") and cfg.get_value(sec, k) is Vector2i: print("SIZE %s %d %d" % [k, cfg.get_value(sec, k).x, cfg.get_value(sec, k).y])


## Pop out and dock, six times over.
func _w_pops() -> void:
	for w in app.find_children("*", "AcceptDialog", true, false):
		if not PopoutHost.LIVE_KEYS.has(PopoutHost.key_for(w)): continue
		var key := PopoutHost.key_for(w)
		if key == "context_module_window" or key == "llm_assistant_window" and not w.has_method("open_window"): continue
		w.popup_centered()
		await _frames(12)
		if not w.is_embedded(): await PopoutHost.toggle(w); await _frames(12)
		var s := PackedStringArray(["in %dx%d" % [w.size.x, w.size.y]])
		for i in 6:
			await PopoutHost.toggle(w)
			await _frames(14)
			s.append("%s %dx%d" % ["in" if w.is_embedded() else "OUT", w.size.x, w.size.y])
			if i in [0, 5]:
				for f in _faults(w): _ok("%s %s: %s" % [key, "docked again" if w.is_embedded() else "popped out", f], false)
		print("MEAS pops %s: %s" % [key, " | ".join(s)])
		await _put_away(w)
		w.popup_centered()
		await _frames(12)
		print("MEAS pops %s: opened again %s %dx%d" % [key, "in" if w.is_embedded() else "OUT", w.size.x, w.size.y])
		await _put_away(w)


func _grip(w: Window) -> Control:
	if not w is AcceptDialog: return null
	for c in w.get_ok_button().get_parent().get_children():
		if c is Control and c.tooltip_text == "Drag to resize": return c
	return null


func _pull(w: Window, by: Vector2, steps: int) -> void:
	var g := _grip(w)
	var at := _mid(g)
	for k in steps + 2:
		var e: InputEvent
		if k == 0 or k == steps + 1:
			e = InputEventMouseButton.new()
			e.button_index = MOUSE_BUTTON_LEFT
			e.pressed = k == 0
		else:
			e = InputEventMouseMotion.new()
			e.button_mask = 1
			e.relative = by
			at += by
		e.position = at
		e.global_position = at
		get_window().push_input(e)
		await _frames(1)


## The grip pulled to the smallest size, then what covers what, then shut and opened again.
func _w_grip() -> void:
	var c := _census()
	var done := {}
	for name_ in c:
		var before := _shown()
		(c[name_] as Callable).call()
		await _frames(25)
		var w := _new_one(before)
		if w == null: continue
		var g := _grip(w)
		if g != null and g.is_visible_in_tree() and not done.has(DccWidgets.window_key(w)):
			done[DccWidgets.window_key(w)] = true
			var s0 := w.size
			await _pull(w, Vector2(-60, -60), 30)
			await _frames(5)
			var s1 := w.size
			var f := _faults(w)
			print("MEAS grip %s [%s]: %s -> %s, min %s%s" % [name_, w.title, s0, s1, w.min_size, "" if f.is_empty() else "  | " + "; ".join(f)])
			_palette = "dark"
			await _frame_only(w, "smallest " + name_)
			await _put_away(w)
			before = _shown()
			(c[name_] as Callable).call()
			await _frames(25)
			w = _new_one(before)
			if w != null: print("MEAS grip %s opened again: %s" % [name_, w.size])
		for x in _shown():
			if not before.has(x): await _put_away(x)


## Reads the outermost line of an embedded window and names what lies on it.
func _frame_only(w: Window, nm: String) -> void:
	var sb := w.get_theme_stylebox("panel") as StyleBoxFlat
	if sb == null or sb.border_width_left == 0 or not w.is_embedded(): return
	await RenderingServer.frame_post_draw
	var img := get_window().get_texture().get_image()
	var r := Rect2i(get_window().get_final_transform() * Rect2(w.position, w.size))
	if not Rect2i(Vector2i.ZERO, img.get_size()).encloses(r):
		print("MEAS frame %s: partly off the screen, not read" % nm)
		return
	var out := PackedStringArray()
	var k := sb.corner_radius_top_left + 2
	for side in ["left", "right", "top", "bottom"]:
		var n := r.size.y if side in ["left", "right"] else r.size.x
		var seen := {}
		for i in range(k, n - k):
			var p := Vector2i(i, 0) if side == "top" else Vector2i(i, r.size.y - 1) if side == "bottom" else Vector2i(0, i) if side == "left" else Vector2i(r.size.x - 1, i)
			var h := img.get_pixelv(r.position + p).to_html(false)
			seen[h] = int(seen.get(h, 0)) + 1
		if seen.size() > 1:
			var keys := seen.keys()
			keys.sort_custom(func(a, b): return seen[a] > seen[b])
			out.append("%s %d%% %s then %s" % [side, 100 * int(seen[keys[0]]) / maxi(1, n - 2 * k), keys[0], keys[1]])
	print("MEAS frame %s: %s" % [nm, "one colour all round" if out.is_empty() else "NOT ONE COLOUR: " + " | ".join(out)])


## The palette changed while a window is open, both ways: the frame must take the new tone.
func _w_palette() -> void:
	var c := _census()
	## A change takes seconds, so one window of each make: a card, a question, a prompt, the slicer, and the large ones.
	for name_ in ["regenerate", "confirm", "prompt", "⧉ Sprite sheet slicer", "Factions", "new world", "start screen", "Travel library", "About", "save browser"]:
		if not c.has(name_): continue
		var before := _shown()
		(c[name_] as Callable).call()
		await _frames(25)
		var w := _top()
		if w == null: continue
		for light in [true, false]:
			DccTheme.apply_theme(not light)
			app.rebuild_theme(true)
			_palette = "light" if light else "dark"
			await _frames(6)
			w = _top()
			if w == null:
				print("MEAS palette %s: the change shut the window" % name_)
				break
			await _measure(w, "changed while open: " + name_)
		await _frames(3)
		for x in _shown():
			if not before.has(x): await _put_away(x)


## New world where the window is low: Create, the keyboard's way through the fields, and the finger's.
func _w_newworld() -> void:
	app.open_new_world()
	await _frames(40)
	var w: Window = app.new_world_dialog
	print("MEAS newworld size %s at %s needs %s faults %s" % [w.size, w.position, w.get_contents_minimum_size(), _faults(w)])
	var inside := Rect2(Vector2.ZERO, w.get_visible_rect().size)
	for b in w.find_children("*", "Button", true, false):
		if String(b.text) in ["Create", "Generate", "Cancel", "Create world"] or b == w.get_ok_button():
			if b.is_visible_in_tree(): print("MEAS newworld button '%s' %s whole=%s" % [b.text, b.get_global_rect(), inside.encloses(b.get_global_rect())])
	var scrolls := []
	for s in w.find_children("*", "ScrollContainer", true, false):
		if s.is_visible_in_tree():
			scrolls.append(s)
			var bar: VScrollBar = s.get_v_scroll_bar()
			print("MEAS newworld scroller %s %s follows the focus=%s range %d of %d bar shown=%s" % [s.name, s.get_global_rect(), s.follow_focus, bar.page, bar.max_value, bar.visible])
	## By scrolling: can every control be brought on screen?
	var lost := PackedStringArray()
	var all := 0
	for k in w.find_children("*", "Control", true, false):
		if not k.is_visible_in_tree() or k.focus_mode == Control.FOCUS_NONE: continue
		all += 1
		var sc := _scroller(k)
		if sc != null: sc.ensure_control_visible(k)
		await _frames(1)
		if not inside.encloses(k.get_global_rect()) or sc != null and not sc.get_global_rect().grow(1).encloses(k.get_global_rect()) and k.size.y <= sc.size.y: lost.append("%s '%s'" % [k.get_class(), _label(k)])
	_ok("newworld: every field can be scrolled into view", lost.is_empty(), "%d of %d: %s" % [lost.size(), all, ", ".join(lost).left(300)])
	for s in scrolls: s.scroll_vertical = 0
	await _frames(3)
	## By Tab alone.
	var hidden := PackedStringArray()
	var seen := {}
	var start := w.gui_get_focus_owner()
	if start == null:
		for k in w.find_children("*", "Control", true, false):
			if start == null and k.is_visible_in_tree() and k.focus_mode == Control.FOCUS_ALL: start = k
		if start != null: start.grab_focus()
	for i in 200:
		var k := w.gui_get_focus_owner()
		if k == null or seen.has(k): break
		seen[k] = true
		var sc := _scroller(k)
		if sc != null and not sc.get_global_rect().grow(2).intersects(Rect2(k.get_global_rect().get_center(), Vector2.ONE)): hidden.append("%s '%s' in %s" % [k.get_class(), _label(k), sc.name])
		for down in [true, false]:
			var e := InputEventKey.new()
			e.keycode = KEY_TAB
			e.physical_keycode = KEY_TAB
			e.pressed = down
			get_window().push_input(e)
			await _frames(1)
	var modes := {}
	for k in w.find_children("*", "Control", true, false):
		if k.is_visible_in_tree() and (k is BaseButton or k is LineEdit or k is Slider): modes[k.focus_mode] = int(modes.get(k.focus_mode, 0)) + 1
	print("MEAS newworld fields by focus mode (0 none, 1 click, 2 all) %s; Tab ended on %s" % [modes, w.gui_get_focus_owner()])
	print("MEAS newworld Tab went through %d controls; %d had the focus out of sight: %s" % [seen.size(), hidden.size(), ", ".join(hidden).left(700)])
	## A finger drawn over the left column.
	for s in scrolls:
		s.scroll_vertical = 0
		await _frames(2)
		var bar: VScrollBar = s.get_v_scroll_bar()
		if bar.max_value <= bar.page: continue
		var at := _mid(s)
		for k in 14:
			var e: InputEvent = InputEventScreenDrag.new() if k in range(1, 13) else InputEventScreenTouch.new()
			if e is InputEventScreenTouch: e.pressed = k == 0
			else: e.relative = Vector2(0, -20)
			if e is InputEventScreenDrag: at.y -= 20
			e.position = at
			if DccTheme.is_touch():
				var tw: InputEvent = InputEventMouseMotion.new() if e is InputEventScreenDrag else InputEventMouseButton.new()
				tw.device = InputEvent.DEVICE_ID_EMULATION
				tw.position = at
				tw.global_position = at
				if tw is InputEventMouseButton:
					tw.button_index = MOUSE_BUTTON_LEFT
					tw.pressed = k == 0
				else:
					tw.button_mask = 1
					tw.relative = Vector2(0, -20)
				get_window().push_input(tw)
			get_window().push_input(e)
			await _frames(1)
		await _frames(10)
		print("MEAS newworld finger over %s: scrolled to %d" % [s.name, s.scroll_vertical])
		s.scroll_vertical = 0
		var wh := InputEventMouseButton.new()
		wh.button_index = MOUSE_BUTTON_WHEEL_DOWN
		wh.pressed = true
		wh.factor = 1.0
		wh.position = _mid(s)
		wh.global_position = wh.position
		get_window().push_input(wh)
		await _frames(10)
		print("MEAS newworld wheel over %s: scrolled to %d" % [s.name, s.scroll_vertical])
	await _put_away(w)


func _scroller(k: Control) -> ScrollContainer:
	var n: Node = k.get_parent()
	while n != null and not n is Window:
		if n is ScrollContainer: return n
		n = n.get_parent()
	return null


func _label(k: Control) -> String:
	return String(k.get("text")).left(24) if k.get("text") != null and String(k.get("text")) != "" else String(k.name).left(24)


## The small panels with no margin: what lies on their frame, side by side.
func _w_popups() -> void:
	for light in [false, true]:
		DccTheme.apply_theme(not light)
		app.rebuild_theme(true)
		await _frames(8)
		var tone := "light" if light else "dark"
		app.layers_popover.open()
		await _frames(15)
		await _panel(app.layers_popover, "layers list " + tone)
		app.layers_popover.hide()
		await _frames(4)
		app.select("settlement", 0)
		await _frames(4)
		var e := InputEventMouseMotion.new()
		e.position = get_window().get_final_transform() * app.viewport.get_global_rect().get_center()
		e.global_position = e.position
		get_window().push_input(e)
		app.open_context_card()
		await _frames(20)
		for w in get_window().get_embedded_subwindows():
			if w.visible and w is PopupPanel: await _panel(w, "%s %s" % [w.get_script().resource_path.get_file() if w.get_script() != null else String(w.name), tone])
		for w in get_window().get_embedded_subwindows():
			if w.visible and w is Popup: w.hide()
		await _frames(4)


func _panel(w: Window, nm: String) -> void:
	if not w.visible:
		print("MEAS popup %s: not open" % nm)
		return
	var sb := w.get_theme_stylebox("panel") as StyleBoxFlat
	print("MEAS popup %s size %s at %s border %s margins %s" % [nm, w.size, w.position, sb.border_width_left if sb != null else -1, sb.get_margin(SIDE_LEFT) if sb != null else -1])
	await _frame_only(w, "popup " + nm)
	var size := Vector2(w.get_visible_rect().size)
	var names := PackedStringArray()
	for c in w.find_children("*", "Control", true, false):
		if not c.is_visible_in_tree(): continue
		var draws: bool = c is ColorRect or c is BaseButton or c is LineEdit or c is Panel or c is PanelContainer or c is VScrollBar
		if not draws: continue
		var r: Rect2 = c.get_global_rect()
		if r.position.x < 1 or r.position.y < 1 or r.end.x > size.x - 1 or r.end.y > size.y - 1: names.append("%s '%s' %s" % [c.get_class(), _label(c), r])
	print("MEAS popup %s: controls on its edge: %s" % [nm, ", ".join(names).left(600) if not names.is_empty() else "none"])


## The line round a question card: its contrast with the card and with what lies beside it.
func _w_card() -> void:
	for light in [false, true]:
		DccTheme.apply_theme(not light)
		app.rebuild_theme(true)
		await _frames(8)
		for how in ["card", "confirm", "browser"]:
			var before := _shown()
			if how == "card": app._confirm("Card", "A question of the verifier.", "Yes", func(): pass)
			elif how == "confirm": DccWidgets.confirm(app, "Confirm", "A question.", "Yes", func(): pass)
			else: app.save_project_as()
			await _frames(20)
			var w := _new_one(before)
			if w == null: continue
			await RenderingServer.frame_post_draw
			var img := get_window().get_texture().get_image()
			var r := Rect2i(get_window().get_final_transform() * Rect2(w.position, w.size))
			var y := r.position.y + r.size.y / 2
			var line := img.get_pixel(r.position.x, y)
			var body := img.get_pixel(r.position.x + 3, y)
			var out := img.get_pixel(maxi(0, r.position.x - 3), y)
			print("MEAS card %s %s: line %s body %s beside %s; contrast line/body %.2f line/beside %.2f body/beside %.2f" % ["light" if light else "dark", how, line.to_html(false), body.to_html(false), out.to_html(false), _contrast(line, body), _contrast(line, out), _contrast(body, out)])
			for x in _shown():
				if not before.has(x): await _put_away(x)


func _contrast(a: Color, b: Color) -> float:
	var x := a.srgb_to_linear().get_luminance() + 0.05
	var y := b.srgb_to_linear().get_luminance() + 0.05
	return maxf(x, y) / minf(x, y)
