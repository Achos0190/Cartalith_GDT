extends RefCounted
## Owner report 2026-12-06 (Android): a vault timeline could only be bound to a place or a faction; it could not be taken
## as the world's own. Through the REAL shell on each form, by real clicks: the prompt's entity list offers "the world"
## first; Import onto the world puts the note's events on the year strip as entity-less Imported rows, one Undo takes them
## all back; Link to the world (a dated table) shows the table's rows live with no knowledge link made; both decisions and
## the rows survive a save and a reopen (`history/events.json`, `vault.json` `timelines[]`).
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/world_timeline_drive.gd
##   --dll DLL --out DIR --root C:/cw/vtw_scratch --timeout 600
## Scratch vault only (C:/cw/vtw_vault); never the owner's. Mutant: the pre-change `shell/chronos_prompt.gd` (no world
## row) must turn "the entity list offers the world" and everything after it red.

const VAULT := "C:/cw/vtw_vault"
const ANNALS := "Annals of Varrowmere.md"
const TABLE := "Saltcrown regnal table.md"
const COMET := "Comet notes.md"
const PRIV := "Private/Wardens journal.md"
const ChronosLanesO := preload("res://shell/chronos_lanes.gd")
const ChronosItemsO := preload("res://shell/chronos_items.gd")

var _fails := 0
var _checks := 0
var app: Node
var bridge
var form := ""
var tag := ""


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(ctx, t: String, cls: String = "") -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
		if cls == "" or e["class"] == cls:
			return e
	return {}


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := _find(ctx, t)
		if not e.is_empty():
			return e
		await ctx.wait(0.25)
	return {}


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


func _click_ctl(ctx, c: Control) -> void:
	await _reveal(ctx, c)
	await DriveCtx.click(ctx, DriveCtx.rect_of(c).get_center())
	await ctx.wait(0.5)


## Scrolls `c` into its ScrollContainer's visible rect with real wheel events, as a hand would before pressing it (a line
## below the fold of the prompt's list took the click on whatever lay under it: 2026-11-28 before-runs, tablet and phone).
func _reveal(ctx, c: Control) -> void:
	var sc: ScrollContainer = null
	var n: Node = c.get_parent()
	while n != null and sc == null:
		if n is ScrollContainer:
			sc = n
		n = n.get_parent()
	if sc == null:
		return
	for k in 40:
		var view := DriveCtx.rect_of(sc)
		var r := DriveCtx.rect_of(c)
		if r.position.y >= view.position.y - 1.0 and r.end.y <= view.end.y + 1.0:
			return
		var btn := MOUSE_BUTTON_WHEEL_DOWN if r.end.y > view.end.y else MOUSE_BUTTON_WHEEL_UP
		DriveCtx._motion(ctx, view.get_center())
		DriveCtx._button(ctx, view.get_center(), true, btn)
		DriveCtx._button(ctx, view.get_center(), false, btn)
		await ctx.wait(0.08)


func _write(rel: String, text: String) -> void:
	var path := VAULT.path_join(rel)
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_string(text)
	f.close()


func _read(rel: String) -> String:
	return FileAccess.get_file_as_string(VAULT.path_join(rel))


func _rm_tree(p: String) -> void:
	var d := DirAccess.open(p)
	if d == null:
		return
	for f in d.get_files():
		d.remove(f)
	for s in d.get_directories():
		_rm_tree(p.path_join(s))
		d.remove(s)


func _ladder() -> Node:
	for n in app.find_children("ChronosItems", "VBoxContainer", true, false):
		if (n as Control).is_visible_in_tree():
			return n
	return null


func _canvas() -> Control:
	var l := _ladder()
	return null if l == null else l.find_child("ChronosLanes", true, false)


func _level() -> int:
	var l := _ladder()
	return -1 if l == null else int(l.level)


func _prompt() -> Node:
	for p in app.find_children("ChronosPrompt", "", true, false):
		if (p as Window).visible:
			return p
	return null


func _line(p: Node, name_part: String) -> Button:
	for l in p.find_children("Line", "Button", true, false):
		if (l as Button).text.contains(name_part):
			return l
	return null


