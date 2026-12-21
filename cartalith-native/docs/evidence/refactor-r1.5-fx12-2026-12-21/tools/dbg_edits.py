"""Scratch-only debug edits for FX-12 triage. Applied to C:/cw/fx12dbg only; never committed."""
import pathlib, re, sys
P = pathlib.Path("C:/cw/fx12dbg/godot-project")

def rep(fn, old, new):
    f = P / fn
    t = f.read_text(encoding="utf-8")
    assert t.count(old) == 1, (fn, old[:60], t.count(old))
    f.write_text(t.replace(old, new), encoding="utf-8")

# A. newworld_sync: what the second Create waits on
rep("_newworld_sync_probe.gd",
"""func _create() -> void:
	dlg.get_ok_button().pressed.emit()
	await bridge.generation_finished
	await _frames(8)
""",
"""func _create() -> void:
	var fin := [false]
	bridge.generation_finished.connect(func(_ok): fin[0] = true, CONNECT_ONE_SHOT)
	_log("DBG create: has_world=%s world_dirty=%s generating=%s dlg.visible=%s" % [bridge.has_world, bridge.world_dirty, bridge.generating, dlg.visible])
	dlg.get_ok_button().pressed.emit()
	for i in 900:
		if fin[0]:
			break
		await get_tree().process_frame
		if i == 90:
			var shown := PackedStringArray()
			for w in app.find_children("*", "Window", true, false):
				if (w as Window).visible:
					shown.append("%s<%s>" % [(w as Window).title, w.get_class()])
			_log("DBG 90 frames after press: generating=%s visible windows=%s" % [bridge.generating, ", ".join(shown)])
	if not fin[0]:
		_log("DBG HANG: no generation_finished within 900 frames")
		_finish()
		return
	await _frames(8)
""")
rep("_newworld_sync_probe.gd",
"""	bridge = app.bridge
	dlg = app.new_world_dialog
""",
"""	bridge = app.bridge
	dlg = app.new_world_dialog
	bridge.dirty_changed.connect(func(v): _log("DBG dirty_changed %s at %s" % [v, str(get_stack().slice(0, 6))]))
""")

# B. exportdialog: close the section-5 read handle (experiment)
rep("_exportdialog_probe.gd",
"""	var sig := f.get_buffer(8) if f != null else PackedByteArray()
""",
"""	var sig := f.get_buffer(8) if f != null else PackedByteArray()
	if f != null:
		f.close()
	print("DBG closed the section-5 read handle")
""")

# C. lmglyph: what the L13 pick sees
rep("_lmglyph_probe.gd",
"""		_check("L13 pointing at the landmark's centre picks the landmark", ov._pick_mark(lpt, interior, rect)["l"] == 0)""",
"""		_p("DBG L13 pick=%s lh=%s s=%s ih=%s ph=%s drawn_l=%s drawn_s=%s" % [ov._pick_mark(lpt, interior, rect), ov._hit_test_landmark(lpt, interior, rect), ov._hit_test_settlement(lpt, interior, rect), ov._hit_test_icon(lpt, interior, rect), ov._hit_test_poi(lpt, interior, rect), ov._drawn_under("l", int(ov._hit_test_landmark(lpt, interior, rect)[0]), lpt, rect), ov._drawn_under("s", si, lpt, rect)])
		_check("L13 pointing at the landmark's centre picks the landmark", ov._pick_mark(lpt, interior, rect)["l"] == 0)""")

# D. townpins: where the P1 sample is, and who shares the P3 fan
rep("_townpins_probe.gd",
"""						_p("  faction mismatch %s i=%d kind=%s got=%s want=%s r=%.2f" % [tag, i, tier, str(got), str(ov._faction_color(int(ov._settlements[i]["faction"]))), float(inf["r"])])""",
"""						_p("  faction mismatch %s i=%d kind=%s got=%s want=%s r=%.2f" % [tag, i, tier, str(got), str(ov._faction_color(int(ov._settlements[i]["faction"]))), float(inf["r"])])
						_p("  DBG mismatch sample global px=%s" % [ov.get_global_transform() * Vector2(inf["sample"])])""")
