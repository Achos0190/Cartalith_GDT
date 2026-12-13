extends "res://tools/world_timeline_drive.gd"
## The defects of the 6T device pass of 2026-12-13 (build v.26.12.13-001; `cartalith-native/docs/evidence/device-6t-2026-12-13/
## README.md`), through the REAL shell by real clicks, keys and touches, on each form. One phase per run (`SIX_PHASE`):
##
##   spin      (2)  a spin box's digits are as tall as its row's label on the phone: the WORLD dock's Next seed and the
##                 planner's Group size (the field is a SpinBox's INTERNAL LineEdit, which `phone_fit()` never reached);
##   planner   (3)  the crosshair mode closes the CIVIL sheet (the crosshair's point is on the open map), its bar is in
##                 the phone's unit (44 dp buttons) and stands above the bottom chrome; a stage picked on the spine leaves
##                 the matrix's mode menu phone-sized; the centre panel ends above the bottom nav; after the planner closes
##                 the zoom row clears the tool strip; the open is timed, split into its two calls;
##   timeline (4-8) the events sheet stays on the screen when its "no Markdown vault" note appears; a vault connected
##                 mid-session (with an older one still registered) raises the "vault timelines new" badge and is the one
##                 the engine names; the prompt is phone-sized and prints a range as "A to B"; L2's When column holds a
##                 range's end; the read-only document's header does not say EDITING;
##   label    (hold card) a hand-placed label's card offers "Label manager…" at peek, and a swipe on its header raises it to
##                 the full list, where Delete label is;
##   exit     (1)  both Android pickers hand `DisplayServer` a plain method Callable (never a lambda), and the callback
##                 still delivers the pick and forgets it.
##
## Run (TP-2 launcher), per form:
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell phone|phone_393|tablet|desktop res://tools/sixt_fix_drive.gd \
##       --dll DLL --out DIR --root C:/cw/<own scratch> --fresh --timeout 900
## or at 1080 x 2340, density 2.8125, through `drive_vp_host.tscn` (`--drive res://tools/sixt_fix_drive.gd`).
## Env: SIX_PHASE (required), DRIVE_SHOTS (full-size frames), SIX_TAG (frame prefix, "after" by default). Vault folders are
## scratch (`C:/cw/6t_vault_a`, `C:/cw/6t_vault_b`), never the owner's. Every check prints `ok` or `FAIL`.

const VAULT_A := "C:/cw/6t_vault_a"
const VAULT_B := "C:/cw/6t_vault_b"
const RANGE_NOTE := "Ranges.md"

var _k := 1.0   ## the phone's unit (physical px per dp); 1.0 off the phone


func _vh() -> float:
	return ctx_root_size().y


var _ctx_ref


func ctx_root_size() -> Vector2:
	return _ctx_ref.get_scene_root().get_viewport().get_visible_rect().size


func _past_welcome(ctx) -> void:
	if app.is_phone():
		# by node, not by `dump_ui` text: inside `drive_vp_host`'s SubViewport the dump did not list the embedded New World
		# card's CANCEL (2026-12-13 first vp run), and the card then sat over every later press
		for want in ["+ NEW WORLD", "CANCEL"]:
			var b: Button = null
			var end := Time.get_ticks_msec() + 20000
			while b == null and Time.get_ticks_msec() < end:
				for n in app.get_tree().root.find_children("*", "Button", true, false):
					if (n as Button).is_visible_in_tree() and (n as Button).text.strip_edges().to_upper() == want:
						b = n
						break
				if b == null:
					await ctx.wait(0.25)
			_check(ctx, "welcome: '%s' pressed" % want, b != null)
			if b != null:
				await DriveCtx.click(ctx, DriveCtx.rect_of(b).get_center())
				await ctx.wait(1.0)
	else:
		var cont := await _wait_for(ctx, "Continue without a world")
		if not cont.is_empty():
			await _click_entry(ctx, cont)
	await ctx.wait(0.8)


func _generate(ctx, gw: int = 512, gh: int = 384) -> void:
	bridge.generate({"seed": 483920, "width_km": 800.0, "grid_w": gw, "grid_h": gh, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.2)
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.25)
	await ctx.wait(2.0)
	_check(ctx, "a world exists", bool(bridge.has_world))


