extends SceneTree
## FX-15 (`REFACTOR_PLAN.md` section 3.3, R1.5 block B): runs four pieces of shell GDScript and records what they
## compute, so Rust tests can compare their own results with the REAL scripts' output, bit for bit.
##
##   A  `new_world_dialog.gd::plates_for_km`      -> `plates_for_km_gdscript.tsv`
##   B  `overlay_adjust.gd` (every kind, stacks, Display P3, refusals) -> `adjust.json`, `adjust.bin`, `oklab.bin`
##   C  the luminance threshold: `markdown_highlighter.gd` and `map_overlay.gd` as they ship (0.04045 since S-05)
##      against the 0.03928 both held before; compared here, because both sides are GDScript -> printed
##   D  `colour_paint_tool.gd::_simplify_keep`    -> `simplify_keep_gdscript.tsv`, `segment_distance_gdscript.tsv`
##
## The Rust sides: `cartalith-engine` `plates::tests`, `cartalith-spatial` `stroke_simplify::tests`, and
## `cartalith-render` `render_it fx15_overlay_adjust::` (`#[ignore]`d, reads leg B's files).
##
## **Never re-implements the code under test.** Every number comes from a call into the shell's own script, or into
## the same source text with ONE literal replaced (`_variant`): that is how leg C gets the threshold from before S-05 and how
## `--mutant` plants a defect. Never writes outside `--out`, and never touches the engine or a project.
##
##   godot --headless --path <copy> -s res://_fx15_probe.gd -- --out DIR [--legs ABCD] [--strokes N] [--stacks N] [--mutant NAME]
##
## Pure computation, so headless is valid: nothing here reads a pixel. Exit 0 = recorded and every check in the probe
## held; 1 = a check failed; 2 = could not run.

const DIALOG := "res://shell/new_world_dialog.gd"
const ADJUST := "res://shell/overlay_adjust.gd"
const PAINT := "res://shell/colour_paint_tool.gd"
const HILITE := "res://shell/markdown_highlighter.gd"
const OVERLAY := "res://map_overlay.gd"
const RENDER_WS := "res://shell/workspaces/render_workspace.gd"

## Defects planted in the GDScript side: name -> [script, literal that occurs exactly once, replacement]. Each must
## turn the Rust comparison of its leg red.
const MUTANTS := {
	"a_anchor": [DIALOG, "round(6.0 + 30.0 * log(", "round(6.0 + 30.001 * log("],
	"b_levels": [ADJUST, "t = pow(t, 1.0 / float(p[\"gamma\"]))", "t = pow(t, 1.001 / float(p[\"gamma\"]))"],
	"b_curves": [ADJUST, "var tau := 3.0 / sqrt(r2)", "var tau := 2.99 / sqrt(r2)"],
	"b_hsl": [ADJUST, "var k := 1.0 + saturation", "var k := 1.001 + saturation"],
	"b_gradient_map": [ADJUST, "const LUMA_G := 0.7152", "const LUMA_G := 0.7142"],
	"d_tie": [PAINT, "if bi >= 0 and best > tol:", "if bi >= 0 and best >= tol:"],
	"d_farthest": [PAINT, "if d > best:", "if d >= best:"],
}

var _out := ""
var _legs := "ABCD"
var _strokes := 240
## Random one-entry HSL stacks added to leg B's fixed cases: the kind whose two sides differ, so how often such a
## difference reaches a drawn 8-bit level is worth a larger sample.
var _stacks := 0
var _mutant := ""
var _fail := 0


## Reads the arguments (an unknown one ends the run) and runs the legs asked for.
func _initialize() -> void:
	var a := OS.get_cmdline_user_args()
	var i := 0
	while i < a.size():
		if i + 1 >= a.size() or not (a[i] in ["--out", "--legs", "--strokes", "--stacks", "--mutant"]):
			printerr("FX15 bad argument: ", a[i])
			quit(2)
			return
		match a[i]:
			"--out": _out = a[i + 1]
			"--legs": _legs = a[i + 1]
			"--strokes": _strokes = int(a[i + 1])
			"--stacks": _stacks = int(a[i + 1])
			"--mutant": _mutant = a[i + 1]
		i += 2
	if not DirAccess.dir_exists_absolute(_out) or (_mutant != "" and not MUTANTS.has(_mutant)):
		printerr("FX15 needs an existing --out folder and a known --mutant")
		quit(2)
		return
	if "A" in _legs:
		_leg_a()
	if "B" in _legs:
		_leg_b()
	if "C" in _legs:
		_leg_c()
	if "D" in _legs:
		_leg_d()
	print("FX15 RESULT legs=%s mutant=%s fail=%d" % [_legs, _mutant, _fail])
	quit(0 if _fail == 0 else 1)


## Prints one check line and counts a failure, which makes the run exit 1.
func _check(ok: bool, what: String) -> void:
	print("FX15 %s %s" % ["OK  " if ok else "FAIL", what])
	if not ok:
		_fail += 1


## The script at `path`: the shell's own, or with `--mutant` naming it, that source with the mutant's one replacement.
func _script(path: String) -> GDScript:
	if _mutant != "" and MUTANTS[_mutant][0] == path:
		return _variant(path, MUTANTS[_mutant][1], MUTANTS[_mutant][2])
	return load(path)


## `path`'s source with `from` (which must occur exactly once) replaced by `to`, compiled as a separate script. The
## `class_name` line is dropped, because a second script may not claim a global name. A failure is counted and returns
## null, so the run ends red.
func _variant(path: String, from: String, to: String) -> GDScript:
	var src := FileAccess.get_file_as_string(path).replace("\r\n", "\n")
	if src.count(from) != 1:
		_check(false, "variant of %s: the literal occurs %d times" % [path, src.count(from)])
		return null
	var lines := src.replace(from, to).split("\n")
	for i in lines.size():
		if lines[i].begins_with("class_name "):
			lines[i] = ""
	var s := GDScript.new()
	s.source_code = "\n".join(lines)
	if s.reload() != OK:
		_check(false, "variant of %s does not compile" % path)
		return null
	return s


