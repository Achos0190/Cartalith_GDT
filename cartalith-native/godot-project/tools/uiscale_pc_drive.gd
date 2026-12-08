extends RefCounted
## Ruling JJ (owner, 2026-12-07): the PC starts at Windows' display scale and offers Preferences > UI scale, a stored choice
## overriding the OS figure. Drives the REAL desktop shell with real input (bar click, Down/Enter in the popups) and checks:
##   1. boot: the root window's content scale and `DccIcons.canvas_unit` equal `JJ_EXPECT` (a literal the launcher passes:
##      the snapped `--os-scale`, or 1.0 on this 96 DPI PC), and the settings file holds no UI scale;
##   2. Preferences has a "UI scale" row, its submenu's first row is "Follow Windows (N %)" with N = JJ_EXPECT x 100, ticked;
##   3. choosing 125 % applies live (200 % was this step until the Ruling JJ leftovers clamp: it does not fit 1600 x 900);
##   4. Text size 130 % composes: the content scale stays that choice and the published text factor is 1.3; then back to 100 %;
##   5. choosing Follow Windows erases the stored scale and returns the content scale to JJ_EXPECT.
## Frames: `uiscale_<step>` at each state, for a reader to open. Every check prints "ok" or "FAIL" (the launcher exits 1 on a
## FAIL). Protects `DccShell._ui_scale` / `_os_ui_scale` / `_unit_factor` / `_desktop_unit_changed` and
## `menus.gd::_build_ui_scale_submenu` / `_on_ui_scale_choice`. Mutants: `_jj_mutants.py` (scratch, not committed) turned
## each of those red; see the commit message.
## Run: `fennara_drive.py` with a desktop form of `--resolution 1600x900 -- --os-scale F`, env `JJ_EXPECT=<snapped F>`.
##
## Ruling JJ leftovers (2026-12-07), two additions:
##   6. at JJ_EXPECT 1.5 (1600 x 900) the map's context chip ("WORLD · RESOLVED") and the zoom readout do not overlap
##      (`ViewportHost._apply_safe_insets` moves the readout below the chip when they would meet), frame `uiscale_nooverlap`;
##   7. env `JJ_MODE=clamp` (the launcher pre-stores 200 % in the scratch settings file, the window is 1600 x 900): the welcome
##      card's "Continue without a world" is really clickable, the boot scale is clamped to 1.5 though 2.0 is stored (and the
##      store keeps 2.0), Preferences > UI scale shows 200 % disabled with a tooltip giving the reason and 150 % enabled, and
##      shrinking the window clamps further (1000 x 640 -> 1.0, 880 x 560 floor) while growing it back restores 1.25 after a
##      125 % choice. Protects `DccShell._desktop_max_scale` / `_ui_scale` and `menus.gd::_refresh_ui_scale_menu`.

const _TS := preload("res://shell/dcc_text_size.gd")
var _ctx
var _app: Node
var _fails := 0


