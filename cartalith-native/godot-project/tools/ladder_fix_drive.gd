extends RefCounted
## The timeline ladder against its mockup, and the vault import flow end to end, through the REAL shell on each form
## (owner report 2026-11-28: *"the timeline import and how it looked don't seem to work or look as the mockup"*;
## Ruling GT option C, `design/timeline-designs-2026-11-22/timeline_designs.html`). Run (TP-2 launcher):
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/ladder_fix_drive.gd \
##       --dll DLL --out DIR --root C:/cw/<own scratch> --timeout 600
## The vault is a SYNTHETIC scratch folder (`VAULT`, never the owner's) in the owner's shape: a Chronos block 3000-4769
## with `@` periods, `=` markers and `#red`/`#blue` tags (NOT linked: the user imports it), a dated table, a note already
## linked to a settlement, and a private note. The world's own events sit near -640..-60, as on the owner's world.
##
## What it protects (each check prints `ok` or `FAIL`; the launcher exits 1 on any FAIL):
##   * the prompt finds every timeline, one line each, no path;
##   * Import, Link, Keep and Ignore, each pressed with a real click, apply on click and come back with Undo;
##   * **after an Import the ladder's own track follows the vault at once** (Ruling HF) and its marks hold the imported
##     events (the defect: the strip's model read `tl_range()` through a cache only `timeline_records_changed` drops, and
##     the prompt never emitted it, so the strip kept the old axis and counted the new events off it);
##   * **Undo of a Link removes the link it made** (the defect: the decision row was undone, the link was left, so the
##     note stayed live on the timeline);
##   * L2 lists the imported events; L3 writes the generated document;
##   * the drawn look against the mockup's literals (dark palette, asserted): the cursor's year chip is the accent
##     `#e0a34a`, the period bands are neutral (no accent tint), the prompt's preview spans the strip's own track.
## Every level and the prompt are captured; `TL2_MODE` (before/after) only names the frames.

const VAULT := "C:/cw/tl2_vault"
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


## A named part of the ladder wherever it lives. Since 2026-11-29 the desktop's L2 (filter bar, note line, table) is lent to
## the Context panel's EVENTS tab (`RightDock.host_events`), so it is no longer under the strip's own node; this drive
## looked only there and stopped on a null table (2026-12-12). Must never return a second table: there is one, moved.
func _lad_node(n: String) -> Node:
	var l := _ladder()
	var hit: Node = null if l == null else l.find_child(n, true, false)
	return hit if hit != null else app.find_child(n, true, false)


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