## The digits' cap height against the row label's, both from their own font and size: the 6T's Next seed drew 9 px beside a
## 26 px label (0.35). A field at least 0.8 of its label reads as the same row's text.
func _spin_ratio(ctx, sb: SpinBox, what: String) -> void:
	var le := sb.get_line_edit()
	var lab: Label = null
	for c in sb.get_parent().get_children():
		if c is Label and (c as Label).is_visible_in_tree():
			lab = c
			break
	if lab == null:
		for c in sb.get_parent().get_parent().find_children("*", "Label", true, false):
			if (c as Label).is_visible_in_tree():
				lab = c
				break
	var fs_field := le.get_theme_font_size("font_size")
	var fs_label := lab.get_theme_font_size("font_size") if lab != null else -1
	ctx.log("METRIC %s field font %d px, label font %d px ('%s'), field rect %s" % [what, fs_field, fs_label, lab.text if lab != null else "?", str(DriveCtx.rect_of(le))])
	_check(ctx, "%s: the digits are at least 0.8 of the row label's size" % what, lab != null and float(fs_field) >= 0.8 * float(fs_label), "field %d, label %d" % [fs_field, fs_label])


## One finger pressed at `a`, moved to `b` in `steps` drags, released: ScreenTouch/ScreenDrag pushed into the shell's own
## viewport (the SubViewport under `drive_vp_host`, the root otherwise), where the map's touch router and the controls
## read them. `hold` seconds between press and the first move (0.9 makes a long press when `a == b`).
func _touch(ctx, a: Vector2, b: Vector2, steps: int = 12, hold: float = 0.05) -> void:
	var vp: Viewport = app.get_viewport()
	# On the root window the event goes through `Input` (which also emulates the mouse, as a finger does; the
	# `raised_landmarks_drive.gd::_hold` route); inside `drive_vp_host`'s SubViewport it is pushed there.
	var send := func(e: InputEvent) -> void:
		if vp == app.get_tree().root:
			Input.parse_input_event(e)
		else:
			# no `Input` in between, so the mouse a finger emulates is pushed too, marked as emulated (the map pans on it)
			vp.push_input(e)
			if e is InputEventScreenTouch:
				var m := InputEventMouseButton.new()
				m.device = InputEvent.DEVICE_ID_EMULATION
				m.button_index = MOUSE_BUTTON_LEFT
				m.pressed = (e as InputEventScreenTouch).pressed
				m.button_mask = MOUSE_BUTTON_MASK_LEFT if m.pressed else 0
				m.position = (e as InputEventScreenTouch).position
				m.global_position = m.position
				vp.push_input(m)
			elif e is InputEventScreenDrag:
				var mm := InputEventMouseMotion.new()
				mm.device = InputEvent.DEVICE_ID_EMULATION
				mm.button_mask = MOUSE_BUTTON_MASK_LEFT
				mm.position = (e as InputEventScreenDrag).position
				mm.global_position = mm.position
				mm.relative = (e as InputEventScreenDrag).relative
				vp.push_input(mm)
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = true
	t.position = a
	send.call(t)
	await ctx.wait(hold)
	var prev := a
	for i in steps:
		var p := a.lerp(b, float(i + 1) / float(steps))
		var d := InputEventScreenDrag.new()
		d.index = 0
		d.position = p
		d.relative = p - prev
		prev = p
		send.call(d)
		await ctx.wait(0.03)
	var u := InputEventScreenTouch.new()
	u.index = 0
	u.position = b
	send.call(u)
	await ctx.wait(0.6)


func _phase_spin(ctx) -> void:
	await _generate(ctx)
	if app.is_phone():
		app.select_domain("world")
		await ctx.wait(1.0)
		app._set_sheet_open("left", true)
		await ctx.wait(1.0)
		var seed_sb: SpinBox = app.find_child("PhoneSeedInput", true, false)
		_check(ctx, "the WORLD dock carries the Next seed field", seed_sb != null)
		if seed_sb != null:
			await _reveal(ctx, seed_sb)
			_spin_ratio(ctx, seed_sb, "Next seed")
			await _cap(ctx, "spin_seed", seed_sb)
		app._set_sheet_open("left", false)
	else:
		# desktop and tablet: the dock's spin boxes are untouched by the fix (no phone walk); the New World width field
		# keeps the size it had (10 px desktop, the tablet's readout role)
		var nw = app.get("new_world_dialog")
		if nw != null and nw.get("width_input") != null:
			var fs: int = (nw.width_input as SpinBox).get_line_edit().get_theme_font_size("font_size")
			ctx.log("METRIC New World width field font %d" % fs)
			_check(ctx, "desktop/tablet: the New World width field's font is unchanged (10 desktop, 13 tablet)", fs == (13 if DccTheme.is_tablet() else 10), str(fs))
	# the planner's party form
	app.open_journey_planner()
	await ctx.wait(3.0)
	if app.is_phone():
		app._set_sheet_open("left", true)
		await ctx.wait(1.0)
	var gs: SpinBox = null
	for lab in app.find_children("*", "Label", true, false):
		if (lab as Label).text == "Group size" and (lab as Label).is_visible_in_tree():
			gs = (lab as Label).get_parent().find_child("*", false, false) as SpinBox
			for c in (lab as Label).get_parent().get_children():
				if c is SpinBox:
					gs = c
			if gs != null:
				break
	_check(ctx, "the planner's Group size field is found", gs != null)
	if gs != null:
		await _reveal(ctx, gs)
		if app.is_phone():
			_spin_ratio(ctx, gs, "Group size")
		await _cap(ctx, "spin_group", gs)