## Writes `text` to `name` in the `--out` folder.
func _store(name: String, text: String) -> void:
	var f := FileAccess.open(_out.path_join(name), FileAccess.WRITE)
	f.store_string(text)
	f.close()


## Writes `v` to `name` in the `--out` folder as little-endian 64-bit floats, so nothing is rounded.
func _store_f64(name: String, v: PackedFloat64Array) -> void:
	var f := FileAccess.open(_out.path_join(name), FileAccess.WRITE)
	f.store_buffer(v.to_byte_array())
	f.close()


# -- A: plates_for_km -------------------------------------------------------------------

## Every value the Width field can hold: the field is a `SpinBox` of 1..100 000 step 1, so it snaps to whole
## kilometres (checked here on the shell's own `DccWidgets.number`), and all 100 000 of them are recorded.
func _leg_a() -> void:
	var src := FileAccess.get_file_as_string(DIALOG)
	_check(src.count("DccWidgets.number(size_sec, \"Width (km)\", 1.0, 100000.0, 1.0,") == 1, "A the dialog's width field is 1..100000 step 1")
	var host := VBoxContainer.new()
	root.add_child(host)
	var sb: SpinBox = DccWidgets.number(host, "Width (km)", 1.0, 100000.0, 1.0, 800.0, func(_v: float): pass)
	var snapped_ok := true
	for v: float in [-5.0, 0.0, 0.4, 1.0, 1.5, 199.99, 800.4, 800.5, 40075.017, 99999.6, 100000.4, 1.0e9]:
		for quiet in [true, false]:
			if quiet:
				sb.set_value_no_signal(v)
			else:
				sb.value = v
			var got := sb.value
			snapped_ok = snapped_ok and got == floorf(got) and got >= 1.0 and got <= 100000.0
	_check(snapped_ok, "A the field holds only whole kilometres 1..100000, typed or restored")
	host.free()
	var script := _script(DIALOG)
	var text := "# first_km\tlast_km\tplates: runs of new_world_dialog.gd::plates_for_km, Godot %s (_fx15_probe.gd leg A)\n" % Engine.get_version_info()["string"]
	var from := 1
	var last: int = script.plates_for_km(1.0)
	for km in range(2, 100001):
		var n: int = script.plates_for_km(float(km))
		if n != last:
			text += "%d\t%d\t%d\n" % [from, km - 1, last]
			from = km
			last = n
	text += "%d\t%d\t%d\n" % [from, 100000, last]
	_store("plates_for_km_gdscript.tsv", text)
	print("FX15 A widths=100000 runs=%d" % (text.count("\n") - 1))


# -- B: overlay_adjust ------------------------------------------------------------------

## A Levels entry body in the saved form: input black and white, gamma, output black and white.
func _levels(ib: float, iw: float, g: float, ob: float, ow: float) -> Dictionary:
	return {"levels": {"in_black": ib, "in_white": iw, "gamma": g, "out_black": ob, "out_white": ow}}


## A Curves entry body through `pts`, `[x, y]` pairs.
func _curves(pts: Array) -> Dictionary:
	return {"curves": {"points": pts}}


## An HSL entry body: hue in degrees, saturation and lightness offsets.
func _hsl(h: float, s: float, l: float) -> Dictionary:
	return {"hsl": {"hue_deg": h, "saturation": s, "lightness": l}}


## A Gradient map entry body. `stops`: `[at, r, g, b, a]` rows.
func _ramp(mode: String, stops: Array) -> Dictionary:
	var out := []
	for s in stops:
		out.append({"at": s[0], "col": [s[1], s[2], s[3]], "a": s[4]})
	return {"gradient_map": {"ramp": {"stops": out, "mode": mode}}}


## One stack entry around a kind body.
func _entry(kind: Dictionary, opacity := 1.0, enabled := true) -> Dictionary:
	return {"kind": kind, "enabled": enabled, "opacity": opacity}


