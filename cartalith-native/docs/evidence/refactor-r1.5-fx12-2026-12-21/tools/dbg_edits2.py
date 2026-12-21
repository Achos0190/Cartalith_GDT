"""Scratch-only debug prints, batch 3 (C:/cw/fx12dbg2 only; never committed): settle state at each shot."""
import pathlib
P = pathlib.Path("C:/cw/fx12dbg2/godot-project")
STATE = '''func _dbg_state(a: Node) -> String:
	var toasts := PackedStringArray()
	for n in a.find_children("*", "Control", true, false):
		var c := n as Control
		if c.z_index == 50 and c.is_visible_in_tree():
			toasts.append("%s a=%.2f" % [c.get_global_rect(), c.modulate.a])
	var bo = a.get("busy_overlay")
	var busy := "none" if bo == null else "%s/a=%.2f/finishing=%s" % [bo.visible, bo.modulate.a, str(bo.get("_finishing"))]
	var vh = a.get("viewport")
	var lp = vh.lod_pending() if vh != null and vh.has_method("lod_pending") else -1
	return "lod_pending=%s busy=%s toasts=[%s] t=%d" % [lp, busy, " ; ".join(toasts), Time.get_ticks_msec()]
'''
def rep(fn, old, new, append=None):
    f = P / fn
    t = f.read_text(encoding="utf-8")
    assert t.count(old) == 1, (fn, old[:60], t.count(old))
    t = t.replace(old, new)
    if append:
        t += "\n\n" + append
    f.write_text(t, encoding="utf-8")

rep("_lmglyph_probe.gd", """	img.save_png(_out.path_join(name))
""", """	img.save_png(_out.path_join(name))
	_p("DBG shot %s %s" % [name, _dbg_state(app)])
""", STATE)
rep("_townpins_probe.gd", """	img.save_png(_out.path_join("%s_%s_%s" % [_tag, _form, name]))
""", """	img.save_png(_out.path_join("%s_%s_%s" % [_tag, _form, name]))
	_p("DBG shot %s %s" % [name, _dbg_state(app)])
""", STATE)
rep("_declutter_probe.gd", """	_vp.get_texture().get_image().save_png(_out.path_join("%s_%s_%s" % [_tag, _form, name]))
""", """	_vp.get_texture().get_image().save_png(_out.path_join("%s_%s_%s" % [_tag, _form, name]))
	_p("DBG shot %s %s" % [name, _dbg_state(app)])
""", STATE)
rep("_ctxphone_probe.gd", """	img.save_png(dir.path_join("ctxphone_%s.png" % tag))
""", """	img.save_png(dir.path_join("ctxphone_%s.png" % tag))
	print("DBG shot %s %s" % [tag, _dbg_state(app)])
""", STATE)
rep("_factionhub_probe.gd", """	tex.get_image().save_png(dir.path_join("factionhub_%s.png" % tag))
""", """	tex.get_image().save_png(dir.path_join("factionhub_%s.png" % tag))
	print("DBG shot %s %s" % [tag, _dbg_state(_app)])
	if tag.ends_with("economy") or tag.ends_with("relations") or tag.ends_with("after_generate") or tag.ends_with("territory"):
		var root: Node = _vp if _vp != null else get_tree().root
		for n in root.find_children("*", "Control", true, false):
			var c := n as Control
			if not c.is_visible_in_tree():
				continue
			var r := c.get_global_rect()
			if r.end.y >= 740.0 and r.size.y < 200.0 and r.size.x > 4.0:
				print("DBGRECT %s %s %s %s" % [tag, str(root.get_path_to(c)).right(90), c.get_class(), r])
""", STATE)
print("ok")
