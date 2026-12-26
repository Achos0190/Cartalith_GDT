extends Node
## **The title bar's x always gets an answer** (`shell/modal_gate.gd`, 2026-12-23). Windows only, windowed, under a scratch
## APPDATA. The shell runs in the REAL main window, not in a SubViewport: only there does Godot hold back both the close and
## the input behind a dialog. Closes are real window messages (`_post`), clicks and keys go through `Window.push_input`.
##
##   Godot_v4.8-stable_win64_console.exe --path . --resolution 1600x900 res://_closebutton_probe.tscn -- --leg world
##   tablet: --resolution 1280x800 ... --force-touch     phone: --resolution 393x852 ... --force-touch
##
## Legs, one process each, because three of them end the app:
##   world      every window a command opens, the New-world form, the start screen, a regenerate question, a confirmation, the
##              save browser and a question over a dialog: each open in turn, x pressed, and the ordinary exit question must
##              appear on top with the dialog still open under it; Cancel (a real click) leads back to the dialog. The rows
##              `TABLE` name each window; without the fix they are the census of what swallowed the close.
##   welcome    no world: clicks and keys do not reach the shell behind the start screen; then the x ends the app.
##   welcome_sys, welcome_alt   the same end through the system menu's Close (what the x sends) and through Alt+F4.
##   busy       x during a regenerate: a question that can be answered; it becomes the ordinary one when the run is over.
##   busy_exit  x during a regenerate, "Discard and exit" ends the app.
##   first_run  x during a first generation (nothing to lose) ends the app.
##   save       "Save and exit" over a dialog with a name typed but not entered: the name is saved, and the project's picture is
##              the map, without the dialog or the question.
##   export     x while a map picture is exported: the question says that the export stops; afterwards it no longer does.
##   typing     (desktop, tablet) a name typed in a field, then a save: the cursor stays, and Delete and Enter correct the name instead
##              of deleting the town. For Ctrl+S and Share project, the two saves after which the user goes on.
##   library    pictures added to the asset library just before and after File > Close project, over another project and a new
##              world, are on disk and are read by the next start of the app (`library_read`, a second process).
## `busy_exit` and `first_run` add 60 pictures to the asset library just before the run; all must be on disk at the end.
## `CLOSEBUTTON_SHOT=<file.png>` in the environment saves the question of the leg `busy`.
## A leg that ends the app has passed only if `CLOSED BY` is printed and the exit code is 0. Exit 1 = a check failed, 2 = could
## not run, 3 = the watchdog.

## Commands the walk does not run: they leave the app, open the system's own window, or change the world under the walk.
const SKIP := "(?i)(quit|exit|open project|save|load|import|browse|generate|new world|new seed|clear|reset|delete|remove|bake|finalize|restart|undo|redo|recompute|regenerate|storage|assistant|close project|revert|center landmasses)"

var app: Node
var _checks := 0
var _fails := 0
var _leg := "world"
var _ending := false
var _spy: Spy
var _close_seen := 0
## What `_exit_tree` still has to check once the shell is gone: "" nothing, "lib" the pictures, "save" the project's file.
var _after := ""
var _ref: Image
var _name_saved := ""
## Clicks into a dialog that lay under the question; 0 at the end of the walk would mean the check never ran.
var _under := 0

const PICTURES := 60

## Counts the presses and keys that get past a dialog into the shell. First in the shell, so it hears an event last.
class Spy extends Node:
	var n := 0
	func _unhandled_input(e: InputEvent) -> void: _count(e)
	func _input(e: InputEvent) -> void: _count(e)
	func _count(e: InputEvent) -> void:
		if (e is InputEventMouseButton or e is InputEventKey or e is InputEventScreenTouch) and e.is_pressed():
			n += 1


func _ok(what: String, cond: bool, detail := "") -> bool:
	_checks += 1
	if not cond: _fails += 1
	print("CLOSEBTN %s  %s%s" % ["ok  " if cond else "FAIL", what, "" if detail == "" else "  -- " + detail])
	return cond


func _frames(n: int) -> void:
	for _i in n: await get_tree().process_frame


