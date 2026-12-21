"""Scratch-only (C:/cw/fx12dbg2): which of _lm_hidden's two gates hides L13's landmark."""
import pathlib
f = pathlib.Path("C:/cw/fx12dbg2/godot-project/_lmglyph_probe.gd")
t = f.read_text(encoding="utf-8")
old = """		_check("L13 pointing at the landmark's centre picks the landmark", ov._pick_mark(lpt, interior, rect)["l"] == 0)"""
new = """		_p("DBG3 L13 town_hidden=%s declutter_hidden=%s town_zoom_reached=%s declutter_enabled=%s off_cells=%d cell_km=%.3f town_half_km=%.3f" % [ov._lm_town_hidden(0, rect), ov._lm_declutter_hidden(0, rect), ov._town_layer_zoom_reached(rect), ov.declutter_enabled, off, ov._map_width_km / float(ov._gw), ov._town_half_km(sets[si])])
""" + old
assert t.count(old) == 1
f.write_text(t.replace(old, new), encoding="utf-8")
print("ok")