func _phase_planner(ctx) -> void:
	await _generate(ctx)
	app.select_domain("civilization")
	await ctx.wait(1.0)
	# the open, timed and split: the 6T took about 6 s from the menu row
	var t0 := Time.get_ticks_usec()
	if not app.planner_in_window():
		app.select_domain_mode("civilization", "planner")
	var t1 := Time.get_ticks_usec()
	app.journey_planner_view.open()
	var t2 := Time.get_ticks_usec()
	await get_tree_of(ctx).process_frame
	var t3 := Time.get_ticks_usec()
	ctx.log("METRIC planner open: select_domain_mode %.0f ms, view.open %.0f ms, first frame after %.0f ms" % [(t1 - t0) / 1000.0, (t2 - t1) / 1000.0, (t3 - t2) / 1000.0])
	await ctx.wait(2.0)
	# where view.open's time goes: each step of `_show()` timed again on the open planner (measurement only, the same calls)
	var jv = app.journey_planner_view
	var parts := {}
	for step in ["_refresh_route_choice", "_rebuild_party_form", "_tool_options_journey", "_compute"]:
		var s0 := Time.get_ticks_usec()
		jv.call(step)
		parts[step] = (Time.get_ticks_usec() - s0) / 1000.0
	var s1 := Time.get_ticks_usec()
	app.right_dock_ctrl.show_journey(jv)
	parts["show_journey"] = (Time.get_ticks_usec() - s1) / 1000.0
	if app.is_phone():
		var s2 := Time.get_ticks_usec()
		app.phone_fit(jv.center_panel(), app.phone_scale())
		parts["phone_fit(centre, already fitted)"] = (Time.get_ticks_usec() - s2) / 1000.0
	ctx.log("METRIC planner open parts (ms): %s" % str(parts))
	await ctx.wait(1.0)
	if not app.is_phone() and not DccTheme.is_tablet():
		ctx.log("desktop: the planner is a window and the crosshair is not offered; nothing more in this phase")
		await _cap(ctx, "planner_desktop")
		return
	var jpv = app.journey_planner_view
	if app.is_phone():
		app._set_sheet_open("left", true)
		await ctx.wait(1.0)
	var xb: Button = app.find_child("CrosshairStart", true, false)
	_check(ctx, "the planner offers the crosshair", xb != null and xb.is_visible_in_tree())
	if xb == null:
		return
	if app.is_phone():
		# the 6T had the CIVIL sheet raised when the crosshair was pressed (`f06_crosshair`): raise it the same way
		app._set_phone_detent("half", false)
		await ctx.wait(0.5)
	await _click_ctl(ctx, xb)
	await ctx.wait(1.0)
	var ch: Control = jpv.crosshair()
	_check(ctx, "the crosshair mode is on", bool(ch.is_active()))
	if app.is_phone():
		_check(ctx, "(3) the CIVIL sheet is closed in crosshair mode (the crosshair's point is on the open map)",
			not bool(app._left_sheet_open) and not bool(app._right_sheet_open) and not app.left_dock.visible and String(app._phone_detent) == "peek",
			"left %s right %s dock %s detent %s" % [str(app._left_sheet_open), str(app._right_sheet_open), str(app.left_dock.visible), String(app._phone_detent)])
	var bar: Control = ch.bar()
	var br := DriveCtx.rect_of(bar)
	var vh := _vh()
	var add_btn: Button = bar.find_child("CrosshairAdd", true, false)
	var ins: Dictionary = app.phone_content_insets() if app.is_phone() else {"bottom": 0.0}
	var foot := vh - float(ins["bottom"]) - (float(app.phone_tool_pill_reserve()) if app.is_phone() else 0.0)
	ctx.log("METRIC crosshair bar %s, add %s, foot %.0f, view %s, unit %.3f" % [str(br), str(DriveCtx.rect_of(add_btn)), foot, str(ctx_root_size()), _k])
	if app.is_phone():
		_check(ctx, "(3) the crosshair bar stands above the bottom chrome (nav, timeline, sheet, tool strip)", br.end.y <= foot + 1.0, "bar end %.0f, chrome top %.0f" % [br.end.y, foot])
		_check(ctx, "(3) the bar's buttons are 44 dp tall", DriveCtx.rect_of(add_btn).size.y >= 44.0 * _k - 1.0, "%.0f px at %.3f px/dp" % [DriveCtx.rect_of(add_btn).size.y, _k])
		_check(ctx, "(3) the bar's type is in the phone's unit", add_btn.get_theme_font_size("font_size") >= int(round(DccTheme.FS_BODY * _k)) - 1, str(add_btn.get_theme_font_size("font_size")))
	_check(ctx, "the bar is on the screen", br.position.y >= 0.0 and br.end.y <= vh + 1.0, str(br))
	ch._fit_bar()
	await ctx.wait(0.2)
	ctx.log("METRIC diag: bar after a fresh _fit_bar %s; crosshair layer %s; pill reserve %.0f; bottom inset %.0f" % [str(DriveCtx.rect_of(bar)), str(DriveCtx.rect_of(ch)), float(app.phone_tool_pill_reserve()) if app.is_phone() else 0.0, float(ins["bottom"])])
	await _cap(ctx, "crosshair", bar)
	# two waypoints by real presses, the map panned between them by a real drag
	await _click_ctl(ctx, add_btn)
	var vpr := DriveCtx.rect_of(app.viewport)
	var c := vpr.get_center() - Vector2(0, vpr.size.y * 0.2)
	await _touch(ctx, c, c + Vector2(-0.3 * vpr.size.x, -0.15 * vpr.size.y))
	await _click_ctl(ctx, bar.find_child("CrosshairAdd", true, false))
	await _cap(ctx, "crosshair_two", bar)
	await _click_ctl(ctx, bar.find_child("CrosshairCommit", true, false))
	await ctx.wait(3.0)
	_check(ctx, "Commit journey made a route and reopened the planner", int(bridge.route_count()) >= 1, str(bridge.route_count()))
	if bool(ch.is_active()):
		await _click_ctl(ctx, bar.find_child("CrosshairCancel", true, false))
		await ctx.wait(1.0)
	if not bool(app.journey_planner_view.get("_active")):
		app.open_journey_planner()
		await ctx.wait(2.0)
	if app.is_phone():
		app._set_sheet_open("left", false)
		app._set_sheet_open("right", false)
		await ctx.wait(1.0)
	# the centre panel's foot against the bottom chrome
	var cp: Control = jpv.center_panel()
	if app.is_phone() and cp != null:
		var cr := DriveCtx.rect_of(cp)
		var nav_top := vh - _nav_reserve()
		ctx.log("METRIC centre panel %s, nav top %.0f, offset_bottom %.0f, parent %s" % [str(cr), nav_top, cp.offset_bottom, str(DriveCtx.rect_of(cp.get_parent()))])
		_check(ctx, "(3) the planner's centre panel ends above the bottom nav (no stage row under it)", cr.end.y <= nav_top + 1.0, "panel end %.0f, nav top %.0f" % [cr.end.y, nav_top])
		_check(ctx, "(3) the centre panel starts under the app bar", cr.position.y >= float(app.phone_content_insets()["top"]) - 1.0, str(cr))
	# a stage picked on the spine, then the matrix's mode menu
	if jpv.get("_profile") != null and is_instance_valid(jpv._profile):
		var pr := DriveCtx.rect_of(jpv._profile)
		await DriveCtx.click(ctx, pr.position + Vector2(pr.size.x * 0.3, pr.size.y * 0.6))
		await ctx.wait(1.5)
	var mode_ob: OptionButton = null
	for ob in cp.find_children("*", "OptionButton", true, false):
		if (ob as OptionButton).is_visible_in_tree() and (ob as OptionButton).item_count > 1 and (ob as OptionButton).get_item_text(0) == "—":
			mode_ob = ob
			break
	_check(ctx, "the stage matrix has a mode menu", mode_ob != null)
	if mode_ob != null:
		ctx.log("METRIC diag: stage picked %s; mode menu fitted %s, under the centre panel %s, path %s" % [str(jpv.get("_selected_stage")), str(mode_ob.has_meta(app._PHONE_FIT_META)), str(cp.is_ancestor_of(mode_ob)), str(mode_ob.get_path())])
	if mode_ob != null:
		await _reveal(ctx, mode_ob)
		await DriveCtx.click(ctx, DriveCtx.rect_of(mode_ob).get_center())
		await ctx.wait(0.8)
		var pop := mode_ob.get_popup()
		var row_h := float(pop.get_theme_font("font").get_height(pop.get_theme_font_size("font_size")) + pop.get_theme_constant("v_separation"))
		ctx.log("METRIC mode popup visible %s font %d v_sep %d row %.0f px, popup %s" % [str(pop.visible), pop.get_theme_font_size("font_size"), pop.get_theme_constant("v_separation"), row_h, str(Rect2(pop.position, pop.size))])
		await _cap(ctx, "mode_popup")
		if app.is_phone():
			# 36 dp: the phone walk's row is its font (13 dp) plus 22 dp of separation, 39 dp measured; the desktop row the
			# 6T showed was 44 px, 17 dp
			_check(ctx, "(3) the matrix's mode menu rows are 36 dp or taller after a stage pick (the phone walk ran)", row_h >= 36.0 * _k, "%.0f px at %.3f" % [row_h, _k])
		if pop.visible:
			await DriveCtx.tap_key(ctx, KEY_ESCAPE)
			await ctx.wait(0.5)
	# close the planner the way the strip does (Inspect), then the zoom row against the tool strip
	app.arm_tool("inspect")
	await ctx.wait(1.5)
	if app.is_phone():
		var np: Control = app.viewport.get("_navpad")
		var strip: Control = app.get("_tool_strip")
		if np != null and strip != null and strip.visible:
			var nr := DriveCtx.rect_of(np)
			var sr := DriveCtx.rect_of(strip)
			ctx.log("METRIC after close: zoom row %s, tool strip %s, strip reserve %.0f, insets %s" % [str(nr), str(sr), float(app.phone_tool_pill_reserve()), str(app.viewport.get("_safe_insets"))])
			_check(ctx, "(3) after the planner closes the zoom row clears the tool strip", nr.end.y <= sr.position.y + 1.0 or not np.visible, "zoom end %.0f, strip top %.0f" % [nr.end.y, sr.position.y])
			app.viewport.set_safe_insets(app.phone_content_insets())
			await ctx.wait(0.2)
			ctx.log("METRIC diag: zoom row after a fresh set_safe_insets %s, insets %s" % [str(DriveCtx.rect_of(np)), str(app.viewport.get("_safe_insets"))])
		await _cap(ctx, "planner_closed")