## The adjustment cases, `[kind, name, entries, p3]`: each kind at its neutral setting, its extremes, partial opacity,
## and switched off three ways; then mixed stacks and the Display P3 stage.
func _cases() -> Array:
	var warm := [[0.0, 0.0, 0.0, 128.0, 1.0], [0.5, 255.0, 255.0, 0.0, 1.0], [1.0, 255.0, 0.0, 0.0, 0.5]]
	var sixteen := []
	for i in 16:
		sixteen.append([i * 17.0, float((i * 97) % 256)])
	var many := []
	for i in 32:
		many.append(_entry([_levels(2.0, 250.0, 1.1, 3.0, 251.0), _hsl(11.0, 0.05, -0.02), _curves([[0.0, 5.0], [128.0, 140.0], [255.0, 250.0]])][i % 3], 0.7))
	var c := []
	c.append(["levels", "neutral", [_entry(_levels(0.0, 255.0, 1.0, 0.0, 255.0))], false])
	c.append(["levels", "gamma 0.1", [_entry(_levels(0.0, 255.0, 0.1, 0.0, 255.0))], false])
	c.append(["levels", "gamma 10", [_entry(_levels(0.0, 255.0, 10.0, 0.0, 255.0))], false])
	c.append(["levels", "gamma 2.2", [_entry(_levels(0.0, 255.0, 2.2, 0.0, 255.0))], false])
	c.append(["levels", "input 10..200", [_entry(_levels(10.0, 200.0, 0.8, 0.0, 255.0))], false])
	c.append(["levels", "input 127..128", [_entry(_levels(127.0, 128.0, 1.0, 0.0, 255.0))], false])
	c.append(["levels", "input 0..1", [_entry(_levels(0.0, 1.0, 3.0, 0.0, 255.0))], false])
	c.append(["levels", "inverted output", [_entry(_levels(0.0, 255.0, 1.3, 255.0, 0.0))], false])
	c.append(["levels", "output 50..60", [_entry(_levels(20.0, 235.0, 1.7, 50.0, 60.0))], false])
	c.append(["levels", "opacity 0.5", [_entry(_levels(10.0, 200.0, 2.0, 5.0, 250.0), 0.5)], false])
	c.append(["levels", "opacity 0", [_entry(_levels(10.0, 200.0, 2.0, 5.0, 250.0), 0.0)], false])
	c.append(["levels", "disabled", [_entry(_levels(10.0, 200.0, 2.0, 5.0, 250.0), 1.0, false)], false])
	c.append(["curves", "neutral", [_entry(_curves([[0.0, 0.0], [80.0, 80.0], [255.0, 255.0]]))], false])
	c.append(["curves", "inverted", [_entry(_curves([[0.0, 255.0], [255.0, 0.0]]))], false])
	c.append(["curves", "S", [_entry(_curves([[0.0, 0.0], [64.0, 30.0], [192.0, 225.0], [255.0, 255.0]]))], false])
	c.append(["curves", "steep then flat", [_entry(_curves([[0.0, 0.0], [10.0, 200.0], [128.0, 210.0], [255.0, 211.0]]))], false])
	c.append(["curves", "plateau", [_entry(_curves([[0.0, 20.0], [100.0, 90.0], [150.0, 90.0], [255.0, 240.0]]))], false])
	c.append(["curves", "near-vertical", [_entry(_curves([[0.0, 0.0], [100.0, 10.0], [100.001, 240.0], [255.0, 255.0]]))], false])
	c.append(["curves", "inside 50..200", [_entry(_curves([[50.0, 10.0], [120.0, 180.0], [200.0, 190.0]]))], false])
	c.append(["curves", "16 points", [_entry(_curves(sixteen))], false])
	c.append(["curves", "opacity 0.37", [_entry(_curves([[0.0, 40.0], [128.0, 90.0], [255.0, 200.0]]), 0.37)], false])
	c.append(["hsl", "neutral", [_entry(_hsl(0.0, 0.0, 0.0))], false])
	for h: float in [180.0, 360.0, -360.0, -37.5, 0.001]:
		c.append(["hsl", "hue %s" % h, [_entry(_hsl(h, 0.0, 0.0))], false])
	for s: float in [-1.0, -0.5, 0.25, 1.0]:
		c.append(["hsl", "saturation %s" % s, [_entry(_hsl(0.0, s, 0.0))], false])
	for l: float in [-1.0, -0.3, 0.3, 1.0]:
		c.append(["hsl", "lightness %s" % l, [_entry(_hsl(0.0, 0.0, l))], false])
	c.append(["hsl", "all three", [_entry(_hsl(75.0, 0.4, -0.15))], false])
	c.append(["hsl", "grey and lighter", [_entry(_hsl(0.0, -1.0, 0.2))], false])
	c.append(["hsl", "opacity 0.5", [_entry(_hsl(120.0, 0.5, 0.1), 0.5)], false])
	c.append(["gradient_map", "linear", [_entry(_ramp("Linear", warm))], false])
	c.append(["gradient_map", "ease", [_entry(_ramp("Ease", warm))], false])
	c.append(["gradient_map", "step", [_entry(_ramp("Step", warm))], false])
	c.append(["gradient_map", "one stop", [_entry(_ramp("Linear", [[0.5, 10.0, 20.0, 30.0, 0.75]]))], false])
	c.append(["gradient_map", "coincident stops", [_entry(_ramp("Linear", [[0.0, 0.0, 0.0, 0.0, 1.0], [0.5, 90.0, 0.0, 0.0, 1.0], [0.5, 0.0, 90.0, 0.0, 1.0], [1.0, 255.0, 255.0, 255.0, 1.0]]))], false])
	c.append(["gradient_map", "transparent stops", [_entry(_ramp("Ease", [[0.2, 200.0, 40.0, 40.0, 0.0], [0.8, 40.0, 40.0, 200.0, 0.0]]))], false])
	c.append(["gradient_map", "opacity 0.25", [_entry(_ramp("Linear", warm), 0.25)], false])
	c.append(["stack", "one of each", [_entry(_levels(10.0, 240.0, 1.4, 0.0, 255.0)), _entry(_hsl(30.0, 0.2, 0.05), 0.8), _entry(_curves([[0.0, 0.0], [128.0, 150.0], [255.0, 255.0]])), _entry(_ramp("Ease", warm), 0.3)], false])
	c.append(["stack", "grey, then hue", [_entry(_hsl(0.0, -1.0, 0.0)), _entry(_hsl(90.0, 0.5, 0.0))], false])
	c.append(["stack", "32 entries", many, false])
	c.append(["p3", "no stack", [], true])
	c.append(["p3", "hue 40", [_entry(_hsl(40.0, 0.3, 0.0))], true])
	c.append(["p3", "levels", [_entry(_levels(10.0, 240.0, 1.4, 0.0, 255.0))], true])
	var rng := RandomNumberGenerator.new()
	rng.seed = 151
	for i in _stacks:
		c.append(["random hsl", str(i), [_entry(_hsl(rng.randf_range(-180.0, 180.0), rng.randf_range(-1.0, 1.0), rng.randf_range(-0.8, 0.8)))], false])
	return c


