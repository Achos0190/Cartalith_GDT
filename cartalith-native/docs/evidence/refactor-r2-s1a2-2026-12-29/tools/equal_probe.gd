extends SceneTree
## S1-a2: each body the step deleted (`old_bodies.gd`, cut from the parent by `make_old.py`) against the one that replaced it,
## about 50 inputs a family, in memory. Headless: `godot --headless --path <copy> --script res://equal_probe.gd`;
## `popup_full` means something only without `--headless` (no screen: every window gets its minimum size, whatever it asks).
## Prints `<family> cases=<n> bad=<n>` a family and `RESULT bad=<n>`; exit 0 only when every family ran and none differs.
## What it cannot see: a wrong CALL SITE (`call_sites.py`) and what the real screens do with the answer (GT-frame).

const OLD := preload("res://old_bodies.gd")
var _rng := RandomNumberGenerator.new()
var _bad := {}
var _n := {}
## The distinct answers `popup_full` gave: one answer for every input would prove nothing.
var _rects := {}

## Stands in for the shell: records what it is told, answers the size and form it was given.
class Host extends Control:
	var calls: Array = []
	var phone := false
	var vp := Vector2(1600, 900)
	func _confirm(a: String, b: String, c: String, d: Callable, foot: String = "") -> void:
		calls.append([a, b, c, foot])
		d.call()
	func is_phone() -> bool: return phone
	func phone_scale() -> float: return 1.5

## The two typed stand-ins, made from source at run time so that this file loads without them.
func _stand_in(src: String) -> Object:
	var s := GDScript.new()
	s.source_code = src
	assert(s.reload() == OK)
	return s.new()

func _same(fam: String, a: Variant, b: Variant) -> void:
	_n[fam] = int(_n.get(fam, 0)) + 1
	if typeof(a) != typeof(b) or var_to_str(a) != var_to_str(b):
		_bad[fam] = int(_bad.get(fam, 0)) + 1
		if int(_bad[fam]) <= 2:
			print("  DIFFERS %s\n    old %s\n    new %s" % [fam, var_to_str(a).left(300), var_to_str(b).left(300)])

## A random tree of `n` nodes; the same seed gives the same tree.
func _tree(sd: int, n: int) -> Node:
	_rng.seed = sd
	var all: Array = [Control.new()]
	for i in n:
		var c: Node = [Control, Button, MenuButton, Node, HBoxContainer, Label][_rng.randi() % 6].new()
		c.name = "n%d" % i
		all[_rng.randi() % all.size()].add_child(c)
		all.append(c)
	return all[0]

func _dump(n: Node, out: Array = []) -> Array:
	var r: Array = [n.get_class(), n.get_child_count(true)]
	if n is Control:
		r.append_array([n.mouse_filter, n.visible, n.custom_minimum_size, n.size_flags_horizontal])
	if n is MarginContainer:
		for s in ["left", "top", "right", "bottom"]:
			r.append([n.has_theme_constant_override("margin_" + s), n.get_theme_constant("margin_" + s)])
	if n is Label or n is Button:
		r.append(n.text)
	out.append(r)
	for c in n.get_children(true):
		_dump(c, out)
	return out

func _names(a: Array) -> Array:
	return a.map(func(x: Node) -> String: return String(x.name) if String(x.name).begins_with("n") else x.get_class())

func _initialize() -> void:
	_run.call_deferred()

