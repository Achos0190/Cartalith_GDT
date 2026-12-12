extends "res://tools/stale_cue_drive.gd"
## Where the phone's navpad row (zoom rocker, recentre and, with a drawing tool armed, the Pan-mode latch) sits with
## Sculpt armed from the GENERATE sheet, at the sheet's "half" and "full" detents (OUTSTANDING_WORK row "Phone navpad
## floats mid-map with a drawing tool armed", 2026-12-09). Real input only, a default New World, from launch.
## What it protects: the row must stay at the map's bottom edge with the tool strip (the pill and its row), never on the
## visible map's centre where a person starts a stroke (the 2026-12-09 triage found the latch at (184, 179) on 393 x 852,
## exactly on the band's centre). Checks, per detent:
##   N1 the row is visible (half) -- it is the only way to zoom without a pinch;
##   N2 the row's bottom is at most `NEAR_PX` above the strip's top (it rides the strip, not the band's middle);
##   N3 the row does not cover the centre of the map a person sees (the band between the app bar and the strip);
##   N4 the row does not overlap the strip.
## Ruling JY item 2 (owner, 2026-12-12) adds the strip's own checks for Sculpt: at "half" the strip is the SCULPT chip's row
## alone (S1), the map band between the app bar and the strip is at least `HALF_BAND_MIN_PX` tall (S2), at "peek" the options
## are back (S3) and a real tap on the brush's plus changes the brush (S4), and lowering from half to peek and raising again
## hides and shows them again (S5).
## At "full" the band is one tap target tall: N2-N4 are read only if the row is visible there.
## Extends `stale_cue_drive.gd` for its real-input helpers (`_boot`, `_new_world`, `_sheet_to`, `_tap`, `_entries`).
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell phone|phone_393 res://tools/navpad_anchor_drive.gd
##   --dll DLL --out DIR --root C:/cw/<root> --fresh    (env STALE_SHOTS=DIR for frames). Phone forms only.

## How far above the strip's top the row's bottom may sit, in device px. Labelled judgement: the row is placed
## `NAVPAD_GAP` (8 px) above the higher of the coordinate readout and the strip, and the readout is one text line
## (~20 px), so a row that rides the strip ends within ~30 px of it; the failing layout put it 115 px above.
const NEAR_PX := 40.0
## The least map band (px, app bar to strip) the phone keeps at "half" with Sculpt armed. Measured 2026-12-09 on this drive
## with the two-row strip: 157 px on 393 x 852 and 199 px on 450 x 975 (`navpad-anchor-2026-12-09/README.md`); the strip
## without its option rows gives back about 90 px (measured 2026-12-12, `navpad-strip-2026-12-12/`), so 230 is a floor the old
## layout failed on both phones and the new one clears. A judgement set between the two measurements.
const HALF_BAND_MIN_PX := 230.0


## The texts of the strip's visible buttons and labels.
func _strip_texts(strip: Control) -> Array:
	var out: Array = []
	if strip == null or not strip.is_visible_in_tree():
		return out
	for c in strip.find_children("*", "Control", true, false):
		if (c as Control).is_visible_in_tree() and (c is Button or c is Label):
			out.append(str(c.get("text")))
	return out