## The inks each case is applied to, `[group, Color]`. Alpha runs through 1, 0 and 0.5, because `color()` must carry
## it untouched. `band` holds float channel values between the two luminance thresholds of leg C.
func _inks() -> Array:
	var alphas := [1.0, 0.0, 0.5]
	var out := []
	for v in 256:
		out.append(["grey8", Color8(v, v, v)])
	for r in range(0, 257, 16):
		for g in range(0, 257, 16):
			for b in range(0, 257, 16):
				if not (r == g and g == b):
					out.append(["rgb8", Color8(mini(r, 255), mini(g, 255), mini(b, 255))])
	for v in range(1, 256, 3):
		for d in [[1, 0, 0], [0, 1, 0], [0, 0, 1]]:
			out.append(["near-grey8", Color8(v - d[0], v - d[1], v - d[2])])
	for v: float in [0.03929, 0.04, 0.0404]:
		out.append(["band", Color(0.05, v, 0.03)])
		out.append(["band", Color(v, 0.5, 0.9)])
	var rng := RandomNumberGenerator.new()
	rng.seed = 15
	for i in 1000:
		var v := rng.randf()
		out.append(["grey-float", Color(v, v, v)])
		out.append(["rgb-float", Color(rng.randf(), rng.randf(), rng.randf())])
	for v in [Color(-0.1, 0.5, 1.2), Color(1.5, 1.5, 1.5), Color(-0.2, -0.2, -0.2), Color(0.0, 0.0, 2.0)]:
		out.append(["out-of-range", v])
	for i in out.size():
		out[i][1].a = alphas[i % 3]
	return out


## Documents a stack setter must accept or refuse, so the comparison also covers what never reaches a pixel.
func _documents() -> Array:
	var ok := JSON.stringify({"entries": [_entry(_hsl(10.0, 0.0, 0.0))]})
	var d := [ok, "{\"entries\":[]}", "{}", "", "nonsense", "[]", "{\"entries\":3}", "{\"entries\":[3]}",
		"{\"entries\":[{\"kind\":{\"hsl\":{\"hue_deg\":1,\"saturation\":0,\"lightness\":0}}}]}",
		"{\"entries\":[{\"kind\":{\"warp\":{}}}]}", "{\"entries\":[{\"kind\":{\"hsl\":{\"hue_deg\":1}}}]}",
		"{\"entries\":[{\"kind\":{\"hsl\":{\"hue_deg\":1,\"saturation\":0,\"lightness\":0}},\"enabled\":1}]}",
		"{\"entries\":[{\"kind\":{\"gradient_map\":{\"ramp\":{\"stops\":[{\"at\":0.1,\"col\":[1,2,3]}]}}}}]}",
		"{\"entries\":[{\"kind\":{\"gradient_map\":{\"ramp\":{\"stops\":[],\"mode\":\"Wavy\"}}}}]}"]
	for e in [_entry(_hsl(361.0, 0.0, 0.0)), _entry(_hsl(0.0, -1.1, 0.0)), _entry(_hsl(0.0, 0.0, 1.1)), _entry(_hsl(1.0, 0.0, 0.0), 1.5), _entry(_hsl(1.0, 0.0, 0.0), -0.1),
			_entry(_levels(-1.0, 255.0, 1.0, 0.0, 255.0)), _entry(_levels(0.0, 256.0, 1.0, 0.0, 255.0)), _entry(_levels(9.0, 9.0, 1.0, 0.0, 255.0)), _entry(_levels(0.0, 255.0, 0.05, 0.0, 255.0)),
			_entry(_levels(0.0, 255.0, 1.0, -1.0, 255.0)), _entry(_levels(0.0, 255.0, 1.0, 0.0, 300.0)),
			_entry(_curves([[0.0, 0.0]])), _entry(_curves([[0.0, 0.0], [300.0, 1.0]])), _entry(_curves([[0.0, 0.0], [3.0, 301.0]])), _entry(_curves([[5.0, 0.0], [5.0, 1.0]])),
			_entry(_ramp("Linear", [])), _entry(_ramp("Linear", [[1.5, 0.0, 0.0, 0.0, 1.0]])), _entry(_ramp("Linear", [[0.5, 0.0, 0.0, 0.0, 1.0], [0.4, 0.0, 0.0, 0.0, 1.0]])),
			_entry(_ramp("Linear", [[0.5, 0.0, 256.0, 0.0, 1.0]])), _entry(_ramp("Linear", [[0.5, 0.0, 0.0, 0.0, 1.5]]))]:
		d.append(JSON.stringify({"entries": [_entry(_hsl(5.0, 0.0, 0.0)), e]}))
	var many := []
	for i in 33:
		many.append(_entry(_hsl(5.0, 0.0, 0.0)))
	d.append(JSON.stringify({"entries": many}))
	return d


## `adjust.bin` holds, per case and ink, ten f64: the ink on the 0..255 scale as `color()` forms it (3), the script's
## result there before any clamp (3), and `color()`'s own RGBA (4). `oklab.bin` holds, per ink, the ink, its OkLab and
## the way back (3 + 3 + 3), which `render_workspace.gd` calls directly.
func _leg_b() -> void:
	var oa := _script(ADJUST)
	var inks := _inks()
	var groups := []
	for k in inks:
		groups.append(k[0])
	var bin := PackedFloat64Array()
	var meta := []
	for c in _cases():
		var text := JSON.stringify({"entries": c[2]}, "", true, true)
		var set_r: Dictionary = oa.set_stack_json(text)
		if not bool(set_r["ok"]) or not oa.set_display_space("Display P3" if c[3] else "sRGB"):
			_check(false, "B %s / %s was refused: %s" % [c[0], c[1], set_r])
			continue
		for k in inks:
			var ink: Color = k[1]
			var v := PackedFloat64Array([ink.r * 255.0, ink.g * 255.0, ink.b * 255.0])
			var w: PackedFloat64Array = oa.apply255(v)
			if c[3]:
				w = oa.srgb255_to_p3(w)
			var out: Color = oa.color(ink)
			bin.append_array(v)
			bin.append_array(w)
			bin.append_array(PackedFloat64Array([out.r, out.g, out.b, out.a]))
		meta.append({"kind": c[0], "name": c[1], "stack": text, "p3": c[3], "saved": oa.get_stack_json(), "active": oa.is_active()})
	oa.set_display_space("sRGB")
	oa.clear()
	var docs := []
	for d: String in _documents():
		docs.append({"text": d, "result": oa.validate_json(d)})
	var lab := PackedFloat64Array()
	var alphas := []
	for k in inks:
		var v := PackedFloat64Array([k[1].r * 255.0, k[1].g * 255.0, k[1].b * 255.0])
		var l: PackedFloat64Array = oa.srgb_to_oklab(v)
		lab.append_array(v)
		lab.append_array(l)
		lab.append_array(oa.oklab_to_srgb(l))
		alphas.append(k[1].a)
	_store_f64("adjust.bin", bin)
	_store_f64("oklab.bin", lab)
	_store("adjust.json", JSON.stringify({"godot": Engine.get_version_info()["string"], "groups": groups, "alphas": alphas, "cases": meta, "documents": docs}, "", true, true))
	print("FX15 B cases=%d inks=%d documents=%d" % [meta.size(), inks.size(), docs.size()])


