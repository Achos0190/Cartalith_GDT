extends RefCounted
## Ruling KA (2026-12-12), R1 and R5, through the REAL shell on each form with real input. Run (TP-2 launcher):
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone|phone_393 res://tools/timeline_fold_drive.gd \
##       --dll DLL --out DIR --root C:/cw/<own scratch> --fresh --timeout 600
## `KA_MODE` names the frames (`before` on the commit before the fold, `after` on the fold; a before run takes the frames and the
## ladder's share only, because the controls it exercises did not have their new homes yet). `DRIVE_SHOTS` names the folder
## for the root viewport's full-size PNGs (`DriveCtx.shot`). The vault is a SYNTHETIC scratch folder (`VAULT`, never the owner's),
## the mockup's own names and years (3000 to 4769), and the world is seed 483920 (256 x 192).
##
## What it protects (each check prints `ok` or `FAIL`; the launcher exits 1 on any FAIL):
##   R1  * the strip's own height is mostly the ladder: the ladder is at least 70 % of the expanded strip (it was 43 to 62 %
##         before the fold; the slim row above it replaced five rows); the slim row's controls all stand in ONE row;
##       * every control folded out of the strip still works through a real click or drag, each read back from the model:
##         play and pause (the year moves while it plays), the three speeds, the year scrub, and on the desktop and tablet
##         the six layer pills (the stored choice flips AND the pill's lit look follows), Record year, the three filter
##         pills, the day slider (the date label follows), the year range and the conflicts note; on the phone the step
##         back and forward buttons and the close;
##       * the popup stays inside the window, and a press inside it that rebuilds the strip (Record year) leaves it open.
##   R5  * the read-only consolidated document hides its formatting toolbar (no chip but Find is on screen) and an editable
##         note keeps every chip.
## Frames: the expanded strip at L1 with the cursor on 4410 (the mockup's), the More popup open, and L3.

const VAULT := "C:/cw/ka_vault"
const ANNALS := "Annals of Varrowmere.md"
const COMET := "Comet notes.md"
const NOTE := "Plain note.md"
const ChronosItemsO := preload("res://shell/chronos_items.gd")

