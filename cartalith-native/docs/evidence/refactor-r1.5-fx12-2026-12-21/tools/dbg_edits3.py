"""Scratch-only (C:/cw/fx12dbg): why L13's synthetic landmark is not hit."""
import pathlib
f = pathlib.Path("C:/cw/fx12dbg/godot-project/_lmglyph_probe.gd")
t = f.read_text(encoding="utf-8")
old = """		_check("L13 pointing at the landmark's centre picks the landmark", ov._pick_mark(lpt, interior, rect)["l"] == 0)"""
new = """		var lm0: Dictionary = ov._landmarks[0]
		var lfp: Array = ov._landmark_footprint(lm0, DccSettings.markers_are_circles())
		_p("DBG2 L13 visible=%s shown=%s hidden=%s in_interior=%s lpt=%s nudged=%s tilt=%.1f lift=%.1f footprint=%s settle_pos=%s s_tilt=%.1f" % [ov._landmarks_visible, ov._landmark_shown(lm0), ov._lm_hidden(0, rect), interior.has_point(lpt), lpt, ov._nudged_lm(0, lpt, rect), rad_to_deg(ov._tilt_lm(0, rect)), ov._lift_lm(0, rect), lfp, ov._settle_pos(sets[si], rect), rad_to_deg(ov._tilt_s(si, rect))])
""" + old
assert t.count(old) == 1
f.write_text(t.replace(old, new), encoding="utf-8")
print("ok")
