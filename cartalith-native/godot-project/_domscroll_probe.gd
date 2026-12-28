extends Node
## WINDOWED, IN THE REAL SHELL: each domain keeps its own dock scrolls for the session (2026-12-28). One
## ScrollContainer a dock serves WORLD, CIVIL and CARTO (the left one is also the phone's domain sheet), so scrolling
## one domain used to open the next one part-way down (`docs/evidence/refactor-r1.5-gui-small4-2026-12-28/README.md`).
##
##   Godot --path <project copy> _domscroll_probe.tscn -- --vp 1600x700                                    (desktop)
##   ... -- --vp 1280x800 --force-touch                                                                     (tablet)
##   ... -- --vp 1080x2340 --density 2.8125 --force-touch                                                   (phone)
##
## What it protects: a domain not yet visited opens at the top; one returned to stands where it was left, also after
## two changes inside one frame, a resize, and a change made while the dock is hidden (collapsed, or the phone's sheet
## at peek); the phone's left sheet opened on purpose is at its top; a regenerate keeps the place; a new world, an
## opened project and a close put every domain at the top; on the phone the CIVIL door to Journeys is in view after
## WORLD was scrolled to its end. Every domain must be able to scroll (control: without room nothing here means
## anything), and each scroller's range follows its content after every change. On desktop and tablet the right dock (the Context panel, longer in CARTO by its Layers list) does the
## same. Domains are changed by the rail button's own `pressed` (desktop, tablet) or `select_domain()` (phone).
##
## Mutants in `shell/dcc_shell.gd` / `shell/app.gd`, each of which must turn it red: the call `_show_domain_scrolls()`
## in `_select_domain()` removed; `forget_domain_scrolls()` removed from `_begin_untitled_world()`; the
## `_domain_scroll_due` answer removed from `_asked_scroll()`; `sc.scroll_vertical = _domain_scroll_due[sc]` added back
## in `_show_domain_scrolls()`, in the frame of the change.
##
## Prints `DSCROLL ok|FAIL`; exit 0 / 1 (a check failed) / 2 (cannot run). Arguments read here: `--vp WxH`;
## `--density D` and `--force-touch` are the shell's. Anything else aborts with exit 2.

const SEED := 483920
var app: Node
var bridge: Node
var _vp: SubViewport
var _fails := 0
var _checks := 0
## Steps after which a dock's scroll range did not match its content.
var _stale: Array = []


func _ok(cond: bool, what: String) -> void:
	_checks += 1
	print("DSCROLL %s  %s" % ["ok  " if cond else "FAIL", what])
	if not cond:
		_fails += 1


func _frames(n: int) -> void:
	for _i in n:
		await get_tree().process_frame


func _settle() -> void:
	await _frames(8)
	for pair in [["left", app._left_dock_scroll, app.left_dock_body], ["right", app._right_dock_scroll, app.right_dock_body]]:
		var sc: ScrollContainer = pair[1]
		if sc == null or not sc.is_visible_in_tree():
			continue
		var b := sc.get_v_scroll_bar()
		var want := maxf((pair[2] as Control).size.y, b.page)
		if absf(b.max_value - want) > 1.0:
			_stale.append("%s %s: range %d, content %d" % [pair[0], app._active_domain, int(b.max_value), int(want)])


func _sc() -> ScrollContainer:
	return app._left_dock_scroll


## The furthest the left dock can be scrolled now.
func _end() -> int:
	var b := _sc().get_v_scroll_bar()
	return int(b.max_value - b.page)


func _press(id: String) -> void:
	if DccTheme.is_phone():
		app.select_domain(id)
	else:
		(app._domain_buttons[id] as Button).pressed.emit()


func _go(id: String) -> int:
	_press(id)
	await _settle()
	return _sc().scroll_vertical


## Scrolls every domain to a different place: WORLD to its end, CIVIL to 40, CARTO to 60. Leaves WORLD shown.
func _scroll_all() -> int:
	await _go("world")
	_sc().scroll_vertical = _end()
	var w := _sc().scroll_vertical
	await _go("civilization")
	_sc().scroll_vertical = 40
	await _go("cartography")
	_sc().scroll_vertical = 60
	await _go("world")
	return w