func get_tree_of(ctx) -> SceneTree:
	return ctx.get_scene_root().get_tree()


func _vw(rel: String, text: String, root: String) -> void:
	var p := root.path_join(rel)
	DirAccess.make_dir_recursive_absolute(p.get_base_dir())
	var f := FileAccess.open(p, FileAccess.WRITE)
	f.store_string(text)
	f.close()


func _phase_timeline(ctx) -> void:
	# A vault the engine remembers but cannot reach: connected, then let go (the 6T's "CartalithScratchVault12", a
	# remembered folder that is gone). Then the world.
	_rm_tree(VAULT_A)
	_rm_tree(VAULT_B)
	_vw("Old.md", "# Old\n", VAULT_A)
	_check(ctx, "vault A connects", bool(bridge.vault_connect(VAULT_A, "Scratch vault A").get("ok", false)))
	bridge.vault_disconnect()
	await _generate(ctx)
	var info0: Dictionary = bridge.vault_info()
	ctx.log("METRIC vault_info after generate: %s" % str(info0))
	# (7) the events sheet with no vault: Open as document writes nothing and says why; the sheet stays on the screen
	app.select_domain("civilization")
	await ctx.wait(1.0)
	if app.is_phone():
		await _click_ctl(ctx, app._tl_phone_button)
	else:
		for b in app.timeline_row.find_children("*", "Button", true, false):
			if (b as Button).tooltip_text.begins_with("Expand the timeline") and (b as Control).is_visible_in_tree():
				await _click_ctl(ctx, b)
				break
	await ctx.wait(2.0)
	if _ladder() == null:
		ctx.error("no ladder on the strip")
		return
	if _level() == 0:
		await _click_ctl(ctx, _ladder().find_child("LadderUp", true, false))
		await ctx.wait(1.0)
	await _click_ctl(ctx, _ladder().find_child("AllEvents", true, false))
	await ctx.wait(1.5)
	_check(ctx, "L2 is open", _level() == 2, str(_level()))
	var ob: Button = app.find_child("OpenAsDocument", true, false)
	if ob != null:
		await _click_ctl(ctx, ob)
		await ctx.wait(1.5)
	var note: Label = app.find_child("LadderNote", true, false)
	_check(ctx, "the no-vault line is shown", note != null and note.is_visible_in_tree() and note.text.contains("vault"), note.text if note != null else "")
	var sheet: Window = _ladder().get("_sheet")
	if sheet != null and app.is_phone():
		var sr := Rect2(Vector2(sheet.position), Vector2(sheet.size))
		var nav_top := _vh() - _nav_reserve()
		ctx.log("METRIC events sheet %s, view %s, nav top %.0f" % [str(sr), str(ctx_root_size()), nav_top])
		_check(ctx, "(7) the events sheet stays above the bottom nav with the no-vault line up", sr.end.y <= nav_top + 1.0 and sr.position.y >= 0.0, "%s, nav top %.0f" % [str(sr), nav_top])
	await _cap(ctx, "events_novault")
	if _level() == 2:
		if sheet != null:
			sheet.hide()
		elif app.find_child("LadderSheetClose", true, false) != null:
			# desktop docks L2 with no close button; only a form that has one presses it
			await _click_ctl(ctx, app.find_child("LadderSheetClose", true, false))
		await ctx.wait(1.0)
	# (5)(6) vault B connected mid-session: the badge comes, and the engine names B
	_vw(RANGE_NOTE, "---\ntitle: Ranges\n---\n```chronos\n- [-300~-20] The long drought\n* [-150] The comet\n```\n", VAULT_B)
	var con: Dictionary = bridge.vault_connect(VAULT_B, "Scratch vault B")
	_check(ctx, "vault B connects mid-session", bool(con.get("ok", false)), str(con))
	var info: Dictionary = bridge.vault_info()
	ctx.log("METRIC vault_info after B: %s" % str(info))
	_check(ctx, "(6) the engine names the vault just connected (B), not the remembered one (A)", String(info.get("display_name", "")) == "Scratch vault B", String(info.get("display_name", "")))
	var t0 := Time.get_ticks_msec()
	var seen := false
	while Time.get_ticks_msec() - t0 < 20000:
		var lad := _ladder()
		var badge: Button = lad.find_child("TimelinesBadge", true, false) if lad != null else null
		if badge != null and badge.is_visible_in_tree() and badge.text.contains("vault timeline"):
			seen = true
			break
		await ctx.wait(0.5)
	ctx.log("METRIC badge after %.1f s (seen %s), attention %d" % [(Time.get_ticks_msec() - t0) / 1000.0, str(seen), ChronosItemsO.attention_count()])
	_check(ctx, "(5) a vault connected mid-session raises the 'vault timelines new' badge within 20 s, no relaunch", seen)
	await _cap(ctx, "badge", _ladder())
	if not seen:
		return
	# the vault window's header names B
	# set-up, not the item under test: the window opened by the call Records ▸ Markdown vault… makes (`menus.gd` ID_VAULT),
	# because `DriveCtx.menu_open` cannot see the phone's MENU tab inside `drive_vp_host`'s SubViewport
	app.open_vault_overview()
	await ctx.wait(1.5)
	var named := ""
	for l in app.vault_window.find_children("*", "Label", true, false):
		if (l as Label).is_visible_in_tree() and ((l as Label).text.contains("Scratch vault")):
			named += (l as Label).text + " | "
	ctx.log("METRIC vault window names: %s" % named)
	_check(ctx, "(6) the vault window names B and not A", named.contains("Scratch vault B") and not named.contains("Scratch vault A"), named)
	await _cap(ctx, "vault_window")
	app.vault_window.hide()   # set-up: out of the way of the strip's badge
	await ctx.wait(0.5)
	# (4)(8) the prompt
	var p := await _open_prompt(ctx) as Window
	_check(ctx, "pressing the badge opens the prompt", p != null)
	if p != null:
		await ctx.wait(1.0)
		var pr := Rect2(Vector2(p.position), Vector2(p.size))
		var line: Button = null
		for l in p.find_children("Line", "Button", true, false):
			if (l as Control).is_visible_in_tree():
				line = l
				break
		var lh := DriveCtx.rect_of(line).size.y if line != null else 0.0   # `rect_of` is already in screen px
		var done_b: Button = p.find_child("Done", true, false)
		var dh := DriveCtx.rect_of(done_b).size.y if done_b != null else 0.0
		ctx.log("METRIC prompt %s scale %.3f, line height %.0f px, view %s" % [str(pr), p.content_scale_factor, lh, str(ctx_root_size())])
		if app.is_phone():
			_check(ctx, "(4) the prompt spans the phone's width (at least 90 %)", pr.size.x >= 0.9 * ctx_root_size().x, "%.0f of %.0f" % [pr.size.x, ctx_root_size().x])
			_check(ctx, "(4) the prompt is drawn in the phone's unit (content scale = phone scale)", absf(p.content_scale_factor - _k) < 0.01, "%.3f vs %.3f" % [p.content_scale_factor, _k])
			_check(ctx, "(4) a timeline line is 44 dp tall, not 115 dp", lh >= 44.0 * _k - 2.0 and lh <= 60.0 * _k, "%.0f px at %.3f" % [lh, _k])
			_check(ctx, "(4) the footer's Done is 44 dp tall, not 115 dp", dh >= 44.0 * _k - 2.0 and dh <= 60.0 * _k, "%.0f px at %.3f" % [dh, _k])
		_check(ctx, "the prompt stays on the screen", pr.position.y >= 0.0 and pr.end.y <= _vh() + 1.0 and pr.end.x <= ctx_root_size().x + 1.0, str(pr))
		var texts: Array = []
		for l in p.find_children("*", "Label", true, false):
			if (l as Label).is_visible_in_tree():
				texts.append((l as Label).text)
		var ranged := texts.filter(func(t): return String(t).contains("-300"))
		ctx.log("METRIC prompt range text %s" % str(ranged))
		_check(ctx, "(8) the prompt prints the range as '-300 to -20'", ranged.any(func(t): return String(t).contains("-300 to -20")), str(ranged))
		await _cap(ctx, "prompt", p)
		await _close_prompt(ctx)
	# (8) L2's When column holds a range's end: import the note's block (set-up, the engine's own decide), then L2
	var cand := _cand(RANGE_NOTE)
	var tid0 := int((bridge.settlements()[0] as Dictionary)["tid"])
	var dec: Dictionary = bridge.world_gen.timeline_decide(RANGE_NOTE, String(cand.get("form", "chronos")), int(cand.get("ordinal", 0)), "import", "settlement", tid0, 0)
	_check(ctx, "the range block imports", bool(dec.get("ok", false)), str(dec))
	ChronosItemsO.vault_changed(app)
	await ctx.wait(1.5)
	if _level() < 1:
		await _click_ctl(ctx, _ladder().find_child("LadderUp", true, false))
		await ctx.wait(1.0)
	await _click_ctl(ctx, _ladder().find_child("AllEvents", true, false))
	await ctx.wait(1.5)
	var table: Tree = app.find_child("LadderTable", true, false)
	if table != null:
		var worst := 1e9
		var longest := ""
		var it := table.get_root().get_first_child() if table.get_root() != null else null
		var f: Font = table.get_theme_font("font")
		var fsz: int = table.get_theme_font_size("font_size")
		while it != null:
			var t := it.get_text(0)
			if t.contains("–"):
				var need := f.get_string_size(t, HORIZONTAL_ALIGNMENT_LEFT, -1, fsz).x
				var room := float(table.get_column_width(0)) - 2.0 * table.get_theme_constant("h_separation")
				if room - need < worst:
					worst = room - need
					longest = t
			it = it.get_next()
		ctx.log("METRIC L2 When column %d px, worst room %.1f px for '%s'" % [table.get_column_width(0), worst, longest])
		_check(ctx, "(8) L2's When column holds a range's whole text ('-300–-20')", longest != "" and worst >= 0.0, "%.1f px for '%s'" % [worst, longest])
		await _cap(ctx, "l2_range", table)
	# (8) the read-only document's header
	var ob2: Button = app.find_child("OpenAsDocument", true, false)
	if ob2 != null:
		await _click_ctl(ctx, ob2)
		await ctx.wait(2.0)
		var vw2 = app.vault_window
		var ed: Node = vw2.find_child("VaultMarkdownEditor", true, false) if vw2 != null else null
		var title_l: Label = ed.get("_title_label") if ed != null else null
		_check(ctx, "(8) the read-only document's header does not say EDITING", ed != null and bool(ed.read_only) and title_l != null and not title_l.text.begins_with("EDITING") and title_l.text.begins_with("READ-ONLY"), title_l.text if title_l != null else "no editor")
		await _cap(ctx, "doc_readonly")


