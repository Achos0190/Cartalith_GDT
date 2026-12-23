extends RefCounted
## The small UI defects the 2026-12-12 device passes found (`cartalith-native/docs/evidence/device-6t-2026-12-12/README.md`,
## `device-pad-2026-12-12/README.md` "Second pass"), each checked through the REAL windowed shell with real clicks and keys.
## Run once per form (desktop 1600 x 900, tablet 1700 x 1000, phone 393 x 852):
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone_393 res://tools/ui_defects_1212_drive.gd
##       --dll DLL --out DIR --root C:/cw/<scratch> --timeout 900 --fresh
## Environment: UID_FIXTURE (required) = a pre-Ruling-JF save (`crates/cartalith-godot/tests/fixtures/
## project_384cap_512x328_2026-09-28.zip`); it is COPIED into the scratch user folder and the copy is opened, so the fixture
## is never written. DRIVE_SHOTS (optional) = folder for full-size frames.
## What it protects (each check prints `ok` or `FAIL`; the launcher exits 1 on any FAIL):
##   D6 Recent worlds: choosing a row whose file is gone removes that row (and says so), it does not try to open it.
##   D4 the older-rules card sits below the top bar's title, never over it.
##   D3 "New <role> label": the field's placeholder names the role ("Settlement name", not "Region name"); on the phone
##      the Create button sits under the field in the top half of the screen, where no keyboard reaches.
##   D1 New World: REGION after WORLD puts the reference region frame back (2048 columns -> 1311 rows, the 6T's run 1),
##      and Reset generation parameters puts the size back to the default (800 km, 14 plates).
##   D5 the Map width popup draws no near-black band round its panel (phone).
##   D8 the Pipeline status rows 09 and 10 keep their state on at most two lines; the gap note is still on screen.
##   D2 (phone) the Generate dock's seed is a field that takes a typed seed into the next Generate.
##   D7 Preferences > Quick bar: the selected row's text clears WCAG AA 4.5:1 against its band after a palette switch.
## Set-up that is not under test and is done by call, said where it happens: remembering a missing path, opening the
## fixture through `open_project_busy` (as `bank_offer_drive.gd`), opening the label prompt at a cell, hiding the New World
## dialog between legs, and setting its grid to 512 columns so a debug-build generate stays short.

var _ctx
var _app: Node
var _bridge
var _vp: Viewport
var _form := ""
var _fails := 0
var _checks := 0


