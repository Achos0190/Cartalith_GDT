extends "res://tools/sixt_fix_drive.gd"
## **The three cosmetic faults of the 6T pass of 2026-12-15** (`OUTSTANDING_WORK.md` "Found on the 6T 2026-12-15" item 5 and "Found
## on the 6T 2026-12-14" item 5), through the real shell, one phase per run (`COS_PHASE`):
##   pill    the vault window's "All linked notes" entry for a note whose vault is not connected here (`device-6t-2026-12-15/
##           p05_disconnected.jpg`: three lines inside a one-line pill). The wrap is measured by shaping the button's own text
##           with its own font at its own width (`TextParagraph`), not read from the code that builds the text: at most two lines.
##   height  the phone MAP sheet in 2D ends on a bare "3D HEIGHT" heading (`g02_mapsheet_bottom.jpg`): no visible label of the
##           sheet's body says "3D height" in 2D, and the heading IS there in 3D (the positive control).
##   margin  the raised hold card's rows start 4 dp from the left edge (14 dp item 5): the first lit pixel of a row's text sits
##           within 2 dp of the first lit pixel of the card's own title, read from the framebuffer, not from a margin constant.
## Run, per form: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell phone_393 res://tools/cosmetics_1215_drive.gd
## --dll DLL --out DIR --root C:/cw/<own scratch> --fresh` with COS_PHASE set (or `vp_drive.py` for 1080 x 2340 at density 2.8125).
## Desktop and tablet: `pill` shows the sentence form (unchanged, no wrap check); the others have no phone chrome. Env DRIVE_SHOTS for frames.

const VAULT_P := "C:/cw/lg15_vault"


func _lines(b: Button) -> int:
	var tp := TextParagraph.new()
	tp.width = maxf(8.0, b.size.x - 16.0)
	tp.add_string(b.text, b.get_theme_font("font"), b.get_theme_font_size("font_size"))
	return tp.get_line_count()


func _phase_pill(ctx) -> void:
	_rm_tree(VAULT_P)
	_vw("Nyma'elilyhollow.md", "# Nyma'elilyhollow\n", VAULT_P)
	await _generate(ctx)
	var sets: Array = bridge.settlements()
	_check(ctx, "the world has settlements", sets.size() > 0)
	if sets.is_empty():
		return
	var s: Dictionary = sets[0]
	_check(ctx, "the vault connects", bool(bridge.vault_connect(VAULT_P, "Scratch vault").get("ok", false)))
	var at: Dictionary = bridge.vault_attach("settlement", int(s.get("id", 0)), String(s.get("name", "Nyma'elilyhollow")), "Nyma'elilyhollow.md", "")
	_check(ctx, "the note attaches to a settlement", bool(at.get("ok", false)), str(at))
	bridge.vault_disconnect()
	app.open_vault_overview()
	await ctx.wait(1.5)
	var pill: Button = null
	for b in app.vault_window.find_children("*", "Button", true, false):
		if (b as Button).is_visible_in_tree() and (b as Button).text.to_lower().contains("nyma'elilyhollow.md"):   # `DccWidgets.action` upper-cases a button's text
			pill = b
	_check(ctx, "the All linked notes entry for the unconnected note is listed", pill != null)
	if pill == null:
		var seen := PackedStringArray()
		for b in app.vault_window.find_children("*", "Button", true, false):
			if (b as Button).is_visible_in_tree():
				seen.append((b as Button).text.replace("\n", " / ").left(60))
		ctx.log("METRIC visible buttons in the vault window: %s; links %s" % [str(seen), str(bridge.vault_all_links())])
		return
	await _reveal(ctx, pill)
	var n := _lines(pill)
	ctx.log("METRIC pill text %s; %d lines at width %.0f" % [str(pill.text), n, pill.size.x])
	if app.is_phone():
		_check(ctx, "the entry wraps to at most two lines on the phone", n <= 2, str(n))
	_check(ctx, "the entry still names the note's path and the entity", pill.text.to_lower().contains("nyma'elilyhollow.md") and pill.text.to_lower().contains("settlement"), pill.text)
	var lead := pill.text.substr(0, 1)
	_check(ctx, "the entry still says the status (a leading glyph on the phone, the words elsewhere)", (app.is_phone() and lead != "" and lead.to_upper() == lead.to_lower() and pill.tooltip_text != "") or (not app.is_phone() and pill.text.to_lower().contains("(")), pill.text)
	await _cap(ctx, "pill", pill)


func _phase_height(ctx) -> void:
	await _generate(ctx)
	if not app.is_phone():
		ctx.log("METRIC no phone MAP sheet on this form")
		return
	var mapb: Button = app._phone_tab_cells["map"]["button"]
	await _touch(ctx, DriveCtx.rect_of(mapb).get_center(), DriveCtx.rect_of(mapb).get_center(), 0, 0.05)
	await ctx.wait(1.0)
	app.set_phone_detent("full")
	await ctx.wait(1.0)
	var vp = app.viewport
	_check(ctx, "2D is showing", not vp.is_3d())
	var head2d := _height_headings()
	ctx.log("METRIC 2D: visible '3D height' headings %d" % head2d)
	_check(ctx, "2D: no '3D height' heading is visible on the MAP sheet", head2d == 0, str(head2d))
	app._phone_map_body.scroll_vertical = 1000000   # the sheet's foot is what the 6T showed ending on a bare heading
	await ctx.wait(0.5)
	await _cap(ctx, "map_2d_foot")
	vp.set_3d(true)
	await ctx.wait(3.0)
	var head3d := _height_headings()
	ctx.log("METRIC 3D: visible '3D height' headings %d" % head3d)
	_check(ctx, "3D: the '3D height' heading is visible (positive control)", head3d == 1, str(head3d))
	app._phone_map_body.scroll_vertical = 1000000
	await ctx.wait(0.5)
	await _cap(ctx, "map_3d_foot")
	vp.set_3d(false)
	await ctx.wait(2.0)
	_check(ctx, "back in 2D: the heading is hidden again", _height_headings() == 0, str(_height_headings()))