func _phase_label(ctx) -> void:
	await _generate(ctx)
	app.select_domain("cartography")
	await ctx.wait(1.0)
	var c: Dictionary = app.viewport.grid_at_view_centre()
	var li: int = bridge.label_create(float(c["gx"]), float(c["gy"]), "Testmark")
	_check(ctx, "a hand-placed label exists", li >= 0, str(li))
	app.viewport.refresh_annotations()
	await ctx.wait(1.0)
	var at := DriveCtx.rect_of(app.viewport).get_center()
	if app.is_phone():
		await _touch(ctx, at, at, 1, 0.9)
		await ctx.wait(0.5)
		var pm = app._phone_menu
		_check(ctx, "the hold opened the card", bool(pm.peek_card_is_open()))
		var chips: PackedStringArray = pm.peek_chip_labels()
		ctx.log("METRIC hold card chips %s" % str(chips))
		_check(ctx, "hold card: 'Label manager…' is a chip at peek", Array(chips).has("Label manager…"), str(chips))
		await _cap(ctx, "hold_peek")
		# a swipe up on the card's HEADER (the title), not the 14 dp handle, by touch drag events
		var title: Label = pm.get("_peek_title")
		var hp := DriveCtx.rect_of(title).get_center()
		await _touch(ctx, hp, hp - Vector2(0, 0.4 * _vh()), 16)
		_check(ctx, "hold card: a swipe up on the header raises it to the full list", String(pm.peek_detent()) == "half", String(pm.peek_detent()))
		var rows: PackedStringArray = pm.peek_full_row_labels()
		ctx.log("METRIC full rows %s" % str(rows))
		_check(ctx, "hold card: the full list carries Delete label", Array(rows).any(func(r): return String(r).begins_with("Delete label")), str(rows))
		await _cap(ctx, "hold_half")
	else:
		DriveCtx._motion(ctx, at)
		DriveCtx._button(ctx, at, true, MOUSE_BUTTON_RIGHT)
		DriveCtx._button(ctx, at, false, MOUSE_BUTTON_RIGHT)
		await ctx.wait(1.0)
		var lm := _find(ctx, "Label manager…")
		var dl := _find(ctx, "Delete label")
		_check(ctx, "desktop/tablet card: Label manager… and Delete label are both offered (unchanged)", not lm.is_empty() and not dl.is_empty())
		await _cap(ctx, "card_desktop")