func _finish() -> void:
	print("RESULT %s  checks=%d fails=%d" % ["PASS" if _fails == 0 else "FAIL", _checks, _fails])
	_ending = false
	## The walk presses Preferences > Diagnostic trace; its writer thread is the exit crash of 2026-12-22 and not this probe's.
	Trace.stop()
	get_tree().quit(1 if _fails > 0 else 0)


## Said when the app ends without the probe having asked for it: the close did it.
func _exit_tree() -> void:
	if _ending and _after == "lib":
		var n := DirAccess.get_files_at("user://asset_library/img").size()
		_ok("all pictures added just before the run are on disk", n == PICTURES, "%d of %d" % [n, PICTURES])
	if _ending and _after == "save":
		_ok("the name that was typed but not entered was saved", _name_saved.contains("Zyx"), _name_saved)
		var z := ZIPReader.new()
		var got := Image.new()
		if z.open(_project()) == OK: got.load_png_from_buffer(z.read_file("preview.png"))
		var d := _differ(got, _ref)
		_ok("the project's picture is the map alone", d >= 0.0 and d < 2.0, "mean difference %.2f" % d)
	if _ending and _fails > 0:
		print("RESULT FAIL  CLOSED BY the x  checks=%d fails=%d" % [_checks, _fails])
		get_tree().quit(1)
	elif _ending:
		print("CLOSEBTN ok    the x ended the app\nRESULT PASS  CLOSED BY the x  checks=%d fails=%d" % [_checks + 1, _fails])


## A real message to the main window: "close" is WM_CLOSE, "sys" WM_SYSCOMMAND/SC_CLOSE (what the title bar's x sends), "alt"
## a pressed F4 with the Alt bit, which Windows itself turns into SC_CLOSE.
func _post(how := "close") -> void:
	var m: String = {"close": "0x10,0,0", "sys": "0x112,0xF060,0", "alt": "0x104,0x73,0x203E0001"}[how]
	var hwnd := DisplayServer.window_get_native_handle(DisplayServer.WINDOW_HANDLE)
	var rc := OS.execute("python", ["-I", "-c", "import ctypes,ctypes.wintypes as w; u=ctypes.windll.user32; u.PostMessageW.argtypes=[w.HWND,w.UINT,ctypes.c_size_t,ctypes.c_size_t]; raise SystemExit(0 if u.PostMessageW(%d,%s) else 1)" % [hwnd, m]])
	if rc != 0:
		_ok("CONTROL: the close message was posted", false, "rc %d" % rc)


## A left click (and on the touch forms the finger it comes from) at `at`, in window pixels.
func _click(at: Vector2) -> void:
	for down in [true, false]:
		var b := InputEventMouseButton.new()
		b.button_index = MOUSE_BUTTON_LEFT
		b.pressed = down
		b.position = at
		b.global_position = at
		get_window().push_input(b)
		if "--force-touch" in OS.get_cmdline_user_args():
			var t := InputEventScreenTouch.new()
			t.pressed = down
			t.position = at
			get_window().push_input(t)
		await _frames(2)


func _key(code: Key) -> void:
	for down in [true, false]:
		var k := InputEventKey.new()
		k.keycode = code
		k.physical_keycode = code
		k.pressed = down
		get_window().push_input(k)
		await _frames(2)


## One wheel notch up at `at`, over the map unless something is in between.
func _wheel(at: Vector2) -> void:
	for down in [true, false]:
		var b := InputEventMouseButton.new()
		b.button_index = MOUSE_BUTTON_WHEEL_UP
		b.pressed = down
		b.factor = 1.0
		b.position = at
		b.global_position = at
		get_window().push_input(b)
	await _frames(2)


## A point of dialog `w` that the question `q` over it leaves free, in window pixels, or INF.
func _inside_only(w: Window, q: Window) -> Vector2:
	var cover := Rect2(Vector2(q.position) - Vector2(8, 40), Vector2(q.size) + Vector2(16, 48))
	var r := Rect2(w.position, w.size).grow(-14)
	for p in [r.position, r.end, Vector2(r.end.x, r.position.y), Vector2(r.position.x, r.end.y), Vector2(r.position.x, r.get_center().y), Vector2(r.get_center().x, r.end.y)]:
		if r.size.x > 0 and r.size.y > 0 and not cover.has_point(p): return get_window().get_final_transform() * p
	return Vector2.INF


