extends "res://_themeflip_probe.gd"
## Merge-12 window check, part b (2026-12-24): `_themeflip_probe.gd`'s `flip` leg (dark, light, dark, light, dark; every colour held to
## the token tables) run with a WORLD OPEN (the populated fixture), both docks showing and three windows open (About, Shortcuts, New
## world), and the map picture hashed after every flip: the palette must not touch it. Windowed, scratch APPDATA, window lock.
##   --path . --resolution 1600x900 res://_wflip_probe.tscn -- --leg world --world <populated .ctl> [--theme light]
## `--theme light` = the colours the owner's last session left: the shell then starts in light, the leg forces dark first, as `flip` does.
## `RESULT fails=N` is the result; no RESULT line = no result.

var _hashes: Array[String] = []


func _map_hash() -> String:
	var t: Texture2D = app.bridge.color_texture()
	if t == null: return "no texture"
	var img := t.get_image()
	var hc := HashingContext.new()
	hc.start(HashingContext.HASH_MD5)
	hc.update(img.get_data())
	return "%s %s" % [hc.finish().hex_encode(), img.get_size()]


func _flip() -> void:
	await super._flip()
	_hashes.append(_map_hash())
	if _hashes.size() == 2:
		## Who carries an `icon_hover_pressed_color` override: names the buttons a DIFF line only gives by path.
		for b in app.find_children("*", "Button", true, false):
			if (b as Button).has_theme_color_override("icon_hover_pressed_color") and (b as Button).is_visible_in_tree():
				print("MEAS hover-pressed override: '%s' tooltip '%s' path %s script %s colour %s" % [(b as Button).text, (b as Button).tooltip_text, "/".join(PackedStringArray(String(b.get_path()).split("/").slice(-6))), (b.get_script() as Script).resource_path if b.get_script() != null else "-", (b as Button).get_theme_color("icon_hover_pressed_color").to_html(false)])
	if _hashes.size() == 3:
		## After the second flip (dark again): who is the ColorRect that came back white, and what are the tab containers' windows.
		for cr in app.find_children("*", "ColorRect", true, false):
			if (cr as ColorRect).color.is_equal_approx(Color(1, 1, 1, 0x8c / 255.0)):
				print("MEAS white scrim: %s visible=%s in_tree_visible=%s size %s parent %s script %s" % ["/".join(PackedStringArray(String(cr.get_path()).split("/").slice(-5))), cr.visible, cr.is_visible_in_tree(), (cr as Control).size, cr.get_parent().name, (cr.get_script() as Script).resource_path if cr.get_script() != null else "-"])
		for tc in app.find_children("*", "TabContainer", true, false):
			if (tc as TabContainer).has_theme_stylebox_override("tab_selected"):
				var wn: Node = tc
				while wn != null and not (wn is Window): wn = wn.get_parent()
				print("MEAS tab container with an override: %s visible=%s window %s" % ["/".join(PackedStringArray(String(tc.get_path()).split("/").slice(-4))), tc.is_visible_in_tree(), wn.name if wn != null else "-"])
	print("MAPHASH after flip %d: %s" % [_hashes.size() - 1, _hashes[-1]])


func _leg_world() -> void:
	var path := _arg("--world")
	_ok("CONTROL: the world fixture opened", path != "" and app._load_project(path), path)
	await _frames(40)
	app.open_about()
	await _frames(8)
	app.open_shortcuts()
	await _frames(8)
	_hashes.append(_map_hash())
	print("MAPHASH before: %s" % _hashes[0])
	_ok("CONTROL: a map is drawn", _hashes[0] != "no texture" and not _hashes[0].begins_with("d41d8cd9"), _hashes[0])
	var open_wins := 0
	for w in app.find_children("*", "Window", true, false):
		if (w as Window).visible: open_wins += 1
	print("MEAS windows open before the flips (About, Shortcuts): %d; the flip leg opens New world as the third" % open_wins)
	_ok("CONTROL: two windows are open", open_wins >= 2, str(open_wins))
	print("MEAS dark at the start: %s" % DccTheme.is_dark())
	await _leg_flip()
	var wins := 0
	for w in app.find_children("*", "Window", true, false):
		if (w as Window).visible: wins += 1
	_ok("CONTROL: the three windows are still open after four flips", wins >= 3, str(wins))
	var same := true
	for h in _hashes: same = same and h == _hashes[0]
	_ok("the map picture is the same before and after each of the four flips", same and _hashes.size() >= 5, "%d pictures (6 from a light start: the leg flips to dark first)" % _hashes.size())