## The bottom chrome's height in px. The public `phone_nav_reserve()` is new in this change, so against the before tree
## the drive reads the private `_phone_nav_reserve()` it wraps (the same number), and the before run is not cut short.
func _nav_reserve() -> float:
	return float(app.phone_nav_reserve() if app.has_method("phone_nav_reserve") else app.call("_phone_nav_reserve"))


func _phase_exit(ctx) -> void:
	# called by name on loaded Script objects, not statically, so this drive also parses against the before tree (which has neither method)
	var saf: Script = load("res://shell/vault_saf_connect.gd")
	var brw: Script = load("res://shell/browse_dialog.gd")
	if not saf.get_script_method_list().any(func(m): return m.name == "picker_callback") \
			or not brw.get_script_method_list().any(func(m): return m.name == "saf_picker_callback"):
		_check(ctx, "(1) the pickers hand over a static method Callable (picker_callback / saf_picker_callback exist)", false)
		return
	var a: Callable = saf.call("picker_callback")
	var b: Callable = brw.call("saf_picker_callback")
	_check(ctx, "(1) the folder picker's callback is a plain method Callable, not a lambda", not a.is_custom() and a.is_standard(), "custom %s" % str(a.is_custom()))
	_check(ctx, "(1) the document picker's callback is a plain method Callable, not a lambda", not b.is_custom() and b.is_standard(), "custom %s" % str(b.is_custom()))
	# the callback still delivers what was picked, once, and forgets the pick
	var got: Array = []
	saf.set("_pending_pick", func(u: String): got.append(u))
	a.call(true, PackedStringArray(["content://x/tree/primary%3AV"]), 0)
	_check(ctx, "(1) the folder pick reaches on_picked", got == ["content://x/tree/primary%3AV"], str(got))
	_check(ctx, "(1) the pending pick is forgotten after the answer", not (saf.get("_pending_pick") as Callable).is_valid())
	a.call(false, PackedStringArray(), 0)
	_check(ctx, "(1) a cancel delivers nothing", got.size() == 1)


func run(ctx) -> void:
	_ctx_ref = ctx
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var phone: bool = app.is_phone()
	_k = app.phone_scale() if phone else 1.0
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	var phase := OS.get_environment("SIX_PHASE")
	tag = "six_%s_%s" % [OS.get_environment("SIX_TAG") if OS.get_environment("SIX_TAG") != "" else "after", phase]
	ctx.log("form: %s, canvas %s, unit %.3f, phase %s" % [form, str(ctx_root_size()), _k, phase])
	if phase != "exit":
		await _past_welcome(ctx)
	match phase:
		"spin": await _phase_spin(ctx)
		"planner": await _phase_planner(ctx)
		"timeline": await _phase_timeline(ctx)
		"label": await _phase_label(ctx)
		"exit": await _phase_exit(ctx)
		_: ctx.error("FAIL SIX_PHASE must be spin, planner, timeline, label or exit")
	ctx.log("checks %d, fails %d" % [_checks, _fails])
	if _fails > 0:
		ctx.error("FAIL %d of %d checks" % [_fails, _checks])