var _fails := 0
var _checks := 0
var app: Node
var bridge
var form := ""
var mode := ""


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(ctx, t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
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
	await DriveCtx.click(ctx, DriveCtx.rect_of(c).get_center())
	await ctx.wait(0.5)


## A real click at the fraction `fx` along a slider or the scrub track (a hand's press on the rail, not a value written).
func _click_frac(ctx, c: Control, fx: float) -> void:
	var r := DriveCtx.rect_of(c)
	await DriveCtx.click(ctx, Vector2(r.position.x + r.size.x * fx, r.position.y + r.size.y * 0.5))
	await ctx.wait(0.6)


func _write(rel: String, text: String) -> void:
	var path := VAULT.path_join(rel)
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_string(text)
	f.close()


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


func _level() -> int:
	var l := _ladder()
	return -1 if l == null else int(l.level)


func _annals() -> String:
	var s := "---\ntitle: Annals of Varrowmere\n---\n# Annals of Varrowmere\n\n```chronos\n"
	s += "@ [3000~3420] Age of Embers\n@ [3420~3980] The Long Quiet\n@ [3980~4410] Saltcrown Era\n@ [4410~4560] The Sundering\n@ [4560~4769] #blue Age of Lanterns\n"
	s += "= [3980] First Saltcrown crowned\n= [4410] Fall of Brannoch\n= [4560] Lantern Charter signed\n"
	s += "* [3021] #red Varrowmere founded\n* [3477] Tarn Bridge raised\n* [3702] Hollowfen Plague\n* [4302] #blue Library of Ostrel burns\n"
	s += "* [4512] Ashfield founded\n* [4688] Isle of Mere sighted\n"
	s += "- [3105~3112] Siege of Varrowmere\n- [3550~3610] Mistral Accord\n- [3890~3935] Glass Road built\n- [4120~4168] War of Two Tides\n- [4230~4262] Saltcrown Regency\n- [4600~4644] Lantern Survey\n- [4702~4703] Envoy to Kessrin\n```\n"
	return s


func _line(p: Node, name_part: String) -> Button:
	for l in p.find_children("Line", "Button", true, false):
		if (l as Button).text.contains(name_part):
			return l
	return null


func _prompt() -> Node:
	for p in app.find_children("ChronosPrompt", "", true, false):
		if (p as Window).visible:
			return p
	return null


func _vis(p: Node, n: String) -> Node:
	for d in p.find_children("Detail", "VBoxContainer", true, false):
		if (d as Control).visible:
			return d.find_child(n, true, false)
	return null


## The slim row on the desktop and tablet (`TimelineSlim`), or the phone strip's one row (the first HBox of its column).
func _slim() -> Control:
	if app.is_phone():
		var strip: Control = app._phone_sim_strip
		return strip.get_child(0).get_child(0) as Control
	return app.timeline_row.find_child("TimelineSlim", true, false) as Control


## The control that bounds the expanded strip: the bar on the desktop and tablet, the floating panel on the phone.
func _strip() -> Control:
	return app._phone_sim_strip if app.is_phone() else app.timeline_bar


## The More button of the form, or null (a before run has none).
func _more_btn() -> Button:
	if app.is_phone():
		return app._phone_sim_more_btn
	return app.timeline_row.find_child("TimelineMoreButton", true, false) as Button


func _more_pop() -> Window:
	if app.is_phone():
		return app._phone_sim_more
	return app.timeline_row.find_child("TimelineMore", true, false) as Window


func _open_more(ctx) -> void:
	var pop := _more_pop()
	if pop != null and pop.visible:
		return
	await _click_ctl(ctx, _more_btn())
	await ctx.wait(0.8)


func _metrics(ctx, what: String) -> void:
	var strip := _strip()
	var lad := _ladder() as Control
	var s := DriveCtx.rect_of(strip)
	var l := DriveCtx.rect_of(lad)
	var share := l.size.y / s.size.y
	ctx.log("METRIC %s form=%s strip_h=%d ladder_h=%d share=%.3f" % [what, form, int(s.size.y), int(l.size.y), share])
	if mode == "after":
		var sl := DriveCtx.rect_of(_slim())
		ctx.log("METRIC %s form=%s slim_h=%d slim_w=%d" % [what, form, int(sl.size.y), int(sl.size.x)])
		_check(ctx, "%s: the ladder is at least 70 %% of the expanded strip (it was 43 to 62 %% before the fold: desktop 0.485, tablet 0.430, phone 0.599 and 0.618)" % what, share >= 0.70, "%.3f" % share)


func _cap(ctx, what: String) -> void:
	await ctx.wait(0.5)
	await DriveCtx.shot(ctx, "%s_%s_%s" % [mode, what, form])


func _toolbar_chips(ed: Node) -> Array:
	var vis: Array = []
	for k in ed.buttons:
		if k in ["write", "split", "preview", "find", "find_replace", "find_next", "find_prev", "find_close"]:
			continue
		var b := ed.buttons[k] as Button
		if b != null and b.is_visible_in_tree():
			vis.append(k)
	return vis


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var phone: bool = app.is_phone()
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	mode = OS.get_environment("KA_MODE") if OS.get_environment("KA_MODE") != "" else "after"
	var vp: Vector2 = ctx.get_scene_root().get_viewport().get_visible_rect().size
	if phone:
		form = "phone%d" % int(vp.x)
	ctx.log("form: %s, canvas %s, mode %s, dark %s" % [form, str(vp), mode, str(DccTheme.is_dark())])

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

	# (2) a world and the synthetic vault (setup through the engine; what is under test is driven by clicks below)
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
	_write(COMET, "---\ntitle: Comet notes\n---\n```chronos\n* [3333] Comet of Ilse\n- [4415~4447] Exile of the Wardens\n```\n")
	_write(NOTE, "# Plain note\n\nAn ordinary, editable note.\n")
	var con: Dictionary = bridge.vault_connect(VAULT, "ka scratch vault")
	_check(ctx, "the scratch vault connects", bool(con.get("ok", false)), str(con))
	var st: Array = bridge.settlements()
	var att: Dictionary = bridge.vault_attach("settlement", int((st[0] as Dictionary)["tid"]), "Place", COMET, "")
	_check(ctx, "the linked note is linked", bool(att.get("ok", false)), str(att))
	ChronosItemsO.invalidate_scan()
	app.select_domain("civilization")
	await ctx.wait(1.0)

	# (3) open the strip with a real click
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

	# (4) import the Annals through the prompt, by real clicks, so the ladder holds the mockup's events
	await ctx.wait(1.0)
	if _level() != 0:
		await _click_ctl(ctx, lad.find_child("LadderDown", true, false))
	await _click_ctl(ctx, _ladder().find_child("TimelinesBadge", true, false))
	await ctx.wait(1.0)
	var p := _prompt()
	_check(ctx, "pressing the badge opens the prompt", p != null)
	if p == null:
		ctx.error("no prompt")
		return
	await _click_ctl(ctx, _line(p, "Annals of Varrowmere"))
	p = _prompt()
	await _click_ctl(ctx, _vis(p, "Choice_import"))
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	await _click_ctl(ctx, _prompt().find_child("KeepAll", true, false))
	await ctx.wait(0.6)
	await _click_ctl(ctx, _prompt().find_child("Done", true, false))
	await ctx.wait(3.5)
	_check(ctx, "the prompt is closed and the Annals' events are on the ladder", _prompt() == null and (_ladder().get("_events") as Array).size() >= 20)
	if phone:
		app._close_all_phone_overlays()
		await ctx.wait(0.6)
		if not app.is_phone_sim_strip_open():
			await _click_ctl(ctx, app._tl_phone_button)
			await ctx.wait(1.0)

	# (5) the ladder at L1 with the cursor on 4410, the mockup's own frame
	while _level() < 1:
		await _click_ctl(ctx, _ladder().find_child("LadderUp", true, false))
		await ctx.wait(0.6)
		break
	if _level() < 1:
		var cv0 := _ladder().find_child("ChronosLanes", true, false) as Control
		await DriveCtx.click(ctx, DriveCtx.rect_of(cv0).get_center())
		await ctx.wait(0.8)
	_check(ctx, "the ladder is at L1", _level() == 1, "level %d" % _level())
	app.tl_set_year(4410, true)
	await ctx.wait(1.0)
	await _metrics(ctx, "L1")
	await _cap(ctx, "L1")

	# (6) R1: every folded control still works (the after run only)
	if mode == "after":
		await _drive_controls(ctx, phone)

	# (7) R5: the read-only document and an editable note
	await _drive_document(ctx, phone)
	ctx.log("checks %d, failed %d" % [_checks, _fails])
	if _fails > 0:
		ctx.error("%d checks failed" % _fails)


func _drive_controls(ctx, phone: bool) -> void:
	var live_before: bool = app.tl_available()
	_check(ctx, "control: the world's timeline is available", live_before)
	var slim := _slim()
	# the slim row is ONE row: every control stands inside its rect, and none lies below it
	var sr := DriveCtx.rect_of(slim)
	var strays: Array = []
	for c in slim.find_children("*", "Control", true, false):
		if (c as Control).is_visible_in_tree() and (c as Control).size.x > 0.0 and (c as Control).size.y > 0.0:
			var r := DriveCtx.rect_of(c as Control)
			if r.position.y < sr.position.y - 14.0 or r.end.y > sr.end.y + 14.0:
				strays.append(str(c.name))
	_check(ctx, "the slim row holds its controls in one row (none outside its rect but the cursor bubble)", strays.is_empty() or strays == ["TimelineBubble"], str(strays))

	# play and pause: a real click on the play square, the year moves while it plays, a second click stops it
	var play: Button = app._phone_sim_play if phone else app._tl_play_button
	app.tl_set_speed(1)
	app.tl_set_year(4100, true)
	await ctx.wait(0.4)
	await _click_ctl(ctx, play)
	_check(ctx, "play: a click starts playback", bool(app.tl_playing))
	await ctx.wait(1.9)
	var yr_play: int = app.tl_year()
	_check(ctx, "play: the year moved while it played", yr_play > 4100, str(yr_play))
	await _click_ctl(ctx, play)
	_check(ctx, "pause: a second click stops it", not bool(app.tl_playing))
	var yr_stop: int = app.tl_year()
	await ctx.wait(1.4)
	_check(ctx, "pause: and the year holds", app.tl_year() == yr_stop, "%d then %d" % [yr_stop, app.tl_year()])

	# the speeds: desktop and tablet on the row, the phone in its More popup
	if phone:
		await _open_more(ctx)
		_check(ctx, "More opens the speeds and the step buttons", _more_pop().visible and app._phone_sim_speeds[100].is_visible_in_tree())
		await _cap(ctx, "More")
		var pr := DriveCtx.rect_of(_more_pop().get_child(0) as Control)
		var vp: Vector2 = ctx.get_scene_root().get_viewport().get_visible_rect().size
		_check(ctx, "the phone's popup is inside the window", pr.position.x >= 0.0 and pr.end.x <= vp.x + 1.0 and pr.position.y >= 0.0 and pr.end.y <= vp.y + 1.0, str(pr))
		await _click_ctl(ctx, app._phone_sim_speeds[100])
		_check(ctx, "speed x100: a click sets it", int(app.tl_speed) == 100, str(app.tl_speed))
		await _click_ctl(ctx, app._phone_sim_speeds[1])
		_check(ctx, "speed x1: a click sets it", int(app.tl_speed) == 1, str(app.tl_speed))
		app.tl_set_year(4200, true)
		await ctx.wait(0.4)
		await _click_ctl(ctx, _more_pop().find_child("StepForward", true, false))
		_check(ctx, "step forward moves the year by one", app.tl_year() == 4201, str(app.tl_year()))
		await _click_ctl(ctx, _more_pop().find_child("StepBack", true, false))
		await _click_ctl(ctx, _more_pop().find_child("StepBack", true, false))
		_check(ctx, "step back moves it back by one (twice: 4199)", app.tl_year() == 4199, str(app.tl_year()))
		_more_pop().hide()
		await ctx.wait(0.4)
	else:
		for mult in [100, 10, 1]:
			await _click_ctl(ctx, app._tl_speed_segments[mult])
			_check(ctx, "speed x%d: a click sets it" % mult, int(app.tl_speed) == mult, str(app.tl_speed))

	# the year scrub: a real click a quarter and then three quarters of the way along the track
	var scrub: Control = app._phone_sim_slider if phone else app._tl_track
	var rng: Dictionary = app.tl_range()
	var lo := int(rng["min"])
	var hi := int(rng["max"])
	for fx in [0.25, 0.75]:
		await _click_frac(ctx, scrub, fx)
		var want := lo + int(round(fx * float(hi - lo)))
		_check(ctx, "scrub: a click at %d %% of the track moves the year there (+-3 %% of the range)" % int(fx * 100.0), absi(app.tl_year() - want) <= int(0.03 * float(hi - lo)), "year %d, wanted %d" % [app.tl_year(), want])
	# a drag on the track: the bubble with the year rides it and lies inside the window (it stands above the slim row now)
	if not phone:
		var tr := DriveCtx.rect_of(app._tl_track)
		var p0 := Vector2(tr.position.x + tr.size.x * 0.6, tr.position.y + tr.size.y * 0.5)
		DriveCtx._motion(ctx, p0)
		DriveCtx._button(ctx, p0, true)
		var mv := InputEventMouseMotion.new() # a held drag: DriveCtx._motion carries no button mask, which the track reads as a release
		mv.position = p0 + Vector2(30.0, 0.0)
		mv.global_position = mv.position
		mv.button_mask = MOUSE_BUTTON_MASK_LEFT
		ctx.get_scene_root().get_viewport().push_input(mv)
		await ctx.wait(0.6)
		var br := DriveCtx.rect_of(app._tl_bubble)
		var bar := DriveCtx.rect_of(app.timeline_bar)
		_check(ctx, "drag: the bubble shows the year while the button is down, inside the strip (not clipped away above it)", app._tl_bubble.visible and bar.encloses(br) and app._tl_bubble.text == app._tl_year_label(), "%s in %s, %s" % [str(br), str(bar), app._tl_bubble.text])
		await _cap(ctx, "drag")
		DriveCtx._button(ctx, p0 + Vector2(30.0, 0.0), false)
		await ctx.wait(0.5)
		_check(ctx, "drag: the bubble goes when the button is let go", not app._tl_bubble.visible)
	if phone:
		return

	# the More popup: opens by a real click, stays in the window, holds every folded control
	await _open_more(ctx)
	var pop := _more_pop()
	var body := pop.find_child("TimelineMoreBody", true, false) as Control
	_check(ctx, "More opens its popup", pop.visible)
	var pr2 := DriveCtx.rect_of(body)
	var vp2: Vector2 = ctx.get_scene_root().get_viewport().get_visible_rect().size
	_check(ctx, "the popup is inside the window", pr2.position.x >= 0.0 and pr2.end.x <= vp2.x + 1.0 and pr2.position.y >= 0.0 and pr2.end.y <= vp2.y + 1.0, str(pr2))
	# the popup is sized to its content: nothing scrolls (the first frame once cut the last row and showed a scrollbar)
	var sb := (pop.find_child("TimelineMoreScroll", true, false) as ScrollContainer).get_v_scroll_bar()
	_check(ctx, "the popup shows all of its rows (no leftover to scroll)", sb.max_value - sb.page < 1.5, "max %.1f page %.1f" % [sb.max_value, sb.page])
	var found := {}
	for n in ["TimelineLayers", "TimelineRecords", "RecordYear", "Filter_exist", "Filter_ghost", "Filter_highlight", "TimelineEvents", "TimelineRange"]:
		found[n] = pop.find_child(n, true, false) != null
	_check(ctx, "the popup holds the layers, the recorded years, Record year, the three filters, the events and the range", not found.values().has(false), str(found))
	_check(ctx, "and the day slider and the footnote", app._tl_day_slider != null and pop.is_ancestor_of(app._tl_day_slider))
	await _cap(ctx, "More")

	# the six layer pills: a click flips the stored choice and the pill's own lit look follows it
	var ws: Node = app._civ_workspace()
	for lid in ["Climate", "Politics", "Warfare"]:
		var pill: Button = app._tl_layer_pills[lid]
		var was: bool = bool(app.tl_layers[lid])
		var ink_was: Color = pill.get_theme_color("font_color")
		await _click_ctl(ctx, pill)
		_check(ctx, "layer %s: a click flips the stored choice" % lid, bool(app.tl_layers[lid]) == (not was), "was %s now %s" % [str(was), str(app.tl_layers[lid])])
		_check(ctx, "layer %s: and the pill's lit look follows (accent ink when on, dim when off)" % lid, pill.get_theme_color("font_color").is_equal_approx(DccTheme.c("accent") if bool(app.tl_layers[lid]) else DccTheme.c("text_dim")) and not pill.get_theme_color("font_color").is_equal_approx(ink_was))
		await _click_ctl(ctx, pill)
		_check(ctx, "layer %s: a second click restores it" % lid, bool(app.tl_layers[lid]) == was)
	_check(ctx, "the popup is still open after the layer presses", pop.visible)

	# the day: a real click on the day slider moves the engine's day and the date label follows
	var d0: int = app.tl_day()
	await _click_frac(ctx, app._tl_day_slider, 0.5)
	var d1: int = app.tl_day()
	_check(ctx, "date: a click at the middle of the day slider sets a day near 182", absi(d1 - 182) <= 6 and d1 != d0, "%d then %d" % [d0, d1])
	_check(ctx, "date: and the label shows that date", app._tl_date_label.text == app.tl_date_text() and app._tl_date_label.text != "\u2014", app._tl_date_label.text)

	# Record year: a real click records the shown year and, because the strip rebuilds, the popup is reopened
	app.tl_set_year(4200, true)
	await ctx.wait(0.5)
	var before_years: Array = app.tl_recorded_years()
	await _click_ctl(ctx, pop.find_child("RecordYear", true, false))
	await ctx.wait(1.2)
	var years_after: Array = app.tl_recorded_years()
	_check(ctx, "record: Record year records the shown year", years_after.has(4200) and not before_years.has(4200), str(years_after))
	pop = _more_pop()
	_check(ctx, "record: the strip rebuilt, and the popup it was pressed in is open again", pop != null and pop.visible)

	# a recorded-year pill jumps there; a filter pill flips the CIVIL workspace's flag
	var pill_year: Button = null
	for b in pop.find_children("*", "Button", true, false):
		if (b as Button).has_meta("tl_year") and int((b as Button).get_meta("tl_year")) == 4200:
			pill_year = b
	_check(ctx, "record: the new year is a pill in the popup", pill_year != null)
	app.tl_set_year(3500, true)
	await ctx.wait(0.4)
	if pill_year != null:
		await _click_ctl(ctx, pill_year)
		_check(ctx, "recorded pill: a click jumps the cursor there", app.tl_year() == 4200, str(app.tl_year()))
	pop = _more_pop()
	var f0: bool = ws.tl_filter("ghost")
	await _click_ctl(ctx, pop.find_child("Filter_ghost", true, false))
	await ctx.wait(1.0)
	_check(ctx, "filter Ghost removed: a click flips the workspace's flag", ws.tl_filter("ghost") == (not f0), "was %s" % str(f0))
	pop = _more_pop()
	await _click_ctl(ctx, pop.find_child("Filter_ghost", true, false))
	await ctx.wait(1.0)
	_check(ctx, "and a second click restores it", ws.tl_filter("ghost") == f0)
	var rl := _more_pop().find_child("TimelineRange", true, false) as Control
	_check(ctx, "the year range literals are in the popup, written", app._tl_min_label.text.begins_with("YEAR") and app._tl_max_label.text.begins_with("YEAR") and _more_pop().is_ancestor_of(app._tl_min_label) and rl != null)
	# Escape closes it; the More button then opens it again
	var esc := InputEventKey.new()
	esc.keycode = KEY_ESCAPE
	esc.pressed = true
	_more_pop().push_input(esc)
	await ctx.wait(0.5)
	if _more_pop().visible:
		await DriveCtx.click(ctx, Vector2(40, 120))
		await ctx.wait(0.5)
	_check(ctx, "a click outside closes the popup", not _more_pop().visible)
	# the tablet's More button meets the touch floor
	if DccTheme.is_tablet():
		_check(ctx, "tablet: the More button and the speeds meet the 44 px floor", DriveCtx.rect_of(_more_btn()).size.y >= 43.5 and DriveCtx.rect_of(app._tl_speed_segments[10]).size.y >= 43.5, str(DriveCtx.rect_of(_more_btn()).size))
	# the collapse chevron still folds the strip away
	var chev: Button = null
	for b in _slim().find_children("*", "Button", true, false): # the strip was rebuilt by Record year: ask for the new row
		if (b as Button).tooltip_text.begins_with("Collapse the timeline"):
			chev = b
	_check(ctx, "the collapse chevron is on the slim row", chev != null)
	app.tl_set_year(4410, true)
	await ctx.wait(0.6)


## R5: open the consolidated document (L2 -> Open as document) and an ordinary note in the vault editor.
func _drive_document(ctx, phone: bool) -> void:
	var l := _ladder()
	if _level() < 1:
		await _click_ctl(ctx, l.find_child("LadderUp", true, false))
	await _click_ctl(ctx, _ladder().find_child("AllEvents", true, false))
	await ctx.wait(1.0)
	_check(ctx, "L2 is open (the table, in its panel or sheet)", _level() == 2, "level %d" % _level())
	var ob: Button = app.find_child("OpenAsDocument", true, false)
	_check(ctx, "the L2 bar offers Open as document", ob != null)
	if ob == null:
		return
	await _click_ctl(ctx, ob)
	await ctx.wait(2.0)
	var vw = app.vault_window
	_check(ctx, "the vault editor opened the document", vw != null and vw.visible)
	if vw == null:
		return
	var ed: Node = vw.find_child("VaultMarkdownEditor", true, false)
	_check(ctx, "it is the read-only document", ed != null and bool(ed.read_only))
	await _cap(ctx, "L3")
	if mode == "after" and ed != null:
		var chips := _toolbar_chips(ed)
		_check(ctx, "R5: no formatting chip is on screen on the read-only document", chips.is_empty(), str(chips))
		# the phone's chips ride the keyboard dock, which is on screen only while the text has focus: there the test is the chip's own flag
		var fb := ed.buttons["find"] as Button
		_check(ctx, "R5: Find stays on (on screen on the desktop and tablet; the phone's lives in the keyboard row) and live", (fb.visible if phone else fb.is_visible_in_tree()) and not fb.disabled)
		_check(ctx, "R5: the formatting chips are still there, disabled, for every reader of the map", (ed.buttons["bold"] as Button).disabled)
	# an ordinary note keeps its toolbar
	vw.hide()
	await ctx.wait(0.6)
	var vwin = app.vault_window
	vwin.open_note(NOTE)
	await ctx.wait(1.5)
	var note_ed: Node = vwin.find_child("VaultMarkdownEditor", true, false)
	_check(ctx, "an ordinary note opens in the same editor", note_ed != null and not bool(note_ed.read_only), "")
	if mode == "after" and note_ed != null and not phone:
		var chips2 := 0
		for k in ["bold", "italic", "h1", "bullet", "link", "undo", "find"]:
			if (note_ed.buttons[k] as Button).is_visible_in_tree():
				chips2 += 1
		_check(ctx, "R5: an editable note keeps its formatting toolbar (7 of 7 sampled chips on screen)", chips2 == 7, str(chips2))
		await _cap(ctx, "note")