func _height_headings() -> int:
	var n := 0
	for l in app._phone_map_body.find_children("*", "Label", true, false):
		if (l as Label).is_visible_in_tree() and (l as Label).text.to_lower().contains("3d height"):
			n += 1
	return n


## The leftmost x in `[x0, x1)` of the rows `[y0, y1)` whose pixel differs from `bg` by more than `tol` (per channel sum), or -1.
func _first_lit(img: Image, x0: int, x1: int, y0: int, y1: int, bg: Color, tol: float) -> int:
	for x in range(maxi(0, x0), mini(img.get_width(), x1)):
		for y in range(maxi(0, y0), mini(img.get_height(), y1)):
			var c := img.get_pixel(x, y)
			if absf(c.r - bg.r) + absf(c.g - bg.g) + absf(c.b - bg.b) > tol:
				return x
	return -1


func _phase_margin(ctx) -> void:
	await _generate(ctx)
	if not app.is_phone():
		ctx.log("METRIC no phone hold card on this form")
		return
	app.select_domain("cartography")
	await ctx.wait(1.0)
	var c: Dictionary = app.viewport.grid_at_view_centre()
	bridge.label_create(float(c["gx"]), float(c["gy"]), "Testmark")
	app.viewport.refresh_annotations()
	await ctx.wait(1.0)
	var at := DriveCtx.rect_of(app.viewport).get_center()
	await _touch(ctx, at, at, 1, 0.9)
	await ctx.wait(0.5)
	var pm = app._phone_menu
	var title: Label = pm.get("_peek_title")
	var hp := DriveCtx.rect_of(title).get_center()
	await _touch(ctx, hp, hp - Vector2(0, 0.4 * _vh()), 16)
	_check(ctx, "the card is raised", String(pm.peek_detent()) == "half", String(pm.peek_detent()))
	await ctx.wait(0.8)
	var img: Image = app.get_viewport().get_texture().get_image()
	var tr := DriveCtx.rect_of(title)
	var bgc := img.get_pixel(int(tr.end.x) - 2, int(tr.position.y + tr.size.y / 2.0))   # the sheet's own fill beside the title
	var tx := _first_lit(img, 0, int(tr.end.x), int(tr.position.y), int(tr.end.y), bgc, 0.5)
	_check(ctx, "the card's title has lit pixels (positive control)", tx >= 0, str(tx))
	var worst := 0.0
	var rows := 0
	var scroll_r := DriveCtx.rect_of(pm.get("_peek_full_scroll") as Control)
	for wrap in pm.get("_peek_full_col").get_children():
		for b in wrap.get_children():
			if not (b is Button) or not (b as Button).is_visible_in_tree() or (b as Button).disabled:
				continue   # a disabled row's text is dim by design: its first lit pixel is not the text's
			var r := DriveCtx.rect_of(b as Control)
			if not scroll_r.encloses(r):
				continue   # a row cut by the scroller's edge is not fully drawn
			rows += 1
			var rx := _first_lit(img, int(r.position.x), int(r.position.x + r.size.x / 2.0), int(r.position.y) + 2, int(r.end.y) - 2, bgc, 0.5)
			var d := absf(float(rx - tx))
			worst = maxf(worst, d)
			ctx.log("METRIC row '%s': first lit x %d, title %d, difference %.0f px" % [(b as Button).text.left(24), rx, tx, d])
			_check(ctx, "row '%s' has lit pixels" % (b as Button).text.left(16), rx >= 0)
	_check(ctx, "at least three rows were read", rows >= 3, str(rows))
	var allow := 2.0 * _k + 1.0   # 2 dp plus a pixel for the two glyphs' own side bearings
	_check(ctx, "every row's text starts within 2 dp of the title's", worst <= allow, "worst %.0f px, allowed %.1f" % [worst, allow])
	await _cap(ctx, "card_raised")


func run(ctx) -> void:
	_ctx_ref = ctx
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var phone: bool = app.is_phone()
	_k = app.phone_scale() if phone else 1.0
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	var phase := OS.get_environment("COS_PHASE")
	tag = "cos_%s_%s" % [OS.get_environment("SIX_TAG") if OS.get_environment("SIX_TAG") != "" else "run", phase]
	ctx.log("form: %s, canvas %s, unit %.3f, phase %s" % [form, str(ctx_root_size()), _k, phase])
	await _past_welcome(ctx)
	match phase:
		"pill": await _phase_pill(ctx)
		"height": await _phase_height(ctx)
		"margin": await _phase_margin(ctx)
		_: ctx.error("FAIL COS_PHASE must be pill, height or margin")
	ctx.log("checks %d, fails %d" % [_checks, _fails])
	if _fails > 0:
		ctx.error("FAIL %d of %d checks" % [_fails, _checks])