## Where the leg `save` puts its project: the scratch profile.
func _project() -> String:
	return OS.get_environment("APPDATA").replace("\\", "/").path_join("closebutton.ctl")


## The map's part of the frame on screen, dialogs and all, at the size of a project's picture. Its own reading, not the app's.
func _on_screen() -> Image:
	await RenderingServer.frame_post_draw
	var img := get_window().get_texture().get_image()
	img = img.get_region(Rect2i(get_window().get_final_transform() * app.viewport.get_global_rect()))
	var k := 256.0 / maxf(img.get_width(), img.get_height())
	img.resize(maxi(1, roundi(img.get_width() * k)), maxi(1, roundi(img.get_height() * k)), Image.INTERPOLATE_LANCZOS)
	return img


## Mean difference of two pictures per channel (0 to 255), or -1 when they cannot be compared.
func _differ(a: Image, b: Image) -> float:
	if a == null or b == null or a.get_size() != b.get_size() or a.is_empty(): return -1.0
	a.convert(Image.FORMAT_RGB8)
	b.convert(Image.FORMAT_RGB8)
	var x := a.get_data()
	var y := b.get_data()
	var t := 0
	for i in x.size(): t += absi(x[i] - y[i])
	return float(t) / x.size()


## Adds `PICTURES` small pictures to the asset library, for the run that starts in the same frame.
func _add_pictures() -> void:
	_ok("CONTROL: the pictures were added", _make_pictures("close", PICTURES) == PICTURES)
	_after = "lib"


## Adds `count` small pins named after `tag` to the asset library; how many the library took.
func _make_pictures(tag: String, count: int) -> int:
	var n := 0
	for i in count:
		var img := Image.create(256, 256, false, Image.FORMAT_RGBA8)
		var rng := RandomNumberGenerator.new()
		rng.seed = hash("%s %d" % [tag, i])
		for k in 3000: img.set_pixel(rng.randi() % 256, rng.randi() % 256, Color(rng.randf(), rng.randf(), rng.randf()))
		n += int(bool(app.bridge.as_pin_add("%s %d" % [tag, i], "#aa3322", img.save_png_to_buffer()).get("ok", false)))
	return n


## The middle of `c` in window pixels, whichever embedded window it lies in.
func _mid(c: Control) -> Vector2:
	var p := c.get_global_transform_with_canvas() * (c.size * 0.5)
	var w := c.get_window()
	if w != get_window(): p = w.get_final_transform() * p + Vector2(w.position)
	return get_window().get_final_transform() * p


func _button(root: Node, text: String) -> Button:
	for b in root.find_children("*", "Button", true, false):
		if (b as Button).is_visible_in_tree() and (b as Button).text == text: return b
	return null


func _shown() -> Array:
	var out: Array = []
	for w in get_window().get_embedded_subwindows():
		if w.visible and not w is Popup: out.append(w)
	return out


## Waits until the exit question is on screen; false after `secs`.
func _question(secs := 2.0) -> bool:
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < secs * 1000.0:
		if is_instance_valid(app._quit_prompt) and app._quit_prompt.visible: return true
		await get_tree().process_frame
	return false