func _check(what: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	if not cond:
		_fails += 1
	_ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _shot(name: String) -> void:
	await _frames(6)
	await DriveCtx.shot(_ctx, "%s_%s" % [_form, name])


func _find(t: String, cls: String = "") -> Dictionary:
	for e in DriveCtx.dump_ui(_ctx, t):
		if cls == "" or str(e["class"]).contains(cls):
			return e
	return {}


func _wait_for(pred: Callable, secs := 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		for e in DriveCtx.dump_ui(_ctx):
			if pred.call(e):
				return e
		await _ctx.wait(0.25)
	return {}


func _centre(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


func _click_entry(e: Dictionary) -> void:
	await DriveCtx.click(_ctx, _centre(e))


func _click_ctrl(c: Control) -> void:
	await DriveCtx.click(_ctx, DriveCtx.rect_of(c).get_center())


## Presses the go-ahead of any confirm a step raised: a `ConfirmationDialog` ("Regenerate this world?") by its OK, and the
## shell's own unsaved-changes card by its "Discard and ..." button. Real clicks. Returns whether it pressed anything.
func _confirm_any() -> bool:
	for d in _app.get_tree().root.find_children("*", "ConfirmationDialog", true, false):
		var cd := d as ConfirmationDialog
		if cd.visible:
			_ctx.log("confirming '%s'" % cd.title)
			await _click_ctrl(cd.get_ok_button())
			await _ctx.wait(0.5)
			return true
	for e in DriveCtx.dump_ui(_ctx):
		if str(e["class"]).contains("Button") and e["enabled"] and str(e["text"]).strip_edges().to_lower().begins_with("discard and"):
			_ctx.log("pressing '%s'" % str(e["text"]).strip_edges())
			await _click_entry(e)
			await _ctx.wait(0.5)
			return true
	return false


## Waits for a generate a click asked for: it must start (a confirm in the way is pressed), then finish.
func _wait_world(secs := 300.0) -> bool:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	var started := false
	while Time.get_ticks_msec() < end:
		if _bridge.generating:
			started = true
		elif started and not (_app.busy_overlay != null and _app.busy_overlay.visible):
			await _ctx.wait(2.0)
			return _bridge.has_world
		else:
			await _confirm_any()
		await _ctx.wait(0.5)
	_ctx.log("wait_world: started=%s generating=%s" % [str(started), str(_bridge.generating)])
	return false


func _past_welcome() -> void:
	if _form == "phone":
		var nw := await _wait_for(func(e): return str(e["text"]) == "+ NEW WORLD")
		_check("boot: the worlds list shows + NEW WORLD", not nw.is_empty())
		await _click_entry(nw)
		var cancel := await _wait_for(func(e): return str(e["text"]) == "CANCEL")
		await _click_entry(cancel)
		await _ctx.wait(1.0)
		return
	var cont := await _wait_for(func(e): return str(e["text"]) == "Continue without a world")
	_check("boot: the welcome shows Continue without a world", not cont.is_empty())
	await _click_entry(cont)
	await _ctx.wait(0.6)


# ---- D6 Recent worlds -------------------------------------------------------------------------------------------------

func _leg_recent() -> void:
	var gone := OS.get_user_data_dir().path_join("Worlds/t15_483920.zip")
	DccSettings.remember_project(gone)   # set-up: a remembered save that is no longer on disk, as on the 6T
	_check("D6 set-up: the missing save is listed", DccSettings.recent_projects().has(gone))
	var picked := false
	if _form == "phone":
		picked = await DriveCtx.menu_open(_ctx, "File", "Recent worlds")
		await _shot("d6_recent_list")
		var row := DriveCtx._row(_ctx, "t15_483920")
		_check("D6 the phone's Recent worlds shows the missing row", not row.is_empty())
		if not row.is_empty():
			await _click_entry(row)
			picked = true
	else:
		var ok: bool = await DriveCtx.menu_open(_ctx, "File", "Recent worlds")
		await _frames(6)
		var sub: PopupMenu = null
		for p in _app.find_children("RecentWorlds", "PopupMenu", true, false):
			if (p as PopupMenu).visible:
				sub = p
		_check("D6 File > Recent worlds opens its list", ok and sub != null)
		if sub != null:
			var label := sub.get_item_text(0)
			_check("D6 the missing row says so", label.ends_with("— file not found"), label)
			await _shot("d6_recent_list")
			picked = await DriveCtx.click_popup_item(_ctx, sub, "t15_483920")
	await _ctx.wait(1.5)
	await _shot("d6_after_pick")
	_check("D6 choosing the missing row removes it from Recent worlds", picked and not DccSettings.recent_projects().has(gone),
		str(DccSettings.recent_projects()))
	_check("D6 and no world was opened from it", not _bridge.has_world)
	if _app.get("_phone_menu") != null and _app._phone_menu.has_method("close") and _app._phone_menu.is_open():
		_app._phone_menu.close()
		await _ctx.wait(0.5)


# ---- D4 the older-rules card -----------------------------------------------------------------------------------------

func _leg_offer() -> void:
	var src := OS.get_environment("UID_FIXTURE")
	var copy := OS.get_user_data_dir().path_join("uid_old_%s.zip" % _form)
	_check("D4 set-up: the old save is copied", src != "" and DirAccess.copy_absolute(src, copy) == OK, src)
	var opened: bool = await _app.open_project_busy(copy)   # set-up, as bank_offer_drive.gd
	await _ctx.wait(2.0)
	if _app.get("open_project_dialog") != null and _app.open_project_dialog:
		_app.open_project_dialog.hide()
	_check("D4 set-up: the old save opens", opened and _bridge.has_world)
	var card := _app.get_node_or_null("BankSitesOffer") as Control
	_check("D4 the older-rules card is shown", card != null and card.visible)
	if card == null:
		return
	await _frames(10)
	await _shot("d4_offer")
	var cr := DriveCtx.rect_of(card)
	# the top bar's own title: the topmost "CARTALITH" text on screen that is not inside the card
	var title := {}
	for e in DriveCtx.dump_ui(_ctx, "CARTALITH"):
		if str(e["text"]).strip_edges().to_upper() == "CARTALITH" and (title.is_empty() or e["rect"][1] < title["rect"][1]):
			title = e
	_check("D4 the top bar's title is on screen", not title.is_empty())
	if not title.is_empty():
		var tb: float = title["rect"][1] + title["rect"][3]
		_check("D4 the card starts below the top bar's title", cr.position.y >= tb, "card top %.0f, title bottom %.0f" % [cr.position.y, tb])
	if _form == "phone":
		var top: float = float(_app.phone_content_insets()["top"])
		_check("D4 phone: the card clears the reserved top chrome", cr.position.y >= top, "card top %.0f, reserve %.0f" % [cr.position.y, top])
	var no := _find("Keep as it is", "Button")
	if not no.is_empty():
		await _click_entry(no)
		await _ctx.wait(0.6)
	_check("D4 Keep as it is closes the card", _app.get_node_or_null("BankSitesOffer") == null or not (_app.get_node("BankSitesOffer") as Control).visible)


# ---- D3 the new label prompt -----------------------------------------------------------------------------------------

func _leg_label() -> void:
	var carto = null
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CartographyWorkspace":
			carto = w
	_check("D3 set-up: the CARTO workspace exists", carto != null)
	if carto == null:
		return
	var n0: int = _bridge.label_list().size()
	carto._prompt_label_name(40.0, 40.0)   # set-up: the Label tool's answer to a click on empty ground
	await _ctx.wait(1.0)
	var dlg: AcceptDialog = null
	for w in _app.get_children():
		if w is AcceptDialog and (w as Window).visible and String((w as Window).title).ends_with(" label"):
			dlg = w
	_check("D3 the New label prompt opens", dlg != null)
	if dlg == null:
		return
	var edit: LineEdit = dlg.find_children("*", "LineEdit", true, false)[0]
	_check("D3 the title names the settlement role", dlg.title == "New settlement label", dlg.title)
	_check("D3 the placeholder names the same role", edit.placeholder_text == "Settlement name", edit.placeholder_text)
	await _shot("d3_prompt")
	var create: Button = null
	for b in dlg.find_children("*", "Button", true, false):
		if (b as Button).is_visible_in_tree() and (b as Button).text.strip_edges().to_lower() == "create":
			create = b
	_check("D3 a visible Create button", create != null)
	if create == null:
		return
	var h: float = _vp.get_visible_rect().size.y
	var r := DriveCtx.rect_of(create)
	if _form == "phone":
		# The 6T's keyboard (SwiftKey, frame s45) covered everything below 63 % of the screen and still cut the button
		# docked above where the shell thought it began; the top half is clear of any keyboard.
		_check("D3 phone: Create is in the top half, clear of a keyboard", r.end.y <= h * 0.5, "bottom %.0f of %.0f" % [r.end.y, h])
	await DriveCtx.type_text(_ctx, edit, "Zedfix")
	await _click_ctrl(create)
	await _ctx.wait(0.8)
	_check("D3 a real press on Create closes the prompt", not is_instance_valid(dlg) or not dlg.visible)
	if n0 >= 0:
		_check("D3 and makes the label", _bridge.label_list().size() == n0 + 1, "%d -> %d" % [n0, _bridge.label_list().size()])


# ---- D1 / D5 New World -------------------------------------------------------------------------------------------------

func _dlg() -> NewWorldDialog:
	return _app.new_world_dialog


func _open_nw() -> bool:
	var ok: bool = await DriveCtx.menu_open(_ctx, "File", "New world")
	await _ctx.wait(1.2)
	await _confirm_any()
	return ok and _dlg().visible


func _close_nw() -> void:
	_dlg().hide()   # set-up between legs
	await _ctx.wait(0.5)


## Pixels a popup's shadow darkened: darker than before by at least 4/255 on their brightest channel and, after, darker than
## the dark palette's popup panel (18/255, measured on the phone frame, `phone_d5_mapwidth_popup.png` before the fix),
## so the panel itself, its border and its text are not counted. On this PC the phone's shadow draws as a soft dark band
## (8 to 12/255 round the panel); on the 6T the same band drew solid black (`s87_width.jpg`). Every second pixel.
func _black_count(img: Image, before: Image) -> int:
	var n := 0
	for y in range(0, img.get_height(), 2):
		for x in range(0, img.get_width(), 2):
			var c := img.get_pixel(x, y)
			var b := before.get_pixel(x, y)
			var ca := maxf(c.r, maxf(c.g, c.b))
			if ca < 17.0 / 255.0 and maxf(b.r, maxf(b.g, b.b)) - ca >= 4.0 / 255.0:
				n += 1
	return n


func _leg_new_world() -> void:
	_check("D1 File > New world opens the dialog", await _open_nw())
	var d := _dlg()
	await _shot("d1_open")
	var world_chip := d.find_child("nw_extent_world", true, false) as Control
	var region_chip := d.find_child("nw_extent_region", true, false) as Control
	_check("D1 the REGION and WORLD chips are there", world_chip != null and region_chip != null)
	if world_chip == null or region_chip == null:
		return
	for c in [world_chip, region_chip]:
		var n: Node = c.get_parent()
		while n != null:
			if n is ScrollContainer:
				(n as ScrollContainer).ensure_control_visible(c)
			n = n.get_parent()
	await _frames(4)
	await _click_ctrl(world_chip)
	await _ctx.wait(0.4)
	var cols := int(d.grid_w_input.value)
	_check("D1 WORLD makes it a 2:1 grid", int(d.grid_h_input.value) * 2 == cols, "%d x %d" % [cols, d.grid_h_input.value])
	# D5: the Map width popup, by a real click, then Planet from it
	var ob: OptionButton = d.size_preset_input
	var n2: Node = ob.get_parent()
	while n2 != null:
		if n2 is ScrollContainer:
			(n2 as ScrollContainer).ensure_control_visible(ob)
		n2 = n2.get_parent()
	await _frames(6)
	var before_img: Image = _vp.get_texture().get_image()
	await _click_ctrl(ob)
	await _frames(10)
	var pop := ob.get_popup()
	_check("D5 the Map width popup opens on a click", pop.visible)
	var after_img: Image = _vp.get_texture().get_image()
	await _shot("d5_mapwidth_popup")
	var black := _black_count(after_img, before_img)
	var changed := 0
	for y in range(0, after_img.get_height(), 2):
		for x in range(0, after_img.get_width(), 2):
			if not after_img.get_pixel(x, y).is_equal_approx(before_img.get_pixel(x, y)):
				changed += 1
	_check("D5 positive control: the popup changed the frame", changed > 500, "%d sampled px changed" % changed)
	if _form == "phone":
		_check("D5 phone: no shadow band round the popup", black < 100, "%d sampled px darkened past the panel" % black)
	else:
		_ctx.log("D5 %s: %d sampled px darkened past the panel (the shadow stays on this form)" % [_form, black])
	if pop.visible:
		await DriveCtx.click_popup_item(_ctx, pop, "Planet")
	await _ctx.wait(0.4)
	_check("D1 set-up: Map width reads 40 075 km", is_equal_approx(d.width_input.value, 40075.0), str(d.width_input.value))
	await _click_ctrl(region_chip)
	await _ctx.wait(0.4)
	await _shot("d1_region_after_world")
	# the reference region frame: the fixture's own 512 x 328, and the 6T's run 1 2048 x 1311
	var want: int = {512: 328, 2048: 1311}.get(cols, -1)
	_check("D1 REGION after WORLD puts the region frame back", want > 0 and int(d.grid_h_input.value) == want,
		"%d x %d, want %d rows" % [cols, d.grid_h_input.value, want])
	await _close_nw()
	var reset_ok: bool = await DriveCtx.menu_open(_ctx, "File", "Reset generation parameters")
	_check("D1 File > Reset generation parameters runs", reset_ok)
	await _ctx.wait(0.8)
	if _app.get("_phone_menu") != null and _app._phone_menu.is_open():
		_app._phone_menu.close()
		await _ctx.wait(0.5)
	_check("D1 New World reopens", await _open_nw())
	await _shot("d1_after_reset")
	_check("D1 after Reset the width is the default 800 km", is_equal_approx(d.width_input.value, 800.0), str(d.width_input.value))
	_check("D1 and the plates are the default 14", d.effective_plates() == 14, str(d.effective_plates()))
	_check("D1 and the grid is 2048 x 1311", int(d.grid_w_input.value) == 2048 and int(d.grid_h_input.value) == 1311,
		"%d x %d" % [d.grid_w_input.value, d.grid_h_input.value])


## A short generate from the dialog's own button (set-up: 512 columns so the debug build stays quick).
func _generate_small() -> bool:
	var d := _dlg()
	d.grid_w_input.value = 512
	await _frames(4)
	var gen: Button = null
	if _form == "phone":
		for b in d.find_children("*", "Button", true, false):
			if (b as Button).is_visible_in_tree() and (b as Button).text.strip_edges().to_upper() == "CREATE WORLD":
				gen = b
	else:
		gen = d.get_ok_button()
	_check("D8 set-up: the dialog's generate button", gen != null)
	if gen == null:
		return false
	await _click_ctrl(gen)
	return await _wait_world()


## The WORLD dock's (or the tool bar's, the same handler) Generate world, by a real click: the per-stage timings come from
## this route. On the phone the GENERATE tab opens the sheet first.
func _regenerate() -> bool:
	for attempt in 2:
		for e in DriveCtx.dump_ui(_ctx):
			if str(e["class"]).contains("Button") and e["enabled"] and str(e["text"]).strip_edges().to_lower() == "generate world" \
					and (_app.get_node(NodePath(e["path"])) as Node).get_window() == _app.get_window():
				await _click_entry(e)
				return await _wait_world()
		if _form == "phone":
			await _open_generate_sheet()
	return false


func _open_generate_sheet() -> void:
	var tabs := DriveCtx.dump_ui(_ctx).filter(func(e): return str(e["text"]) == "GENERATE" and e["rect"][1] > _vp.get_visible_rect().size.y * 0.7)
	if not tabs.is_empty():
		await _click_entry(tabs[0])
		await _ctx.wait(1.0)


# ---- D8 Pipeline status ----------------------------------------------------------------------------------------------

func _leg_pipeline() -> void:
	if _form == "phone":
		_ctx.log("D8 phone: not read (the finding was the tablet's; the sheet's rows are not on screen here)")
		return
	var ww = null
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "WorldWorkspace":
			ww = w
	var labels: Array = ww._stage_state_labels if ww != null else []
	_check("D8 the Pipeline status rows exist", labels.size() == 10, str(labels.size()))
	if labels.size() != 10:
		return
	var lbl: Label = labels[8]
	_check("D8 row 09 shows a timed done", lbl.text.contains("done"), lbl.text)
	if not lbl.is_visible_in_tree():
		_ctx.log("D8 %s: the WORLD dock's rows are not on screen in this form (line counts not read)" % _form)
		return
	var n: Node = lbl.get_parent()
	while n != null:
		if n is ScrollContainer:
			(n as ScrollContainer).ensure_control_visible(lbl)
		n = n.get_parent()
	await _frames(8)
	await _shot("d8_pipeline")
	for i in [8, 9]:
		var l: Label = labels[i]
		_check("D8 row %02d's state keeps to at most two lines" % (i + 1), l.get_line_count() <= 2, "%d lines, %.0f px wide: '%s'" % [l.get_line_count(), l.size.x, l.text])
	var note := _find("no settings of its own")
	_check("D8 the gap note is still on screen", not note.is_empty())


# ---- D2 the phone dock's seed ------------------------------------------------------------------------------------------

func _leg_seed() -> void:
	if _form != "phone":
		_ctx.log("D2 %s: the dock carries no seed on this form by design (File > New world holds it)" % _form)
		return
	if _app.find_children("PhoneSeedInput", "SpinBox", true, false).is_empty():
		await _open_generate_sheet()
	if _app.phone_detent() != "full":
		_app.set_phone_detent("full")   # set-up: the sheet tall enough to show the Run section (its sizing is not under test)
		await _ctx.wait(0.8)
	var spin: SpinBox = null
	for s in _app.find_children("PhoneSeedInput", "SpinBox", true, false):
		spin = s
	_check("D2 the Generate dock's Run section has a seed field", spin != null)
	if spin == null:
		await _shot("d2_dock")
		return
	var n: Node = spin.get_parent()
	while n != null:
		if n is ScrollContainer:
			(n as ScrollContainer).ensure_control_visible(spin)
		n = n.get_parent()
	await _frames(8)
	await DriveCtx.type_text(_ctx, spin.get_line_edit(), "483920\n")
	await _ctx.wait(0.4)
	await _shot("d2_dock_seed")
	_check("D2 a typed seed is the one the next Generate uses", int(_dlg().request()["seed"]) == 483920, str(_dlg().request()["seed"]))


# ---- D7 Quick bar Customise --------------------------------------------------------------------------------------------

func _lum(c: Color) -> float:
	var f := func(v: float) -> float: return v / 12.92 if v <= 0.03928 else pow((v + 0.055) / 1.055, 2.4)
	return 0.2126 * f.call(c.r) + 0.7152 * f.call(c.g) + 0.0722 * f.call(c.b)


func _ratio(a: Color, b: Color) -> float:
	var la := _lum(a)
	var lb := _lum(b)
	return (maxf(la, lb) + 0.05) / (minf(la, lb) + 0.05)


## Down a chain of submenus by their row labels with real keys (desktop, tablet) or taps (the phone's MENU lists). On the
## phone a row that is not there is skipped (its menu screen may flatten a submenu into a band).
func _menu_path(menu: String, rows: Array) -> bool:
	if not await DriveCtx.menu_open(_ctx, menu, String(rows[0])):
		if _form != "phone":
			return false
	await _frames(6)
	for i in range(1, rows.size()):
		var label := String(rows[i])
		if _form == "phone":
			var row := DriveCtx._row(_ctx, label)
			if row.is_empty():
				_ctx.log("menu path: no phone row '%s'" % label)
				return false
			await _click_entry(row)
			await _frames(10)
			continue
		var target: PopupMenu = null
		for n in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
			var p := n as PopupMenu
			if not p.visible:
				continue
			for j in p.item_count:
				if p.get_item_text(j).to_lower().trim_suffix("…").begins_with(label.to_lower()):
					target = p
		if target == null:
			_ctx.log("menu path: no open popup with a row '%s'" % label)
			return false
		if not await DriveCtx.click_popup_item(_ctx, target, label):
			return false
		await _frames(6)
	return true


## Set-up between legs: closes any popup a failed step left open.
func _close_popups() -> void:
	for n in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
		if (n as PopupMenu).visible:
			(n as PopupMenu).hide()
	await _frames(4)


func _leg_customise() -> void:
	if _form == "phone":
		_ctx.log("D7 phone: not read (the finding was the tablet's; the phone's Preferences screen has no Theme row to switch)")
		return
	var was_dark := DccTheme.is_dark()
	# one palette switch by real clicks, so the window (built at boot) is shown in the palette it was NOT built in
	var other := "Light" if was_dark else "Dark"
	var ok: bool = await _menu_path("Preferences", ["Application", "Theme", other])
	await _ctx.wait(1.0)
	_check("D7 set-up: Preferences > Theme > %s switched the palette" % other, ok and DccTheme.is_dark() != was_dark)
	if _app.get("_phone_menu") != null and _app._phone_menu.is_open():
		_app._phone_menu.close()
		await _ctx.wait(0.5)
	await _close_popups()
	var opened: bool = await _menu_path("Preferences", ["Application", "Quick bar"])
	await _ctx.wait(1.0)
	var qw: Window = _app.quick_bar_window
	_check("D7 Preferences > Quick bar opens the window", opened and qw != null and qw.visible)
	if qw == null or not qw.visible:
		return
	for list_name in ["Catalogue", "Pins"]:
		var list := qw.find_child(list_name, true, false) as ItemList
		if list_name == "Pins" and list != null and list.item_count == 0:
			# put the catalogue's selected command on the bar with the window's own button, so the list has a row
			for b in qw.find_children("*", "Button", true, false):
				if (b as Button).is_visible_in_tree() and (b as Button).text.strip_edges() == "+ Add to bar":
					await _click_ctrl(b)
					await _frames(8)
		if list == null or not list.is_visible_in_tree() or list.item_count == 0:
			_ctx.log("D7 %s list not on screen (%s items)" % [list_name, str(list.item_count) if list != null else "no list"])
			continue
		var lr := DriveCtx.rect_of(list)
		var k: float = lr.size.x / maxf(list.size.x, 1.0)   # canvas px per list px (a scaled window)
		var ir := list.get_item_rect(0)
		var at := lr.position + (ir.get_center() + Vector2(0, -list.get_v_scroll_bar().value)) * k
		await DriveCtx.click(_ctx, Vector2(lr.position.x + 30.0 * k, at.y))
		await _frames(8)
		_check("D7 %s: a real click selects its first row" % list_name, list.is_selected(0))
		# twice: with the pointer still on the row (a tap leaves it there), then moved off it
		for pass_name in ["pointer on the row", "pointer moved off"]:
			if pass_name == "pointer moved off":
				DriveCtx._motion(_ctx, lr.position + Vector2(lr.size.x * 0.5, lr.size.y - 6.0))
				await _frames(8)
			var img: Image = _vp.get_texture().get_image()
			await _shot("d7_%s_%s" % [list_name.to_lower(), "on" if pass_name.ends_with("row") else "off"])
			# the row's band: the commonest colour in it; its ink: the pixel of greatest contrast against the band
			var x0 := int(lr.position.x + 4.0 * k)
			var x1 := int(lr.position.x + lr.size.x * 0.6)
			var y0 := int(lr.position.y + (ir.position.y - list.get_v_scroll_bar().value) * k + 2.0)
			var y1 := int(y0 + ir.size.y * k - 4.0)
			var counts := {}
			for y in range(y0, y1):
				for x in range(x0, x1):
					var key := img.get_pixel(x, y).to_html(false)
					counts[key] = int(counts.get(key, 0)) + 1
			var band_key := ""
			for key in counts:
				if band_key == "" or int(counts[key]) > int(counts[band_key]):
					band_key = key
			var band := Color(band_key)
			var ink := band
			for y in range(y0, y1):
				for x in range(x0, x1):
					var c := img.get_pixel(x, y)
					if _ratio(c, band) > _ratio(ink, band):
						ink = c
			var ratio := _ratio(ink, band)
			_check("D7 %s, %s: the selected row's text clears 4.5:1 against its band" % [list_name, pass_name], ratio >= 4.5,
				"ink #%s on band #%s = %.2f:1" % [ink.to_html(false), band.to_html(false), ratio])
			if not DccTheme.is_dark():
				_check("D7 %s, %s: on the light palette the ink is darker than the band" % [list_name, pass_name], _lum(ink) < _lum(band))
	qw.hide()
	await _ctx.wait(0.4)


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_bridge = _app.bridge
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	ctx.log("form %s, canvas %s, dark %s" % [_form, str(_vp.get_visible_rect().size), str(DccTheme.is_dark())])
	await _past_welcome()
	await _leg_recent()
	await _leg_customise()
	await _close_popups()
	await _leg_offer()
	await _leg_label()
	await _leg_new_world()
	_check("D8 set-up: a small world generates", await _generate_small())
	if _form != "phone":
		_check("D8 set-up: the dock's Generate world regenerates it", await _regenerate())
	await _leg_pipeline()
	await _leg_seed()
	await _shot("zz_end")
	ctx.log("UI DEFECTS 1212 (%s): %d checks, %d failure(s)" % [_form, _checks, _fails])
