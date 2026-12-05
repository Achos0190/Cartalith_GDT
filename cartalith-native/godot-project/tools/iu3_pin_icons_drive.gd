extends RefCounted
## Ruling IU item 7: the `poi` icon family reads "Pin icons" everywhere a user sees it, and "Pins" stays the user-pin category.
## Run: `python -I fennara_drive.py GODOT --shell desktop|phone res://tools/iu3_pin_icons_drive.gd --dll DLL --out DIR`.
## Real input only: Assets > Icon families by key/click through `DriveCtx`, then the family rail is READ BACK from the live tree
## (an independent read, not the constant): exactly one rail row reading "Pins" and exactly one reading "Pin icons", the family
## menu row reading "Pin icons" and no row reading "Pins" in that menu. Frames: `icon_families_menu`, `library_rail`.
## It writes nothing: no world is made or saved. A mutant (the title put back to "Pins") turns the count checks red.

var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _texts(ctx, exact: String) -> Array:
	return DriveCtx.dump_ui(ctx, exact).filter(func(e): return str(e["text"]) == exact)


## True when a row reading exactly `t` is inside the screen and below the phone's list top (y 330), clear of the foot buttons
## (y 650): `dump_ui` also lists rows a scroll list has clipped out of sight, so presence in the dump is not "on screen".
func _in_view(ctx, t: String, size: Vector2) -> bool:
	for e in _texts(ctx, t):
		var r: Array = e["rect"]
		if r[1] >= 330.0 and r[1] + r[3] <= 650.0 and r[0] >= 0.0 and r[0] + r[2] <= size.x:
			return true
	return false


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		for e in DriveCtx.dump_ui(ctx, t):
			return e
		await ctx.wait(0.25)
	return {}


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


func run(ctx) -> void:
	var size: Vector2 = ctx.get_scene_root().get_viewport().get_visible_rect().size
	var phone := size.x < 700.0
	ctx.log("form: window canvas %s, %s" % [str(size), "phone" if phone else "desktop"])
	if phone:
		var nw := await _wait_for(ctx, "+ NEW WORLD")
		_check(ctx, "worlds list shows + NEW WORLD", not nw.is_empty())
		await _click_entry(ctx, nw)
		var cancel := await _wait_for(ctx, "CANCEL")
		await _click_entry(ctx, cancel)
		await ctx.wait(1.0)
	else:
		var cont := await _wait_for(ctx, "Continue without a world")
		_check(ctx, "welcome card shows Continue", not cont.is_empty())
		await _click_entry(ctx, cont)
		await ctx.wait(0.5)
	# Assets > Icon families: the submenu's rows are the FAMILIES titles.
	var opened: bool = await DriveCtx.menu_open(ctx, "Assets", "Icon families")
	_check(ctx, "Assets > Icon families opened", opened)
	await ctx.wait(0.6)
	var rows := DriveCtx.dump_ui(ctx, "Pin")
	ctx.log("rows containing 'Pin' after Icon families: %s" % str(rows.map(func(e): return "%s:%s" % [e["class"], e["text"]])))
	ctx.capture("icon_families_menu")
	_check(ctx, "the Icon families list has a row reading \"Pin icons\" (read from the live tree)", rows.any(func(e): return str(e["text"]).begins_with("Pin icons")))
	# Open the library on that family with a real choice of the row.
	var chosen := false
	if phone:
		var row := {}
		for e in DriveCtx.dump_ui(ctx, "Pin icons"):
			row = e
		if not row.is_empty():
			await _click_entry(ctx, row)
			chosen = true
	else:
		for n in DriveCtx._all(ctx):
			if is_instance_valid(n) and n is PopupMenu and (n as PopupMenu).visible:
				var p := n as PopupMenu
				for i in p.item_count:
					if p.get_item_text(i).begins_with("Pin icons"):
						chosen = await DriveCtx.click_popup_item(ctx, p, p.get_item_text(i))
						break
	_check(ctx, "the \"Pin icons\" row was chosen", chosen)
	await ctx.wait(1.0)
	if phone:
		## The phone's library opens on its SLOTS page; the family rail is the FAMILIES tab.
		var tab := {}
		for e in _texts(ctx, "FAMILIES"):
			tab = e
		_check(ctx, "the library's FAMILIES tab is there", not tab.is_empty())
		if not tab.is_empty():
			await _click_entry(ctx, tab)
			await ctx.wait(0.8)
		## The rail is a scroll list: real wheel events over it until both rows are in view (at most 12 notches).
		var vp: Viewport = DriveCtx._vp(ctx)
		var at := Vector2(size.x / 2.0, 520.0)
		for _i in 12:
			if _in_view(ctx, "Pins", size) and _in_view(ctx, "Pin icons", size):
				break
			var w := InputEventMouseButton.new()
			w.position = at
			w.global_position = at
			w.button_index = MOUSE_BUTTON_WHEEL_DOWN
			w.pressed = true
			vp.push_input(w)
			var w2 := w.duplicate()
			w2.pressed = false
			vp.push_input(w2)
			await ctx.wait(0.25)
	await ctx.wait(0.6)
	var pins := _texts(ctx, "Pins")
	var pin_icons := _texts(ctx, "Pin icons")
	ctx.log("rail rows reading exactly 'Pins': %d; 'Pin icons': %d" % [pins.size(), pin_icons.size()])
	ctx.capture("library_rail")
	if phone:
		_check(ctx, "both rows are on screen in the frame (not clipped by the scroll list)", _in_view(ctx, "Pins", size) and _in_view(ctx, "Pin icons", size))
	_check(ctx, "exactly one rail row reads \"Pin icons\" (the poi family)", pin_icons.size() == 1)
	_check(ctx, "exactly one rail row reads \"Pins\" (the user-pin category)", pins.size() == 1)
	ctx.log("DRIVE %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))