## The largest channel difference between two colours (the measure `_near` bounds).
func _dist(a: Color, b: Color) -> float:
	return maxf(absf(a.r - b.r), maxf(absf(a.g - b.g), absf(a.b - b.b)))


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


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var size: Vector2 = ctx.get_scene_root().get_viewport().get_visible_rect().size
	var phone: bool = app.is_phone()
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	tag = OS.get_environment("TL2_MODE") if OS.get_environment("TL2_MODE") != "" else "run"
	ctx.log("form: %s, canvas %s, mode %s, dark %s" % [form, str(size), tag, str(DccTheme.is_dark())])

	# (1) past the welcome card, by real clicks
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
		if not cont.is_empty():
			await _click_entry(ctx, cont)
		await ctx.wait(0.5)
	_check(ctx, "the dark palette is active (the pixel literals below are the dark mockup's)", DccTheme.is_dark())

	# (2) a world and the synthetic vault (setup through the engine; the flow under test is driven by clicks below)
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
	_write(COMET, "---\ntitle: Comet notes\n---\n```chronos\n* [3333] Comet of Ilse\n- [4415~4447] Exile of the Wardens\n```\n")
	_write(PRIV, "# Wardens\n\n```chronos\n* [4430] Secret oath of the Wardens\n- [4415~4440] Hidden muster\n* [4433] Wardens ride\n- [4441~4447] The long watch\n```\n")
	var before := {}
	for r in [ANNALS, TABLE, COMET, PRIV]:
		before[r] = _read(r)
	var con: Dictionary = bridge.vault_connect(VAULT, "tl2 scratch vault")
	_check(ctx, "the scratch vault connects", bool(con.get("ok", false)), str(con))
	var st: Array = bridge.settlements()
	var tid0 := int((st[0] as Dictionary)["tid"])
	var att: Dictionary = bridge.vault_attach("settlement", tid0, "Place", COMET, "")
	_check(ctx, "the linked note is linked", bool(att.get("ok", false)), str(att))
	ChronosItemsO.invalidate_scan()
	app.select_domain("civilization")
	await ctx.wait(1.0)

	# (3) open the strip with a real click: the phone's TIMELINE button, the desktop/tablet collapsed strip's expand hit area
	if phone:
		await _click_ctl(ctx, app._tl_phone_button)
	else:
		var hit: Button = null
		for b in app.timeline_row.find_children("*", "Button", true, false):
			if (b as Button).tooltip_text.begins_with("Expand the timeline") and (b as Control).is_visible_in_tree():
				hit = b
		_check(ctx, "the collapsed strip offers its expand area", hit != null)
		if hit != null:
			await _click_ctl(ctx, hit)
	await ctx.wait(2.5)
	var lad := _ladder()
	_check(ctx, "the ladder is on the strip", lad != null)
	if lad == null:
		ctx.error("no ladder")
		return
	var rng: Dictionary = app.tl_range()
	_check(ctx, "before any import the track follows the one linked note (3333..4447, Ruling HF)", int(rng["min"]) == 3333 and int(rng["max"]) == 4447, str(rng))
	var badge: Button = lad.find_child("TimelinesBadge", true, false)
	await ctx.wait(1.0)
	_check(ctx, "the scan found the vault's timelines (the badge says so)", badge.visible and badge.text.contains("vault timeline"), badge.text)
	if _level() != 0:
		await _click_ctl(ctx, lad.find_child("LadderDown", true, false))
	_check(ctx, "L0 reached by the chevron", _level() == 0, "level %d" % _level())
	await _cap(ctx, "L0_noimport", _ladder())

	# (4) the prompt, by a real click on the badge
	badge = _ladder().find_child("TimelinesBadge", true, false)
	await _click_ctl(ctx, badge)
	await ctx.wait(1.0)
	var p := _prompt()
	_check(ctx, "pressing the badge opens the prompt", p != null)
	if p == null:
		ctx.error("no prompt")
		return
	var lines: Array = p.find_children("Line", "Button", true, false)
	_check(ctx, "one line per timeline (4: the Chronos block, the table, the linked note, the private note)", lines.size() == 4, str(lines.map(func(l): return (l as Button).text)))
	_check(ctx, "no line shows a path", lines.all(func(l): return not (l as Button).text.contains("/") and not (l as Button).text.contains(".md")))
	var cl := _line(p, "Comet notes")
	_check(ctx, "the linked note says it is already live", cl != null and _row_text(cl).contains("already live on the timeline"), "" if cl == null else _row_text(cl))
	await _cap(ctx, "prompt", _prompt().get_child(0) if _prompt() != null else null)

	# (5) Import: open the line, choose Import..., pick the entity, apply; then Undo; then import again
	await _click_ctl(ctx, _line(p, "Annals of Varrowmere"))
	p = _prompt()
	var pv: Array = p.find_children("Preview", "Control", true, false).filter(func(n): return (n as Control).is_visible_in_tree())
	_check(ctx, "opening a line shows one preview", pv.size() == 1, str(pv.size()))
	if pv.size() == 1:
		var r0: Dictionary = app.tl_range()
		_check(ctx, "the preview is on the SHARED axis: the strip's own track, widened to the timeline's 3000..4769 (mockup: 'a preview on the shared axis')", int(pv[0].lo) == 3000 and int(pv[0].hi) == 4769 and int(r0["min"]) == 3333 and int(r0["max"]) == 4447, "preview %s..%s, track %s" % [str(pv[0].lo), str(pv[0].hi), str(r0)])
	# 2026-12-12 (the comparison against the mockup): the verdict sentence runs on one line where the card has the room
	# (it stood as a 120 px column of three lines on every form), and the empty result line under it takes no room
	var vd: Label = _vis(p, "Verdict")
	var vrow: Control = vd.get_parent()
	ctx.log("verdict '%s': %d line(s), label %d px wide in a %d px row" % [vd.text, vd.get_line_count(), int(vd.size.x), int(vrow.size.x)])
	_check(ctx, "control: this card has a verdict sentence (the founding comparison)", vd.text.contains("founding year"), vd.text)
	_check(ctx, "the verdict sentence is one line (desktop, tablet) or at most two (phone)", vd.get_line_count() <= (2 if phone else 1), "%d lines at %d px" % [vd.get_line_count(), int(vd.size.x)])
	var res_row: Control = (_vis(p, "Standing") as Control).get_parent()
	_check(ctx, "before any choice the result line is empty and takes no room", (_vis(p, "Standing") as Label).text == "" and not res_row.visible and not (_vis(p, "Warning") as Control).visible)
	await _cap(ctx, "prompt_open", _prompt().get_child(0) if _prompt() != null else null)
	var vpw: float = ctx.get_scene_root().get_viewport().get_visible_rect().size.x
	var pr := DriveCtx.rect_of(_prompt().get_child(0) as Control)
	_check(ctx, "the open prompt stays on the screen (its right edge inside the window)", pr.position.x >= 0.0 and pr.end.x <= vpw + 1.0, "%s of %d" % [str(pr), int(vpw)])
	if pv.size() == 1:
		_check(ctx, "the preview leaves the 5 periods out: 16 hollow marks for 21 lines", (pv[0].incoming as Array).size() == 16, str((pv[0].incoming as Array).size()))
	await _click_ctl(ctx, _vis(p, "Choice_import"))
	_check(ctx, "Import... opens the entity picker and applies nothing yet", (_vis(p, "Picker") as Control).visible and String(_cand(ANNALS).get("standing", "")) == "undecided")
	bridge._set_dirty(false) # setup: a clean world, so the import's own mark is what is measured
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	_check(ctx, "Import applies: the decision is 'import' and the 16 events (21 lines less 5 periods) are on the map", String(_cand(ANNALS).get("previous", "")) == "import" and _imported_from(ANNALS) == 16, "%s, %d" % [str(_cand(ANNALS).get("previous", "")), _imported_from(ANNALS)])
	_check(ctx, "the import marks the world dirty, so a save carries it", bool(bridge.world_dirty))
	await ctx.wait(3.0) # past the shell's 2 s extent cache, so a stale strip cannot be excused by timing
	var cv := _canvas()
	rng = app.tl_range()
	_check(ctx, "the shell's track follows the vault after the import (3000..4769)", int(rng["min"]) == 3000 and int(rng["max"]) == 4769, str(rng))
	_check(ctx, "THE LADDER's track follows it too (what the strip draws)", cv.lo == 3000 and cv.hi == 4769, "canvas %d..%d" % [cv.lo, cv.hi])
	var lad_titles: Array = (_ladder().get("_events") as Array).map(func(i): return String(i["title"]))
	_check(ctx, "the ladder's model holds the imported events", lad_titles.has("Siege of Varrowmere") and lad_titles.has("Envoy to Kessrin"), str(lad_titles.size()))
	_check(ctx, "the imported '=' markers are L0's landmark ticks", cv.landmarks.filter(func(i): return String(i.get("ev_kind", "")) == "marker").size() == 3, str(cv.landmarks.map(func(i): return String(i["title"]))))
	_check(ctx, "every landmark tick lies on the track (none drawn off the canvas)", cv.landmarks.all(func(i): return int(i["start_year"]) >= cv.lo and int(i["start_year"]) <= cv.hi), str(cv.landmarks.map(func(i): return int(i["start_year"]))))
	_check(ctx, "the 5 '@' periods are the bands", cv.bands.size() == 5 and not bool(cv.bands[0]["synthetic"]), str(cv.bands.size()))
	var stl: Label = _vis(p, "Standing")
	var und: Button = _vis(p, "Undo")
	_check(ctx, "the result line and its Undo show", stl.text.begins_with("Imported") and und.visible and und.is_visible_in_tree(), stl.text)
	await _cap(ctx, "prompt_imported", _prompt().get_child(0) if _prompt() != null else null)
	await _click_ctl(ctx, und)
	await ctx.wait(1.0)
	_check(ctx, "Undo of Import removes the 21 events and the decision", _imported_from(ANNALS) == 0 and String(_cand(ANNALS).get("standing", "")) == "undecided", "%d, %s" % [_imported_from(ANNALS), str(_cand(ANNALS).get("standing", ""))])
	await ctx.wait(3.0)
	cv = _canvas()
	_check(ctx, "and the ladder drops them (its track back to the linked note)", cv.lo == 3333 and cv.hi == 4447 and not (_ladder().get("_events") as Array).any(func(i): return String(i["title"]) == "Siege of Varrowmere"), "canvas %d..%d" % [cv.lo, cv.hi])
	p = _prompt()
	await _click_ctl(ctx, _vis(p, "Choice_import"))
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	_check(ctx, "imported again", _imported_from(ANNALS) == 16, str(_imported_from(ANNALS)))

	# (6) Link the table to a settlement, then Undo: the link itself must go
	p = _prompt()
	await _click_ctl(ctx, _line(p, "Saltcrown regnal table"))
	p = _prompt()
	var pv2: Array = p.find_children("Preview", "Control", true, false).filter(func(n): return (n as Control).is_visible_in_tree())
	_check(ctx, "a timeline inside the track previews on the whole track (3000..4769), not on its own 3980..4262", pv2.size() == 1 and int(pv2[0].lo) == 3000 and int(pv2[0].hi) == 4769, "" if pv2.size() != 1 else "%s..%s" % [str(pv2[0].lo), str(pv2[0].hi)])
	await _click_ctl(ctx, _vis(p, "Choice_link"))
	_check(ctx, "Link to... opens the entity picker", (_vis(p, "Picker") as Control).visible)
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	_check(ctx, "Link applies: the table is linked and decided 'link'", _linked(TABLE) and String(_cand(TABLE).get("previous", "")) == "link", str(_cand(TABLE).get("previous", "")))
	await ctx.wait(3.0)
	var live: Array = (_ladder().get("_events") as Array).filter(func(i): return String(i.get("rel", "")) == TABLE)
	_check(ctx, "the linked table's 9 rows are live on the ladder", live.size() == 9, str(live.size()))
	await _click_ctl(ctx, _vis(p, "Undo"))
	await ctx.wait(1.0)
	_check(ctx, "Undo of Link removes the link it made (the note is no longer live)", not _linked(TABLE), str(bridge.vault_all_links().map(func(l): return l.get("path", ""))))
	_check(ctx, "and the decision", String(_cand(TABLE).get("standing", "")) == "undecided")

	# (7) Keep and Ignore on the private note, each undone
	p = _prompt()
	await _click_ctl(ctx, _line(p, "Wardens journal"))
	p = _prompt()
	await _click_ctl(ctx, _vis(p, "Choice_keep"))
	await ctx.wait(0.6)
	_check(ctx, "Keep applies on click", String(_cand(PRIV).get("previous", "")) == "keep" and (_vis(p, "Undo") as Control).visible)
	await _click_ctl(ctx, _vis(p, "Undo"))
	_check(ctx, "Undo of Keep", String(_cand(PRIV).get("standing", "")) == "undecided")
	await _click_ctl(ctx, _vis(p, "Choice_ignore"))
	await ctx.wait(0.6)
	_check(ctx, "Ignore applies on click", String(_cand(PRIV).get("previous", "")) == "ignore")
	await _click_ctl(ctx, _vis(p, "Undo"))
	_check(ctx, "Undo of Ignore", String(_cand(PRIV).get("standing", "")) == "undecided")
	await _cap(ctx, "prompt_private", _prompt().get_child(0) if _prompt() != null else null)

	# (8) the footer: leave the rest, Done
	p = _prompt()
	await _click_ctl(ctx, p.find_child("KeepAll", true, false))
	await ctx.wait(0.6)
	_check(ctx, "'Leave the rest as they are' keeps every undecided one (table, private, linked note)", String(_cand(TABLE).get("previous", "")) == "keep" and String(_cand(PRIV).get("previous", "")) == "keep" and String(_cand(ANNALS).get("previous", "")) == "import")
	await _click_ctl(ctx, _prompt().find_child("Done", true, false))
	await ctx.wait(0.8)
	_check(ctx, "Done closes the prompt", _prompt() == null)
	await ctx.wait(1.0)
	badge = _ladder().find_child("TimelinesBadge", true, false)
	_check(ctx, "nothing left to decide: the badge is gone", not badge.visible, badge.text)

	# (9) the levels after the import: L0, L1, L2, L3
	if phone:
		app._close_all_phone_overlays()
		await ctx.wait(0.6)
		if not app.is_phone_sim_strip_open():
			await _click_ctl(ctx, app._tl_phone_button)
			await ctx.wait(1.0)
	cv = _canvas()
	_check(ctx, "L0 after the import: the ladder rests at L0", _level() == 0, "level %d" % _level())
	await _cap(ctx, "L0", _ladder())
	# the cursor sits on the track (a landmark's year), then the chip and the bands are measured on screen
	var lm: Dictionary = cv.landmarks[cv.landmarks.size() - 1] if not cv.landmarks.is_empty() else {}
	if not lm.is_empty():
		app.tl_set_year(int(lm["start_year"]), true)
		await ctx.wait(0.8)
	await ctx.wait(0.4)
	var cx: float = cv._x(float(clampi(cv.cursor_year, cv.lo, cv.hi)))
	# the mockup's chip spans the strip's top 13 px. Three rows across it, the closest to the accent kept: one row can
	# land on a digit of the year printed in the chip (it did at 4702 on the phone, 2026-12-13, once L0 ticked the last
	# imported event), and the chip's fill is what is checked, not its text. With no chip none of the rows is accent.
	var chip_px := Color.BLACK
	for cy in [2.0, 5.0, 11.0]:
		var px := _pixel(ctx, cv.get_screen_transform() * Vector2(cx, cy))
		if _dist(px, Color("e0a34a")) < _dist(chip_px, Color("e0a34a")):
			chip_px = px
	_check(ctx, "L0: the cursor carries an accent year chip at its top (mockup .cur-chip, #e0a34a)", _near(chip_px, Color("e0a34a"), 0.14), str(chip_px))
	await _cap(ctx, "L0_cursor", _ladder())
	# L0 -> L1 by a click that hits no landmark
	var spot := Vector2(cv.size.x * 0.5, cv.size.y * 0.5)
	for k in 16:
		if cv.marks_at(spot).is_empty():
			break
		spot.x += 17.0
	await DriveCtx.click(ctx, cv.get_screen_transform() * spot)
	await ctx.wait(0.8)
	_check(ctx, "a click on the strip climbs to L1", _level() == 1, "level %d" % _level())
	cv = _canvas()
	var on_axis: Array = cv.events.map(func(i): return String(i["title"]))
	_check(ctx, "L1: the imported events are marks on the track", on_axis.has("Siege of Varrowmere") and on_axis.has("Glass Road built") and on_axis.has("Comet of Ilse"), str(on_axis.size()))
	# a band pixel with no mark under it: neutral grey, not the accent wash (mockup .band0/.band1)
	var band_ok := false
	var band_px := Color()
	for k in 40:
		var probe := Vector2(cv._plot_x0 + 6.0 + k * 9.0, cv.size.y - 22.0)
		if cv.marks_at(probe).is_empty() and absf(probe.x - cx) > 8.0:
			band_px = _pixel(ctx, cv.get_screen_transform() * probe)
			band_ok = true
			break
	_check(ctx, "L1: a period band is neutral, not accent-tinted (|r - b| < 0.03)", band_ok and absf(band_px.r - band_px.b) < 0.03, str(band_px))
	await _cap(ctx, "L1", _ladder())
	# tap one mark: it moves the year
	var target: Dictionary = {}
	for m in cv.marks:
		if String(m["item"]["title"]) == "Tarn Bridge raised":
			target = m
	_check(ctx, "L1: Tarn Bridge raised is drawn", not target.is_empty())
	if not target.is_empty():
		var r: Rect2 = target["rect"]
		await DriveCtx.click(ctx, cv.get_screen_transform() * Vector2(r.position.x + 4.0, float(target["cy"])))
		await ctx.wait(0.6)
		_check(ctx, "L1: a tap on a mark moves the year cursor (3477)", int(app.tl_year()) == 3477, str(app.tl_year()))
		await _cap(ctx, "L1_tapped", _ladder())
	# L2 by 'All N events' (desktop/tablet), or a swipe up on the phone's canvas
	if phone:
		var c0 := Vector2(cv.size.x * 0.5, cv.size.y * 0.5)
		var from := cv.get_screen_transform() * Vector2(c0.x, c0.y + 10.0)
		var to := cv.get_screen_transform() * Vector2(c0.x, c0.y - 70.0)
		DriveCtx._motion(ctx, from)
		await ctx.wait(0.1)
		DriveCtx._button(ctx, from, true)
		await ctx.wait(0.1)
		DriveCtx._motion(ctx, to)
		await ctx.wait(0.1)
		DriveCtx._button(ctx, to, false)
		await ctx.wait(0.8)
	else:
		await _click_ctl(ctx, _ladder().find_child("AllEvents", true, false))
		await ctx.wait(0.6)
	_check(ctx, "L2 is open", _level() == 2, "level %d" % _level())
	var table: Tree = _lad_node("LadderTable")
	var titles := []
	var it := table.get_root().get_first_child()
	while it != null:
		titles.append(it.get_text(1))
		it = it.get_next()
	_check(ctx, "L2 lists the imported events", titles.any(func(t): return String(t).contains("Siege of Varrowmere")) and titles.any(func(t): return String(t).contains("Envoy to Kessrin")), str(titles.size()))
	_check(ctx, "L2: one row per event", titles.size() == int(_ladder().get("_total")), "%d rows, %d events" % [titles.size(), int(_ladder().get("_total"))])
	await ctx.wait(0.4)
	# the first row on the track (3021 Varrowmere founded) is in the table's view, not 222 world rows above it
	var first_on: TreeItem = null
	var ti2 := table.get_root().get_first_child()
	while ti2 != null and first_on == null:
		if int((ti2.get_metadata(0) as Dictionary)["start_year"]) >= 3000:
			first_on = ti2
		ti2 = ti2.get_next()
	var fr: Rect2 = table.get_item_area_rect(first_on) if first_on != null else Rect2(0, -1000, 0, 0)
	_check(ctx, "L2 opens with the track's first row in view, not on the world's earlier foundings", fr.position.y >= 0.0 and fr.end.y <= table.size.y, "row rect %s, table %s" % [str(fr), str(table.size)])
	await _cap(ctx, "L2", (_ladder().get("_sheet") as Window).get_child(0) if _ladder().get("_sheet") != null else (_lad_node("LadderTable") as Control).get_parent())
	# L3
	var doc_rel := "_cartalith/Consolidated timeline.md"
	await _click_ctl(ctx, _lad_node("OpenAsDocument"))
	await ctx.wait(1.5)
	var gen := _read(doc_rel)
	_check(ctx, "L3 writes the generated document with its marker", gen.begins_with("---\ncartalith: generated-timeline\n"), gen.substr(0, 50))
	_check(ctx, "L3: periods, markers and the imported events in Chronos syntax", gen.contains("@ [3000~3420] Age of Embers") and gen.contains("Siege of Varrowmere") and gen.contains("= [4410]"))
	_check(ctx, "L3: private-note events are left out", not gen.contains("Secret oath"))
	_check(ctx, "L3 opens framed as the strip's track (mockup: '> DEFAULTVIEW 3000|4769', before ORDERBY)", gen.contains("```chronos\n> DEFAULTVIEW 3000|4769\n> ORDERBY start\n"), gen.substr(gen.find("```chronos"), 60))
	var gen_offered: bool = (bridge.world_gen.timelines_scan(0, 200)["candidates"] as Array).any(func(c): return String(c["rel"]) == doc_rel)
	_check(ctx, "the generated L3 document is not offered back as a vault timeline", not gen_offered)
	var vw = app.vault_window
	_check(ctx, "L3: the vault editor opened it", vw != null and vw.visible)
	await _cap(ctx, "L3", (vw as Window).get_child(0) if vw != null else null)
	if vw != null and vw.visible:
		vw.hide()
	await ctx.wait(0.4)
	var note_txt := String((_lad_node("LadderNote") as Label).text)
	await DriveCtx.tap_key(ctx, KEY_ESCAPE)
	await ctx.wait(0.5)
	if _level() == 2:
		await DriveCtx.tap_key(ctx, KEY_ESCAPE) # a focused search field takes the first Esc
		await ctx.wait(0.5)
	var note_l: Label = _lad_node("LadderNote")
	_check(ctx, "stepping down from L2 leaves no stale L3 line in the strip", _level() < 2 and note_txt.begins_with("Wrote") and not note_l.is_visible_in_tree(), "level %d, note '%s' visible %s" % [_level(), note_txt.substr(0, 30), str(note_l.is_visible_in_tree())])
	await _cap(ctx, "after_l3_back", _ladder())
	_check(ctx, "no note was edited by any of it", [ANNALS, TABLE, COMET, PRIV].all(func(r): return _read(r) == before[r]))
	ctx.log("RESULT %s %s: %d checks, %d failed" % [form, tag, _checks, _fails])
	if _fails > 0:
		ctx.error("%d checks failed" % _fails)