## Presses the x while `w` is open and checks the whole answer: question on top, `w` untouched, nothing let through behind,
## Cancel leads back to `w`.
func _x_over(w: Window, what: String) -> void:
	await _frames(20)
	if not is_instance_valid(w) or not w.visible: return
	var name_ := "%s [%s]" % [what, w.title if w.title != "" else String(w.name)]
	var excl := w.exclusive
	var seen := _close_seen
	_post()
	var asked: bool = await _question()
	print("CLOSEBTN TABLE %-7s exclusive=%s  %s" % ["answers" if _close_seen > seen else "SWALLOWS", excl, name_])
	if not _ok("x over %s: the exit question comes" % name_, asked): return
	await _frames(6)
	var q: AcceptDialog = app._quit_prompt
	var subs := get_window().get_embedded_subwindows()
	_ok("... on top of everything and with the keyboard", subs[-1] == q and q.has_focus(), "top=%s" % subs[-1].title)
	_ok("... and the dialog under it is still open", is_instance_valid(w) and w.visible)
	_spy.n = 0
	await _click(_outside())
	await _key(KEY_F9)
	_ok("... and a click beside it and a key do not reach the shell", _spy.n == 0, "%d events" % _spy.n)
	var at := _inside_only(w, q)
	if excl and at != Vector2.INF:
		var heard := [0]
		var hear := func(e: InputEvent): heard[0] += int(e is InputEventMouseButton)
		w.window_input.connect(hear)
		await _click(at)
		_ok("... and the dialog under it hears no click", heard[0] == 0, "%d" % heard[0])
		w.window_input.disconnect(hear)
		_under += 1
	var cancel := _button(q, "Cancel")
	if not _ok("CONTROL: the question has its Cancel", cancel != null): return
	await _click(_mid(cancel))
	await _frames(6)
	_ok("... Cancel closes the question and nothing else", not is_instance_valid(app._quit_prompt) and is_instance_valid(w) and w.visible)


## A point of the main window outside every open dialog, or the top left corner when a dialog covers all of it (the phone).
func _outside() -> Vector2:
	var size := Vector2(get_window().size)
	var f := get_window().get_final_transform()
	for at in [Vector2(6, size.y * 0.5), Vector2(size.x * 0.5, 6), Vector2(size.x - 6, size.y * 0.5), Vector2(size.x * 0.5, size.y - 6)]:
		var free := true
		for w in _shown():
			var r := Rect2(Vector2(w.position) - Vector2(8, 40), Vector2(w.size) + Vector2(16, 48))
			if (f * r).has_point(at): free = false
		if free: return at
	return Vector2(6, 6)


func _put_away(w) -> void:
	if is_instance_valid(w) and w.visible: w.hide()
	await _frames(4)


func _ready() -> void:
	var a := OS.get_cmdline_user_args()
	if a.has("--leg"): _leg = a[a.find("--leg") + 1]
	if _leg == "library_read":
		app = load("res://shell/app.tscn").instantiate()
		add_child(app)
		await _frames(30)
		print("LIBRARY %d" % app.bridge.as_pin_catalog().size())
		get_tree().quit(0)
		return
	if DisplayServer.get_name() != "Windows":
		print("ABORT run windowed on Windows")
		get_tree().quit(2)
		return
	get_tree().create_timer(900.0).timeout.connect(func():
		print("CLOSEBTN FAIL  WATCHDOG")
		_ending = false
		get_tree().quit(3))
	get_window().close_requested.connect(func(): _close_seen += 1)
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	_spy = Spy.new()
	app.add_child(_spy)
	app.move_child(_spy, 0)
	var t := Time.get_ticks_msec()
	while _shown().is_empty() and Time.get_ticks_msec() - t < 20000: await get_tree().process_frame
	await _frames(30)
	print("CLOSEBTN form: touch=%s phone=%s window=%s" % [DccTheme.is_touch(), DccTheme.is_phone(), get_window().size])
	if not _ok("CONTROL: the start screen is up", not _shown().is_empty()): return _finish()
	match _leg:
		"welcome": await _leg_welcome("close")
		"welcome_sys": await _leg_welcome("sys")
		"welcome_alt": await _leg_welcome("alt")
		"first_run":
			await _put_away(_shown()[0])
			_add_pictures()
			_run(1200, 768)
			await _frames(30)
			_ok("CONTROL: the app is generating and has no world", app.bridge.generating and not app.bridge.has_world)
			await _expect_end("close", 120.0)
		_:
			var start: Window = _shown()[0]
			await _put_away(start)
			_run(1200)
			await _until_idle()
			if not _ok("CONTROL: there is a world", app.bridge.has_world): return _finish()
			if _leg == "world": await _leg_world(start)
			elif _leg == "save": await _leg_save()
			elif _leg == "export": await _leg_export()
			elif _leg == "typing": await _leg_typing()
			elif _leg == "library": await _leg_library()
			else: await _leg_busy()


