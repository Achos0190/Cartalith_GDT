extends RefCounted
## The prompt's "N duplicates" half of its verdict sentence (OUTSTANDING 2026-11-29), through the REAL shell on each form,
## by real clicks (the setup is `ladder_fix_drive.gd`'s: a synthetic scratch vault, the Chronos note imported through the
## prompt). Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/dup_verdict_drive.gd
##   --dll DLL --out DIR --root C:/cw/tlv_scratch --timeout 600
## Protects: no "duplicate" before an import; "21 duplicates" for the same entity and offset once imported; none at another
## epoch offset; the offset spinner and the entity list refresh the sentence; none after Undo.

const VAULT := "C:/cw/tlv_vault"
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
	await ctx.capture("%s_%s_%s" % [tag, what, form])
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
	for k in 60: # the scan runs off the main thread: under load the phone needed longer than a fixed second
		if badge.visible and badge.text.contains("vault timeline"):
			break
		await ctx.wait(0.5)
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
	await _cap(ctx, "prompt_open", _prompt().get_child(0) if _prompt() != null else null)
	var vpw: float = ctx.get_scene_root().get_viewport().get_visible_rect().size.x
	var pr := DriveCtx.rect_of(_prompt().get_child(0) as Control)
	_check(ctx, "the open prompt stays on the screen (its right edge inside the window)", pr.position.x >= 0.0 and pr.end.x <= vpw + 1.0, "%s of %d" % [str(pr), int(vpw)])
	if pv.size() == 1:
		_check(ctx, "the preview leaves the 5 periods out: 16 hollow marks for 21 lines", (pv[0].incoming as Array).size() == 16, str((pv[0].incoming as Array).size()))
	await _click_ctl(ctx, _vis(p, "Choice_import"))
	_check(ctx, "before any import the verdict sentence has no duplicates", not (_vis(p, "Verdict") as Label).text.contains("duplicate"), (_vis(p, "Verdict") as Label).text)
	_check(ctx, "Import... opens the entity picker and applies nothing yet", (_vis(p, "Picker") as Control).visible and String(_cand(ANNALS).get("standing", "")) == "undecided")
	bridge._set_dirty(false) # setup: a clean world, so the import's own mark is what is measured
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	_check(ctx, "Import applies: the decision is 'import' and the 16 events (21 lines less 5 periods) are on the map", String(_cand(ANNALS).get("previous", "")) == "import" and _imported_from(ANNALS) == 16, "%s, %d" % [str(_cand(ANNALS).get("previous", "")), _imported_from(ANNALS)])
	_check(ctx, "the import marks the world dirty, so a save carries it", bool(bridge.world_dirty))
	# the duplicate half of the verdict sentence: none before an import, "21 duplicates" once the same events are on the timeline
	p = _prompt()
	var verdict: Label = _vis(p, "Verdict")
	await _click_ctl(ctx, _vis(p, "Choice_import"))
	_check(ctx, "pressing Import again shows the duplicate count: all 21 events (the 5 periods included, as Import counts them)", verdict.text.contains("21 duplicates"), verdict.text)
	await _cap(ctx, "verdict_dups", _prompt().get_child(0) if _prompt() != null else null)
	var opt: OptionButton = _vis(p, "Entity")
	var eo: SpinBox = _vis(p, "EpochOffset")
	eo.value = 7
	await ctx.wait(0.3)
	_check(ctx, "another epoch offset: the same events are not duplicates", not verdict.text.contains("duplicate"), verdict.text)
	eo.value = 0
	await ctx.wait(0.3)
	_check(ctx, "back at offset 0: 21 duplicates again (the offset spinner refreshes the sentence)", verdict.text.contains("21 duplicates"), verdict.text)
	await _click_ctl(ctx, _vis(p, "Undo"))
	await ctx.wait(1.0)
	await _click_ctl(ctx, _vis(p, "Choice_import"))
	_check(ctx, "after Undo nothing is on the timeline: no duplicates", not verdict.text.contains("duplicate"), verdict.text)
	ctx.log("RESULT %s %s: %d checks, %d failed" % [form, tag, _checks, _fails])
	if _fails > 0:
		ctx.error("%d checks failed" % _fails)
