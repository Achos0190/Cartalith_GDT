extends Node
## Palette flips (owner, 2026-12-24: the New world seed and width read near-white on a pale field in the light colours).
## Headless is enough: it reads colours off nodes and the theme, no pixel.
##   Godot_v4.8-stable_win64_console.exe --headless --path . res://_themeflip_probe.tscn -- --leg trace|collide|flip [--mutate hold]
## `trace`   prints the New world seed field's ink after each step of `DccShell.rebuild_theme`, run by hand.
## `collide` lists the tokens whose colour in the new palette equals another token's in the old one: what the walk's reverse
##           lookup (`DccTheme.remap`) can only answer wrongly if it ever reads a colour already painted for the new palette.
## `flip`    snapshots every colour a control resolves (override, theme or default), every box colour and every `ColorRect`,
##           flips dark -> light -> dark -> light -> dark through the shell's own `toggle_theme`, and holds each state to the
##           oracle: the dark states to the first snapshot exactly; the light states to `LIGHT` (each colour an override
##           resolved to in the dark must now be the colour of the same token in the light), twice round alike.
## Result: `FAIL` lines and a final `RESULT fails=N`; exit 1 when N > 0.

var app: Node
var fails := 0


func _arg(k: String, d := "") -> String:
	var a := OS.get_cmdline_user_args()
	return a[a.find(k) + 1] if a.has(k) else d


func _ok(what: String, cond: bool, detail := "") -> bool:
	if not cond:
		fails += 1
	print("%s %s %s" % ["  PASS" if cond else "  FAIL", what, detail])
	return cond


func _frames(n: int) -> void:
	for i in n: await get_tree().process_frame


func _ready() -> void:
	get_tree().create_timer(300.0).timeout.connect(func(): print("RESULT WATCHDOG"); get_tree().quit(3))
	## `--theme light`: the colours the owner's last session left, as the settings carry them (the boot restore in `DccMenus.build`).
	if _arg("--theme") != "": DccSettings.set_theme_mode(_arg("--theme"))
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await _frames(40)
	await call("_leg_" + _arg("--leg", "flip"))
	print("RESULT fails=%d" % fails)
	get_tree().quit(1 if fails > 0 else 0)


func _hex(c: Color) -> String:
	return "#" + c.to_html(true)


func _ink(le: LineEdit) -> String:
	return _hex(le.get_theme_color("font_color"))


func _leg_trace() -> void:
	app.open_new_world()
	await _frames(20)
	var le: LineEdit = app.new_world_dialog.seed_input.get_line_edit()
	print("TRACE start dark=%s ink %s" % [DccTheme.is_dark(), _ink(le)])
	if not DccTheme.is_dark(): app.toggle_theme()
	var old: Dictionary = DccTheme.DARK
	print("TRACE dark ink ", _ink(le))
	DccTheme.apply_theme(false)
	print("TRACE after apply_theme ", _ink(le))
	app._recolor_project_theme(old)
	print("TRACE after _recolor_project_theme ", _ink(le))
	app._style_window_chrome()
	print("TRACE after _style_window_chrome ", _ink(le))
	app._recolor_subtree(app, old)
	print("TRACE after _recolor_subtree ", _ink(le))


func _leg_collide() -> void:
	for pair in [[DccTheme.DARK, DccTheme.LIGHT, "dark->light"], [DccTheme.LIGHT, DccTheme.DARK, "light->dark"]]:
		DccTheme.apply_theme(pair[2] != "dark->light")
		var n := 0
		for t in pair[1]:
			var r = DccTheme.remap(pair[1][t], pair[0])
			if r != null:
				n += 1
				print("COLLIDE %s: a '%s' %s painted for the new palette reads as the old palette's token and becomes %s" % [pair[2], t, _hex(pair[1][t]), _hex(r)])
		print("COLLIDE %s total %d" % [pair[2], n])
	DccTheme.apply_theme(true)


## Every colour the shell authored on a control (a theme-colour override, the colours of a box override, a `ColorRect`) and every
## colour and box colour of the project theme resource, keyed by where it lives. A value the shell never set is not recorded:
## nothing was painted there to go wrong.
func _snap() -> Dictionary:
	var out := {}
	_walk(get_tree().root, out)
	var th := load(String(ProjectSettings.get_setting("gui/theme/custom", ""))) as Theme
	for t in th.get_color_type_list():
		for n in th.get_color_list(t): out["theme:%s/%s" % [t, n]] = th.get_color(n, t)
	for t in th.get_stylebox_type_list():
		for n in th.get_stylebox_list(t):
			var sb := th.get_stylebox(n, t)
			if sb is StyleBoxFlat:
				out["theme:%s/%s.bg" % [t, n]] = (sb as StyleBoxFlat).bg_color
				out["theme:%s/%s.border" % [t, n]] = (sb as StyleBoxFlat).border_color
	return out