## Starts a generation. `cells` across: 256 is done in about a second, 768 leaves time to press something during the run.
func _run(seed_: int, cells := 256) -> void:
	app.bridge.generate({"seed": seed_, "width_km": 1200.0, "grid_w": cells, "grid_h": cells * 3 / 4, "archetype": "", "villages": true, "sea_level": 0.42})


func _until_idle() -> void:
	while app.bridge.generating or app.busy_overlay.is_blocking(): await get_tree().process_frame
	await _frames(30)


## Presses the x and gives the app `secs` to end; still being here is the failure.
func _expect_end(how: String, secs := 8.0) -> void:
	_ending = true
	print("CLOSEBTN pressing the x (%s)" % how)
	_post(how)
	await get_tree().create_timer(secs).timeout
	_ending = false
	_ok("the x ends the app", false, "still running after %.0f s, question open: %s" % [secs, is_instance_valid(app._quit_prompt) and app._quit_prompt.visible])
	_finish()


func _leg_welcome(how: String) -> void:
	var w: Window = _shown()[0]
	_spy.n = 0
	var size := Vector2(get_window().size)
	for at in [_outside(), Vector2(size.x * 0.03, size.y * 0.3), Vector2(size.x * 0.5, 8), Vector2(size.x * 0.97, size.y * 0.6), Vector2(size.x * 0.1, size.y - 8)]:
		await _click(at)
	for k in [KEY_TAB, KEY_F9, KEY_Q, KEY_DELETE, KEY_Y]: await _key(k)
	_ok("5 clicks beside the start screen and 5 keys do not reach the shell", _spy.n == 0, "%d events" % _spy.n)
	_ok("... and the start screen is still open", w.visible)
	await _put_away(w)
	_spy.n = 0
	await _click(_outside())
	await _key(KEY_F9)
	_ok("CONTROL: with it closed the same click and key do", _spy.n >= 2, "%d events" % _spy.n)
	app.open_welcome()
	await _frames(30)
	_ok("CONTROL: the start screen is open again", not _shown().is_empty())
	await _expect_end(how)


## The wheel over the map beside a card. The map reads it in its own `_input`, before `_spy` could notice, so this is what says that
## the gate is asked first. On the phone a card covers the map and there is no such place.
func _wheel_beside_a_card() -> void:
	var map := (app.viewport.get_global_rect() as Rect2).grow(-40)
	var at := get_window().get_final_transform() * map.position
	var zoom: float = app.viewport._zoom
	await _wheel(at)
	_ok("CONTROL: with nothing open the wheel zooms the map", app.viewport._zoom != zoom)
	var card: AcceptDialog = app._confirm("Card", "A question.", "Yes", func(): pass)
	await _frames(10)
	if not Rect2(card.position, card.size).grow(30).has_point(map.position):
		zoom = app.viewport._zoom
		## The click first: it takes the focus from the card, and only without it does Godot offer the wheel to what lies behind.
		await _click(at)
		await _wheel(at)
		_ok("beside a card the wheel does not reach the map", app.viewport._zoom == zoom)
	else: _ok("CONTROL: only the phone has no place beside a card", DccTheme.is_phone())
	await _put_away(card)


func _leg_world(start: Window) -> void:
	await _wheel_beside_a_card()
	## The walk: every menu command that opens a window.
	var idx := CommandIndex.new()
	idx.build(app, app.bridge, true)
	var skip := RegEx.create_from_string(SKIP)
	var done := {}
	var seen := {}
	for row in idx.all():
		var title := String(row.get("title", ""))
		if String(row.get("kind", "")) != "menu" or not bool(row.get("available", true)) or done.has(title) or skip.search(title) != null: continue
		done[title] = true
		var before := _shown()
		idx._fire(row)
		await _frames(10)
		for w in _shown():
			if before.has(w): continue
			if not seen.has(w.get_instance_id()): await _x_over(w, title)
			seen[w.get_instance_id()] = true
			await _put_away(w)
	_ok("CONTROL: the walk opened windows", seen.size() >= 10, "%d" % seen.size())
	_ok("CONTROL: dialogs under the question were clicked", _under > 0 or DccTheme.is_phone(), "%d" % _under)
	## What the walk leaves out.
	app.open_welcome()
	var again := _top()
	await _x_over(again, "start screen, over a world")
	await _put_away(again)
	_ok("a dialog that closes gets its `transient` back", again.transient)
	app.open_new_world()
	await _x_over(_top(), "new world")
	await _put_away(_top())
	app.save_project_as()
	await _x_over(_top(), "save browser")
	await _put_away(_top())
	var went := [false]
	var ask: AcceptDialog = preload("res://shell/regenerate_cards.gd").ask(app, {}, [], func(_left): went[0] = true)
	await _x_over(ask, "question before a regenerate")
	var conf := DccWidgets.confirm(app, "Confirm", "A question.", "Yes", func(): went[0] = true, func(): went[0] = true)
	await _frames(6)
	_ok("CONTROL: a second dialog lies over the first", _shown().size() >= 2)
	await _x_over(conf, "confirmation over a dialog")
	_ok("no open question was answered by the x", not went[0] and is_instance_valid(ask) and ask.visible)
	await _put_away(conf)
	await _put_away(ask)
	## Nothing open: as it always was.
	_post()
	_ok("x with nothing open: the exit question comes", await _question())
	_finish()


