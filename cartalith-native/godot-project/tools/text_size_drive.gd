extends RefCounted
## Preferences ▸ Text size (owner request 2026-12-07), driven through the REAL shell with real input on one form per launch.
## Run: `fennara_drive.py GODOT --shell <form> res://tools/text_size_drive.gd --dll … --out …` against a scratch config whose
## `[text_size]` is unset (100 %). What it does, in order, and what turns it red ("FAIL" lines, exit 1):
##   1. starts a small world, takes a CENSUS of every visible text control's font size and a frame of the Preferences menu,
##      a dock, a dialog (Help ▸ Credits; on the phone Help ▸ Keyboard reference) and, on the phone, the MENU sheet, all at 100 % (`ts_<form>_100_*`);
##   2. picks Preferences ▸ Text size ▸ 150 % with real key or touch input (the phone through the MENU sheet's rows);
##   3. FAIL unless the stored setting reads back 1.5 from the settings FILE (not from `DccSettings`'s cache), at least 95 %
##      of the controls present in both censuses grew to round(before x 1.5) +- 1, and no control's size SHRANK;
##   4. the same four frames at 150 % (`ts_<form>_150_*`), and a SQUEEZE scan (a visible control whose drawn size is under its
##      own content minimum, i.e. its text is cut) at each size: FAIL on any squeeze at 150 % that 100 % did not have;
##   5. picks 100 % again: FAIL unless the census equals the first one exactly (the identity: nothing left scaled).
## The mutant that must turn it red: `DccShell.apply_text_size` returning at once (a setting stored but not applied); run by
## `tools/text_size_mutant.py`. Never writes a world; the scratch config holds the only setting it changes.

const TS_SIZES := 1.5            ## the size picked, a literal (not `DccSettings.TEXT_SIZES`' own entry read back)
const MIN_SHARE := 0.95          ## share of common controls that must scale, a labelled judgement (late-set overrides are rare)
const CFG := "CARTALITH_CONFIG_PATH"

var _ctx
var _app: Node
var _vp: Viewport
var _form := ""
var _fails := 0
var _n := 0
var _scr := Vector2.ZERO
var _census_nodes := {}   ## key -> control of the last `_census()` (debug logging of odd ones)
var _popup_fs := {}   ## frame-set tag -> the Preferences popup's font size while it was OPEN


func _l(s: String) -> void:
	_ctx.log("TS|%s" % s)