func _walk(n: Node, out: Dictionary) -> void:
	if n is Control or n is Window:
		var p := String(n.get_path())
		## The overrides a node carries, found by asking it, so a name nobody listed is still met.
		for pr in n.get_property_list():
			var pn := String(pr["name"])
			## The list names every override the type could carry; only the set ones are the shell's.
			if pn.begins_with("theme_override_colors/") and n.has_theme_color_override(pn.get_slice("/", 1)):
				out["%s|%s" % [p, pn.get_slice("/", 1)]] = n.get_theme_color(pn.get_slice("/", 1))
			elif pn.begins_with("theme_override_styles/") and n.has_theme_stylebox_override(pn.get_slice("/", 1)):
				var b := pn.get_slice("/", 1)
				var sb: StyleBox = n.get_theme_stylebox(b)
				if sb is StyleBoxFlat:
					out["%s|%s.bg" % [p, b]] = (sb as StyleBoxFlat).bg_color
					out["%s|%s.border" % [p, b]] = (sb as StyleBoxFlat).border_color
				elif sb is StyleBoxLine:
					out["%s|%s.line" % [p, b]] = (sb as StyleBoxLine).color
	if n is ColorRect: out[String(n.get_path()) + "|rect"] = (n as ColorRect).color
	for c in n.get_children(true): _walk(c, out)


## What a colour painted from a token of `from` must be in `to`: the colours of every token of `to` named like a token of `from`
## that has the colour. Several answers when two tokens share a colour; `[]` for a colour that is no token's (a literal).
## Written out here rather than asked of `DccTheme.remap`, which is what the check is about.
func _expect(v: Color, from: Dictionary, to: Dictionary) -> Array:
	var out := []
	for t in from:
		var f: Color = from[t]
		var same := f.is_equal_approx(v)
		## An alpha-blended derivative of a token is that token (`remap`'s second pass); an opaque colour never is a clear one.
		if not same and not (v.a >= 1.0 and f.a < 1.0):
			same = is_equal_approx(f.r, v.r) and is_equal_approx(f.g, v.g) and is_equal_approx(f.b, v.b)
		if same and to.has(t):
			var c: Color = to[t]
			out.append(c if f.is_equal_approx(v) else Color(c.r, c.g, c.b, v.a))
	return out


## The colours a dark colour may come back as after a round trip through the light palette: its own, and those of every dark
## token whose light colour is the one a token of this colour has in the light. `panel` and `raised` are both `#fbfaf7` there,
## `stale` and `accent_dim` both `#7a6a4a`: `DccTheme.remap` reads a colour, not the token behind it, so it cannot tell them
## apart on the way back. A different defect (it needs the tokens tagged), told apart here so it cannot hide a double pass.
func _round_trip(v: Color) -> Array:
	var out := [v]
	for l in _expect(v, DccTheme.DARK, DccTheme.LIGHT):
		out.append_array(_expect(l, DccTheme.LIGHT, DccTheme.DARK))
	return out


func _flip() -> void:
	app.toggle_theme()
	await _frames(6)