## The last opened window that is showing, or null.
func _top() -> Window:
	var s := _shown()
	return null if s.is_empty() else s[-1]


func _leg_busy() -> void:
	if _leg == "busy_exit": _add_pictures()
	_run(1201, 768)
	while not app.busy_overlay.is_blocking(): await get_tree().process_frame
	await _frames(6)
	_ok("CONTROL: a generation runs with a world open", app.bridge.generating and app.bridge.has_world)
	_post()
	if not _ok("x during a run: a question comes", await _question()): return _finish()
	await _frames(6)
	if _leg == "busy_exit":
		var out := _button(app._quit_prompt, "Discard and exit")
		if not _ok("CONTROL: it offers to leave", out != null and app.bridge.generating): return _finish()
		_ending = true
		var drawn := [0]
		RenderingServer.frame_post_draw.connect(func(): drawn[0] += int(app.busy_overlay._label == "closing…" and app.busy_overlay.is_visible_in_tree()))
		## Seen from the shell's own exit: a frame with the words was drawn before the wait began.
		app.tree_exiting.connect(func(): _ok("the card said that the app is closing", drawn[0] >= 1, "%s, %d frames" % [app.busy_overlay._label, drawn[0]]))
		if OS.get_environment("CLOSEBUTTON_SHOT") != "":
			RenderingServer.frame_post_draw.connect(func():
				if app.busy_overlay._label == "closing…": get_window().get_texture().get_image().save_png(OS.get_environment("CLOSEBUTTON_SHOT")))
		await _click(_mid(out))
		await get_tree().create_timer(120.0).timeout
		_ending = false
		_ok("Discard and exit ends the app", false)
		return _finish()
	if OS.get_environment("CLOSEBUTTON_SHOT") != "":
		await RenderingServer.frame_post_draw
		get_window().get_texture().get_image().save_png(OS.get_environment("CLOSEBUTTON_SHOT"))
	_ok("... that does not offer to save", _button(app._quit_prompt, "Save and exit") == null)
	var wait := _button(app._quit_prompt, "Keep waiting")
	if _ok("CONTROL: it offers to wait, and the run is still on", wait != null and app.bridge.generating):
		await _click(_mid(wait))
		await _frames(6)
		_ok("... Keep waiting answers it during the run", not is_instance_valid(app._quit_prompt) and app.bridge.generating)
	_post()
	_ok("a second x asks again", await _question())
	var first = app._quit_prompt
	await _until_idle()
	_ok("the run is over: the ordinary question has taken its place", await _question() and app._quit_prompt != first and _button(app._quit_prompt, "Save and exit") != null)
	_ok("... and the run was not disturbed", app.bridge.has_world)
	_finish()