## The node `n` inside the one open card (the prompt shows one detail at a time).
func _vis(p: Node, n: String) -> Node:
	for d in p.find_children("Detail", "VBoxContainer", true, false):
		if (d as Control).visible:
			return d.find_child(n, true, false)
	return null


func _cand(rel: String) -> Dictionary:
	for c in bridge.world_gen.timelines_scan(0, 200)["candidates"]:
		if String(c["rel"]) == rel:
			return c
	return {}


func _imported_from(rel: String) -> int:
	var got: Dictionary = bridge.world_gen.timeline_items({"kinds": PackedStringArray(["Imported"])})
	return (got.get("items", []) as Array).filter(func(i): return String(i.get("rel", "")) == rel and String(i.get("ev_kind", "")) != "period").size()


func _linked(rel: String) -> bool:
	return bridge.vault_all_links().any(func(l): return String((l as Dictionary).get("path", "")) == rel)


## A prompt line's whole text: the line button's own and the labels beside it (the count and verdict sit in a label next to
## the name since the 2026-11-28 restyle; before it, in the button).
func _row_text(line: Button) -> String:
	var s := line.text
	for ch in line.get_parent().get_children():
		if ch is Label:
			s += " " + (ch as Label).text
	return s


func _pixel(ctx, at: Vector2) -> Color:
	var img: Image = ctx.get_scene_root().get_viewport().get_texture().get_image()
	var f: float = ctx.get_scene_root().get_window().content_scale_factor
	return img.get_pixel(clampi(int(at.x * f), 0, img.get_width() - 1), clampi(int(at.y * f), 0, img.get_height() - 1))


func _near(a: Color, b: Color, tol: float = 0.12) -> bool:
	return absf(a.r - b.r) <= tol and absf(a.g - b.g) <= tol and absf(a.b - b.b) <= tol


func _cap(ctx, what: String, focus: Node = null) -> void:
	await ctx.wait(0.4)
	await DriveCtx.shot(ctx, "%s_%s_%s" % [tag, what, form])
	# where the subject sits, in root canvas px, for the side-by-side sheet's crop
	var vp: Vector2 = ctx.get_scene_root().get_viewport().get_visible_rect().size
	if focus is Control and is_instance_valid(focus) and (focus as Control).is_visible_in_tree():
		var r := DriveCtx.rect_of(focus as Control)
		ctx.log("RECT %s %d %d %d %d of %d %d" % [what, int(r.position.x), int(r.position.y), int(r.size.x), int(r.size.y), int(vp.x), int(vp.y)])


func _annals() -> String:
	var s := "---\ntitle: Annals of Varrowmere\n---\n# Annals of Varrowmere\n\n```chronos\n"
	s += "@ [3000~3420] Age of Embers\n@ [3420~3980] The Long Quiet\n@ [3980~4410] Saltcrown Era\n@ [4410~4560] The Sundering\n@ [4560~4769] #blue Age of Lanterns\n"
	s += "= [3980] First Saltcrown crowned\n= [4410] Fall of Brannoch\n= [4560] Lantern Charter signed\n"
	s += "* [3021] #red Varrowmere founded\n* [3477] Tarn Bridge raised\n* [3702] Hollowfen Plague\n* [4302] #blue Library of Ostrel burns\n"
	s += "* [4512] Ashfield founded\n* [4688] Isle of Mere sighted\n"
	s += "- [3105~3112] Siege of Varrowmere\n- [3550~3610] Mistral Accord\n- [3890~3935] Glass Road built\n- [4120~4168] War of Two Tides\n- [4230~4262] Saltcrown Regency\n- [4600~4644] Lantern Survey\n- [4702~4703] Envoy to Kessrin\n```\n"
	return s


func _table() -> String:
	var s := "# Saltcrown regnal table\n\n| Year | Ruler | Event |\n|---|---|---|\n"
	var rows := [[3980, "Aldric I", "crowned"], [4001, "Aldric I", "Tide Law"], [4040, "Maren", "crowned"], [4077, "Maren", "Harbour Act"],
		[4120, "Corvan", "crowned"], [4168, "Corvan", "peace of Tides"], [4201, "Isolde", "crowned"], [4230, "Isolde", "Regency"], [4262, "Bren", "crowned"]]
	for r in rows:
		s += "| %d | %s | %s |\n" % r
	return s