func _check(what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	_ctx.log("%s  TS|%s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _find(t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(_ctx, t):
		if str(e["text"]).strip_edges() == t:
			return e
	return {}


func _c(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


func _touch_at(p: Vector2) -> void:
	for down in [true, false]:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = down
		t.position = p
		_vp.push_input(t)
		var m := InputEventMouseButton.new()
		m.device = InputEvent.DEVICE_ID_EMULATION
		m.button_index = MOUSE_BUTTON_LEFT
		m.pressed = down
		m.position = p
		m.global_position = p
		m.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
		_vp.push_input(m)
		if down:
			await _app.get_tree().create_timer(0.08).timeout
		await _frames(3)


func _press(p: Vector2) -> void:
	if DccTheme.is_touch():
		await _touch_at(p)
	else:
		await DriveCtx.click(_ctx, p)
	await _ctx.wait(0.4)


func _shot(tag: String) -> void:
	await _frames(4)
	await _ctx.wait(0.25)
	_n += 1
	await _ctx.capture("ts_%s_%02d_%s" % [_form, _n, tag], 4000)


func _close_all() -> void:
	for _i in 3:
		await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
		await _ctx.wait(0.12)
	for n in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
		if (n as PopupMenu).visible:
			(n as PopupMenu).hide()
	var pm = _app.get("_phone_menu")
	if pm != null and pm.is_open():
		pm.close()
	for w in _app.get_tree().root.find_children("*", "Window", true, false):
		if (w as Window).visible and not (w is PopupMenu) and w != _app.get_window():
			(w as Window).hide()
	await _ctx.wait(0.3)


## "class|text|n" -> font size of every visible text control (Label, Button, LineEdit, RichTextLabel) and of every popup, n
## being the occurrence among identical class|text keys in tree order. Keyed by what the control SAYS, not by its path: a text
## size that crosses the tablet's whole-bar line remounts the composition, and auto-named paths do not survive that.
func _census() -> Dictionary:
	var d := {}
	var seen := {}
	for n in _app.get_tree().root.find_children("*", "Control", true, false):
		var c := n as Control
		if not (c is Label or c is BaseButton or c is LineEdit or c is RichTextLabel) or not c.is_visible_in_tree():
			continue
		var key := "normal_font_size" if c is RichTextLabel else "font_size"
		if str(c.get("text")).strip_edges() == "":
			continue   ## an empty label has no identity to match across a remount
		var base := "%s|%s" % [c.get_class(), str(c.get("text")).replace("
", "/").substr(0, 40)]
		var idx: int = int(seen.get(base, 0))
		seen[base] = idx + 1
		d["%s|%d" % [base, idx]] = c.get_theme_font_size(key)
		_census_nodes["%s|%d" % [base, idx]] = c
	## Popups are Windows, shown or not: the menus' rows are drawn at the popup's own size.
	for n in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
		var p := n as PopupMenu
		var first := ""
		for i in p.item_count:
			if p.get_item_text(i) != "":
				first = p.get_item_text(i)
				break
		if first == "":
			continue
		var base := "popup|%s" % first.substr(0, 30)
		var idx: int = int(seen.get(base, 0))
		seen[base] = idx + 1
		d["%s|%d" % [base, idx]] = p.get_theme_font_size("font_size")
	return d


## path -> custom minimum width of every visible Label that ellipsises or clips (the dock rows' label columns).
func _census_minx() -> Dictionary:
	var d := {}
	for n in _app.get_tree().root.find_children("*", "Label", true, false):
		var l := n as Label
		if l.has_meta("dcc_text_size_no_column"):
			continue   ## the status hint's width is the shell's own fit, which this check must not grade
		if l.is_visible_in_tree() and l.custom_minimum_size.x > 0.0 and (l.clip_text or l.text_overrun_behavior != TextServer.OVERRUN_NO_TRIMMING):
			d[str(l.get_path())] = l.custom_minimum_size.x
	return d


## Visible controls drawn smaller than their own content minimum on an axis: their text or children are cut.
func _squeeze(tag: String) -> Dictionary:
	var out := {}
	for n in _app.get_tree().root.find_children("*", "Control", true, false):
		var c := n as Control
		if not c.is_visible_in_tree() or not (c is Label or c is BaseButton or c is LineEdit):
			continue
		if c is Label and (c as Label).autowrap_mode != TextServer.AUTOWRAP_OFF:
			continue
		var w := c.get_window()
		if w == null or not w.visible:
			continue
		var r := DriveCtx.rect_of(c)
		if not Rect2(Vector2.ZERO, _scr).intersects(r) or r.size.x < 2.0:
			continue
		## Cut by the window's edge: it starts on screen and ends past it (a row whose content minimum exceeded the window).
		if r.position.x < _scr.x - 1.0 and r.end.x > _scr.x + 1.0 and w == _app.get_window():
			out["edge:" + str(c.get_path())] = "EDGE %s '%s' %s screen %s" % [c.get_class(), str(c.get("text")).replace("
", "/").substr(0, 40), str(r), str(_scr)]
		var m := c.get_combined_minimum_size()
		if c.size.x + 1.0 < m.x or c.size.y + 1.0 < m.y:
			out[str(c.get_path())] = "%s '%s' size %s min %s" % [c.get_class(), str(c.get("text")).replace("\n", "/").substr(0, 40), str(c.size), str(m)]
	_l("SQUEEZE|%s|%d" % [tag, out.size()])
	return out


func _stored_from_file() -> float:
	var cf := ConfigFile.new()
	if cf.load(OS.get_environment(CFG)) != OK:
		return -1.0
	return float(cf.get_value("text_size", "scale", 1.0))


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_scr = _vp.get_visible_rect().size
	_form = OS.get_environment("TS_FORM")
	if _form == "":
		_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_l("FORM|%s canvas=%s phone=%s tablet=%s" % [_form, str(_scr), str(DccTheme.is_phone()), str(DccTheme.is_tablet())])
	await _start_world()
	await _close_all()
	var base_census := _census()
	var base_minx := _census_minx()
	var sq100 := {}
	sq100.merge(_squeeze("base100"))
	await _frames_set("100")
	sq100.merge(_squeeze("open100"))
	_check("stored size starts at 100 %", is_equal_approx(_stored_from_file(), 1.0) or _stored_from_file() < 0.0)

	await _close_all()
	_check("picked Preferences > Text size > 150 %", await _pick("150 %"))
	await _ctx.wait(0.8)
	_check("the settings FILE now holds 1.5", is_equal_approx(_stored_from_file(), TS_SIZES), str(_stored_from_file()))
	await _close_all()
	await _ctx.wait(0.5)
	var after := _census()
	var after_minx := _census_minx()
	var grown := 0
	var common_minx := 0
	for k in base_minx:
		if after_minx.has(k):
			common_minx += 1
			if float(after_minx[k]) >= float(base_minx[k]) * 1.4:
				grown += 1
			else:
				_l("MINX_ODD|%s %.0f->%.0f" % [k.substr(maxi(0, k.length() - 70)), base_minx[k], after_minx[k]])
	_l("MINX|common=%d grown=%d" % [common_minx, grown])
	_check("fixed-width ellipsising labels (dock label columns) grew with the text", common_minx == 0 or float(grown) / float(common_minx) >= MIN_SHARE,
		"%d of %d" % [grown, common_minx])
	var common := 0
	var scaled := 0
	var shrank := 0
	var odd: Array = []
	for k in base_census:
		if not after.has(k):
			continue
		common += 1
		var b: int = base_census[k]
		var a: int = after[k]
		if absi(a - int(round(b * TS_SIZES))) <= 1:
			scaled += 1
		else:
			odd.append("%s %d->%d" % [k.substr(0, 80), b, a])
			var on = _census_nodes.get(k)
			if on != null and is_instance_valid(on):
				odd.append("   path=%s override=%s meta=%s inside=%s" % [str(on.get_path()).substr(maxi(0, str(on.get_path()).length() - 90)), str(on.has_theme_font_size_override("font_size")), str(on.get_meta("dcc_text_size", {})), str(on.is_visible_in_tree())])
		if a < b:
			shrank += 1
	_l("CENSUS|common=%d scaled=%d shrank=%d" % [common, scaled, shrank])
	for o in odd.slice(0, 12):
		_l("CENSUS_ODD|%s" % o)
	_check("at least 100 controls are in both censuses", common >= 100, str(common))
	_check("at least %d %% of them grew to 1.5x +-1" % int(MIN_SHARE * 100.0), common > 0 and float(scaled) / float(common) >= MIN_SHARE,
		"%d of %d" % [scaled, common])
	_check("no control's font shrank", shrank == 0, str(shrank))
	var sq150 := {}
	sq150.merge(_squeeze("base150"))
	await _frames_set("150")
	sq150.merge(_squeeze("open150"))
	if not DccTheme.is_phone():
		_check("an OPEN Preferences popup draws its rows at 1.5x", float(_popup_fs.get("150", 0)) >= 1.4 * float(_popup_fs.get("100", 99)),
			"%s -> %s" % [str(_popup_fs.get("100")), str(_popup_fs.get("150"))])
	var fresh: Array = []
	for k in sq150:
		if not sq100.has(k):
			fresh.append(sq150[k])
	for f in fresh.slice(0, 25):
		_l("SQUEEZE_NEW|%s" % f)
	_check("no control is squeezed at 150 % that was not at 100 %", fresh.is_empty(), "%d new" % fresh.size())

	await _close_all()
	_check("picked Preferences > Text size > 100 %", await _pick("100 %"))
	await _ctx.wait(0.8)
	await _close_all()
	await _ctx.wait(0.5)
	var back := _census()
	var back_minx := _census_minx()
	var diff := 0
	for k in base_minx:
		if back_minx.has(k) and not is_equal_approx(float(back_minx[k]), float(base_minx[k])):
			diff += 1
			if diff <= 8:
				_l("RESTORE_ODD|minx %s %.0f->%.0f" % [k.substr(maxi(0, k.length() - 60)), base_minx[k], back_minx[k]])
	for k in base_census:
		if back.has(k) and int(back[k]) != int(base_census[k]):
			diff += 1
			if diff <= 8:
				_l("RESTORE_ODD|%s %d->%d" % [k.substr(maxi(0, k.length() - 70)), base_census[k], back[k]])
	_check("back at 100 % every font is exactly what it was", diff == 0, "%d differ" % diff)
	_check("the settings FILE holds 1.0 again", is_equal_approx(_stored_from_file(), 1.0), str(_stored_from_file()))
	_l("DONE fails=%d frames=%d" % [_fails, _n])


## The four frames the owner asked for: a menu, a dock, a dialog, and the phone's MENU sheet.
func _frames_set(tag: String) -> void:
	await _close_all()
	await _shot("%s_base_dock" % tag)
	if DccTheme.is_phone():
		var ok: bool = await _phone_open(["Preferences"])
		_check("[%s] phone MENU > Preferences opens" % tag, ok)
		await _shot("%s_phone_sheet_preferences" % tag)
		await _close_all()
		var ok2: bool = await _phone_open(["Help", "Keyboard reference"])
		_check("[%s] phone MENU > Help > Keyboard reference opens" % tag, ok2)
		await _ctx.wait(0.6)
		await _shot("%s_phone_dialog" % tag)
	else:
		var ok: bool = await _bar_open(["Preferences"])
		_check("[%s] Preferences menu opens" % tag, ok)
		var pp: PopupMenu = null
		for pn in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
			if (pn as PopupMenu).visible and (pp == null or (pn as PopupMenu).item_count > pp.item_count):
				pp = pn   ## the open one (the longest, when a submenu is open beside its parent)
		if pp != null:
			## The popup re-styles itself on every open (`DccWidgets.style_popup`), so the census of hidden popups cannot see it.
			_popup_fs[tag] = pp.get_theme_font_size("font_size")
			_l("POPUPFONT|%s|visible=%s fs=%d override=%s sep=%d meta=%s" % [tag, str(pp.visible), pp.get_theme_font_size("font_size"),
				str(pp.has_theme_font_size_override("font_size")), pp.get_theme_font_size("font_separator_size"), str(pp.get_meta("dcc_text_size", {}))])
		await _shot("%s_menu_preferences" % tag)
		await _close_all()
		## Credits, not the Keyboard reference: the tablet's short bar keeps Help's four rows without the keyboard list.
		var ok2: bool = await _bar_open(["Help", "Credits"], true)
		_check("[%s] Help > Credits opens" % tag, ok2)
		await _ctx.wait(0.6)
		await _shot("%s_dialog" % tag)
	await _close_all()


## A row starting with `label` that is on screen AND clear of the header and the bottom tab bar (a row under the tab bar is in
## the tree and in `dump_ui`, and a touch there hits a tab: measured 2026-12-07, a "Preferences" row at y 775 on a 852 screen).
func _row_clear(label: String) -> bool:
	var e := DriveCtx._row(_ctx, label)
	if e.is_empty():
		return false
	var r: Array = e["rect"]
	return r[1] > 110.0 and r[1] + r[3] < _scr.y - 110.0


## Brings the sheet's row starting with `label` on screen by setting its scroller's offset (navigation set-up, as
## `phscale_audit_drive.gd::_scroll_to_tap` does: a synthetic drag does not reach the sheet's own touch scroller); the row
## is then pressed with a real touch. True when found.
func _scroll_to(label: String) -> bool:
	if _row_clear(label):
		return true
	var pm = _app.get("_phone_menu")
	if pm == null:
		return false
	var sc: ScrollContainer = null
	for s in (pm as Node).find_children("*", "ScrollContainer", true, false):
		if (s as ScrollContainer).is_visible_in_tree():
			sc = s
	if sc == null:
		return false
	var want := label.to_lower()
	sc.scroll_vertical = 0
	await _frames(3)
	for _step in 80:
		for n in sc.find_children("*", "Label", true, false):
			if String((n as Label).text).to_lower().begins_with(want):
				var content := sc.get_child(0) as Control
				var y: float = ((n as Control).get_global_transform() * Vector2.ZERO).y - (content.get_global_transform() * Vector2.ZERO).y
				sc.scroll_vertical = maxi(0, int(y - sc.size.y * 0.3))
				await _frames(6)
				return _row_clear(label)
		## Not built yet (the sheet builds its rows as they come into view): one page further down.
		var before := sc.scroll_vertical
		sc.scroll_vertical = before + int(sc.size.y * 0.8)
		await _frames(4)
		if sc.scroll_vertical == before:
			break
	return false


## Down to the row of `p` that starts with `prefix` (a submenu row; its text carries the current value after it), Enter, and the
## submenu it opens; null when the row is missing or opens nothing.
func _enter_row(p: PopupMenu, prefix: String, command := false) -> PopupMenu:
	var want := -1
	for i in p.item_count:
		if p.get_item_text(i).begins_with(prefix):
			want = i
	if want < 0:
		_l("PICK|no '%s' row in %s" % [prefix, str(range(p.item_count).map(func(i): return p.get_item_text(i)).slice(0, 40))])
		return null
	DriveCtx._motion(_ctx, Vector2(p.position) + Vector2(float(p.size.x) * 0.5, 22.0))   ## Down needs the pointer on the popup
	await _frames(2)
	var guard := p.item_count + 2
	while p.get_focused_item() != want and guard > 0:
		await DriveCtx.tap_key(_ctx, KEY_DOWN)
		guard -= 1
	await DriveCtx.tap_key(_ctx, KEY_ENTER)
	await _frames(4)
	if command:
		return p
	var sub := p.get_item_submenu_node(want)
	return sub if sub != null and sub.visible else null


## Opens `chain` on the bar: a bar menu named `chain[0]` when the bar has one, else the tablet short bar's ☰ overflow with the
## same names one level down. With `command` the last row is a command (it runs); otherwise it is a submenu (left open).
func _bar_open(chain: Array, command := false) -> bool:
	var mb := DriveCtx._menu_button(_ctx, String(chain[0]))
	var steps: Array = chain.slice(1)
	if mb == null:
		mb = DriveCtx._menu_button(_ctx, "☰")
		steps = chain
	if mb == null:
		return false
	await DriveCtx.click(_ctx, DriveCtx.rect_of(mb).get_center())
	await _frames(3)
	var p: PopupMenu = mb.get_popup()
	if not p.visible:
		return false
	for i in steps.size():
		p = await _enter_row(p, String(steps[i]), command and i == steps.size() - 1)
		if p == null:
			return false
	return true


## The phone's MENU tab, then each of `labels` in turn (scrolled into view when below the fold, then pressed with a real
## touch). True when every row was reached. At 150 % the MENU root's later rows (Help) sit below the fold.
func _phone_open(labels: Array) -> bool:
	var tabs := DriveCtx.dump_ui(_ctx, "MENU").filter(func(e): return str(e["text"]) == "MENU")
	if tabs.is_empty():
		return false
	tabs.sort_custom(func(a, b): return a["rect"][1] > b["rect"][1])   # the bottom tab, not the screen title
	await _press(_c(tabs[0]))
	await _ctx.wait(0.6)
	for l in labels:
		if not await _scroll_to(String(l)):
			_l("NAV|phone row '%s' not found" % String(l))
			await _shot("nav_failed_%s" % String(l).replace(" ", "_"))
			return false
		await _press(_c(DriveCtx._row(_ctx, String(l))))
		await _ctx.wait(0.6)
	return true


## Preferences > Text size > `label` with real input; true when the row was reached.
func _pick(label: String) -> bool:
	if DccTheme.is_phone():
		if not await _phone_open(["Preferences", "Application", "Text size"]):
			await _shot("pick_failed_sheet")
			return false
		var row := DriveCtx._row(_ctx, label)
		if row.is_empty():
			return false
		await _press(_c(row))
		return true
	## Ruling JQ item 1: the APPLICATION band (Text size, UI scale, Stylus, Storage locations…) is under Preferences > Application.
	var chain: Array = ["Application", "Text size"]
	var mb := DriveCtx._menu_button(_ctx, "Preferences")
	if mb == null:
		## The tablet's short bar (a text size past the whole-bar line) keeps Preferences under the overflow square.
		mb = DriveCtx._menu_button(_ctx, "☰")
		chain = ["Preferences", "Application", "Text size"]
	if mb == null:
		_l("PICK|no Preferences menu and no ☰ overflow on the bar")
		return false
	await DriveCtx.click(_ctx, DriveCtx.rect_of(mb).get_center())
	await _frames(3)
	var sub: PopupMenu = mb.get_popup()
	for step in chain:
		sub = await _enter_row(sub, String(step))
		if sub == null:
			_l("PICK|row '%s' not reached" % String(step))
			return false
	await _shot("submenu_text_size")
	var idx := -1
	for i in sub.item_count:
		if sub.get_item_text(i) == label:
			idx = i
	if idx < 0:
		_l("PICK|no '%s' row" % label)
		return false
	var guard := sub.item_count + 2
	while sub.get_focused_item() != idx and guard > 0:
		await DriveCtx.tap_key(_ctx, KEY_DOWN)
		guard -= 1
	await DriveCtx.tap_key(_ctx, KEY_ENTER)
	await _frames(4)
	return true


## Set-up only: past the boot screen, then a small world through the bridge (seed 24601), as `menu_visual_drive.gd` does.
func _start_world() -> void:
	for _i in 80:
		if not _find("Continue without a world").is_empty() or not _find("+ NEW WORLD").is_empty():
			break
		await _ctx.wait(0.25)
	var e := _find("Continue without a world")
	if e.is_empty():
		e = _find("+ NEW WORLD")
	if not e.is_empty():
		for _try in 4:
			await _press(_c(e))
			await _ctx.wait(0.8)
			if _find(String(e["text"]).strip_edges()).is_empty():
				break
		if DccTheme.is_phone():
			var c := _find("CANCEL")
			if not c.is_empty():
				await _press(_c(c))
	await _ctx.wait(1.0)
	var bridge = _app.bridge
	bridge.generate({"seed": 24601, "width_km": 800.0, "grid_w": 512, "grid_h": 328, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await _ctx.wait(0.5)
	while (bool(bridge.generating) or bridge.settlements().size() == 0) and Time.get_ticks_msec() - t0 < 300000:
		await _ctx.wait(0.5)
	await _ctx.wait(3.0)
	_l("WORLD|up=%s settlements=%d" % [str(bridge.has_world), bridge.settlements().size()])