func _leg_save() -> void:
	app._write_project(_project())
	await _frames(20)
	_ref = await _on_screen()
	app.open_faction_roster()
	await _frames(25)
	var w := _top()
	var field: LineEdit = null
	for l in w.find_children("*", "LineEdit", true, false):
		if field == null and l.is_visible_in_tree() and l.editable and l.text.length() > 3: field = l
	if not _ok("CONTROL: the roster has a name field", field != null): return _finish()
	## A tap, not `grab_focus()`: on touch the field takes the focus from nothing else (`DccWidgets.touch_focus_field`).
	await _click(_mid(field))
	await _frames(6)
	_ok("CONTROL: the tap put the cursor in the field", field.has_focus())
	field.insert_text_at_caret("Zyx")
	var with_dialog: Image = await _on_screen()
	_ok("CONTROL: with the dialog the screen shows another picture", _differ(with_dialog, _ref) > 5.0, "%.2f" % _differ(with_dialog, _ref))
	_ok("CONTROL: the name is typed and not taken", field.text.contains("Zyx") and not _faction_names().contains("Zyx"))
	_post()
	if not _ok("x: the question comes", await _question()): return _finish()
	await _frames(6)
	app.bridge.project_saved.connect(func(_p): _name_saved = _faction_names())
	_after = "save"
	_ending = true
	await _click(_mid(_button(app._quit_prompt, "Save and exit")))
	await get_tree().create_timer(60.0).timeout
	_ending = false
	_ok("Save and exit ends the app", false)
	_finish()


## Every faction's name as the engine holds it.
func _faction_names() -> String:
	return str(app.bridge.world_gen.get_factions())


func _leg_export() -> void:
	var d = app.open_export_dialog()
	await _frames(20)
	var big := 0
	for i in d._widths.size():
		if not d._sizes.is_item_disabled(i) and d._widths[i] > d._widths[big] and d._widths[i] <= 8192: big = i
	d._sizes.select(big)
	d.set_destination(OS.get_environment("APPDATA").path_join("closebutton.png"))
	d._begin_export()
	await _frames(12)
	if not _ok("CONTROL: an export is running", d._running): return _finish()
	_post()
	if not _ok("x during an export: the question comes", await _question()): return _finish()
	await _frames(4)
	_ok("... and says that the export stops", d._running and _words().contains("still being exported"), _words().left(200))
	await _click(_mid(_button(app._quit_prompt, "Cancel")))
	await _frames(6)
	_ok("... Cancel leaves the export alone", d._running or d._bar.value >= d._bar.max_value)
	_post()
	_ok("... asked again it says so again", await _question() and d._running and _words().contains("still being exported"))
	while d._running: await get_tree().process_frame
	await _frames(4)
	_ok("the export ends under the open question: the sentence is gone, the question is not", is_instance_valid(app._quit_prompt) and app._quit_prompt.visible and not _words().contains("exported") and _words().contains("Exit the app?"), _words().left(200))
	app._quit_prompt.hide()
	await _frames(6)
	_post()
	_ok("x after it: the question no longer says so", await _question() and not _words().contains("exported"), _words().left(200))
	_finish()


## The exit question's text.
func _words() -> String:
	var out := PackedStringArray()
	for l in app._quit_prompt.find_children("*", "Label", true, false): out.append(String(l.text))
	return " | ".join(out)


## Letters and keys through the window, as from a keyboard.
func _type(text: String) -> void:
	for ch in text:
		var k := InputEventKey.new()
		k.keycode = OS.find_keycode_from_string(ch.to_upper())
		k.physical_keycode = k.keycode
		k.unicode = ch.unicode_at(0)
		k.pressed = true
		get_window().push_input(k)
		await _frames(1)


func _ctrl_s() -> void:
	var k := InputEventKey.new()
	k.keycode = KEY_S
	k.physical_keycode = KEY_S
	k.ctrl_pressed = true
	k.pressed = true
	get_window().push_input(k)
	await _frames(3)
	await _until_idle()


## Puts the cursor at the end of `field` with a tap; on touch it takes the focus from nothing else.
func _cursor(field: LineEdit) -> bool:
	var n: Node = field.get_parent()
	while n != null and not n is ScrollContainer: n = n.get_parent()
	if n != null: (n as ScrollContainer).ensure_control_visible(field)
	await _frames(4)
	await _click(_mid(field))
	await _frames(4)
	field.caret_column = field.text.length()
	await _frames(2)
	return field.has_focus()