rep("_townpins_probe.gd",
"""		_p("TILT %s %.1f %.1f" % [style, rad_to_deg(ta), rad_to_deg(tb)])""",
"""		_p("TILT %s %.1f %.1f" % [style, rad_to_deg(ta), rad_to_deg(tb)])
		var fsa: Dictionary = ov._fan(nrect)["s_a"]
		var fan_dbg := PackedStringArray()
		for kk in fsa:
			if absf(float(fsa[kk])) > 0.001 or int(kk) == cap or int(kk) == ni:
				var sx: Dictionary = two[int(kk)]
				fan_dbg.append("%d:%s@(%s,%s)=%.1f" % [int(kk), String(ov._settle_display_kind(sx)), str(sx["x"]), str(sx["y"]), rad_to_deg(float(fsa[kk]))])
		_p("DBG P3 %s cap=%d twin=%d fan s_a=[%s] keys_with_cap_twin_absent=%s" % [style, cap, ni, ", ".join(fan_dbg), str(not fsa.has(cap) or not fsa.has(ni))])
		var cs: Dictionary = two[cap]
		var near := PackedStringArray()
		for kk in two.size():
			var o: Dictionary = two[kk]
			if kk != cap and absi(int(o["x"]) - int(cs["x"])) <= 12 and absi(int(o["y"]) - int(cs["y"])) <= 12:
				near.append("%d:%s@(%s,%s) hidden=%s" % [kk, String(ov._settle_display_kind(o)), str(o["x"]), str(o["y"]), str(ov._settlement_declutter_hidden(kk, nrect))])
		_p("DBG P3 %s neighbours within 12 cells of cap: %s" % [style, ", ".join(near)])""")

# E. fgui2_walk: the windows' content minimum
rep("_fgui2_walk_probe.gd",
"""func _check_window(w: Window, title: String) -> void:
	var win_rect := Rect2(Vector2.ZERO, Vector2(w.size))
""",
"""func _check_window(w: Window, title: String) -> void:
	var win_rect := Rect2(Vector2.ZERO, Vector2(w.size))
	if title.contains("Stylus") or title.contains("GENERATION"):
		var kids := PackedStringArray()
		for ch in w.get_children():
			if ch is Control:
				kids.append("%s min=%s size=%s" % [ch.get_class(), (ch as Control).get_combined_minimum_size(), (ch as Control).size])
		print("WALK DBG %s size=%s wrap=%s content_min=%s scale=%s kids=[%s]" % [title, w.size, w.wrap_controls, w.get_contents_minimum_size(), w.content_scale_factor, " | ".join(kids)])
""")

# F. factionhub: raw-copy strip (the _claimsabsent_probe helper) instead of the ZIPReader repack
ca = (P / "_claimsabsent_probe.gd").read_text(encoding="utf-8")
m = re.search(r"^func _strip\(.*?^\treturn dropped\n", ca, re.S | re.M)
fn = m.group(0).replace("func _strip(", "func _strip_raw(")
rep("_factionhub_probe.gd",
"""	_ok("FH9 NOGRID control -- the claim grid was taken out of the copy", _strip_entries(path, stripped, "rasters/territory.") >= 1)""",
"""	print("DBG FH9 using the raw-copy strip")
	_ok("FH9 NOGRID control -- the claim grid was taken out of the copy", _strip_raw(path, stripped, "rasters/territory.") >= 1)""")
f = P / "_factionhub_probe.gd"
f.write_text(f.read_text(encoding="utf-8") + "\n\n" + fn, encoding="utf-8")

# G. civilcensus: reach CIVIL by the phone's domain tab (the path MS-4 left)
rep("_civilcensus_probe.gd",
"""		var can: bool = pm != null and pm.has_method("_go_civilization")""",
"""		var can: bool = _app.has_method("_switch_domain_from_tab")
		print("  DBG PhoneMenu has _go_civilization=%s; using the domain tab's _switch_domain_from_tab" % [pm != null and pm.has_method("_go_civilization")])""")
rep("_civilcensus_probe.gd",
"""			pm.call("_go_civilization")""",
"""			_app.call("_switch_domain_from_tab", "civilization")""")
print("ok")