## Picks the "the world" row (row 0) of the OptionButton `opt` the way a hand does: a click opens its popup, Up keys walk
## to the top row and Enter takes it. Up, not `DriveCtx.click_popup_item`'s Down: the popup does not wrap, and with 220
## rows the focus starts below row 0 (popup rows have no rect API, so keys are the hand's path).
func _pick_world(ctx, opt: OptionButton) -> void:
	# scrolled into view without wheel events: a wheel over an OptionButton steps its selection (seen: row 1 to 17)
	var sc := opt.get_parent()
	while sc != null and not (sc is ScrollContainer):
		sc = sc.get_parent()
	if sc != null:
		(sc as ScrollContainer).ensure_control_visible(opt)
		await ctx.wait(0.3)
	var at := DriveCtx.rect_of(opt).get_center()
	ctx.log("picker rect %s, selected %d" % [str(DriveCtx.rect_of(opt)), opt.selected])
	# a press opens the popup; the release waits until a row is taken, since a release over the just-opened list takes the
	# row under the pointer (seen: row 17), which is not what a hand choosing "the world" does
	DriveCtx._motion(ctx, at)
	DriveCtx._button(ctx, at, true)
	await ctx.wait(0.4)
	var pm := opt.get_popup()
	var released := false
	if not pm.visible: # under --force-touch the button opens its list on the release, as a finger's tap does
		DriveCtx._button(ctx, at, false)
		released = true
		await ctx.wait(0.4)
	var guard := pm.item_count + 2
	ctx.log("picker popup visible %s, focused %d" % [str(pm.visible), pm.get_focused_item()])
	if not pm.visible:
		ctx.error("the entity list did not open")
		return
	while pm.get_focused_item() != 0 and guard > 0:
		await DriveCtx.tap_key(ctx, KEY_UP)
		guard -= 1
	ctx.log("picker popup focused %d after %d Up" % [pm.get_focused_item(), pm.item_count + 2 - guard])
	await DriveCtx.tap_key(ctx, KEY_ENTER)
	await ctx.wait(0.3)
	if not released:
		DriveCtx._button(ctx, at, false)
	await ctx.wait(0.5)


func _rows(rel: String, kind: String) -> Array:
	var got: Dictionary = bridge.world_gen.timeline_items({"kinds": PackedStringArray([kind])})
	return (got.get("items", []) as Array).filter(func(i): return String(i.get("rel", "")) == rel)


func _decision(rel: String) -> Dictionary:
	for c in bridge.world_gen.timelines_scan(0, 200)["candidates"]:
		if String(c["rel"]) == rel:
			return c
	return {}


func _strip_titles() -> Array:
	var cv := _canvas()
	return [] if cv == null else (cv.events as Array).map(func(e): return String((e as Dictionary).get("title", "")))


func _open_prompt(ctx) -> Node:
	var lad := _ladder()
	if lad == null:
		ctx.log("no ladder on the strip (level %d)" % _level())
		return null
	var badge: Button = lad.find_child("TimelinesBadge", true, false)
	for k in 60:
		if badge.visible and badge.text.contains("vault timeline"):
			break
		await ctx.wait(0.5)
	# the strip rebuilds when the scan lands, so the badge is found again right before the click
	badge = _ladder().find_child("TimelinesBadge", true, false)
	DriveCtx._motion(ctx, DriveCtx.rect_of(badge).get_center())
	await ctx.wait(0.2)
	var hov: Control = ctx.get_scene_root().get_viewport().gui_get_hovered_control()
	ctx.log("badge visible %s text '%s' rect %s, attention %d, hovered %s" % [str(badge.is_visible_in_tree()), badge.text, str(DriveCtx.rect_of(badge)), ChronosItemsO.attention_count(), "none" if hov == null else str(hov.get_path())])
	await _click_ctl(ctx, badge)
	await ctx.wait(1.0)
	return _prompt()


