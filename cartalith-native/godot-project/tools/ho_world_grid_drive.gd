extends RefCounted
## Ruling HO's check (owner, 2026-11-23): on the tablet the shell boots into the full-screen worlds grid
## (`OpenProjectDialog._build_world_grid()`, the tablet canvas's `scrPicker`), while the desktop keeps its welcome
## card and the phone its own worlds list. Driven against the REAL shell with real input:
##
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/ho_world_grid_drive.gd --dll DLL --out DIR --root ROOT
##
## ROOT must hold scratch saves in `appdata/Godot/app_userdata/cartalith_drive_scratch/Worlds/` (never the owner's), and
## the check asks for at least two world cards so an empty folder cannot pass it. On the tablet it (1) asserts the grid
## fills the window and the welcome card is hidden, (2) taps NEW WORLD and asserts the New World dialog replaced the grid,
## (3) Escape there, re-opens the cold start through `DccApp.open_welcome()` (what boot calls), (4) Escape on the grid
## closes it with no world, (5) re-opens it and taps the first world card, and asserts that world is the open one.
## Desktop and phone assert their own start screens are what they were. Every check prints `ok` or `FAIL`; the launcher
## exits 1 on a FAIL. What protects it: the mutant `_tablet_grid()` -> `return false` must turn the tablet run red.
## It writes no world: a card only opens a scratch save.

var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _app(ctx) -> DccApp:
	for n in DriveCtx._all(ctx):
		if n is DccApp:
			return n
	return null


func _until(ctx, cond: Callable, secs: float = 20.0) -> bool:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		if cond.call():
			return true
		await ctx.wait(0.25)
	return false


func _tap(ctx, c: Control) -> void:
	var r := DriveCtx.rect_of(c)
	await DriveCtx.click(ctx, r.get_center())


func run(ctx) -> void:
	var app := await _wait_app(ctx)
	if app == null:
		_check(ctx, "found the DccApp", false)
		return
	var vp: Vector2 = app.get_viewport_rect().size
	var form := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	ctx.log("form %s, canvas %s" % [form, str(vp)])
	if form == "phone":
		var shown := await _until(ctx, func(): return app.phone_project_picker != null and app.phone_project_picker.visible)
		_check(ctx, "phone boots into its own worlds list", shown)
		_check(ctx, "phone does not show the tablet grid / welcome dialog", not app.open_project_dialog.visible)
		ctx.capture("ho_phone_boot")
		return
	var dlg: OpenProjectDialog = app.open_project_dialog
	_check(ctx, "start screen is up on boot", await _until(ctx, func(): return dlg.visible))
	await ctx.wait(0.5)
	if form == "desktop":
		_check(ctx, "desktop keeps the welcome card", dlg._picker.visible and not dlg._wgrid.visible)
		_check(ctx, "desktop welcome is a card, not full-screen", dlg.size.x < int(vp.x) and dlg.size.y < int(vp.y),
			"dialog %s in %s" % [str(dlg.size), str(vp)])
		ctx.capture("ho_desktop_boot")
		return
	# tablet
	_check(ctx, "tablet boots into the worlds grid", dlg._wgrid.visible and not dlg._picker.visible)
	var r := DriveCtx.rect_of(dlg._wgrid)
	_check(ctx, "grid fills the window", r.size.x >= vp.x - 2.0 and r.size.y >= vp.y - 2.0 and r.position.length() < 2.0,
		"grid rect %s, window %s" % [str(r), str(vp)])
	var cards: Array = dlg._wgrid_cards.get_children()
	var worlds := cards.filter(func(c): return not String(c.name).begins_with("Tile"))
	_check(ctx, "at least two world cards from the scratch saves", worlds.size() >= 2, "%d cards" % worlds.size())
	_check(ctx, "first tile is NEW WORLD, second OPEN", cards.size() > 1 and cards[0].name == "TileNEWWORLD" and cards[1].name == "TileOPEN")
	var cols := 3 if vp.x >= 1100.0 else 2
	_check(ctx, "columns follow the width (%d at %d dp)" % [cols, int(vp.x)], dlg._wgrid_cards.columns == cols)
	if worlds.size() >= 2:
		var a := DriveCtx.rect_of(worlds[0])
		_check(ctx, "cards are at least the canvas's 186 px tall", a.size.y >= 186.0 * 0.99, str(a.size))
	ctx.capture("ho_tablet_boot")
	# (2) NEW WORLD by a real tap
	await _tap(ctx, cards[0])
	var nw := await _until(ctx, func(): return app.new_world_dialog.visible, 5.0)
	_check(ctx, "NEW WORLD tile opens the New World dialog", nw)
	_check(ctx, "and the grid is gone", not dlg.visible)
	await ctx.wait(1.0)
	_check(ctx, "the New World dialog is still up a second after the tap", app.new_world_dialog.visible)
	## No frame here: `ctx.frame()`/`capture()` taken after the grid hands over to the New World dialog read a stale
	## image (the grid, or the bare shell) for seconds, while an OS screen grab of the same run showed the dialog
	## drawn (2026-11-29). So this step is checked by state, and its rect is logged.
	ctx.log("new world dialog at %s size %s" % [str(app.new_world_dialog.position), str(app.new_world_dialog.size)])
	await DriveCtx.tap_key(ctx, KEY_ESCAPE)
	await _until(ctx, func(): return not app.new_world_dialog.visible, 3.0)
	_check(ctx, "Escape leaves the New World dialog", not app.new_world_dialog.visible)
	# (3)-(4) back on the grid; Escape closes it, the shell stays world-less
	app.open_welcome()
	_check(ctx, "open_welcome() shows the grid again", await _until(ctx, func(): return dlg.visible and dlg._wgrid.visible, 3.0))
	await DriveCtx.tap_key(ctx, KEY_ESCAPE)
	await _until(ctx, func(): return not dlg.visible, 3.0)
	_check(ctx, "Escape closes the grid", not dlg.visible)
	_check(ctx, "and no world was opened", not app.bridge.has_world)
	_check(ctx, "closing the grid gives the window its own size back", dlg.size.x < int(vp.x) and dlg.min_size.x == 880,
		"size %s min %s" % [str(dlg.size), str(dlg.min_size)])
	# (5) a world card opens that world
	app.open_welcome()
	await _until(ctx, func(): return dlg.visible, 3.0)
	await ctx.wait(0.5)
	worlds = dlg._wgrid_cards.get_children().filter(func(c): return not String(c.name).begins_with("Tile"))
	var want := String(dlg._welcome_paths()[0])
	await _tap(ctx, worlds[0])
	var opened := await _until(ctx, func(): return app.bridge.has_world and not dlg.visible, 40.0)
	_check(ctx, "tapping the first card opens that world", opened and app.current_project_path == want,
		"current %s, wanted %s" % [app.current_project_path, want])
	await ctx.wait(1.0)
	ctx.capture("ho_tablet_opened")
	ctx.log("fails=%d" % _fails)


func _wait_app(ctx) -> DccApp:
	var app: DccApp = null
	var end := Time.get_ticks_msec() + 20000
	while app == null and Time.get_ticks_msec() < end:
		app = _app(ctx)
		if app == null:
			await ctx.wait(0.25)
	return app