# -- C: the luminance threshold ---------------------------------------------------------

## Where each script reads the shell's one curve (`overlay_adjust.gd::_eotf`, Ruling LC item 18: the sRGB standard's own
## threshold, IEC 61966-2-1); each source holds its line exactly once.
const OV_LIN := "	return _OA._eotf(v)\n"
const HI_LIN := "	return 0.2126 * _OA._eotf(c.r) + 0.7152 * _OA._eotf(c.g) + 0.0722 * _OA._eotf(c.b)\n"
## What the two scripts held before S-05, with the threshold left open: 0.03928 (WCAG 2.x's printed value), or a mutant's.
const OV_OWN := "	return v / 12.92 if v <= %s else pow((v + 0.055) / 1.055, 2.4)\n"
const HI_OWN := "	var f := func(v: float) -> float: return v / 12.92 if v <= %s else pow((v + 0.055) / 1.055, 2.4)\n	return 0.2126 * f.call(c.r) + 0.7152 * f.call(c.g) + 0.0722 * f.call(c.b)\n"

## The f32 whose bits are `u`.
func _f32(u: int) -> float:
	var b := PackedByteArray([0, 0, 0, 0])
	b.encode_u32(0, u)
	return b.decode_float(0)


## The bits of `v` as an f32, as an integer.
func _bits32(v: float) -> int:
	var b := PackedByteArray([0, 0, 0, 0])
	b.encode_float(0, v)
	return b.decode_u32(0)


## The largest channel difference between two colour lists, or INF when their lengths differ.
func _colour_gap(a: Array, b: Array) -> float:
	if a.size() != b.size():
		return INF
	var m := 0.0
	for i in a.size():
		m = maxf(m, maxf(absf(a[i].r - b[i].r), maxf(absf(a[i].g - b[i].g), maxf(absf(a[i].b - b[i].b), absf(a[i].a - b[i].a)))))
	return m


## Both scripts with their old 0.03928 (`ov`, `hi`) against the shipped ones (`ov2`, `hi2`), over every 8-bit channel value, every
## float a `Color` channel can hold between the two thresholds, and then each decision the result feeds. A second
## variant at 0.05 is the mutant: the 8-bit sweep must see it.
func _leg_c() -> void:
	var ov := _variant(OVERLAY, OV_LIN, OV_OWN % "0.03928")
	var ov2: GDScript = load(OVERLAY)
	var ovm := _variant(OVERLAY, OV_LIN, OV_OWN % "0.05")
	var hi := _variant(HILITE, HI_LIN, HI_OWN % "0.03928")
	var hi2: GDScript = load(HILITE)
	var him := _variant(HILITE, HI_LIN, HI_OWN % "0.05")
	var diff8 := [0, 0]
	var mut8 := [0, 0]
	for v in 256:
		var c := Color8(v, v, v)
		diff8[0] += int(ov._lin(c.r) != ov2._lin(c.r) or ov.rel_luminance(c) != ov2.rel_luminance(c))
		diff8[1] += int(hi._luminance(c) != hi2._luminance(c))
		mut8[0] += int(ov._lin(c.r) != ovm._lin(c.r))
		mut8[1] += int(hi._luminance(c) != him._luminance(c))
	_check(diff8 == [0, 0], "C 8-bit: 256 channel values, differing map_overlay=%d highlighter=%d" % diff8)
	_check(mut8[0] > 0 and mut8[1] > 0, "C mutant 0.05 is seen by the 8-bit sweep: %d and %d values" % mut8)

	## Every f32 in the band, and 1000 either side as the control.
	var first := _bits32(0.03928)
	var last := _bits32(0.04045)
	var n := 0
	var moved := [0, 0]
	var outside := 0
	var lin_lo := INF
	var lin_hi := -INF
	var ratio := 0.0
	var de := 0.0
	for u in range(first - 1000, last + 1001):
		var v := _f32(u)
		var in_band := v > 0.03928 and v <= 0.04045
		var d: float = ov2._lin(v) - ov._lin(v)
		var c := Color(v, v, v)
		var h: bool = hi2._luminance(c) != hi._luminance(c)
		if not in_band:
			outside += int(d != 0.0 or h)
			continue
		n += 1
		moved[0] += int(d != 0.0)
		moved[1] += int(h)
		lin_lo = minf(lin_lo, d)
		lin_hi = maxf(lin_hi, d)
		if u % 16 == 0:
			ratio = maxf(ratio, absf(ov2.contrast_ratio(Color.WHITE, c) - ov.contrast_ratio(Color.WHITE, c)))
			de = maxf(de, ov.lab_of(c).distance_to(ov2.lab_of(c)))
	_check(n > 300000 and moved[0] > 0 and moved[1] > 0, "C band: %d f32 channel values; the luminance moves for %d (map_overlay), %d (highlighter)" % [n, moved[0], moved[1]])
	_check(outside == 0, "C outside the band nothing moves (%d)" % outside)
	print("FX15 C linear value change %s .. %s; contrast against white at most %s; CIE76 at most %s" % [
		String.num_scientific(lin_lo), String.num_scientific(lin_hi), String.num_scientific(ratio), String.num_scientific(de)])

	_leg_c_text(hi, hi2)
	_leg_c_glyph(ov, ov2)
	_leg_c_guards(ov, ov2)


