extends Node
## Ruling IP (owner, 2026-11-30; `HULL_TABLE_SCOPE.md` at its defaults plus the Raft),
## HT-4 in the real shell: a NEW journey takes the world's hidden `civ.jp_hull_table_io`
## (its plan carries `hull_table_io: true`), the planner's River stretches group prints
## the stretch's depth as a number (owner 2026-11-30: never drawn on the map), the hull
## menu names each hull's draft (and "downstream only" for the Flatboat and the Raft),
## "use river" (pressed with real input: a mouse on the desktop, a screen touch on the
## phone) adds the leg, and the leg stage's calculation trace names depth against draft
## and closes (the filed "-0.000000 d ... does NOT close" defect).
##
##   desktop: Godot_v4.7.2-stable_win64_console.exe --path . _htriver_probe.tscn -- --out <dir>
##   phone:   Godot_v4.7.2-stable_win64_console.exe --path . _htriver_probe.tscn -- --out <dir> --vp 450x975 --force-touch --density 1.094
##
## WINDOWED (pixel frames); refuses headless. Arguments as `_imriver_probe.gd` (whose
## harness this copies). Prints `HTRV ...` lines; `HTRV PASS` and exit 0 when every
## check held, `HTRV FAIL: ...` and exit 1 on the first that did not, exit 2 when it
## cannot run. Its mutant is a Python exact-literal edit of the shell (`if
## o.has("depth_m"):` made false), which must turn the "depth in the offer note" check red.

const DESKTOP := Vector2i(1600, 1000)
const SEED := 912345
const GRID := Vector2i(1024, 656)
const KM := 1200.0

var app: Node
var mode := "desktop"
var touch := false
var vp_set := false
var out_dir := ""

func _p(s: String) -> void:
	print("HTRV " + s)

func _fail(s: String) -> void:
	print("HTRV FAIL: " + s)
	get_tree().quit(1)

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame

func _find(node: Node, pred: Callable) -> Node:
	if pred.call(node):
		return node
	for c in node.get_children():
		var f := _find(c, pred)
		if f != null:
			return f
	return null

func _shot(step: String) -> void:
	await _frames(6)
	await RenderingServer.frame_post_draw
	var img := get_viewport().get_texture().get_image()
	var path := "%s/htrv_%s_%s.png" % [out_dir, mode, step]
	img.save_png(path)
	_p("shot %s" % path)

## Where the planner's results draw: the planner window on the desktop (PC-8),
## the right dock / sheet in the swap form.
func _results_root() -> Control:
	var jpv = app.journey_planner_view
	if jpv.has_method("in_window") and jpv.in_window():
		return jpv.window().results_body
	return app.right_dock_body

## Scrolls `c` to near the top of the ScrollContainer that holds it.
func _reveal(c: Control) -> void:
	var sc: Node = c.get_parent()
	while sc != null and not (sc is ScrollContainer):
		sc = sc.get_parent()
	if sc != null:
		var s := sc as ScrollContainer
		s.scroll_vertical += int(c.get_global_rect().position.y - s.get_global_rect().position.y) - 12
		await _frames(4)

## Scrolls the results so the section headed `title` (lower case) is at the top.
func _reveal_section(title: String) -> void:
	var head := _find(_results_root(), func(n): return n is Label and String((n as Label).text).to_lower().contains(title)) as Control
	if head != null:
		await _reveal(head)

## A real click (desktop) or tap (phone) at the centre of `c`, after scrolling it
## into view: a mouse motion then a press and a release (or a touch down and up)
## fed to `Input.parse_input_event`, the path the OS's own input takes, at the
## control's position in the root window (an embedded window's own position
## added: the desktop planner is one).
func _press(c: Control) -> void:
	await _reveal(c)
	var pos := c.get_global_rect().get_center()
	var w := c.get_window()
	if w != get_tree().root:
		pos += Vector2(w.position)
	if not touch:
		var mv := InputEventMouseMotion.new()
		mv.position = pos
		mv.global_position = pos
		Input.parse_input_event(mv)
		await _frames(3)
		_p("press %s at %s: hovered %s" % [c.text if c is Button else c.name, str(pos), str(c.get_viewport().gui_get_hovered_control())])
	for down in [true, false]:
		if touch:
			var t := InputEventScreenTouch.new()
			t.index = 0
			t.position = pos
			t.pressed = down
			Input.parse_input_event(t)
		else:
			var m := InputEventMouseButton.new()
			m.button_index = MOUSE_BUTTON_LEFT
			m.position = pos
			m.global_position = pos
			m.pressed = down
			Input.parse_input_event(m)
		await _frames(3)

