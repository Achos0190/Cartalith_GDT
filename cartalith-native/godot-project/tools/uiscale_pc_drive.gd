extends RefCounted
## Ruling JJ (owner, 2026-12-07): the PC starts at Windows' display scale and offers Preferences > UI scale, a stored choice
## overriding the OS figure. Drives the REAL desktop shell with real input (bar click, Down/Enter in the popups) and checks:
##   1. boot: the root window's content scale and `DccIcons.canvas_unit` equal `JJ_EXPECT` (a literal the launcher passes:
##      the snapped `--os-scale`, or 1.0 on this 96 DPI PC), and the settings file holds no UI scale;
##   2. Preferences has a "UI scale" row, its submenu's first row is "Follow Windows (N %)" with N = JJ_EXPECT x 100, ticked;
##   3. choosing 200 % applies live (content scale 2.0, the 200 % row ticked, Follow unticked, the file holds 2.0);
##   4. Text size 130 % composes: the content scale stays 2.0 and the published text factor is 1.3; then back to 100 %;
##   5. choosing Follow Windows erases the stored scale and returns the content scale to JJ_EXPECT.
## Frames: `uiscale_<step>` at each state, for a reader to open. Every check prints "ok" or "FAIL" (the launcher exits 1 on a
## FAIL). Protects `DccShell._ui_scale` / `_os_ui_scale` / `_unit_factor` / `_desktop_unit_changed` and
## `menus.gd::_build_ui_scale_submenu` / `_on_ui_scale_choice`. Mutants: `_jj_mutants.py` (scratch, not committed) turned
## each of those red; see the commit message.
## Run: `fennara_drive.py` with a desktop form of `--resolution 1600x900 -- --os-scale F`, env `JJ_EXPECT=<snapped F>`.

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
	if not await DriveCtx.menu_open(_ctx, "Preferences", "UI scale"):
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


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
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

	var p := await _open_scale_menu()
	_check("Preferences > UI scale present and opens", p != null)
	if p != null:
		var want := "Follow Windows (%d %%)" % roundi(expect * 100.0)
		_check("first row is '%s'" % want, p.get_item_text(0) == want, p.get_item_text(0))
		_check("Follow Windows ticked", p.is_item_checked(0))
		_check("100 % not ticked while following", not _row_checked(p, "100 %"))
		await ctx.capture("uiscale_menu", 4000)
	await _close()

	await _choose("200 %")
	_check("200 % applied live", is_equal_approx(_root_scale(), 2.0) and is_equal_approx(DccIcons.canvas_unit, 2.0), "%.4f" % _root_scale())
	_check("200 % stored", is_equal_approx(_stored(), 2.0), "%.2f" % _stored())
	p = await _open_scale_menu()
	if p != null:
		_check("200 % ticked, Follow not", _row_checked(p, "200 %") and not _row_checked(p, "Follow Windows"))
		await ctx.capture("uiscale_200_menu", 4000)
	await _close()
	await ctx.capture("uiscale_200", 4000)

	## Text size composes with the UI scale: fonts only, the unit untouched.
	if await DriveCtx.menu_open(ctx, "Preferences", "Text size"):
		await ctx.wait(0.3)
		for n in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
			var tp := n as PopupMenu
			if tp.visible and tp.item_count > 0 and tp.get_item_text(0).ends_with("%") and tp.name != "UiScaleChoice":
				await DriveCtx.click_popup_item(ctx, tp, "130 %")
				break
	await ctx.wait(0.8)
	await _close()
	var ts: float = _TS.factor
	_check("text 130 % with UI 200 %: unit stays 2.0, text factor 1.3", is_equal_approx(_root_scale(), 2.0) and is_equal_approx(ts, 1.3), "unit %.4f text %.2f" % [_root_scale(), ts])
	await ctx.capture("uiscale_200_text130", 4000)
	DccSettings.set_text_size(1.0)   ## teardown of the scratch setting, then applied the way the menu applies it
	_app.apply_text_size()
	await _ctx.wait(1.5)   ## past the text size's settle walk (`DccShell._ts_settle`, 0.55 s), which re-lays the bar out

	await _choose("Follow Windows")
	_check("Follow Windows erases the stored scale", _stored() < 0.0, "%.2f" % _stored())
	_check("Follow Windows returns to JJ_EXPECT live", is_equal_approx(_root_scale(), expect) and is_equal_approx(DccIcons.canvas_unit, expect), "%.4f" % _root_scale())
	await ctx.capture("uiscale_follow", 4000)
	ctx.log("DONE fails=%d" % _fails)