## The highlighter's only decision: `legible()`, which picks each markup ink. `palette()` is its only caller, so both
## themes' palettes are every colour the editor can show. Then random colours with a channel in the band.
func _leg_c_text(hi: GDScript, hi2: GDScript) -> void:
	for dark in [true, false]:
		DccTheme.apply_theme(dark)
		var a: Dictionary = hi.palette()
		var b: Dictionary = hi2.palette()
		_check(a.size() == 13 and _colour_gap(a.values(), b.values()) == 0.0, "C highlighter palette, %s theme: %d inks identical" % ["dark" if dark else "light", a.size()])
	## On the light ground (the theme left applied), at the body floor.
	var rng := RandomNumberGenerator.new()
	rng.seed = 3928
	var ground := DccTheme.c("sunken")
	var flips := 0
	var worst := 0.0
	for i in 200000:
		var c := Color(rng.randf_range(0.03929, 0.04044), rng.randf() * 0.6, rng.randf() * 0.6)
		var x: Color = hi.legible(c, ground, hi.TEXT_FLOOR)
		var y: Color = hi2.legible(c, ground, hi.TEXT_FLOOR)
		if x != y:
			flips += 1
			worst = maxf(worst, _colour_gap([x], [y]))
	print("FX15 C legible(): 200000 float text colours with red in the band, %d chosen differently (largest channel change %.4f)" % [flips, worst])


## Pin glyph ink, white or `PIN_GLYPH_DARK`, whose green 0.04 lies in the band. All 16 777 216 8-bit fills, through the
## overlay's own `pin_glyph_ink` (the settlement pin's inline copy is the same expression); then the float fills
## around the switch-over.
func _leg_c_glyph(ov: GDScript, ov2: GDScript) -> void:
	var a: Object = ov.new()
	var b: Object = ov2.new()
	## Any pin key makes `pin_glyph_ink` judge the fill; without one it is always white.
	a._style_treatment = {"pin_sat": 1.0}
	b._style_treatment = {"pin_sat": 1.0}
	var flips := PackedStringArray()
	var whites := 0
	for r in 256:
		for g in 256:
			for bl in 256:
				var c := Color8(r, g, bl)
				var x: Color = a.pin_glyph_ink(c)
				whites += int(x == Color.WHITE)
				if x != b.pin_glyph_ink(c):
					flips.append("%s (%s to %s, %.6f:1 white, %.6f:1 dark)" % [c.to_html(false), "white" if x == Color.WHITE else "dark", "dark" if x == Color.WHITE else "white",
						ov.contrast_ratio(Color.WHITE, c), ov.contrast_ratio(ov.PIN_GLYPH_DARK, c)])
	_check(whites > 0 and whites < 16777216, "C glyph sweep reaches both inks: %d of 16777216 fills take white" % whites)
	## 34 is `REFACTOR_PLAN.md`'s S-05 row, what the owner approved the merge on (Ruling LC item 18).
	_check(flips.size() == 34, "C pin glyph ink: 16777216 8-bit fills, %d choose the other ink" % flips.size())
	for f in flips:
		print("FX15 C   ", f)
	## Grey float fills: bisect the switch-over, then walk every f32 around it.
	var lo := 0.2
	var hi := 0.8
	while _bits32(hi) - _bits32(lo) > 1:
		var mid := _f32((_bits32(lo) + _bits32(hi)) / 2)
		if a.pin_glyph_ink(Color(mid, mid, mid)) == Color.WHITE:
			lo = mid
		else:
			hi = mid
	var changed := 0
	for u in range(_bits32(lo) - 2000, _bits32(lo) + 2001):
		var v := _f32(u)
		changed += int(a.pin_glyph_ink(Color(v, v, v)) != b.pin_glyph_ink(Color(v, v, v)))
	print("FX15 C pin glyph ink, float grey fills: switch-over at %.7f; %d consecutive f32 values there choose the other ink" % [lo, changed])
	a.free()
	b.free()


## The faction and label guards, over every shipped treatment: `restyle_factions` on the shipped swatches and on random
## user picks, then `guard_ink_pair_report` and `guard_adjusted_factions` with random overlay stacks.
func _leg_c_guards(ov: GDScript, ov2: GDScript) -> void:
	var treatments: Dictionary = load(RENDER_WS).OVERLAY_TREATMENTS
	_check(treatments.size() >= 10, "C %d style treatments" % treatments.size())
	var oa: GDScript = load(ADJUST)
	var rng := RandomNumberGenerator.new()
	rng.seed = 15
	var sets := [ov.FACTION_COLORS]
	for i in 60:
		var s: Array[Color] = []
		for j in 6:
			s.append(Color8(rng.randi() % 256, rng.randi() % 256, rng.randi() % 256))
		sets.append(s)
	var runs := [0, 0, 0]
	var modes := [0, 0, 0]
	var moved := [0, 0, 0]
	var gap := [0.0, 0.0, 0.0]
	var seen := {}
	var a: Object = ov.new()
	var b: Object = ov2.new()
	a._style_treatment = {"pin_sat": 1.0}
	b._style_treatment = {"pin_sat": 1.0}
	var glyphs := [0, 0]
	var compare := func(leg: int, x: Dictionary, y: Dictionary, key: String) -> void:
		runs[leg] += 1
		seen["%d %s" % [leg, x["mode"]]] = true
		modes[leg] += int(x["mode"] != y["mode"])
		var g := _colour_gap(x[key], y[key])
		moved[leg] += int(g != 0.0)
		gap[leg] = maxf(gap[leg], g)
		if key == "colors":
			for i in x[key].size():
				glyphs[0] += 1
				glyphs[1] += int(a.pin_glyph_ink(x[key][i]) != b.pin_glyph_ink(y[key][i]))
	for name in treatments:
		var t: Dictionary = treatments[name]
		var ground: Color = ov.pin_ground(t)
		for i in sets.size():
			for picked in [false, true]:
				var custom := []
				custom.resize(6)
				custom.fill(picked)
				compare.call(0, ov.restyle_factions(sets[i], custom, t), ov2.restyle_factions(sets[i], custom, t), "colors")
		for i in 60:
			oa.set_stack_json(JSON.stringify({"entries": [_entry(_hsl(rng.randf_range(-180, 180), rng.randf_range(-1, 1), rng.randf_range(-0.6, 0.6))),
				_entry(_levels(0.0, 255.0, rng.randf_range(0.4, 2.5), rng.randf_range(0, 80), rng.randf_range(120, 255)))]}))
			var halo: Color = t["label_halo"]
			for ink: Color in [t["label_ink"], t.get("journey_ink", t["label_ink"]), Color(0.95, 0.90, 0.78).lerp(t["label_ink"], 0.75)]:
				compare.call(1, ov.guard_ink_pair_report(ink, halo, oa.color(ink), oa.color(halo)), ov2.guard_ink_pair_report(ink, halo, oa.color(ink), oa.color(halo)), "pair")
			var pre: Array = sets[i % 8]
			var adj := []
			for c: Color in pre:
				adj.append(oa.color(c))
			compare.call(2, ov.guard_adjusted_factions(pre, adj, ground, oa.color(ground)), ov2.guard_adjusted_factions(pre, adj, ground, oa.color(ground)), "colors")
	oa.clear()
	a.free()
	b.free()
	print("FX15 C glyph ink on the factions those guards return: %d fills, %d choose the other ink" % glyphs)
	_check(runs.min() > 500 and seen.size() >= 6, "C guard outcomes reached: %s" % [seen.keys()])
	for leg in 3:
		print("FX15 C %s: %d runs, %d end in another mode, %d with any colour change (largest %s)" % [
			["restyle_factions", "guard_ink_pair_report", "guard_adjusted_factions"][leg], runs[leg], modes[leg], moved[leg], String.num_scientific(gap[leg])])


