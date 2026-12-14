extends "res://tools/world_timeline_drive.gd"
## The rest of the 2026-12-12 comparison of the timeline against the owner's mockup (findings R2, R3, R4, R6, R8 to R11 of
## `cartalith-native/docs/evidence/timeline-mockup-compare-2026-12-12/README.md`) and two findings of the Pad's third pass
## (`device-pad-2026-12-12/README.md`): the strip's L0 left the imported events out, and a reopened prompt line lit "Keep in
## note" while its meta read "decided: import". Through the REAL shell on each form, by real clicks and keys.
## Run (TP-2 launcher):
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone_393 res://tools/timeline_rfix_drive.gd \
##       --dll DLL --out DIR --root C:/cw/<own scratch> --fresh --timeout 900
## `TLR_MODE` names the frames (`before` on the commit before the fixes, `after` on them; both runs make every check, so a
## before run shows which checks the old code fails). `DRIVE_SHOTS` names the folder for the root viewport's full-size PNGs.
## The vault is a SYNTHETIC scratch folder (`VAULT_R`, never the owner's): the mockup's names and years.
##
## What it protects (each check prints `ok` or `FAIL`; the launcher exits 1 on any FAIL):
##   R8   the count is said once: in the title bar on the desktop and tablet, in the header on the phone (whose title bar
##        is unreadable); the window is as tall as its list (no empty band under a short list) and stays on screen;
##   R9   a line's last control ("Show", the chevron) stands at least 6 px clear of the list's scrollbar (or its edge);
##   R10  the epoch offset field is at most half its card's width;
##   Pad  a reopened line that was imported lights "Import...", not "Keep in note";
##   Pad  L0 draws an imported point among its ticks when the three design tiers leave room; L1 draws imported points and
##        ranges as marks (checked on every form, the Pad's tablet among them);
##   R11  at L1 Filter opens its menus right under the head, above the lanes (desktop and tablet; the phone has none);
##   R2   L2's mark column is the lanes' drawn mark (a cell icon in the shape of the row's origin), not a font glyph;
##   R3   on the desktop the search field is the pills' height (within 2 px);
##   R4   the read-only document is in the mono face, and its Chronos lines in the body's ink, not the code colour;
##   R6   the vault window's Close does not lie over the document's text.

const VAULT_R := "C:/cw/tlr_vault"
const GLYPHS := ["●", "▬", "○", "◇", "◉", "▭"]


func _vault_write(rel: String, text: String) -> void:
	var path := VAULT_R.path_join(rel)
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_string(text)
	f.close()


## Whether a prompt segment is lit: its stylebox's border is the accent (`ChronosPrompt._seg_paint`).
func _lit(b: Button) -> bool:
	var sb := b.get_theme_stylebox("normal") as StyleBoxFlat
	return sb != null and sb.border_color.is_equal_approx(DccTheme.c("accent"))


## The visible labels of `p` whose text says how many timelines there are.
func _count_labels(p: Node) -> Array:
	return p.find_children("*", "Label", true, false).filter(func(l): return (l as Label).is_visible_in_tree() and (l as Label).text.contains("in your vault"))