## Town 0's name field in the right dock, opened if need be.
func _town_field() -> LineEdit:
	app.select_domain("civilization")
	app.select("settlement", 0)
	await _frames(12)
	var body: Control = app.right_dock_body
	if body.find_child("InspectEditName", true, false) == null:
		(body.find_child("InspectEditToggle", true, false) as Button).pressed.emit()
		await _frames(12)
	return app.right_dock_body.find_child("InspectEditName", true, false) as LineEdit


## A selected map label's text field; its panel is unfolded by hand, because what is asked is only where the keys go.
func _label_field() -> LineEdit:
	app.select_domain("cartography")
	app.bridge.label_select(app.bridge.label_create(60.0, 60.0, "Mylabel"))
	for ws in app._workspaces:
		if ws.has_method("_rebuild_label_panel"): ws._rebuild_label_panel()
	await _frames(12)
	for l in app.find_children("*", "LineEdit", true, false):
		if String(l.text) == "Mylabel":
			var c: Node = l
			while c != null and c != app:
				if c is CanvasItem: c.visible = true
				c = c.get_parent()
			await _frames(6)
			return l
	return null


func _leg_typing() -> void:
	app._write_project(_project())
	await _frames(20)
	var shared := [0]
	app._share_spy = func(_p): shared[0] += 1
	var saves := {
		"Ctrl+S": func(): await _ctrl_s(),
		"Share project": func(): await app.share_project(),
	}
	for how in saves:
		for what in ["town", "label"]:
			var field: LineEdit = (await _town_field()) if what == "town" else (await _label_field())
			if not _ok("CONTROL %s, %s: the cursor is in the field" % [how, what], field != null and await _cursor(field)): continue
			await _type("Zyx")
			var towns: int = app.bridge.settlements().size()
			var text := field.text
			var caret := field.caret_column
			var tool: String = app.armed_tool
			await saves[how].call()
			await _frames(6)
			var kept: bool = is_instance_valid(field) and field.has_focus()
			_ok("%s, %s: cursor, caret and text stay" % [how, what], kept and field.text == text and field.caret_column == caret, "" if kept else "the cursor is gone")
			await _type("m")
			await _key(KEY_BACKSPACE)
			await _key(KEY_LEFT)
			await _key(KEY_DELETE)
			await _frames(20)
			_ok("... the next keys correct the text", is_instance_valid(field) and field.text == text.left(-1), field.text if is_instance_valid(field) else "no field")
			await _key(KEY_ENTER)
			await _frames(20)
			_ok("... and Delete and Enter delete no town, and no tool was taken", app.bridge.settlements().size() == towns and app.armed_tool == tool, "%d towns of %d, tool %s" % [app.bridge.settlements().size(), towns, app.armed_tool])
			for w in _shown(): await _put_away(w)
	_ok("CONTROL: the project was shared", shared[0] == 2, str(shared[0]))
	_finish()


func _on_disk() -> int:
	return DirAccess.get_files_at("user://asset_library/img").size()


func _leg_library() -> void:
	app._write_project(_project())
	await _frames(10)
	var n := _make_pictures("before", 40)
	app._close_world()
	_ok("40 pictures added in the moment of Close project are on disk and in the library", _on_disk() == n and app.bridge.as_pin_catalog().size() == n and n == 40, "%d on disk, %d in the library" % [_on_disk(), app.bridge.as_pin_catalog().size()])
	for step in ["after the close", "with another project open", "over a new world", "after a second close"]:
		match step:
			"with another project open": await app.open_project_busy(_project())
			"over a new world":
				_run(1202)
				await _until_idle()
			"after a second close": app._close_world()
		n += _make_pictures(step, 5)
		await get_tree().create_timer(4.0).timeout
		_ok("5 pictures added %s are on disk" % step, _on_disk() == n, "%d of %d" % [_on_disk(), n])
	_ok("CONTROL: all were added", n == 60, str(n))
	var said: Array = []
	OS.execute(OS.get_executable_path(), ["--headless", "--path", ProjectSettings.globalize_path("res://"), "res://_closebutton_probe.tscn", "--", "--leg", "library_read"], said)
	_ok("the next start of the app has all of them", String(said[0]).contains("LIBRARY %d" % n), String(said[0]).get_slice("LIBRARY ", 1).left(12).strip_edges())
	_finish()
