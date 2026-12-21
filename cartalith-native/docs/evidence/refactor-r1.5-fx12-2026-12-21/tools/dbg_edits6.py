"""Scratch-only (C:/cw/fx12dbg): where FH9 MOVE's real click lands on tablet."""
import pathlib
f = pathlib.Path("C:/cw/fx12dbg/godot-project/_factionhub_probe.gd")
t = f.read_text(encoding="utf-8")
old = """	var via_vp := embedder != null and embedder != get_tree().root
"""
new = old + """	print("DBGCLICK btn=%s text=%s rect=%s win=%s<%s> win.pos=%s embedded=%s final=%s origin=%s pt=%s via_vp=%s embedder=%s btns_in_dialog=%s" % [btn.get_path(), btn.text, btn.get_global_rect(), win.title if win != null else "-", win.get_class() if win != null else "-", win.position if win != null else Vector2i.ZERO, win.is_embedded() if win != null else false, win.get_final_transform() if win != null else Transform2D(), origin, pt, via_vp, embedder])
"""
assert t.count(old) == 1
t = t.replace(old, new)
old2 = """		await _click(mbtn, origin)
		await _frames(6)
"""
new2 = """		var all_move := PackedStringArray()
		for db in dbtns:
			all_move.append("%s vis=%s rect=%s" % [(db as Button).text, (db as Button).is_visible_in_tree(), (db as Button).get_global_rect()])
		print("DBGCLICK dialog=%s<%s> pos=%s size=%s buttons=[%s]" % [mdlg.title, mdlg.get_class(), mdlg.position, mdlg.size, " | ".join(all_move)])
		await _click(mbtn, origin)
		var hov = mdlg.gui_get_hovered_control() if mdlg.has_method("gui_get_hovered_control") else null
		var hov2 = mbtn.get_viewport().gui_get_hovered_control() if mbtn.get_viewport().has_method("gui_get_hovered_control") else null
		print("DBGCLICK after click: dialog visible=%s hovered(dialog)=%s hovered(btn vp)=%s" % [mdlg.visible, hov.get_path() if hov != null else "null", hov2.get_path() if hov2 != null else "null"])
		await _frames(6)
"""
assert t.count(old2) == 1
t = t.replace(old2, new2)
f.write_text(t, encoding="utf-8")
print("ok")