func _prompt_geometry(ctx, p: Window, what: String) -> void:
	var sc: ScrollContainer = null
	for n in p.find_children("*", "ScrollContainer", true, false):
		sc = n
		break
	if sc == null:
		_check(ctx, "%s: the prompt has its list" % what, false)
		return
	var content := sc.get_child(0) as Control
	var band := sc.size.y - content.size.y
	var vp: Vector2 = ctx.get_scene_root().get_viewport().get_visible_rect().size
	var wr := Rect2(Vector2(p.position), Vector2(p.size))
	ctx.log("METRIC %s window %s list %.0f content %.0f band %.0f" % [what, str(wr), sc.size.y, content.size.y, band])
	# R8: no empty band under a list that fits (a list taller than the cap scrolls and has no band at all)
	_check(ctx, "R8 %s: the window is as tall as its list (no band over 12 px under it)" % what, band <= 12.0, "band %.0f px, list %.0f, content %.0f" % [band, sc.size.y, content.size.y])
	## The Pad 2026-12-13 and 12-14 (`g04_prompt_crop`): two lines still scrolled, the thumb at 89 % of the track. The scroll's
	## own panel style takes 12 px off its viewport, so a scroll sized to the bare content was 12 px short. The viewport is the
	## scroll less that style's margins; while the content fits under the cap (420 px), the bar must be hidden and the thumb absent.
	var vsb := sc.get_theme_stylebox("panel")
	var viewport_h := sc.size.y - (vsb.get_minimum_size().y if vsb != null else 0.0)
	_check(ctx, "R8 %s: a list that fits shows no scrollbar (viewport %.0f of content %.0f)" % [what, viewport_h, content.size.y],
		content.size.y > 400.0 or (viewport_h >= content.size.y - 0.5 and not sc.get_v_scroll_bar().visible),
		"viewport %.0f, content %.0f, bar visible %s" % [viewport_h, content.size.y, str(sc.get_v_scroll_bar().visible)])
	_check(ctx, "R8 %s: the window stays on the screen" % what, wr.position.y >= 0.0 and wr.end.y <= vp.y + 1.0, "%s in %s" % [str(wr), str(vp)])
	# R9: the last control of every line clears the scrollbar (or the list's edge when none is shown)
	var bar := sc.get_v_scroll_bar()
	var edge := DriveCtx.rect_of(sc).end.x - (DriveCtx.rect_of(bar).size.x if bar.visible else 0.0)
	var worst := INF
	for ch in p.find_children("Chevron", "Label", true, false):
		if (ch as Control).is_visible_in_tree():
			var r := DriveCtx.rect_of(ch as Control)
			var txt := (ch as Label).text
			var ink := (ch as Label).get_theme_font("font").get_string_size(txt, HORIZONTAL_ALIGNMENT_LEFT, -1, (ch as Label).get_theme_font_size("font_size")).x
			var right := r.position.x + ink if (ch as Label).horizontal_alignment == HORIZONTAL_ALIGNMENT_LEFT else r.end.x
			worst = minf(worst, edge - right)
	ctx.log("METRIC R9 %s scroll %s content %s bar %s shown %s" % [what, str(DriveCtx.rect_of(sc)), str(DriveCtx.rect_of(content)), str(DriveCtx.rect_of(bar)), str(bar.visible)])
	for ch in p.find_children("Chevron", "Label", true, false):
		if (ch as Control).is_visible_in_tree():
			ctx.log("METRIC R9 %s chevron '%s' %s align %d" % [what, (ch as Label).text, str(DriveCtx.rect_of(ch as Control)), (ch as Label).horizontal_alignment])
	# 16 px: the 2026-12-12 sheet's "touches" was a 10 px gap (the list panel's own padding); the fix adds a 10 px gutter,
	# so the bar is twice the 8 px spacing floor (labelled judgement), which the old 10 px fails
	_check(ctx, "R9 %s: every line's last control stands 16 px or more clear of the scrollbar" % what, worst >= 16.0 and worst < INF, "gap %.1f px, bar shown %s" % [worst, str(bar.visible)])


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var phone: bool = app.is_phone()
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	var mode := OS.get_environment("TLR_MODE") if OS.get_environment("TLR_MODE") != "" else "after"
	tag = "tlr_" + mode
	ctx.log("form: %s, canvas %s, mode %s" % [form, str(ctx.get_scene_root().get_viewport().get_visible_rect().size), mode])

	# (1) past the welcome card, by real clicks
	if phone:
		await _click_entry(ctx, await _wait_for(ctx, "+ NEW WORLD"))
		await _click_entry(ctx, await _wait_for(ctx, "CANCEL"))
		await ctx.wait(1.0)
	else:
		var cont := await _wait_for(ctx, "Continue without a world")
		if not cont.is_empty():
			await _click_entry(ctx, cont)
		await ctx.wait(0.5)

	# (2) setup through the engine: a world and the synthetic vault (the Annals, a linked note, a dated table)
	bridge.generate({"seed": 483920, "width_km": 800.0, "grid_w": 256, "grid_h": 192, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.2)
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.25)
	await ctx.wait(2.0)
	_check(ctx, "a world exists", bool(bridge.has_world))
	_rm_tree(VAULT_R)
	DirAccess.make_dir_recursive_absolute(VAULT_R)
	_vault_write(ANNALS, _annals())
	_vault_write(COMET, "---\ntitle: Comet notes\n---\n```chronos\n* [3333] Comet of Ilse\n- [4415~4447] Exile of the Wardens\n```\n")
	_vault_write(TABLE, _table())
	var con: Dictionary = bridge.vault_connect(VAULT_R, "tlr scratch vault")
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
		for b in app.timeline_row.find_children("*", "Button", true, false):
			if (b as Button).tooltip_text.begins_with("Expand the timeline") and (b as Control).is_visible_in_tree():
				await _click_ctl(ctx, b)
				break
	await ctx.wait(2.5)
	if _ladder() == null:
		ctx.error("no ladder on the strip")
		return

	# (4) the prompt as it opens: R8, R9
	var p := await _open_prompt(ctx) as Window
	_check(ctx, "pressing the badge opens the prompt", p != null)
	if p == null:
		ctx.error("no prompt")
		return
	await ctx.wait(0.8)
	await _cap(ctx, "prompt", p.get_child(0))
	var says := _count_labels(p)
	if phone:
		_check(ctx, "R8: the phone says the count once, in its readable header", says.size() == 1, str(says.size()))
	else:
		_check(ctx, "R8: the title bar carries the count", p.title.begins_with("3 timelines"), p.title)
		_check(ctx, "R8: and no header repeats it", says.is_empty(), str(says.map(func(l): return (l as Label).text)))
	_prompt_geometry(ctx, p, "as it opens")
	var h0 := p.size.y

	# (5) one line opened (preview, choices, sentence), then More: R8 grows, R9, R10
	await _click_ctl(ctx, _line(p, "Annals of Varrowmere"))
	await ctx.wait(0.8)
	p = _prompt() as Window
	_check(ctx, "R8: opening a line grows the window to hold it", p.size.y > h0, "%d -> %d" % [h0, p.size.y])
	_prompt_geometry(ctx, p, "one line open")
	await _cap(ctx, "prompt_open", p.get_child(0))
	await _click_ctl(ctx, _vis(p, "More"))
	await ctx.wait(0.6)
	var off := _vis(p, "EpochOffset") as Control
	var det := off.get_parent().get_parent() as Control if off != null else null
	_check(ctx, "R10: the epoch offset field is at most half its card's width", off != null and off.is_visible_in_tree() and DriveCtx.rect_of(off).size.x <= 0.5 * DriveCtx.rect_of(det).size.x,
		"" if off == null else "%.0f of %.0f px" % [DriveCtx.rect_of(off).size.x, DriveCtx.rect_of(det).size.x])
	_check(ctx, "R10: and wide enough for its own text", off != null and (off as SpinBox).get_line_edit().size.x >= (off as SpinBox).get_line_edit().get_theme_font("font").get_string_size("epoch offset 0", HORIZONTAL_ALIGNMENT_LEFT, -1, (off as SpinBox).get_line_edit().get_theme_font_size("font_size")).x)
	await _cap(ctx, "prompt_more", p.get_child(0))

	# (6) import the Annals onto the world (the Pad's own case: "the world (its own timeline)", the list's first row)
	await _click_ctl(ctx, _vis(p, "Choice_import"))
	await _pick_world(ctx, _vis(p, "Entity") as OptionButton)
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	_check(ctx, "the Annals are imported onto the world (21 rows, 5 of them periods)", _rows(ANNALS, "Imported").size() == 21 and _rows(ANNALS, "Imported").all(func(i): return String((i as Dictionary).get("entity_kind", "")) in ["", "world"]), str(_rows(ANNALS, "Imported").size()))
	# the smaller Pad finding: the line's Undo was clipped by the list's scrollbar (the same 10 px gutter as R9)
	var und := _vis(p, "Undo") as Control
	var psc: ScrollContainer = p.find_children("*", "ScrollContainer", true, false)[0]
	var pbar := psc.get_v_scroll_bar()
	var pedge := DriveCtx.rect_of(psc).end.x - (DriveCtx.rect_of(pbar).size.x if pbar.visible else 0.0)
	_check(ctx, "Pad: the line's Undo stands clear of the scrollbar (16 px or more, as R9)", und != null and und.is_visible_in_tree() and pedge - DriveCtx.rect_of(und).end.x >= 16.0, "" if und == null else "gap %.1f, bar shown %s" % [pedge - DriveCtx.rect_of(und).end.x, str(pbar.visible)])
	await _cap(ctx, "prompt_imported", p.get_child(0))
	await _close_prompt(ctx)
	await ctx.wait(3.0)

	# (7) the Pad: the reopened line lights the decision it carries
	p = await _open_prompt(ctx) as Window
	if p != null:
		await _click_ctl(ctx, _line(p, "Annals of Varrowmere"))
		await ctx.wait(0.6)
		p = _prompt() as Window
		var meta := ""
		for l in p.find_children("Meta", "Label", true, false):
			if (l as Label).text.contains("21 events"):
				meta = (l as Label).text
		var imp := _vis(p, "Choice_import") as Button
		var keep := _vis(p, "Choice_keep") as Button
		_check(ctx, "control: the reopened line reads decided: import", meta.contains("decided: import"), meta)
		_check(ctx, "Pad: the reopened line lights Import..., the choice it carries", imp != null and _lit(imp), "")
		_check(ctx, "Pad: and not Keep in note", keep != null and not _lit(keep), "")
		await _cap(ctx, "prompt_reopened", p.get_child(0))
		await _close_prompt(ctx)
	else:
		_check(ctx, "the prompt opens again (the badge is still there for the table)", false)
	await ctx.wait(2.0)
	if phone:
		app._close_all_phone_overlays()
		await ctx.wait(0.6)
		if not app.is_phone_sim_strip_open():
			await _click_ctl(ctx, app._tl_phone_button)
			await ctx.wait(1.0)

	# (8) L0: the imported events have ticks when the design's tiers leave room
	for k in 3:
		if _level() > 0:
			await _click_ctl(ctx, _ladder().find_child("LadderDown", true, false))
			await ctx.wait(0.6)
	_check(ctx, "the ladder is at L0", _level() == 0, "level %d" % _level())
	var cv := _canvas()
	var lm: Array = cv.landmarks
	ctx.log("L0 ticks: %s" % str(lm.map(func(i): return "%s %s" % [String(i["title"]), String(i.get("source", ""))])))
	_check(ctx, "L0: still at most five ticks, the three markers among them", lm.size() <= 5 and lm.filter(func(i): return String(i.get("ev_kind", "")) == "marker").size() == 3, str(lm.size()))
	_check(ctx, "Pad: L0 ticks an imported event that is not a marker (the room the tiers leave)", lm.any(func(i): return String(i.get("source", "")) == "Imported" and String(i.get("ev_kind", "")) != "marker"), str(lm.size()))
	await _cap(ctx, "L0", _ladder())

	# (9) L1: the imported points and ranges are marks (the Pad's tablet among the forms)
	if phone:
		var up := await _wait_for(ctx, "tap to expand")
		if not up.is_empty():
			await _click_entry(ctx, up)
	else:
		var up_btn: Button = _ladder().find_child("LadderUp", true, false)
		if up_btn != null and up_btn.is_visible_in_tree():
			await _click_ctl(ctx, up_btn)
		else: # the tablet's L0 is the strip alone: a tap on it that hits no tick climbs
			cv = _canvas()
			# the spot of the plot farthest from every tick (a tap within the pick radius of a tick picks it instead)
			var best_x := cv.size.x * 0.5
			var best_d := -1.0
			for k in range(1, 40):
				var x := cv.size.x * float(k) / 40.0
				var dmin := INF
				for t in (cv.landmarks as Array):
					dmin = minf(dmin, absf(cv._x(float((t as Dictionary)["start_year"])) - x))
				if dmin > best_d:
					best_d = dmin
					best_x = x
			await DriveCtx.click(ctx, cv.get_screen_transform() * Vector2(best_x, cv.size.y * 0.5))
	await ctx.wait(1.0)
	_check(ctx, "the ladder is at L1", _level() == 1, "level %d" % _level())
	app.tl_set_year(4410, true)
	await ctx.wait(0.8)
	cv = _canvas()
	var mk: Array = (cv.marks as Array).map(func(m): return (m as Dictionary)["item"])
	_check(ctx, "L1: imported points are marks", mk.any(func(i): return String(i.get("source", "")) == "Imported" and not i.has("end_year") and String(i.get("ev_kind", "")) != "period"), str(mk.size()))
	_check(ctx, "L1: imported ranges are marks", mk.any(func(i): return String(i.get("source", "")) == "Imported" and i.has("end_year")), str(mk.size()))
	await _cap(ctx, "L1", _ladder())

	# (10) R11: Filter opens its menus under the head, above the lanes
	if not phone:
		var fb: Button = _ladder().find_child("FilterToggle", true, false)
		await _click_ctl(ctx, fb)
		await ctx.wait(0.6)
		var fl: Control = _ladder().find_child("LadderFilters", true, false)
		var fr := DriveCtx.rect_of(fl)
		var br := DriveCtx.rect_of(fb)
		var cr := DriveCtx.rect_of(_canvas())
		ctx.log("METRIC filter button %s bar %s lanes %s" % [str(br), str(fr), str(cr)])
		_check(ctx, "R11: the filter bar opens", fl.is_visible_in_tree())
		_check(ctx, "R11: right under the Filter button (within 12 px)", fr.position.y >= br.end.y - 1.0 and fr.position.y - br.end.y <= 12.0, "%.0f px below it" % (fr.position.y - br.end.y))
		_check(ctx, "R11: above the lanes", fr.end.y <= cr.position.y + 1.0, "bar ends %.0f, lanes start %.0f" % [fr.end.y, cr.position.y])
		await _cap(ctx, "L1_filter", _ladder())
		await _click_ctl(ctx, _ladder().find_child("FilterToggle", true, false))
		await ctx.wait(0.4)

	# (11) L2: R2 marks, R3 the bar's one height
	await _click_ctl(ctx, _ladder().find_child("AllEvents", true, false))
	await ctx.wait(1.2)
	_check(ctx, "L2 is open", _level() == 2, "level %d" % _level())
	var table: Tree = app.find_child("LadderTable", true, false)
	var rows := 0
	var iconless := 0
	var glyphed := 0
	var by_shape := {}
	var it := table.get_root().get_first_child() if table != null and table.get_root() != null else null
	while it != null:
		rows += 1
		var ic := it.get_icon(1)
		if ic == null:
			iconless += 1
		if GLYPHS.any(func(g): return it.get_text(1).begins_with(g)):
			glyphed += 1
		var d: Dictionary = it.get_metadata(0)
		if ic != null:
			var o := ChronosLanesO.origin_of(d)
			by_shape["%s/%s" % [o, "range" if d.has("end_year") else "point"]] = ic
		it = it.get_next()
	_check(ctx, "R2: every L2 row draws a mark", rows > 20 and iconless == 0, "%d rows, %d without" % [rows, iconless])
	_check(ctx, "R2: no row starts with a font glyph", glyphed == 0, str(glyphed))
	var gen_pt: Texture2D = by_shape.get("gen/point")
	var imp_pt: Texture2D = by_shape.get("imported/point")
	var imp_rg: Texture2D = by_shape.get("imported/range")
	_check(ctx, "R2: a world event's point is a filled disc (opaque centre)", gen_pt != null and gen_pt.get_image().get_pixel(gen_pt.get_width() / 2, gen_pt.get_height() / 2).a > 0.9)
	_check(ctx, "R2: an imported point is hollow (clear centre), as the lanes' diamond", imp_pt != null and imp_pt.get_image().get_pixel(imp_pt.get_width() / 2, imp_pt.get_height() / 2).a < 0.1)
	_check(ctx, "R2: an imported range is a pill twice as wide as tall", imp_rg != null and imp_rg.get_width() == 2 * imp_rg.get_height())
	if form == "desktop":
		var sr := DriveCtx.rect_of(app.find_child("LadderSearch", true, false) as Control)
		var kr := DriveCtx.rect_of(app.find_child("Menu_Kind", true, false) as Control)
		_check(ctx, "R3: the search field is the pills' height (within 2 px)", absf(sr.size.y - kr.size.y) <= 2.0, "search %.0f, Kind %.0f" % [sr.size.y, kr.size.y])
	await _cap(ctx, "L2", table)

	# (12) L3: R4 mono, plain ink; R6 Close clear of the text
	var ob: Button = app.find_child("OpenAsDocument", true, false)
	if ob == null:
		_check(ctx, "the L2 bar offers Open as document", false)
	else:
		await _click_ctl(ctx, ob)
		await ctx.wait(2.0)
		var vw = app.vault_window
		var ed: Node = vw.find_child("VaultMarkdownEditor", true, false) if vw != null else null
		_check(ctx, "the vault editor opened the read-only document", ed != null and bool(ed.read_only))
		if ed != null:
			var te: TextEdit = ed.text_edit
			_check(ctx, "R4: the document is in the mono face", te.get_theme_font("font") == DccTheme.mono())
			var line := -1
			for i in te.get_line_count():
				if te.get_line(i).contains("DEFAULTVIEW"):
					line = i
					break
			var hl = te.syntax_highlighter
			var cols: Dictionary = hl.get_line_syntax_highlighting(line) if line >= 0 else {}
			var c0: Color = (cols.get(0, {}) as Dictionary).get("color", Color(0, 0, 0, 0))
			_check(ctx, "R4: a Chronos line is in the body's ink, not the code colour", line >= 0 and c0.is_equal_approx(hl.color_of(0)) and not c0.is_equal_approx(hl.color_of(4)), "line %d colour %s" % [line, str(c0)])
			var ok_btn: Button = (vw as AcceptDialog).get_ok_button()
			var orr := DriveCtx.rect_of(ok_btn)
			var ter := DriveCtx.rect_of(te)
			ctx.log("METRIC vault close %s text %s window %s" % [str(orr), str(ter), str(Rect2(Vector2((vw as Window).position), Vector2((vw as Window).size)))])
			# the text on screen is the part of the editor the window's page scroll shows (the page scrolls on the phone)
			var vsc: Variant = vw.get("_scroll")
			var shown := ter.intersection(DriveCtx.rect_of(vsc as Control)) if vsc is Control else ter
			ctx.log("METRIC vault page %s content %s bar %s" % [str(DriveCtx.rect_of(vsc as Control)) if vsc is Control else "-", str(DriveCtx.rect_of(vw.get_child(0) as Control)), str(DriveCtx.rect_of(ok_btn.get_parent() as Control))])
			_check(ctx, "R6: Close does not lie over the document's text", not orr.intersects(shown), "close %s, text on screen %s" % [str(orr), str(shown)])
			await _cap(ctx, "L3", vw.get_child(0) if vw.get_child_count() > 0 else null)
			vw.hide()
			await ctx.wait(0.5)
	ctx.log("RESULT %s tlr: %d checks, %d failed" % [form, _checks, _fails])
	if _fails > 0:
		ctx.error("%d checks failed" % _fails)
