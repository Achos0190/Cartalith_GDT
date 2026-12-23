"""Makes `_s3v_fh.gd` in a project copy: the faction hub probe, which also writes, at the Relations frame, which letter lies
on a pixel and where its glyph sits in the font's atlas. With S3V_WARM text is drawn once, off the visible page, before the
hub opens: another order of earlier drawing and nothing else. usage: mkfh.py <godot-project>"""
import sys, pathlib
P = pathlib.Path(sys.argv[1]); s = (P/"_factionhub_probe.gd").read_text(encoding="utf-8").replace("\r\n", "\n")
a = '	tex.get_image().save_png(dir.path_join("factionhub_%s.png" % tag))\n'; assert s.count(a) == 1
s = s.replace(a, a + '	if tag.ends_with("_relations"):\n		_s3v_dump()\n		await _s3v_again()\n')
i = s.index("func _shot(tag: String) -> void:"); 
s = s[:i] + '''var _s3v_n := 0
func _s3v_labels(n: Node, out: Array) -> void:
	if n is Label and (n as Label).is_visible_in_tree():
		out.append(n)
	for c in n.get_children(true):
		_s3v_labels(c, out)

## The letter on the pixel S3V_AT, its glyph in every size of its font: place in the atlas, and a hash of its own pixels there.
func _s3v_dump() -> void:
	var at := Vector2(930.5, 1235.5)
	var all := []
	_s3v_labels(_vp if _vp != null else get_tree().root, all)
	var ts := TextServerManager.get_primary_interface()
	for l: Label in all:
		var t := l.get_screen_transform()
		if not (t * Rect2(Vector2.ZERO, l.size)).has_point(at):
			continue
		for i in l.text.length():
			var b: Rect2 = t * l.get_character_bounds(i)
			if b.size.x <= 0.0 or at.x < b.position.x - 1.5 or at.x > b.end.x + 1.5 or at.y < b.position.y or at.y > b.end.y:
				continue
			print("GLYPH label '%s' letter '%s' (%d) box %s font size %d scale %s" % [l.text.left(60), l.text[i], i, b, l.get_theme_font_size("font_size"), t.get_scale()])
			var up: Node = l
			while up != null:
				if up is CanvasItem:
					var tr: Transform2D = (up as CanvasItem).get_transform()
					print("CHAIN %s %s xf %s at %s mod %s z %d" % [up.get_class(), up.get_script().resource_path.get_file() if up.get_script() != null else "", var_to_bytes(tr).hex_encode().substr(16), tr.origin, var_to_bytes((up as CanvasItem).modulate * (up as CanvasItem).self_modulate).hex_encode().substr(16), (up as CanvasItem).z_index])
				elif up is Window:
					print("CHAIN window ", up.get_class(), " pos ", (up as Window).position, " size ", (up as Window).size, " scale ", (up as Window).content_scale_factor, " ", var_to_bytes((up as Window).get_final_transform()).hex_encode().substr(16))
				up = up.get_parent()
			print("CHAIN screen ", var_to_bytes(t).hex_encode().substr(16))
			for rid in l.get_theme_font("font").get_rids():
				for sz in ts.font_get_size_cache_list(rid):
					var g := ts.font_get_glyph_index(rid, sz.x, l.text.unicode_at(i), 0)
					for gi in ts.font_get_glyph_list(rid, sz):
						if (gi & 0xffffff) != g:
							continue
						var uv: Rect2 = ts.font_get_glyph_uv_rect(rid, sz, gi)
						var tx: int = ts.font_get_glyph_texture_idx(rid, sz, gi)
						var img: Image = ts.font_get_texture_image(rid, sz, tx) if tx >= 0 else null
						var own := img.get_region(Rect2i(uv)).get_data().hex_encode().md5_text().left(12) if img != null and uv.has_area() else "-"
						if img != null and sz.x == 24:
							img.save_png(OS.get_environment("FACTIONHUB_SHOT_DIR").path_join("../atlas_%d.png" % _s3v_n))
							var near := img.get_region(Rect2i(uv).grow(2).intersection(Rect2i(Vector2i.ZERO, img.get_size()))).get_data().hex_encode().md5_text().left(12)
							print("ATLAS %d mipmaps %s subpixel %d page %s hash %s, the letter with 2 px round it %s; glyphs on it %d" % [_s3v_n, ts.font_get_generate_mipmaps(rid), ts.font_get_subpixel_positioning(rid), img.get_size(), img.get_data().hex_encode().md5_text().left(12), near, ts.font_get_glyph_list(rid, sz).size()])
							_s3v_n += 1
						print("GLYPH   size %s glyph %d sub %d atlas %d uv %s of %s pixels %s" % [sz, g, gi >> 27, tx, uv, img.get_size() if img != null else "-", own])

func _s3v_px() -> String:
	await _frames(3)
	await RenderingServer.frame_post_draw
	var im: Image = (_vp.get_texture() if _vp != null else get_viewport().get_texture()).get_image()
	return str([1234, 1235, 1236].map(func(y): return [im.get_pixel(930, y).r8, im.get_pixel(930, y).g8, im.get_pixel(930, y).b8]))

## The three pixels again and again in ONE process, with no script changed: as it stands; after everything is drawn anew; and with
## more things to draw UNDER the hub, which covers the whole screen, so that nothing of them can be seen. Only if S3V_AGAIN is set.
func _s3v_again() -> void:
	if OS.get_environment("S3V_AGAIN") == "":
		return
	for i in 3:
		print("AGAIN as it stands %d %s" % [i, await _s3v_px()])
	_app.viewport.overlay.queue_redraw()
	print("AGAIN the map drawn anew ", await _s3v_px())
	var root: Node = _vp if _vp != null else get_tree().root
	var under := CanvasLayer.new()
	under.layer = -100
	root.add_child(under)
	var was := 0
	for n in [1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 24, 32, 64, 128, 256]:
		for k in n - was:
			var r := ColorRect.new()
			r.size = Vector2(3, 3)
			r.position = Vector2(400 + was + k, 900)
			under.add_child(r)
		was = n
		print("AGAIN %d squares under the hub %s" % [n, await _s3v_px()])
	under.queue_free()
	print("AGAIN squares gone ", await _s3v_px())

## Text drawn once in the fonts of the shell, in a corner nobody photographs, then taken away.
func _s3v_warm() -> void:
	var w := OS.get_environment("S3V_WARM")
	if w == "":
		return
	var root: Node = _vp if _vp != null else get_tree().root
	var all := []
	_s3v_labels(root, all)
	var seen := {}
	var box := CanvasLayer.new()
	root.add_child(box)
	for l: Label in all:
		var k := [l.get_theme_font("font"), l.get_theme_font_size("font_size")]
		if seen.has(k):
			continue
		seen[k] = true
		var n := Label.new()
		n.text = w
		n.add_theme_font_override("font", k[0])
		n.add_theme_font_size_override("font_size", k[1])
		n.scale = l.get_screen_transform().get_scale()
		box.add_child(n)
	await _frames(4)
	box.queue_free()
	await _frames(2)
	print("GLYPH warmed '%s' in %d fonts" % [w, seen.size()])


''' + s[i:]
print([l for l in s.splitlines() if "_identity" in l][:2])
b = '	await _shot("%s_identity" % ("phone" if _phone else "desktop"))\n'; assert s.count(b) == 1
s = s.replace(b, '	await _s3v_warm()\n' + b)
(P/"_s3v_fh.gd").write_text(s, encoding="utf-8", newline="\n")
(P/"_s3v_fh.tscn").write_text((P/"_factionhub_probe.tscn").read_text(encoding="utf-8").replace("_factionhub_probe.gd", "_s3v_fh.gd"), encoding="utf-8", newline="\n")
