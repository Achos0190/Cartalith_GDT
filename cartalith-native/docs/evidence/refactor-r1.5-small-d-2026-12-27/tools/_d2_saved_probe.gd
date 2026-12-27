extends "res://_vsd_resize_probe.gd"
## Batch D round 2 (2026-12-27): what a tool window remembers. Extends the verifier's `_vsd_resize_probe.gd` and grades
## its `saved` leg. Protects: a window the shell cut to fit a shrunk app window is remembered, and reopens, at the size
## it had; a size the user then drags it to on its own grip is remembered as dragged.
##   --path . --resolution 1600x900 _d2_saved_probe.tscn -- --wleg saved


func _open(name_: String, opener: Callable) -> Window:
	var before := _shown()
	opener.call()
	await _frames(20)
	return _new_one(before)


func _w_saved() -> void:
	var first := get_window().size
	var openers := {"new world": func(): app.open_new_world(), "data manager": func(): app.open_data_manager(),
		"travel library": func(): app.open_travel_library()}
	for name_ in openers:
		var w := await _open(name_, openers[name_])
		var s0 := w.size
		var key := DccWidgets.window_key(w)
		get_window().size = Vector2i(900, 640)
		await _frames(30)
		var s1 := w.size
		get_window().size = first
		await _frames(30)
		w.hide()
		await _frames(10)
		var kept := DccSettings.window_size(key)
		w = await _open(name_, openers[name_])
		print("SAVED %s: opened %s shrunk %s remembered %s reopened %s" % [name_, s0, s1, kept, w.size])
		_ok("%s: the shrink was real" % name_, s1.x < s0.x or s1.y < s0.y, "%s %s" % [s0, s1])
		_ok("%s: the shrink is not remembered" % name_, kept == s0 and w.size == s0, "opened %s remembered %s reopened %s" % [s0, kept, w.size])
		## Shrunk again, then dragged on its own grip.
		get_window().size = Vector2i(900, 640)
		await _frames(30)
		var was := w.size
		var grip: Control = null
		for c in w.get_ok_button().get_parent().get_children():
			if c is Control and (c as Control).tooltip_text == "Drag to resize":
				grip = c
		var ev := InputEventMouseMotion.new()
		ev.button_mask = MOUSE_BUTTON_MASK_LEFT
		ev.relative = Vector2(14, 10)   ## outward: a fitted window is already at its content minimum
		grip.gui_input.emit(ev)
		await _frames(8)
		var dragged := w.size
		get_window().size = first
		await _frames(30)
		w.hide()
		await _frames(10)
		kept = DccSettings.window_size(key)
		var want := Vector2i(dragged.x if dragged.x != was.x else s0.x, dragged.y if dragged.y != was.y else s0.y)
		## A window is never remembered under what its content needs (`_desktop_window_size`), here in the large window.
		want = want.max(Vector2i(w.get_contents_minimum_size().ceil()))
		_ok("%s: a drag on the grip is remembered" % name_, dragged != was and kept == want, "was %s dragged %s remembered %s want %s" % [was, dragged, kept, want])


## `--wleg seed`: the parent leg grades the typed number only; this adds that the keys still go to the field.
func _w_seed() -> void:
	await super()
	var d: Window = app.new_world_dialog
	_ok("the seed field keeps the focus", d.gui_get_focus_owner() == d.seed_input.get_line_edit(), str(d.gui_get_focus_owner()))