# -- D: _simplify_keep ------------------------------------------------------------------

## Stands in for `EngineBridge` where the paint tool asks for the map scale; nothing else is called before release.
class ScaleBridge extends Node:
	## Kilometres per grid cell, set per stroke.
	var kpc := 1.0
	## The one key `km_per_cell()` reads.
	func colour_paint_info() -> Dictionary:
		return {"km_per_cell": kpc}


## The bits of the f64 `v` in hex, high word first.
func _hex64(v: float) -> String:
	var b := PackedByteArray([0, 0, 0, 0, 0, 0, 0, 0])
	b.encode_double(0, v)
	return "%08x%08x" % [b.decode_u32(4), b.decode_u32(0)]


## The pointer's whole-pixel track for one simulated stroke of `kind`.
func _track(kind: String, rng: RandomNumberGenerator) -> Array:
	var out := []
	var p := Vector2(rng.randi_range(200, 1400), rng.randi_range(150, 750))
	var n := rng.randi_range(8, 160)
	var dir := rng.randf() * TAU
	var speed := rng.randf_range(1.0, 25.0)
	for i in n:
		out.append(p.round())
		match kind:
			"curve":
				dir += sin(i * 0.11) * 0.12
			"scribble":
				dir += rng.randf_range(-0.9, 0.9)
			"zigzag":
				if i % 9 == 8:
					dir += 2.6
			"loop":
				dir += TAU / n
			"retrace":
				if i == n / 2:
					dir += PI
			"axis":
				dir = 0.0 if i % 40 < 20 else PI / 2.0
		p += Vector2.from_angle(dir) * speed
	if kind == "loop":
		out.append(out[0])
	return out


## The stroke the paint tool captures for a pointer track: its own `_on_press` and `_on_drag`, so the spacing filter
## and the grid-to-kilometre conversion to 32-bit `Vector2`s are the tool's.
func _capture(tool: Object, track: Array, origin: Vector2, px_per_cell: float) -> Array:
	tool._on_press((track[0].x - origin.x) / px_per_cell, (track[0].y - origin.y) / px_per_cell)
	for i in range(1, track.size()):
		tool._on_drag((track[i].x - origin.x) / px_per_cell, (track[i].y - origin.y) / px_per_cell)
	return tool._pts_km.duplicate()


## `n` copies of `p`.
func _repeat(p: Vector2, n: int) -> Array:
	var out := []
	out.resize(n)
	out.fill(p)
	return out


