extends RefCounted
## Queue 5a's leftovers (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md`), driven on the real shell with real input, one run per form:
##   L1 Story > Journey planner carries Shift+J as its accelerator (D-5). Desktop and tablet: the row's accelerator is
##      `Shift+J`, a real Shift+J press through the viewport opens the planner, a bare J opens nothing, and `app.gd`'s own handler
##      does NOT answer it (a second answer would keep the old key alive after a rebind). Phone: the hidden menu model fires no
##      accelerator, so the handler still answers (the hardware-keyboard case).
##   L2 The icon card's "Show settlement" / "Show landmark" (`GlobalTools.element_rows`): a GENERATED place icon's card has the
##      first and its callable selects THAT settlement; a generated landmark icon's card the second; a hand-placed icon
##      (`origin != generated`) has neither.
##   L3 Phone only: the selection sheet's header carries a bookmark star (`DccShell.right_dock_star`), shown for a settlement,
##      hidden for a subject the bookmarks cannot hold, 44 dp tall at least, and a REAL tap toggles the bookmark both ways.
## Run: `python cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/ia_leftovers_drive.gd --dll DLL --out OUT`
## and the high-density phone host: `python cartalith-native/tools/vp_drive.py GODOT ROOT res://tools/ia_leftovers_drive.gd OUT edit`.

class _Stub extends RefCounted:
	var icon := {}
	var sets := []

	func icon_get(_i: int) -> Dictionary:
		return icon

	func settlements() -> Array:
		return sets

	func landmarks() -> Array:
		return []


class _FakeApp extends RefCounted:
	var bridge


var _fails := 0
var _ctx
var _app: Node