func _close_prompt(ctx) -> void:
	var p := _prompt()
	if p == null:
		return
	for b in p.find_children("*", "Button", true, false):
		if (b as Button).text == "Done" and (b as Control).is_visible_in_tree():
			await _click_ctl(ctx, b)
			break
	await ctx.wait(0.8)


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var size: Vector2 = ctx.get_scene_root().get_viewport().get_visible_rect().size
	var phone: bool = app.is_phone()
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	tag = OS.get_environment("VTW_TAG") if OS.get_environment("VTW_TAG") != "" else "run"
	ctx.log("form: %s, canvas %s, tag %s" % [form, str(size), tag])

	# (1) past the welcome card, by real clicks
	if phone:
		var nw := await _wait_for(ctx, "+ NEW WORLD")
		await _click_entry(ctx, nw)
		var cancel := await _wait_for(ctx, "CANCEL")
		await _click_entry(ctx, cancel)
		await ctx.wait(1.0)
	else:
		var cont := await _wait_for(ctx, "Continue without a world")
		if not cont.is_empty():
			await _click_entry(ctx, cont)
		await ctx.wait(0.5)

	# (2) setup through the engine: a world and the scratch vault (one unlinked Chronos note, one unlinked dated table)
	bridge.generate({"seed": 483920, "width_km": 800.0, "grid_w": 256, "grid_h": 192, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.2)
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.25)
	await ctx.wait(2.0)
	_check(ctx, "a world exists", bool(bridge.has_world))
	_rm_tree(VAULT)
	DirAccess.make_dir_recursive_absolute(VAULT)
	_write(ANNALS, _annals())
	_write(TABLE, _table())
	var before := {ANNALS: _read(ANNALS), TABLE: _read(TABLE)}
	var con: Dictionary = bridge.vault_connect(VAULT, "vtw scratch vault")
	_check(ctx, "the scratch vault connects", bool(con.get("ok", false)), str(con))
	ChronosItemsO.invalidate_scan()
	app.select_domain("civilization")
	await ctx.wait(1.0)
	if phone:
		await _click_ctl(ctx, app._tl_phone_button)
	else:
		for b in app.timeline_row.find_children("*", "Button", true, false):
			if (b as Button).tooltip_text.begins_with("Expand the timeline") and (b as Control).is_visible_in_tree():
				await _click_ctl(ctx, b)
				break
	await ctx.wait(2.5)
	_check(ctx, "the ladder is on the strip", _ladder() != null)
	if _ladder() == null:
		ctx.error("no ladder")
		return
	_check(ctx, "before anything the strip shows none of the notes' events", not _strip_titles().has("Hollowfen Plague"), str(_strip_titles().size()))

	# (3) the owner's flow: open the prompt, open the Chronos note's line, choose Import...
	var p := await _open_prompt(ctx)
	_check(ctx, "pressing the badge opens the prompt", p != null)
	if p == null:
		ctx.error("no prompt")
		return
	await _click_ctl(ctx, _line(p, "Annals of Varrowmere"))
	p = _prompt()
	await _click_ctl(ctx, _vis(p, "Choice_import"))
	var opt: OptionButton = _vis(p, "Entity")
	_check(ctx, "Import... opens the entity picker", opt != null and opt.is_visible_in_tree())
	if opt == null:
		ctx.error("no picker")
		return
	var items: Array = []
	for k in opt.item_count:
		items.append(opt.get_item_text(k))
	ctx.log("picker rows (%d): %s" % [items.size(), str(items.slice(0, 4))])
	_check(ctx, "the entity list offers the world as its first row", items.size() > 0 and String(items[0]).contains("the world"), str(items.slice(0, 3)))
	_check(ctx, "it still offers the places and factions after it", items.size() > 1 and String(items[1]).begins_with("settlement"), str(items.slice(0, 3)))
	_check(ctx, "with nothing selected the list still starts on the first place (unchanged default)", opt.selected == 1, str(opt.selected))
	await _pick_world(ctx, opt)
	_check(ctx, "the world is chosen by real keys", opt.selected == 0 and String((opt.get_item_metadata(0) as Dictionary).get("kind", "")) == "world", str(opt.selected))
	await _cap(ctx, "picker_world", _prompt().get_child(0) if _prompt() != null else null)
	bridge._set_dirty(false)
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	var imp := _rows(ANNALS, "Imported")
	_check(ctx, "Import onto the world: the 21 lines are Imported rows", imp.size() == 21, str(imp.size()))
	_check(ctx, "every world row has no entity (never settlement 0)", imp.size() > 0 and imp.all(func(i): return not (i as Dictionary).has("entity_kind") and not (i as Dictionary).has("entity_id")))
	_check(ctx, "the decision is import, onto the world", String(_decision(ANNALS).get("previous", "")) == "import" and String(_decision(ANNALS).get("decided_kind", "")) == "world" and not _decision(ANNALS).has("decided_id"), str(_decision(ANNALS)))
	_check(ctx, "the result line says it went to the world's timeline", (_vis(p, "Standing") as Label).text.contains("world's timeline"), (_vis(p, "Standing") as Label).text)
	_check(ctx, "the import marks the world dirty", bool(bridge.world_dirty))
	# Undo: one step takes back the rows and the decision
	await _click_ctl(ctx, _vis(p, "Undo"))
	await ctx.wait(1.0)
	_check(ctx, "one Undo removes every imported row", _rows(ANNALS, "Imported").size() == 0, str(_rows(ANNALS, "Imported").size()))
	_check(ctx, "and the decision", String(_decision(ANNALS).get("standing", "")) == "undecided", str(_decision(ANNALS).get("standing", "")))
	await _click_ctl(ctx, _vis(p, "Choice_import"))
	opt = _vis(p, "Entity")
	if opt.selected != 0:
		await _pick_world(ctx, opt)
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	_check(ctx, "imported again onto the world (21)", _rows(ANNALS, "Imported").size() == 21, str(_rows(ANNALS, "Imported").size()))
	# a second Import onto the world is all duplicates: (kind, name, start, end)
	await _click_ctl(ctx, _vis(p, "Choice_import"))
	opt = _vis(p, "Entity")
	if opt.selected != 0:
		await _pick_world(ctx, opt)
	_check(ctx, "pressing Import onto the world again counts 21 duplicates", (_vis(p, "Verdict") as Label).text.contains("21 duplicates"), (_vis(p, "Verdict") as Label).text)

	# (4) Link the table to the world
	await _click_ctl(ctx, _line(p, "Saltcrown regnal table"))
	p = _prompt()
	await _click_ctl(ctx, _vis(p, "Choice_link"))
	opt = _vis(p, "Entity")
	await _pick_world(ctx, opt)
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	var live := _rows(TABLE, "Note")
	_check(ctx, "Link to the world: the table's 9 rows show live as Note rows", live.size() == 9, str(live.size()))
	_check(ctx, "with no entity", live.size() > 0 and live.all(func(i): return not (i as Dictionary).has("entity_kind")))
	_check(ctx, "and no knowledge link was made (the world is no map item)", not _linked(TABLE))
	_check(ctx, "the decision is link, to the world", String(_decision(TABLE).get("previous", "")) == "link" and String(_decision(TABLE).get("decided_kind", "")) == "world", str(_decision(TABLE)))
	await _cap(ctx, "prompt_linked", _prompt().get_child(0) if _prompt() != null else null)
	await _close_prompt(ctx)

	# (5) the strip shows them (the phone rests at L0, bands and ticks only: its own "tap to expand" climbs to the marks)
	await ctx.wait(1.5)
	if _level() == 0:
		await _cap(ctx, "strip_L0", _ladder())
		var up := await _wait_for(ctx, "tap to expand")
		_check(ctx, "L0 offers its expand", not up.is_empty())
		if not up.is_empty():
			await _click_entry(ctx, up)
			await ctx.wait(1.5)
		_check(ctx, "the strip climbed to L1", _level() == 1, str(_level()))
	var titles := _strip_titles()
	_check(ctx, "the strip carries the imported world events (Hollowfen Plague)", titles.has("Hollowfen Plague"), str(titles.size()))
	_check(ctx, "and the table linked to the world (its ruler rows: Maren)", titles.has("Maren"), str(titles))
	var rng: Dictionary = app.tl_range()
	_check(ctx, "the track widened to the world's timeline (3000..4769)", int(rng["min"]) == 3000 and int(rng["max"]) == 4769, str(rng))
	await _cap(ctx, "strip_world", _ladder())
	# the live link: an edit to the table shows with no re-sync
	_write(TABLE, _table() + "| 4290 | Bren | Salt Charter |\n")
	_check(ctx, "an edit to the world-linked table shows live (10 rows)", _rows(TABLE, "Note").size() == 10, str(_rows(TABLE, "Note").size()))
	_write(TABLE, _table())

	# (6) save, reopen, and the same answers
	var path: String = ProjectSettings.globalize_path("user://vtw_save.zip")
	_check(ctx, "the world saved to a scratch file", bool(bridge.save_project(path)), path)
	var zr := ZIPReader.new()
	if zr.open(path) == OK:
		var ev := zr.read_file("history/events.json").get_string_from_utf8()
		_check(ctx, "history/events.json holds the world rows with no entity_id", ev.contains("\"entity_kind\": \"world\"") and not ev.contains("entity_id"), ev.substr(0, 160))
		var vj := zr.read_file("vault.json").get_string_from_utf8()
		_check(ctx, "vault.json records the two world decisions", vj.count("\"world\"") >= 2, str(vj.count("\"world\"")))
		zr.close()
	else:
		_check(ctx, "the save opens as a zip", false)
	var ok_open: bool = bridge.load_save(path)
	await ctx.wait(3.0)
	_check(ctx, "the save reopens", ok_open)
	ChronosItemsO.invalidate_scan()
	_check(ctx, "after reopening: 21 world rows imported", _rows(ANNALS, "Imported").size() == 21, str(_rows(ANNALS, "Imported").size()))
	_check(ctx, "after reopening: the table still shows live as the world's (9)", _rows(TABLE, "Note").size() == 9, str(_rows(TABLE, "Note").size()))
	_check(ctx, "after reopening: both decisions stand", String(_decision(ANNALS).get("previous", "")) == "import" and String(_decision(TABLE).get("previous", "")) == "link" and String(_decision(TABLE).get("standing", "")) == "decided")
	# re-sync onto the world: the prompt reopens on the world, and a changed note plans one change
	_write(ANNALS, _annals().replace("* [3702] Hollowfen Plague", "* [3705] Hollowfen Plague"))
	# setup: the note changed on disk, so the scan is restarted (the shell rescans on its own timer; this is not under test)
	ChronosItemsO.invalidate_scan()
	_ladder()._start_scan()
	p = await _open_prompt(ctx)
	if p == null:
		await ctx.capture("diag_no_prompt_" + form)
		var ws: Array = []
		for w in app.find_children("*", "Window", true, false):
			if (w as Window).visible:
				ws.append("%s(%s)" % [w.name, w.get_class()])
		ctx.log("visible windows: %s" % str(ws))
	_check(ctx, "the prompt reopens after the reopen", p != null)
	if p != null:
		await _click_ctl(ctx, _line(p, "Annals of Varrowmere"))
		p = _prompt()
		opt = _vis(p, "Entity")
		_check(ctx, "the reopened card names the world (its saved target)", opt != null and opt.selected == 0, "" if opt == null else str(opt.selected))
		await _click_ctl(ctx, _vis(p, "More"))
		await _click_ctl(ctx, _vis(p, "Resync"))
		var out: Label = _vis(p, "ExtrasText")
		_check(ctx, "Re-sync onto the world plans the one changed line", out != null and out.text.contains("0 added, 0 removed") and out.text.contains("1 changed"), "" if out == null else out.text)
		await _cap(ctx, "resync_world", _prompt().get_child(0) if _prompt() != null else null)
		await _close_prompt(ctx)
	_write(ANNALS, before[ANNALS])
	_check(ctx, "the notes were never written by the app", _read(TABLE) == before[TABLE] and _read(ANNALS) == before[ANNALS])
	ctx.log("RESULT %s %s: %d checks, %d failed" % [form, tag, _checks, _fails])
	if _fails > 0:
		ctx.error("%d checks failed" % _fails)