func _all_at_top(after: String) -> void:
	await _settle()
	_ok(_sc().scroll_vertical == 0, "%s: the shown domain (%s) is at the top (%d)" % [after, app._active_domain, _sc().scroll_vertical])
	for d in ["civilization", "cartography", "world"]:
		var v := await _go(d)
		_ok(v == 0, "%s: %s opens at the top (%d)" % [after, d, v])


func _generate(seed_value: int, new_world: bool) -> void:
	bridge.generate({"seed": seed_value, "width_km": 2400.0, "grid_w": 256, "grid_h": 192, "archetype": "",
		"villages": true, "sea_level": 0.42}, new_world)
	while bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await _frames(30)


func _ready() -> void:
	var vp_size := Vector2i(1600, 700)
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		var a: String = args[i]
		if a == "--vp" and i + 1 < args.size():
			var wh := args[i + 1].split("x")
			vp_size = Vector2i(int(wh[0]), int(wh[1]))
			i += 2
		elif a == "--density" and i + 1 < args.size():
			i += 2
		elif a == "--force-touch":
			i += 1
		else:
			print("DSCROLL ABORT: unknown argument '%s'" % a)
			get_tree().quit(2)
			return
	var wd := Timer.new()
	wd.wait_time = 240.0
	wd.one_shot = true
	add_child(wd)
	wd.timeout.connect(func():
		print("DSCROLL WATCHDOG")
		get_tree().quit(2))
	wd.start()
	DisplayServer.window_set_size(Vector2i(mini(vp_size.x, 1600), mini(vp_size.y, 1000)))
	_vp = SubViewport.new()
	_vp.size = vp_size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.6).timeout
	for w in ["open_project_dialog", "phone_project_picker"]:
		if w in app and app.get(w) != null:
			app.get(w).hide()
	bridge = app.bridge
	await _generate(SEED, true)
	await _run()
	_ok(_stale.is_empty(), "each dock's scroll range followed its content at every step %s" % str(_stale.slice(0, 4)))
	print("DSCROLL RESULT checks=%d failures=%d" % [_checks, _fails])
	get_tree().quit(0 if _fails == 0 else 1)