func _run() -> void:
	var old: AcceptDialog = OLD.new()
	root.add_child(old)
	var sheet := AcceptDialog.new()
	root.add_child(sheet)
	## As both real windows set it: with it on, the dialog takes its minimum size and every popup rect looks alike.
	for w in [old, sheet]:
		w.wrap_controls = false
		w.borderless = true
	var host := Host.new()
	root.add_child(host)
	for i in 50:
		for k in 3:
			var a := _tree(i, i)
			var b := _tree(i, i)
			old.call("_ignore_mouse__%d" % k, a)
			DccWidgets.ignore_mouse(b)
			_same("ignore_mouse", _dump(a), _dump(b))
			a.free()
			b.free()
		for k in 2:
			_rng.seed = 100 + i
			var m := [_rng.randi_range(0, 40), _rng.randi_range(0, 40), _rng.randi_range(0, 40), _rng.randi_range(0, 40)]
			var pa: Control = old.call("_pad__%d" % k, Button.new(), m[0], m[1], m[2], m[3])
			var pb: Control = DccWidgets.padded(Button.new(), m[0], m[1], m[2], m[3])
			_same("padded", _dump(pa), _dump(pb))
			pa.free()
			pb.free()
			var ga: Array = []
			var gb: Array = []
			var t := _tree(200 + i, 5 + i)
			old.call("_gather_menu_buttons__%d" % k, t, ga)
			CommandIndex._gather_menu_buttons(t, gb)
			_same("gather_menu_buttons", _names(ga), _names(gb))
			_same("gather_menu_buttons", ga == gb, true)
			t.free()
			var ca := VBoxContainer.new()
			var cb := VBoxContainer.new()
			var open := i % 2 == 0
			var ra: Control = old.call("category_expander__%d" % k, ca, "Title %d" % i, open)
			var rb: Control = Workspace.category_expander(cb, "Title %d" % i, open)
			_same("category_expander", [_dump(ca), ca.get_path_to(ra).get_name_count(), ra.get_index(), ra.visible],
				[_dump(cb), cb.get_path_to(rb).get_name_count(), rb.get_index(), rb.visible])
			ca.free()
			cb.free()
			_same("pyramid_tiles", old.call("_pyramid_tiles__%d" % k, i - 5 if i < 30 else i - 30), DccUnits.pyramid_tiles(i - 5 if i < 30 else i - 30))
	## The four places the default argument is left out.
	for k in 2:
		var ca := VBoxContainer.new()
		var cb := VBoxContainer.new()
		old.call("category_expander__%d" % k, ca, "T")
		Workspace.category_expander(cb, "T")
		_same("category_expander", _dump(ca), _dump(cb))
		ca.free()
		cb.free()
	## Every form the theme can be told: phone, touch, portrait, narrow; then as it was.
	for bits in 16:
		DccTheme.set_phone(bits & 1 != 0)
		DccTheme.set_touch(bits & 2 != 0)
		DccTheme.set_portrait(bits & 4 != 0)
		DccTheme.set_narrow(bits & 8 != 0)
		for k in 2:
			_same("field_h", old.call("_field_h__%d" % k), DccTheme.field_h())
	DccTheme.set_phone(false)
	DccTheme.set_touch(false)
	DccTheme.set_portrait(false)
	DccTheme.set_narrow(false)
	## The export question: a file that is there and one that is not, with and without a shell where no file is.
	for i in 50:
		var path := "res://project.godot" if i % 2 == 0 else "res://no_such_file_%d.png" % i
		for k in 2:
			var ran := [0, 0]
			host.calls = []
			old._host = host if i % 4 != 1 else null
			old.call("_overwrite_guard__%d" % k, path, func(): ran[0] += 1)
			var ca := host.calls
			host.calls = []
			DccBrowseDialog.overwrite_guard(old._host, path, func(): ran[1] += 1)
			_same("overwrite_guard", [ca, ran[0]], [host.calls, ran[1]])
	## The generate gate: bridge none / idle / busy, shell none / there.
	var br: Node = _stand_in("extends EngineBridge\nvar t := true\nvar p = 5000.0\nfunc _ready(): pass\nfunc params_available() -> bool: return t\nfunc param_get(k: String): return p if k == \"peak_m\" else -1.0\n")
	var ap: Node = _stand_in("extends DccApp\nvar said: Array = []\nfunc _ready(): pass\nfunc set_status(a: String, b: String, c: String = \"\") -> void: said.append([a, b, c])\n")
	for i in 48:
		var b: Variant = [null, br, br][i % 3]
		br.generating = i % 3 == 2
		var a: Variant = ap if i % 2 == 0 else null
		for k in 2:
			old.bridge = b
			old.app = a
			ap.said = []
			var x: bool = old.call("_engine_busy__%d" % k, "thing %d" % i)
			var sa: Array = ap.said
			ap.said = []
			_same("engine_busy", [x, sa], [Workspace.engine_busy(b, a, "thing %d" % i), ap.said])
	br.generating = false
	old.bridge = br
	for i in 50:
		br.t = i % 7 != 3
		br.p = null if i % 5 == 4 else 100.0 + 173.5 * i if i % 2 == 0 else 100 + i
		for k in 2:
			_same("ramp_metres", old.call("_ramp_metres__%d" % k, i / 40.0 - 0.1), br.ramp_metres(i / 40.0 - 0.1))
	## The full-bleed window: sizes round the declared minimum, a shell or none, phone or not.
	for i in 50:
		host.phone = i % 5 == 4
		var h: Variant = host if i % 3 != 2 else null
		root.size = Vector2i(600 + 20 * i, 400 + 10 * i)
		for k in 2:
			for w in [old, sheet]:
				w.min_size = Vector2i(700 + 11 * i, 700 - 9 * i)
				w.size = Vector2i(50, 50)
			old._host = h
			## One at a time: both are exclusive windows of one parent.
			var got: Array = []
			for w in [old, sheet]:
				if w == old:
					old.call("_popup_full__%d" % k)
				else:
					DccWidgets.popup_full(sheet, h)
				got.append([w.visible, w.position, w.size, w.min_size, w.content_scale_factor])
				w.hide()
				w.content_scale_factor = 1.0
			_same("popup_full", got[0], got[1])
			_rects[str(got[1].slice(0, 3))] = true
	var bad := 0
	print("popup_full distinct answers=%d" % _rects.size())
	for f in ["ignore_mouse", "padded", "popup_full", "overwrite_guard", "field_h", "category_expander", "gather_menu_buttons", "engine_busy", "ramp_metres", "pyramid_tiles"]:
		print("%s cases=%d bad=%d" % [f, int(_n.get(f, 0)), int(_bad.get(f, 0))])
		bad += int(_bad.get(f, 0)) + (1 if int(_n.get(f, 0)) < 30 else 0)
	print("RESULT bad=%d" % bad)
	br.free()
	ap.free()
	quit(1 if bad > 0 else 0)