func _check(what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	_ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _root_scale() -> float:
	return _app.get_tree().root.content_scale_factor


## The stored UI scale as the file on disk holds it (an independent read, not `DccSettings`), or -1.0 when absent.
func _stored() -> float:
	var c := ConfigFile.new()
	if c.load(DccSettings.CONFIG_PATH) != OK:
		return -1.0
	return float(c.get_value("ui_scale", "scale", -1.0))


## Opens Preferences, then its "UI scale" submenu (Enter on the row), and returns the submenu, or null.
func _open_scale_menu() -> PopupMenu:
	## Ruling JQ item 1: the APPLICATION band (Text size, UI scale, Stylus, Storage locations…) is under Preferences > Application.
	if not await DriveCtx.menu_open(_ctx, "Preferences", "Application"):
		return null
	await _ctx.wait(0.3)
	if not await DriveCtx.menu_open(_ctx, DccMenus.APP_PREFS_NODE, "UI scale"):
		return null
	await _ctx.wait(0.3)
	for n in _app.get_tree().root.find_children("UiScaleChoice", "PopupMenu", true, false):
		if (n as PopupMenu).visible:
			return n
	return null


func _row_checked(p: PopupMenu, prefix: String) -> bool:
	for i in p.item_count:
		if p.get_item_text(i).begins_with(prefix):
			return p.is_item_checked(i)
	return false


func _close() -> void:
	for _i in 3:
		await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
		await _ctx.wait(0.1)


func _choose(label: String) -> void:
	var p := await _open_scale_menu()
	_check("UI scale submenu opens (%s)" % label, p != null)
	if p != null:
		await DriveCtx.click_popup_item(_ctx, p, label)
	await _ctx.wait(0.5)
	await _close()


## The map's context chip and zoom readout as click-space rects, read off the viewport host (the same nodes
## `menu_visual_drive._hud_overlap` reads); [] when either is missing or hidden. Both exist only once a world is up.
func _hud_rects() -> Array:
	var vh = _app.viewport
	var chip = vh.get("_vp_context")
	var rd = vh.get("_readout_label")
	if not (chip is Control and rd is Control and (chip as Control).is_visible_in_tree() and (rd as Control).is_visible_in_tree()):
		return []
	return [DriveCtx.rect_of(chip), DriveCtx.rect_of(rd)]


## A small world through the bridge (as `menu_visual_drive._start_world`), so the chip reads "WORLD · RESOLVED" and the readout exists.
func _make_world() -> void:
	var bridge = _app.bridge
	bridge.generate({"seed": 24601, "width_km": 800.0, "grid_w": 512, "grid_h": 328, "archetype": "", "villages": true, "sea_level": 0.45})
	await _ctx.wait(0.5)
	var t0 := Time.get_ticks_msec()
	while (bool(bridge.generating) or bridge.settlements().size() == 0) and Time.get_ticks_msec() - t0 < 300000:
		await _ctx.wait(0.5)
	await _ctx.wait(3.0)


func _click_continue() -> bool:
	for _i in 80:
		if not DriveCtx.dump_ui(_ctx, "Continue without a world").is_empty():
			break
		await _ctx.wait(0.25)
	var e: Array = DriveCtx.dump_ui(_ctx, "Continue without a world")
	if e.is_empty():
		return false
	var r: Array = e[0]["rect"]
	await DriveCtx.click(_ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	await _ctx.wait(1.0)
	return DriveCtx.dump_ui(_ctx, "Continue without a world").is_empty()   ## true when the click closed the card


func _run_clamp() -> void:
	var win := _app.get_window()
	var closed := await _click_continue()
	_check("welcome card's Continue clickable at stored 200 % on 1600 x 900", closed)
	_check("boot scale clamped to 1.5 (stored 2.0)", is_equal_approx(_root_scale(), 1.5), "%.4f" % _root_scale())
	_check("the stored 2.0 survives the clamp", is_equal_approx(_stored(), 2.0), "%.2f" % _stored())
	var p := await _open_scale_menu()
	_check("UI scale submenu opens", p != null)
	if p != null:
		for i in p.item_count:
			var t := p.get_item_text(i)
			if t.begins_with("200 %"):
				_check("200 % disabled", p.is_item_disabled(i))
				_check("200 % tooltip says why", p.get_item_tooltip(i).begins_with("Too large for this window"), p.get_item_tooltip(i))
			elif t.begins_with("150 %") or t.begins_with("125 %") or t.begins_with("100 %"):
				_check("%s enabled" % t, not p.is_item_disabled(i))
		await _ctx.capture("uiscale_clamp_menu", 4000)
	await _close()
	await _choose("125 %")
	_check("125 % chosen -> 1.25", is_equal_approx(_root_scale(), 1.25), "%.4f" % _root_scale())
	win.size = Vector2i(1000, 640)   ## 1000 / 1.25 = 800 < 880: the largest that fits is 1.0
	await _ctx.wait(1.0)
	_check("window shrunk to 1000 x 640 clamps 125 % to 1.0", is_equal_approx(_root_scale(), 1.0), "%.4f" % _root_scale())
	_check("the stored 1.25 survives", is_equal_approx(_stored(), 1.25), "%.2f" % _stored())
	win.size = Vector2i(1600, 900)
	await _ctx.wait(1.0)
	_check("window grown back restores 1.25", is_equal_approx(_root_scale(), 1.25), "%.4f" % _root_scale())
	_ctx.log("DONE fails=%d" % _fails)


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	if OS.get_environment("JJ_MODE") == "clamp":
		await _run_clamp()
		return
	var expect := OS.get_environment("JJ_EXPECT").to_float()
	_check("JJ_EXPECT given", expect > 0.0, OS.get_environment("JJ_EXPECT"))
	for _i in 80:
		if not DriveCtx.dump_ui(ctx, "Continue without a world").is_empty():
			break
		await ctx.wait(0.25)
	var e: Array = DriveCtx.dump_ui(ctx, "Continue without a world")
	if not e.is_empty():
		var r: Array = e[0]["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
		await ctx.wait(1.0)
	ctx.log("BOOT|root=%.4f icons=%.4f canvas=%s stored=%.2f" % [_root_scale(), DccIcons.canvas_unit, str(_app.get_viewport().get_visible_rect().size), _stored()])
	_check("boot content scale = JJ_EXPECT", is_equal_approx(_root_scale(), expect), "%.4f" % _root_scale())
	_check("boot icon unit = JJ_EXPECT", is_equal_approx(DccIcons.canvas_unit, expect), "%.4f" % DccIcons.canvas_unit)
	_check("nothing stored at boot", _stored() < 0.0, "%.2f" % _stored())
	await ctx.capture("uiscale_boot", 4000)
	if is_equal_approx(expect, 1.5):
		await _make_world()
		var hud := _hud_rects()
		_check("chip and zoom readout both drawn (world up)", hud.size() == 2)
		if hud.size() == 2:
			_check("150 %: chip and zoom readout do not overlap", not (hud[0] as Rect2).grow(-0.5).intersects((hud[1] as Rect2).grow(-0.5)), "%s vs %s" % [str(hud[0]), str(hud[1])])
		await ctx.capture("uiscale_nooverlap", 4000)

	var p := await _open_scale_menu()
	_check("Preferences > UI scale present and opens", p != null)
	if p != null:
		var want := "Follow Windows (%d %%)" % roundi(expect * 100.0)
		_check("first row is '%s'" % want, p.get_item_text(0) == want, p.get_item_text(0))
		_check("Follow Windows ticked", p.is_item_checked(0))
		_check("100 % not ticked while following", not _row_checked(p, "100 %"))
		await ctx.capture("uiscale_menu", 4000)
	await _close()

	## 200 % no longer fits a 1600 x 900 window (the clamp, `_run_clamp`), so this step uses 125 % (150 % when following 125 %).
	var tgt := 1.5 if is_equal_approx(expect, 1.25) else 1.25
	var tl := "%d %%" % roundi(tgt * 100.0)
	await _choose(tl)
	_check("%s applied live" % tl, is_equal_approx(_root_scale(), tgt) and is_equal_approx(DccIcons.canvas_unit, tgt), "%.4f" % _root_scale())
	_check("%s stored" % tl, is_equal_approx(_stored(), tgt), "%.2f" % _stored())
	p = await _open_scale_menu()
	if p != null:
		_check("%s ticked, Follow not" % tl, _row_checked(p, tl) and not _row_checked(p, "Follow Windows"))
		await ctx.capture("uiscale_200_menu", 4000)
	await _close()
	await ctx.capture("uiscale_200", 4000)

	## Text size composes with the UI scale: fonts only, the unit untouched.
	if await DriveCtx.menu_open(ctx, "Preferences", "Application") and await DriveCtx.menu_open(ctx, DccMenus.APP_PREFS_NODE, "Text size"):
		await ctx.wait(0.3)
		for n in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
			var tp := n as PopupMenu
			if tp.visible and tp.item_count > 0 and tp.get_item_text(0).ends_with("%") and tp.name != "UiScaleChoice":
				await DriveCtx.click_popup_item(ctx, tp, "130 %")
				break
	await ctx.wait(0.8)
	await _close()
	var ts: float = _TS.factor
	_check("text 130 %% with UI %s: unit stays %.2f, text factor 1.3" % [tl, tgt], is_equal_approx(_root_scale(), tgt) and is_equal_approx(ts, 1.3), "unit %.4f text %.2f" % [_root_scale(), ts])
	await ctx.capture("uiscale_200_text130", 4000)
	DccSettings.set_text_size(1.0)   ## teardown of the scratch setting, then applied the way the menu applies it
	_app.apply_text_size()
	await _ctx.wait(1.5)   ## past the text size's settle walk (`DccShell._ts_settle`, 0.55 s), which re-lays the bar out

	await _choose("Follow Windows")
	_check("Follow Windows erases the stored scale", _stored() < 0.0, "%.2f" % _stored())
	_check("Follow Windows returns to JJ_EXPECT live", is_equal_approx(_root_scale(), expect) and is_equal_approx(DccIcons.canvas_unit, expect), "%.4f" % _root_scale())
	await ctx.capture("uiscale_follow", 4000)
	ctx.log("DONE fails=%d" % _fails)