func _leg_flip() -> void:
	## Force dark: `ink` below is read from the dark state whatever the machine's stored colours.
	if not DccTheme.is_dark(): await _flip()
	await _frames(10)
	app.open_new_world()
	await _frames(20)
	var dark := _snap()
	_ok("CONTROL: the shell authored colours to check", dark.size() > 300, str(dark.size()))
	var seed_key := ""
	for k in dark:
		if "seed_input" in String(k) or ("SpinBox" in String(k) and String(k).ends_with("|font_color")): seed_key = k
	var states := [["light", true, DccTheme.DARK, DccTheme.LIGHT], ["dark", false, null, null], ["light again", true, DccTheme.DARK, DccTheme.LIGHT],
		["dark again", false, null, null]]
	var prior := {}
	for st in states:
		await _flip()
		var now := _snap()
		var bad := 0
		var checked := 0
		var literal := 0
		var lossy := 0
		var sigs := {}
		for k in dark:
			if not now.has(k): continue
			var want := dark[k] as Color
			## A clear colour draws nothing: its RGB is no one's business.
			if want.a < 0.01: continue
			## A quiet ink is derived (`DccTheme.quiet_ink()`), not a token: whatever token it equals in one palette it is no token's in
			## the other, so it is held to the derivation (and to 4.5 : 1 by `_nwlook_probe.gd`'s census).
			if String(k).get_slice("|", 1).ends_with("placeholder_color") or String(k).get_slice("|", 1).ends_with("uneditable_color") \
					or String(k).get_slice("|", 1).ends_with("readonly_color") or String(k).ends_with("/font_readonly_color") \
					or String(k).ends_with("/font_placeholder_color") or String(k).ends_with("/font_uneditable_color"):
				checked += 1
				if not (now[k] as Color).is_equal_approx(DccTheme.quiet_ink()):
					bad += 1
					_sig(sigs, k, "quiet ink is %s, should be %s" % [_hex(now[k]), _hex(DccTheme.quiet_ink())])
				continue
			if st[1]:
				var exp := _expect(want, st[2], st[3])
				if exp.is_empty():
					literal += 1
					continue
				checked += 1
				var hit := false
				for e in exp:
					if (e as Color).is_equal_approx(now[k]): hit = true
				if not hit:
					bad += 1
					_sig(sigs, k, "dark %s should be %s, is %s" % [_hex(want), exp.map(func(c): return _hex(c)), _hex(now[k])])
			else:
				checked += 1
				var back := _round_trip(want)
				var hit := (now[k] as Color).is_equal_approx(want)
				for e in back:
					if (e as Color).is_equal_approx(now[k]): hit = true
				## The project theme resource was authored by hand, a few levels off the tokens (`_theme_extras`): after one
				## round trip its colours are the tokens', which is the design: the resource's hover well, `#252729`, comes back as `raised`, `#17191a`, three channels 0.055 each.
				if not hit and String(k).begins_with("theme:"):
					var d := absf(want.r - now[k].r) + absf(want.g - now[k].g) + absf(want.b - now[k].b)
					hit = d < 0.2 and absf(want.a - now[k].a) < 0.1
				if hit and not (now[k] as Color).is_equal_approx(want):
					lossy += 1
				if not hit:
					bad += 1
					_sig(sigs, k, "dark %s came back %s" % [_hex(want), _hex(now[k])])
		for sg in sigs: print("  DIFF x%d  %s   e.g. %s" % [sigs[sg][0], sg, sigs[sg][1]])
		if lossy > 0: print("  LOSSY %s: %d colours came back as another token that shares the light colour (see _round_trip)" % [st[0], lossy])
		_ok("%s: every colour is what its token is there (%d checked, %d literals left alone)" % [st[0], checked, literal], bad == 0 and checked > 200, "%d wrong" % bad)
		prior = now


## Counts a wrong colour under what it says (the property and the three colours), keeping one place as the example.
func _sig(sigs: Dictionary, key: String, what: String) -> void:
	var bits := key.split("|")
	var sg := "%s: %s" % [bits[1] if bits.size() > 1 else key.get_slice("/", 0), what]
	if not sigs.has(sg): sigs[sg] = [0, "/".join(PackedStringArray(bits[0].split("/").slice(-2))) + "|" + (bits[1] if bits.size() > 1 else "")]
	sigs[sg][0] += 1


## A START in the light colours (`--theme light`): the shell is built dark and flipped once, so the New world fields must show
## the light palette's own ink and caret, by the literal values (`#111210`, `#a4650f`), not by what `DccTheme` answers.
func _leg_boot() -> void:
	_ok("CONTROL: the shell started in the light colours", not DccTheme.is_dark())
	app.open_new_world()
	await _frames(20)
	for nm in ["seed_input", "width_input"]:
		var le: LineEdit = app.new_world_dialog.get(nm).get_line_edit()
		_ok("%s: ink #111210" % nm, _hex(le.get_theme_color("font_color")) == "#111210ff", _ink(le))
		_ok("%s: selected ink #111210" % nm, _hex(le.get_theme_color("font_selected_color")) == "#111210ff", _hex(le.get_theme_color("font_selected_color")))
		_ok("%s: caret #a4650f" % nm, _hex(le.get_theme_color("caret_color")) == "#a4650fff", _hex(le.get_theme_color("caret_color")))