func _collect(node: Node, pred: Callable, out: Array) -> void:
	if pred.call(node):
		out.append(node)
	for c in node.get_children():
		_collect(c, pred, out)

func _button(text: String) -> Button:
	return _find(_results_root(), func(n): return n is Button and (n as Button).is_visible_in_tree() and String((n as Button).text).to_lower() == text) as Button

func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		printerr("PROBE-CANNOT-RUN: headless -- run windowed.")
		get_tree().quit(2)
		return
	var args := OS.get_cmdline_user_args()
	var size := DESKTOP
	var i := 0
	while i < args.size():
		var a := String(args[i])
		if a == "--force-touch":
			touch = true
		elif a == "--vp" and i + 1 < args.size():
			var wh := String(args[i + 1]).split("x")
			size = Vector2i(int(wh[0]), int(wh[1]))
			vp_set = true
			i += 1
		elif a == "--density" and i + 1 < args.size():
			i += 1   ## read by the shell itself (`DccTheme`), not by the probe
		elif a == "--out" and i + 1 < args.size():
			out_dir = String(args[i + 1])
			i += 1
		else:
			print("HTRV FAIL: unknown argument %s" % a)
			get_tree().quit(2)
			return
		i += 1
	if out_dir == "":
		print("HTRV FAIL: --out <dir> is required")
		get_tree().quit(2)
		return
	get_tree().create_timer(900.0).timeout.connect(func() -> void:
		printerr("PROBE-CANNOT-RUN: watchdog"); get_tree().quit(2))
	DisplayServer.window_set_size(size)
	get_window().size = size
	get_tree().root.gui_embed_subwindows = true
	await _frames(4)
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(1.5).timeout
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	if app.phone_project_picker != null:
		app.phone_project_picker.hide()
	await _frames(3)
	if vp_set:
		mode = "phone" if size.y > size.x else "tablet"
	_p("=== mode=%s phone=%s tablet=%s touch=%s screen=%s ===" % [mode, app.is_phone(), DccTheme.is_tablet(), DccTheme.is_touch(), str(app.get_viewport_rect().size)])
	if mode == "phone" and not app.is_phone():
		_fail("--vp/--force-touch did not produce phone mode")
		return
	if mode == "desktop" and (app.is_phone() or DccTheme.is_tablet()):
		_fail("the desktop run did not boot the desktop form")
		return
	var bridge = app.bridge
	if not bool(bridge.param_get("civ.jp_hull_table_io")):
		_fail("the app's world does not have civ.jp_hull_table_io on (stale DLL?)")
		return
	bridge.generate({"seed": SEED, "width_km": KM, "grid_w": GRID.x, "grid_h": GRID.y,
		"archetype": "", "villages": true, "metropolis": false, "sea_level": 0.42})
	var spins := 0
	while bridge.generating and spins < 4000:
		await get_tree().create_timer(0.25).timeout
		spins += 1
	await _frames(10)
	if not bridge.has_world:
		_fail("generate failed")
		return
	var setts: Array = bridge.settlements()
	var idx: Array = range(setts.size())
	idx.sort_custom(func(a, b): return int(setts[a].get("population", 0)) > int(setts[b].get("population", 0)))
	idx = idx.slice(0, 16)
	var pairs: Array = []
	for a in idx.size():
		for b in range(a + 1, idx.size()):
			var pa := Vector2(float(setts[idx[a]].get("x", 0)), float(setts[idx[a]].get("y", 0)))
			var pb := Vector2(float(setts[idx[b]].get("x", 0)), float(setts[idx[b]].get("y", 0)))
			var dd := pa.distance_to(pb)
			if dd >= 0.03 * GRID.x and dd <= 0.25 * GRID.x:
				pairs.append([dd, pa, pb])
	pairs.sort_custom(func(x, y): return float(x[0]) < float(y[0]))
	var jpv = app.journey_planner_view
	var found := -1
	for k in mini(pairs.size(), 12):
		var pa: Vector2 = pairs[k][1]
		var pb: Vector2 = pairs[k][2]
		var ri: int = jpv._commit_stops([{"x": pa.x, "y": pa.y}, {"x": pb.x, "y": pb.y}])
		if ri < 0:
			continue
		app.open_journey_planner_with_route(ri)
		await _frames(14)
		jpv._compute()
		await _frames(10)
		var offers: Array = jpv._last_result.get("river_offers", [])
		_p("pair %d: route %d, river offers %d" % [k, ri, offers.size()])
		if not offers.is_empty():
			found = ri
			break
	if found < 0:
		_fail("no pair was offered a river stretch")
		return
	if mode == "phone":
		app._set_sheet_open("left", false)
		app._set_sheet_open("right", true)
		await _frames(6)
	app.right_dock_ctrl.refresh_journey()
	await _frames(10)
	## The journey is new: its plan carries the world's switch.
	_p("plan hull_table_io = %s" % str(jpv._plan_values.get("hull_table_io", "absent")))
	if not bool(jpv._plan_values.get("hull_table_io", false)):
		_fail("a new journey did not take civ.jp_hull_table_io")
		return
	var offers: Array = jpv._last_result.get("river_offers", [])
	var o: Dictionary = offers[0]
	var hulls: Array = o.get("hulls", [])
	var rows: PackedStringArray = []
	for h in hulls:
		var hd: Dictionary = h
		rows.append("%s %s %s %s" % [String(hd.get("name", "")), "fits %.2f d" % float(hd.get("days", 0.0)) if bool(hd.get("fits", false)) else "-- " + String(hd.get("reason", "")),
			"draft %s" % str(hd.get("draft_m", "-")), "down-only" if bool(hd.get("downstream_only", false)) else ""])
	_p("offer: %s %.0f km, depth %s m, recommended %s; hulls: %s" % [String(o.get("dir", "")), float(o.get("route_km", 0.0)),
		str(o.get("depth_m", "absent")), String(o.get("recommended", "")), " | ".join(rows)])
	if not o.has("depth_m"):
		_fail("the offer carries no depth_m")
		return
	if not hulls.any(func(h): return (h as Dictionary).has("draft_m")):
		_fail("no hull row carries its draft")
		return
	if not hulls.any(func(h): return String((h as Dictionary).get("name", "")) == "Flatboat"):
		_fail("the new hulls are not ranked")
		return
	await _reveal_section("river stretches")
	var note := _find(_results_root(), func(n): return n is Label and (n as Label).is_visible_in_tree() and String((n as Label).text).contains(" · depth ~")) as Label
	if note == null:
		_fail("no offer note prints the depth")
		return
	_p("offer note: %s" % note.text)
	var menu := _find(_results_root(), func(n): return n is OptionButton and (n as OptionButton).is_visible_in_tree() and (n as OptionButton).tooltip_text.begins_with("Hull for this river stretch")) as OptionButton
	if menu == null:
		_fail("no hull menu drawn")
		return
	var items: PackedStringArray = []
	for mi in menu.item_count:
		items.append(menu.get_item_text(mi) + (" [disabled: %s]" % menu.get_item_tooltip(mi) if menu.is_item_disabled(mi) else ""))
	_p("hull menu: %s" % " | ".join(items))
	if not menu.get_item_text(menu.selected).contains("★"):
		_fail("the selected hull is not the recommended one")
		return
	if not " ".join(items).contains(" · draft "):
		_fail("the hull menu names no draft")
		return
	await _shot("offered")
	await _press(menu)
	await _frames(8)
	await _shot("hullmenu")
	menu.get_popup().hide()
	await _frames(4)
	var use := _button("use river")
	if use == null:
		_fail("no use river button drawn")
		return
	await _press(use)
	await _frames(12)
	app.right_dock_ctrl.refresh_journey()
	await _frames(6)
	var plan: Dictionary = jpv._last_result.get("plan", {})
	var applied: Array = plan.get("river_legs_applied", [])
	if applied.size() != 1:
		_fail("use river did not add a leg (%d applied)" % applied.size())
		return
	var stages: Array = plan.get("stages", [])
	var leg_stage := -1
	for si in stages.size():
		if (stages[si] as Dictionary).has("river_leg"):
			leg_stage = si
			break
	if leg_stage < 0:
		_fail("no leg stage")
		return
	await _reveal_section("river stretches")
	await _shot("accepted")
	jpv._on_stage_clicked(leg_stage, false)
	await _frames(10)
	app.right_dock_ctrl.refresh_journey()
	await _frames(6)
	var depth_row := _find(app, func(n): return n is Label and String((n as Label).text).begins_with("depth vs draft · ")) as Label
	var closes := _find(app, func(n): return n is Label and String((n as Label).text).begins_with("The chain closes")) as Label
	var opens := _find(app, func(n): return n is Label and String((n as Label).text).begins_with("The chain does NOT close")) as Label
	_p("trace depth row: %s; closes: %s; opens: %s" % [depth_row.text if depth_row != null else "-", closes != null, opens.text if opens != null else "-"])
	if depth_row == null:
		_fail("the calculation trace does not name depth against draft")
		return
	if opens != null or closes == null:
		_fail("the leg stage's trace does not close")
		return
	await _reveal_section("calculation trace")
	await _shot("trace")
	_p("PASS")
	get_tree().quit(0)