func _run() -> void:
	var phone := DccTheme.is_phone()
	if phone:
		app._pick_phone_tab("domain", false)
		app._set_phone_detent("half", false)
	await _go("world")
	_ok(_sc() != null and _sc().is_visible_in_tree(), "the left dock is on screen (%s)" % app.class_key())
	_sc().scroll_vertical = _end()
	var w := _sc().scroll_vertical
	_ok(w >= 100, "control: WORLD scrolls (%d)" % w)

	var v := await _go("civilization")
	_ok(v == 0, "first visit: CIVIL opens at the top (%d)" % v)
	_ok(_end() >= 40, "control: CIVIL can scroll (%d)" % _end())
	if phone:
		var door: Control = app._phone_dom_journeys_row
		var r := _sc().get_global_rect()
		_ok(door != null and door.is_visible_in_tree() and r.encloses(door.get_global_rect().grow(-1.0)),
			"first visit: the Journeys door is in view after WORLD was scrolled to its end")
	_sc().scroll_vertical = 40
	v = await _go("cartography")
	_ok(v == 0, "first visit: CARTO opens at the top (%d)" % v)
	_ok(_end() >= 60, "control: CARTO can scroll (%d)" % _end())
	_sc().scroll_vertical = 60
	v = await _go("world")
	## Where it was left, or the panel's new end: at boot WORLD also lists Terrain and Biomes, which the mode gate hides
	## from the first domain change on, so its end can be shorter than the one scrolled to (2026-12-28, not this change).
	w = mini(w, _end())
	_ok(v == w, "return: WORLD stands where it was left (%d, %d)" % [v, w])
	v = await _go("civilization")
	_ok(v == 40, "return: CIVIL stands where it was left (%d, 40)" % v)
	v = await _go("cartography")
	_ok(v == 60, "return: CARTO stands where it was left (%d, 60)" % v)

	_press("world")
	_press("civilization")
	await _settle()
	_ok(_sc().scroll_vertical == 40, "two changes in one frame: CIVIL at 40 (%d)" % _sc().scroll_vertical)
	v = await _go("world")
	_ok(v == w, "two changes in one frame: WORLD kept its own (%d, %d)" % [v, w])
	v = await _go("cartography")
	_ok(v == 60, "two changes in one frame: CARTO kept its own (%d, 60)" % v)

	## Out of CIVIL's short list: WORLD's offset, written at once, is clamped to CIVIL's end until the panels are laid
	## out, and leaving WORLD again in the same frame must not keep that clamped figure.
	await _go("civilization")
	_ok(_end() < w, "control: CIVIL's end is short of WORLD's kept offset (%d < %d)" % [_end(), w])
	_press("world")
	_press("cartography")
	await _settle()
	v = await _go("world")
	_ok(v == w, "two changes out of a short list: WORLD kept its own (%d, %d)" % [v, w])

	var home := _vp.size
	_press("civilization")
	_vp.size = home + Vector2i(0, 40)
	get_tree().root.size_changed.emit()
	await _settle()
	_vp.size = home
	get_tree().root.size_changed.emit()
	await _settle()
	_ok(_sc().scroll_vertical == 40, "a resize right after the change: CIVIL at 40 (%d)" % _sc().scroll_vertical)

	if phone:
		app._set_phone_detent("peek", false)
		await _settle()
		_press("cartography")
		await _settle()
		app._pick_phone_tab("domain", false)
		app._set_phone_detent("half", false)
	else:
		app._toggle_dock(true)
		await _settle()
		_press("cartography")
		await _settle()
		app._toggle_dock(true)
	await _settle()
	_ok(_sc().scroll_vertical == 60, "changed while the dock was hidden: CARTO at 60 (%d)" % _sc().scroll_vertical)
	v = await _go("civilization")
	_ok(v == 40, "after the hidden change CIVIL still at 40 (%d)" % v)

	if phone:
		await _go("world")
		app._set_sheet_open("left", true)
		await _settle()
		_ok(_sc().scroll_vertical == 0, "the left sheet opened on purpose is at its top (%d)" % _sc().scroll_vertical)
		app._set_sheet_open("left", false)
		app._pick_phone_tab("domain", false)
		app._set_phone_detent("half", false)
		await _settle()

	await _scroll_all()
	await _generate(SEED, false)
	await _settle()
	## Not the exact figure: WORLD's content is shorter while a run is on and Godot clamps the scroll (not this change).
	## What a regenerate must never do is start the docks over.
	_ok(_sc().scroll_vertical > 0, "regenerate, same seed: the shown dock is not sent to the top (%d)" % _sc().scroll_vertical)
	v = await _go("civilization")
	_ok(v == 40, "regenerate, same seed: CIVIL at 40 (%d)" % v)

	await _generate(SEED + 1, true)
	await _all_at_top("new world")

	var path := "user://domscroll.zip"
	var saved: bool = bridge.save_project(ProjectSettings.globalize_path(path), {})
	_ok(saved, "control: the world is saved to open again")
	await _scroll_all()
	_ok(_sc().scroll_vertical > 0, "control: scrolled before the open (%d)" % _sc().scroll_vertical)
	var opened: bool = await app.open_project_busy(ProjectSettings.globalize_path(path))
	_ok(opened, "control: the project opens")
	await _all_at_top("opened project")

	await _scroll_all()
	_ok(_sc().scroll_vertical > 0, "control: scrolled before the close (%d)" % _sc().scroll_vertical)
	app._close_world()
	await _all_at_top("closed project")

	## The right dock. On the phone it is a sheet that opens at its top, so there is nothing to carry.
	if not phone:
		var rs: ScrollContainer = app._right_dock_scroll
		await _generate(SEED, true)
		await _go("cartography")
		var b := rs.get_v_scroll_bar()
		rs.scroll_vertical = int(b.max_value - b.page)
		var c := rs.scroll_vertical
		_ok(c > 0, "control: CARTO's right dock scrolls (%d)" % c)
		await _go("world")
		_ok(rs.scroll_vertical == 0, "right dock, first visit: WORLD opens at the top (%d)" % rs.scroll_vertical)
		await _go("civilization")
		_ok(rs.scroll_vertical == 0, "right dock, first visit: CIVIL opens at the top (%d)" % rs.scroll_vertical)
		await _go("cartography")
		_ok(rs.scroll_vertical == c, "right dock, return: CARTO stands where it was left (%d, %d)" % [rs.scroll_vertical, c])
		await _generate(SEED + 1, true)
		await _go("world")
		await _go("cartography")
		_ok(rs.scroll_vertical == 0, "right dock, new world: CARTO is at the top (%d)" % rs.scroll_vertical)