## Edge cases as `[kind, points, tolerance]`.
func _edges(rng: RandomNumberGenerator) -> Array:
	var e := [["edge none", [], 0.1], ["edge one point", [Vector2(1, 2)], 0.1], ["edge two points", [Vector2(1, 2), Vector2(3, 4)], 0.1],
		["edge two equal points", [Vector2(1, 2), Vector2(1, 2)], 0.1]]
	for tol: float in [0.0, 0.1, 2.5]:
		e.append(["edge all equal", _repeat(Vector2(7.3, 9.1), 9), tol])
		e.append(["edge duplicates", [Vector2(0, 0), Vector2(0, 0), Vector2(5, 1), Vector2(5, 1), Vector2(5, 1), Vector2(10, 0), Vector2(10, 0)], tol])
		var line := []
		var noisy := []
		for i in 40:
			line.append(Vector2(i * 0.5, i * 0.25))
			noisy.append(Vector2(20037.5 + i * 0.1, 10018.7 + i * 0.3))
		e.append(["edge collinear", line, tol])
		e.append(["edge collinear, 32-bit noise", noisy, tol])
		var ring := []
		for i in 33:
			ring.append(Vector2.from_angle(TAU * (i % 32) / 32.0) * 5.0 + Vector2(100, 100))
		e.append(["edge closed loop", ring, tol])
		e.append(["edge closed square", [Vector2(0, 0), Vector2(4, 0), Vector2(4, 4), Vector2(0, 4), Vector2(0, 0)], tol])
		e.append(["edge there and back", [Vector2(0, 0), Vector2(5, 0), Vector2(10, 0), Vector2(5, 0), Vector2(0, 0)], tol])
		e.append(["edge beyond the ends", [Vector2(0, 0), Vector2(-3, 0.5), Vector2(14, 0.5), Vector2(10, 0)], tol])
	## Distances exactly at the tolerance: kept only when strictly farther. 0.1 is not a 32-bit number, so its
	## tolerance is a hair off the point's own distance.
	for d: float in [0.5, 0.1, 0.30000001]:
		var v := Vector2(5, d)
		for tol: float in [v.y, d, d * (1.0 - 1e-9), d * (1.0 + 1e-9)]:
			e.append(["edge at the tolerance", [Vector2(0, 0), v, Vector2(10, 0)], tol])
	## Equal farthest points: the first must win.
	e.append(["edge equal distances", [Vector2(0, 0), Vector2(2, 1), Vector2(4, 1), Vector2(6, 1), Vector2(8, 1), Vector2(10, 0)], 0.5])
	e.append(["edge equal distances", [Vector2(0, 0), Vector2(2, 1), Vector2(4, -1), Vector2(6, 1), Vector2(8, -1), Vector2(10, 0)], 0.5])
	## Ends nearer than Godot's own "same point" bound (squared length 1e-20).
	for d: float in [1e-11, 1e-10, 1.1e-10, 1e-9]:
		e.append(["edge ends nearly equal", [Vector2(0, 0), Vector2(1, 1), Vector2(-2, 1), Vector2(d, 0)], 0.5])
	e.append(["edge not a number", [Vector2(0, 0), Vector2(NAN, 1), Vector2(3, 5), Vector2(10, 0)], 0.5])
	e.append(["edge not a number", [Vector2(0, 0), Vector2(2, 5), Vector2(3, 5), Vector2(NAN, 0)], 0.5])
	e.append(["edge not a number", [Vector2(0, 0), Vector2(INF, 1), Vector2(3, 5), Vector2(10, 0)], 0.5])
	## A stroke longer than the engine's 4096-point cap, on a lattice, so full of ties.
	var long := []
	var p := Vector2(500, 500)
	for i in 5000:
		long.append(p)
		p += Vector2(rng.randi_range(-1, 1), rng.randi_range(-1, 1)) * 0.25
	e.append(["edge long lattice walk", long, 0.5])
	return e


## Records the edge cases and `--strokes` captured strokes with the indices the tool keeps, then single distances over
## scales from 1e-10 to a whole planet (every 50th with equal ends).
func _leg_d() -> void:
	var script := _script(PAINT)
	var tool: Object = script.new()
	var br := ScaleBridge.new()
	tool.bridge = br
	var rng := RandomNumberGenerator.new()
	rng.seed = 90915
	var rows := _edges(rng)
	var kinds := ["curve", "scribble", "zigzag", "loop", "retrace", "axis", "straight"]
	for i in _strokes:
		## Map widths of the size presets' range over a 2048-cell grid; the radius slider's own 0.05..25 km; camera from
		## the whole map to deep zoom.
		br.kpc = [200.0, 800.0, 5000.0, 40075.0][rng.randi() % 4] / 2048.0
		tool.radius_km = snappedf(0.05 * pow(500.0, rng.randf()), 0.05)
		var kind: String = kinds[i % kinds.size()]
		var ppc := pow(2.0, rng.randf_range(-0.5, 6.0))
		var origin := Vector2(-rng.randf() * 2048.0 * ppc, -rng.randf() * 1024.0 * ppc)
		rows.append(["captured " + kind, _capture(tool, _track(kind, rng), origin, ppc), tool.radius_km * script.SIMPLIFY])
	var text := PackedStringArray(["# kind\ttolerance f64 bits\tx y f32 bits\tkept indices: colour_paint_tool.gd::_simplify_keep, Godot %s (_fx15_probe.gd leg D)" % Engine.get_version_info()["string"]])
	var points := 0
	var unchanged := true
	for r in rows:
		var before: Array = r[1].duplicate()
		var kept: Array = script._simplify_keep(r[1], r[2])
		var hex := PackedStringArray()
		for i in before.size():
			var v: Vector2 = before[i]
			var w: Vector2 = r[1][i]
			unchanged = unchanged and _bits32(v.x) == _bits32(w.x) and _bits32(v.y) == _bits32(w.y)
			hex.append("%08x %08x" % [_bits32(v.x), _bits32(v.y)])
		points += before.size()
		text.append("%s\t%s\t%s\t%s" % [r[0], _hex64(r[2]), " ".join(hex), " ".join(PackedStringArray(kept.map(func(k): return str(k))))])
	_check(unchanged, "D the simplifier leaves its input alone")
	_store("simplify_keep_gdscript.tsv", "\n".join(text) + "\n")
	var dist := PackedStringArray(["# px py ax ay bx by distance, f32 bits: Geometry2D.get_closest_point_to_segment(p, a, b).distance_to(p)"])
	for i in _strokes * 10:
		var scale: float = [1e-10, 0.01, 1.0, 500.0, 40075.0][i % 5]
		var v := []
		for j in 3:
			v.append(Vector2(rng.randf_range(-1, 1), rng.randf_range(-1, 1)) * scale + (Vector2.ZERO if i % 2 == 0 else Vector2(scale, scale) * 3.0))
		if i % 50 == 0:
			v[2] = v[1]
		var d := Geometry2D.get_closest_point_to_segment(v[0], v[1], v[2]).distance_to(v[0])
		dist.append("%08x %08x %08x %08x %08x %08x %08x" % [_bits32(v[0].x), _bits32(v[0].y), _bits32(v[1].x), _bits32(v[1].y), _bits32(v[2].x), _bits32(v[2].y), _bits32(d)])
	_store("segment_distance_gdscript.tsv", "\n".join(dist) + "\n")
	br.free()
	print("FX15 D strokes=%d points=%d distances=%d" % [rows.size(), points, dist.size() - 1])