## The row, the strip and the map band, measured, then N1-N4. `det` names the detent for the log.
func _measure(det: String, armed: bool) -> void:
	await _frames(10)
	var host: Control = _app.viewport
	var pad: Control = host._navpad
	var strip: Control = _app.get("_tool_strip")
	var pr := DriveCtx.rect_of(pad)
	var sr := DriveCtx.rect_of(strip) if strip != null and strip.is_visible_in_tree() else Rect2()
	var hr := DriveCtx.rect_of(host)
	var top: float = hr.position.y + float(host._safe_insets.get("top", 0.0))
	var bot: float = sr.position.y if sr.size.y > 0.0 else DriveCtx.rect_of(_app._phone_sheet_col).position.y
	var band_c := Vector2(hr.position.x + hr.size.x * 0.5, (top + bot) * 0.5)
	_log("%s armed=%s detent=%s: navpad %s visible=%s latch=%s; strip %s reserve %.1f; host %s insets %s; band %.0f..%.0f centre %s" % [
		det, str(armed), _app.phone_detent(), str(pr), str(pad.is_visible_in_tree()), str(host._pan_btn.visible), str(sr),
		host._pill_reserve(), str(hr), str(host._safe_insets), top, bot, str(band_c)])
	if strip != null:
		for c in strip.find_children("*", "Control", true, false):
			if (c as Control).is_visible_in_tree() and (c is Button or c is Label):
				_log("   strip child %s '%s' %s" % [c.get_class(), str(c.get("text")).left(24), str(DriveCtx.rect_of(c))])
	await _shot("%s_%s" % [det, "armed" if armed else "inspect"])
	if armed and det == "half":
		_log("   MAP LEFT at half: band %.0f px (top %.0f, strip top %.0f)" % [bot - top, top, bot])
		_check("S2 half the map band is at least %.0f px" % HALF_BAND_MIN_PX, bot - top >= HALF_BAND_MIN_PX, "%.0f" % (bot - top))
		# the chip row's hint is the positive control: a strip that is gone or empty would pass the second test alone
		var shown := _strip_texts(strip)
		_check("S1 half the strip shows the tool chip's row only (no Commit, Discard or brush chips)",
			shown.any(func(t): return str(t).begins_with("Drag to sculpt"))
			and shown.filter(func(t): return t == "Commit" or t == "Discard" or t.begins_with("Brush size") or t == "+" or t == "\u2212").is_empty(),
			str(shown))
	if det == "half":
		_check("N1 %s the navpad row is shown" % det, pad.is_visible_in_tree())
	if not pad.is_visible_in_tree() or sr.size.y <= 0.0:
		return
	var gap: float = sr.position.y - pr.end.y
	_check("N2 %s the row's bottom is within %.0f px above the strip" % [det, NEAR_PX], gap <= NEAR_PX, "gap %.1f" % gap)
	_check("N3 %s the row is not on the visible map's centre" % det, not pr.has_point(band_c), "%s vs %s" % [str(pr), str(band_c)])
	_check("N4 %s the row does not overlap the strip" % det, not pr.intersects(sr), "%s vs %s" % [str(pr), str(sr)])


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_shots = OS.get_environment("STALE_SHOTS")
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_touch = DccTheme.is_touch()
	_bridge = _app.bridge
	_log("form %s canvas %s" % [_form, str(_vp.get_visible_rect().size)])
	if _form != "phone":
		_check("navpad anchor drive runs on a phone form", false, _form)
		return
	await _boot("")
	await _new_world()
	# GENERATE: the domain tab swiped back from wherever the phone opened (`stale_cue_drive._sculpt_real`'s route)
	for _i in 4:
		var tabs := _entries(func(e): return str(e["text"]) in ["GENERATE", "CIVIL", "CARTO"] and e["rect"][1] > _vp.get_visible_rect().size.y * 0.75)
		tabs.sort_custom(func(x, y): return x["rect"][1] > y["rect"][1])
		if tabs.is_empty() or str(tabs[0]["text"]) == "GENERATE":
			break
		var c := _centre(tabs[0])
		await _drag(c, c + Vector2(90.0, 0.0), 6)
		await _ctx.wait(0.8)
	await _measure("start", false)
	await _sheet_to("half")   # the GENERATE sheet opens at peek; a finger pulls it up to its categories
	var hdr := await _wait_entry(func(e): return e["class"] == "Button" and str(e["text"]).strip_edges() == "SCULPT", 5.0)
	_check("T0a the GENERATE sheet offers the Sculpt category", not hdr.is_empty())
	if hdr.is_empty():
		return
	await _tap(_centre(hdr))
	await _ctx.wait(1.0)
	var chip: Control = null
	for g in _app.find_children("*", "GridContainer", true, false):
		if (g as GridContainer).columns == 5 and (g as Control).is_visible_in_tree() and g.get_child_count() > 0 and g.get_child(0) is Button:
			chip = g.get_child(0) as Control
			break
	_check("T0 the Sculpt category shows its feature chips", chip != null)
	if chip == null:
		return
	await _reveal(chip)
	await _tap(DriveCtx.rect_of(chip).get_center())
	await _ctx.wait(0.8)
	_check("T0b the Sculpt tool is armed", _app.armed_tool == "sculpt", _app.armed_tool)
	await _sheet_to("half")
	_check("the sheet is at half", _app.phone_detent() == "half", _app.phone_detent())
	await _measure("half", true)
	await _sheet_to("full")
	await _measure("full", true)
	await _sheet_to("peek")
	await _measure("peek", true)
	var strip: Control = _app.get("_tool_strip")
	var txt := _strip_texts(strip)
	_check("S3 peek the strip offers Brush size, Commit and Discard again", txt.has("Commit") and txt.has("Discard") and txt.any(func(t): return str(t).begins_with("Brush size")), str(txt))
	var before := str(txt.filter(func(t): return str(t).begins_with("Brush size")))
	var plus := await _wait_entry(func(e): return e["class"] == "Button" and str(e["text"]) == "+" and e["rect"][1] > _vp.get_visible_rect().size.y * 0.5, 5.0)
	if plus.is_empty():
		_check("S4 the brush's plus is on screen at peek", false)
	else:
		await _tap(_centre(plus))
		await _ctx.wait(0.8)
		var after := str(_strip_texts(strip).filter(func(t): return str(t).begins_with("Brush size")))
		_check("S4 a tap on the plus changes the brush size", after != before, "%s -> %s" % [before, after])
	await _sheet_to("half")
	_check("S5 back at half the options are hidden again", _strip_texts(strip).filter(func(t): return str(t) == "Commit").is_empty(), str(_strip_texts(strip)))
	await _sheet_to("peek")
	_check("S5b ... and shown again at peek", _strip_texts(strip).has("Commit"), str(_strip_texts(strip)))
	_log("navpad anchor drive (%s): %d checks, %d failure(s)" % [_form, _checks, _fails])