func _check(what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	_ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _click_text(t: String) -> bool:
	for e in DriveCtx.dump_ui(_ctx, t):
		var r: Array = e["rect"]
		await DriveCtx.click(_ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
		return true
	return false


func _key(code: Key, shift: bool) -> void:
	for down in [true, false]:
		var ev := InputEventKey.new()
		ev.keycode = code
		ev.physical_keycode = code
		ev.shift_pressed = shift
		ev.pressed = down
		_app.get_viewport().push_input(ev)
		await _ctx.wait(0.1)


func _planner_open() -> bool:
	var jp = _app.journey_planner_view
	if _app.planner_in_window():
		return jp.window() != null and jp.window().visible
	return String(_app.armed_tool) == "journey"


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	var phone := DccTheme.is_phone()
	for t in ["Continue without a world", "+ NEW WORLD"]:
		if await _click_text(t):
			break
	await ctx.wait(1.0)
	if phone:
		await _click_text("CANCEL")
		await ctx.wait(0.5)
	_app.bridge.generate({"seed": 4242, "width_km": 400.0, "grid_w": 256, "grid_h": 160, "archetype": "", "villages": true, "sea_level": 0.45}, true)
	while _app.bridge.generating:
		await _app.get_tree().create_timer(0.25).timeout
	await ctx.wait(1.0)
	var form := "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	ctx.log("form: %s canvas %s" % [form, str(_app.get_viewport().get_visible_rect().size)])
	await _l1(phone)
	await _l2()
	if phone:
		await _l3()
	ctx.log("ia leftovers drive: %d failure(s)" % _fails)


func _l1(phone: bool) -> void:
	## The accelerator the row was built with: `_shortcut_defaults` holds only what `_bind_accelerator` set.
	var accel: int = _app.menus.shortcut_default(DccMenus.ID_STORY_JOURNEY_PLANNER)
	_check("L1 the row's shipped accelerator is Shift+J", accel == (KEY_MASK_SHIFT | KEY_J), str(accel))
	_check("L1 and it is rebindable (the store owns it)", _app.menus.is_rebindable_shortcut(DccMenus.ID_STORY_JOURNEY_PLANNER))
	_app.arm_tool("inspect")
	await _ctx.wait(0.5)
	_check("L1 control: the planner starts closed", not _planner_open())
	await _key(KEY_J, false)
	await _ctx.wait(0.6)
	_check("L1 a bare J opens nothing", not _planner_open())
	if phone:
		var ev := InputEventKey.new()
		ev.keycode = KEY_J
		ev.shift_pressed = true
		ev.pressed = true
		_app._unhandled_key_input(ev)
		await _ctx.wait(0.8)
		_check("L1 phone: app.gd still answers Shift+J (no menu accelerator fires there)", _planner_open())
		_app.arm_tool("inspect")
		await _ctx.wait(0.4)
		return
	## Desktop and tablet: the handler must NOT answer it, whatever the menu does.
	var ev2 := InputEventKey.new()
	ev2.keycode = KEY_J
	ev2.shift_pressed = true
	ev2.pressed = true
	_app._unhandled_key_input(ev2)
	await _ctx.wait(0.6)
	_check("L1 app.gd's handler does not also answer Shift+J on this form", not _planner_open())
	await _key(KEY_J, true)
	await _ctx.wait(1.0)
	await _ctx.capture("l1_planner")
	_check("L1 a real Shift+J press opens the Journey planner", _planner_open())
	if _app.planner_in_window():
		_app.journey_planner_view.window().hide()
	else:
		_app.arm_tool("inspect")
	await _ctx.wait(0.5)


func _l2() -> void:
	var icons: Array = _app.bridge.icon_list()
	await _app.bridge.landmark_run()   ## landmarks are a separate pass the generate above does not make
	for fam in ["PLACES", "POI"]:
		_app.bridge.icon_generate({"family": fam, "scale": 1.0})
	icons = _app.bridge.icon_list()
	_ctx.log("icons %d, landmarks %d" % [icons.size(), _app.bridge.landmarks().size()])
	_check("control: generated icons exist", icons.size() > 0, str(icons.size()))
	var seen := {"settlement": false, "poi": false}
	var hand := -1
	for i in icons.size():
		var ic: Dictionary = _app.bridge.icon_get(i)
		var fam := String(ic.get("family", ""))
		var req := {"domain": "world", "hits": [{"kind": "icon", "id": i, "label": ic.get("slot", "icon")}]}
		var rows: Array = GlobalTools.element_rows(_app, req)
		var ids := []
		for r in rows:
			ids.append(String(r["id"]))
		if String(ic.get("origin", "")) != "generated":
			if hand < 0:
				hand = i
			continue
		if fam == "settlement" and not seen["settlement"] and ids.has("el.icon_show_settlement"):
			for r in rows:
				if String(r["id"]) == "el.icon_show_settlement":
					(r["callable"] as Callable).call()
			await _ctx.wait(0.4)
			var sel: Dictionary = _app.selection
			var st: Dictionary = _app.bridge.settlements()[int(sel.get("id", -1))] if String(sel.get("kind", "")) == "settlement" else {}
			_check("L2 Show settlement selects the settlement at the icon's cell", not st.is_empty() and int(st["x"]) == floori(float(ic["x"])) and int(st["y"]) == floori(float(ic["y"])), "sel %s icon %s,%s" % [str(sel), str(ic.get("x")), str(ic.get("y"))])
			seen["settlement"] = true
		elif fam == "poi" and not seen["poi"] and ids.has("el.icon_show_landmark"):
			for r in rows:
				if String(r["id"]) == "el.icon_show_landmark":
					(r["callable"] as Callable).call()
			await _ctx.wait(0.4)
			var sel2: Dictionary = _app.selection
			var lm: Dictionary = _app.bridge.landmarks()[int(sel2.get("id", -1))] if String(sel2.get("kind", "")) == "landmark" else {}
			_check("L2 Show landmark selects the landmark at the icon's cell", not lm.is_empty() and int(lm["x"]) == floori(float(ic["x"])) and int(lm["y"]) == floori(float(ic["y"])), "sel %s" % str(sel2))
			seen["poi"] = true
		elif fam != "settlement" and fam != "poi":
			_check("L2 a scatter icon (%s) has neither row" % fam, not ids.has("el.icon_show_settlement") and not ids.has("el.icon_show_landmark"))
		if seen["settlement"] and seen["poi"]:
			break
	## A HAND-placed icon on a settlement's own cell has neither row: it stands for whatever its author meant. Arming a hand icon
	## needs a loaded asset pack (`icon_arm`), so the same icon is described by a stub bridge whose `origin` is "user".
	var st0: Dictionary = _app.bridge.settlements()[0]
	var stub := _Stub.new()
	stub.icon = {"x": float(st0["x"]) + 0.5, "y": float(st0["y"]) + 0.5, "family": "settlement", "origin": "user"}
	stub.sets = _app.bridge.settlements()
	var fake := _FakeApp.new()
	fake.bridge = stub
	_check("L2 a hand-placed icon on a settlement's cell has no Show row", GlobalTools._icon_source_rows(fake, 0).is_empty())
	stub.icon["origin"] = "generated"
	_check("L2 control: the same icon, generated, does (the stub reaches the row)", GlobalTools._icon_source_rows(fake, 0).size() == 1)
	_check("L2 a generated settlement icon offered Show settlement", seen["settlement"])
	_check("L2 a generated landmark icon offered Show landmark", seen["poi"])


func _l3() -> void:
	var star: Button = _app.right_dock_star
	_check("L3 the phone's selection sheet built its header star", star != null)
	if star == null:
		return
	_app.select("settlement", 0)
	_app.phone_show_right_sheet()
	await _ctx.wait(1.0)
	await _ctx.capture("l3_sheet_star")
	_check("L3 the star is visible for a settlement", star.is_visible_in_tree())
	var r := DriveCtx.rect_of(star)
	_check("L3 and at least 44 dp square (a finger's floor)", r.size.x >= 44.0 * DccTheme.phone_scale() * 0.95 and r.size.y >= 44.0 * DccTheme.phone_scale() * 0.95, "rect %s unit %.3f" % [str(r), DccTheme.phone_scale()])
	var subj := {"kind": "settlement", "id": 0}
	var before: bool = _app.is_bookmarked(subj)
	_check("L3 control: not bookmarked yet", not before)
	await DriveCtx.click(_ctx, r.get_center())
	await _ctx.wait(0.5)
	_check("L3 a real tap bookmarks the selection", _app.is_bookmarked(subj))
	_check("L3 and the glyph turns to the filled star", star.text == "★", star.text)
	await DriveCtx.click(_ctx, DriveCtx.rect_of(star).get_center())
	await _ctx.wait(0.5)
	_check("L3 a second tap removes it", not _app.is_bookmarked(subj) and star.text == "☆", star.text)
	_app.select("culture", 0)
	await _ctx.wait(0.5)
	_check("L3 the star hides for a subject the bookmarks cannot hold", not star.visible, "kind %s" % str(_app.selection))
	_app.phone_hide_right_sheet()
