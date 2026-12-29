extends Node
## Ruling LA (a) (owner, 2026-12-20, `LARGE_ITEM_RULINGS.md`): the plate frame is drawn OUTSIDE the world, around the
## full raster, covering no cell; an export grows by the frame's margin and its map pixels are unchanged. Checked in the
## real shell, windowed, with real input.
##
##   Godot_v4.8-stable_win64_console.exe --path . --resolution 1600x1000 _plateframe_probe.tscn -- --out <dir> [--seed N] [--gw N --gh N] [--mutate cover|paper|noclip] [--before] [--vp WxH --density D --force-touch: the phone form]
##
## **Windowed, never `--headless`** (a headless framebuffer is blank and every pixel check passes or fails vacuously),
## from a project copy with a scratch APPDATA; copy the main tree's untracked `*.import` files and `.godot` into it.
##
## What it protects (each check names itself; each pixel claim has a control):
##   1. THE FRAME EXISTS OUTSIDE THE MAP: `plate_margin_cells()` > 0 under the default look, and `plate_frame_images()` is
##      four strips of the right sizes (top and bottom (gw + 2m) x m, left and right m x gh).
##   2. FIT SHOWS IT (desktop; reported on the phone, where the reset tucks those edges under the app bar and sheet): after `reset_view()` the frame's thick rule is drawn (darker than the frame's outermost paper) on at
##      least two opposite sides (the tight axis); zoomed to contain the plate it is drawn on all four (every form), so the whole world
##      and its frame are reachable on screen.
##   3. THE MAP'S EDGE IS TERRAIN: in the reset view, the map's outer `m` cells on every visible side are not the frame's
##      paper (under 30 % of samples within 0.06 of the paper colour; the old frame painted them all paper).
##   4. BORDER 0 IS THE SAME MAP: with `border_width_frac` 0 every framebuffer pixel over the map is the same as with the
##      default frame (the frame never touches a map pixel); control: the frame strips' pixels do change.
##   5. THE EDGE TOWN (OUTSTANDING item 1's case, a town under the old frame): the westernmost town of the world, which
##      must lie within `plate_margin_cells()` cells of the west edge, has a pin that is a hit target, a real click
##      (desktop) or tap (phone) on it fires `settlement_selected` for it, and zoomed in its town plan is drawn
##      (`_urban_draw_list`).
##   9. EXPORT LABELS: an export copy (`copy_state_from` + `prepare_export`, at the 2048 px export's gain) lays out the same label
##      boxes with the plate frame on as with border 0, and slides no name (`_plate_cells` is not copied: the image's edge is its
##      own plate). Controls: the live overlay's plate margin is > 0, and the same copy handed that margin slides >= 1 label;
##      one label is set up on the map's west edge in both copies (its box asserted to cross the plate) so that control holds
##      on every form, whatever world labels the form's view happens to leave near the edge (2026-12-21).
##   6. EXPORTS GROW: `export_image` at 2048 reports `margin_px` M > 0 and writes (w + 2M) x (h + 2M); with the style
##      tunable `border_width_frac` 0 it writes w x h with `margin_px` 0, and the framed file's map region is that file
##      pixel for pixel. `export_raster_png` (the monolithic path) writes the same padded size. `export_image_estimate`
##      reports the same `margin_px` and prices the framed file's pixels (Plate frame follow-ups item 5).
##   7. NOTHING DRAWS PAST THE PLATE (Plate frame follow-ups item 1, 2026-12-20): framebuffer pixels in the map view
##      outside the plate (the map grown by the frame's margin, `ViewportHost._plate_rect`, grown 3 px for the scissor's
##      rounding) that change when the overlay is hidden -- label and pin ink -- number 0, zoomed to contain the plate and
##      at x4 on the edge town panned so the plate's west edge is in view. Ink on the frame band is allowed (names may
##      cross the neatline into the margin). Control: the overlay does draw ink inside the plate in both legs.
##      Each leg first waits out a first-run coach toast (`wait_no_coach`): it is shell chrome that changes between the captures.
##   8. NO NAME IS CUT (Plate frame follow-ups, edge labels cut mid-word, 2026-12-20): every region name's and every pin
##      name's footprint lies wholly inside the plate (`MapOverlay._into_plate` slides a name that would cross it), zoomed
##      out and at x1.6 with the plate's west edge panned into view; and at x1.6 with the overlay's scissor OFF (the
##      scissor hides a cut name, so this leg removes it) no overlay ink lies outside the plate. Controls: at x1.6 at least
##      one name was actually slid, and the overlay draws ink inside the plate. A mutant that drops the nudge
##      (`_label_local_box`'s `_into_plate`, or the settlement plan's) turns it red (scratch-copy literal mutation, see the
##      evidence README); the x1.6 leg is the one where an edge label reaches the edge (613 px past the plate with no clip,
##      verifier 2026-12-20).
## `--mutate noclip`: the overlay's scissor is switched off (`canvas_item_set_clip(false)`) before each check-7 grab, so
##   check 7's zoomed-out leg must FAIL: by a stray magenta child of the overlay stood just past the plate (the names no
##   longer reach it: the nudge keeps them inside, so the scissor is a net with nothing left to catch but this).
## `--mutate cover`: after `reset_view()` the view is re-zoomed so the MAP alone covers it (the pre-LA reset), so check 2's
##   reset leg must FAIL.
## `--mutate paper`: a paper-coloured rectangle is laid over the map's outer `m` cells (what the old frame drew), so
##   check 3 must FAIL.
## `--mutate exportleak`: the export copy of check 9 is handed the live overlay's plate margin after `copy_state_from` (what a
##   missing `EXPORT_STATE_SKIP` entry for `_plate_cells` does), so check 9 must FAIL.
## Check 10's mutant is a scratch-copy literal one (no flag): `MapOverlay.PLATE_PIN_ALLOWANCE_K := 1.25` -> `0.0` puts the scissor
##   back at the plate's own top edge, and check 10 must FAIL (the head's strip is cut: 0 ink).
##  10. A FIRST-ROW PIN DRAWS WHOLE (2026-12-20): the topmost drawn settlement pin (on the map's first rows) rises past the plate's top
##      edge (control) and the overlay's ink fills its head's strip there; the plate scissor carries a pin-head allowance at the
##      top (`MapOverlay._plate_scissor_rect`). Checks 7's ink-outside measure is taken from the scissor's top edge for this reason.
## `--before`: frames only, for a binary from before Ruling LA (a) (it has no `plate_margin_cells`); checks are reported
##   but the run's verdict is not the point.
## Result: `RESULT: PASS|FAIL (<n> failed) checks=<n>`; exit 0 pass, 1 fail, 2 bad argument or watchdog.
const Kit := preload("res://_probe_kit.gd")

## A side "shows the frame" when at least this share of its in-view samples has the thick rule darker than the paper
## beside it by `RULE_DARKER` in luminance. Labelled judgement: the rule's ink noise varies its strength by 20 %
## (`render::frame_rgb`), and chrome over a sample makes both pixels equal, never darker.
const PinMarker := preload("res://shell/pin_marker.gd")
## `wait_no_coach`: check 7 diffs two captures, and a first-run coach toast that appears between them is counted as overlay
## ink outside the plate (phone form, 2026-12-21: "Drag this handle to expand tool options", 82 867 px under the map).
const Util := preload("res://_view3d_probe_util.gd")
const SIDE_SHARE := 0.6
const RULE_DARKER := 0.06
## Check 3's bar: the share of edge-band samples within `PAPER_NEAR` (sum of channel differences) of the paper colour.
## Labelled judgement; the old frame drew 100 % of them paper (bar crossed by `--mutate paper`).
const PAPER_SHARE_BAR := 0.30
const PAPER_NEAR := 0.06

var _out := ""
var _seed := 483920
var _gw := 384
var _gh := 288
var _mutate := ""
var _before := false
var _vp_size := Vector2i(1600, 1000)
var _touch := false
var _vp: SubViewport
var _app: Node
var _fails := 0
var _checks := 0
var _sel_s: Array = []

func _ok(cond: bool, what: String) -> void:
	_checks += 1
	print(("  PASS  %s" if cond else "  FAIL  %s") % what)
	if not cond:
		_fails += 1

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame

## The whole SubViewport's framebuffer.
## `_grab()` repeated until two grabs 10 frames apart are identical (at most 40 tries): deep-zoom tiles stream in after
## a view change, and a comparison between two grabs must not read a tile arriving as a difference. The last grab is
## returned either way; `_unsettled` counts the calls that ran out of tries, and is printed.
var _unsettled := 0
func _settled() -> Image:
	var prev := await _grab()
	for t in 40:
		await _frames(10)
		var cur := await _grab()
		if cur.get_data() == prev.get_data():
			return cur
		prev = cur
	_unsettled += 1
	return prev

func _grab() -> Image:
	await Kit.steady(_app)
	var img: Image = _vp.get_texture().get_image()
	img.convert(Image.FORMAT_RGB8)
	return img

## Framebuffer pixels per canvas unit (the phone form's content scale; 1 on desktop).
func _kpx() -> float:
	return float(_vp.size.x) / _vp.get_visible_rect().size.x

## Overlay-local point -> framebuffer pixel.
func _px(local: Vector2) -> Vector2i:
	var at: Vector2 = _app.viewport.overlay.get_global_transform_with_canvas() * local * _kpx()
	return Vector2i(int(floor(at.x)), int(floor(at.y)))

func _inside(img: Image, p: Vector2i) -> bool:
	return p.x >= 0 and p.y >= 0 and p.x < img.get_width() and p.y < img.get_height()

func _lum(c: Color) -> float:
	return 0.299 * c.r + 0.587 * c.g + 0.114 * c.b

## The part of the framebuffer the map view (`viewport_host.gd`) occupies. Chrome drawn over it (the view's header and
## its buttons) and labels or pins that overrun the frame are not excluded here: the samples that read the frame
## require it to differ from the border-0 framebuffer (`_border0`), which those marks never do.
func _view_px() -> Rect2:
	var host: Control = _app.viewport
	var r: Rect2 = host.get_global_rect()
	return Rect2(r.position * _kpx(), r.size * _kpx())

## Whether framebuffer pixel `p` is the frame's: inside both images and different with border 0. A pixel the same in
## both is the map, chrome, or a label drawn over the frame, never the frame itself.
func _framed(img: Image, img0: Image, p: Vector2i) -> bool:
	return _inside(img, p) and _inside(img0, p) and _view_px().has_point(Vector2(p)) and img.get_pixelv(p) != img0.get_pixelv(p)

## Check 2's measure for one side: along that side's thick rule (0.34 of the margin from the plate's outer edge,
## `render::frame_rgb`), the samples where both the rule point and the paper point (the outermost cell) are the frame's
## (`_framed`), and the share of them with the rule darker than the paper by `RULE_DARKER`. A frame drawn anywhere
## else, or not on screen, leaves no such sample. Returns [share, samples]. `side`: 0 top, 1 bottom, 2 left, 3 right.
func _side_share(img: Image, img0: Image, rect: Rect2, m: float, side: int) -> Array:
	## The outermost frame cell's centre: bare paper. The rules' smooth edges reach from 0.65 to 9.6 cells in at a 10-cell
	## margin (`render::frame_rgb`: thick at 0.34 of the margin, half-width 2 cells; thin at 0.80, half 0.9; each
	## smoothed over 0.75 cells), so no point between them is clean paper.
	var pc: float = 0.5 * rect.size.x / float(_gw)
	var n := 0
	var dark := 0
	for t in 64:
		var f := (float(t) + 0.5) / 64.0
		var ink: Vector2
		var paper: Vector2
		match side:
			0:
				var x := rect.position.x + f * rect.size.x
				ink = Vector2(x, rect.position.y - m + 0.34 * m)
				paper = Vector2(x, rect.position.y - m + pc)
			1:
				var x := rect.position.x + f * rect.size.x
				ink = Vector2(x, rect.end.y + m - 0.34 * m)
				paper = Vector2(x, rect.end.y + m - pc)
			2:
				var y := rect.position.y + f * rect.size.y
				ink = Vector2(rect.position.x - m + 0.34 * m, y)
				paper = Vector2(rect.position.x - m + pc, y)
			_:
				var y := rect.position.y + f * rect.size.y
				ink = Vector2(rect.end.x + m - 0.34 * m, y)
				paper = Vector2(rect.end.x + m - pc, y)
		var pi := _px(ink)
		var pp := _px(paper)
		if not (_framed(img, img0, pi) and _framed(img, img0, pp)):
			continue
		n += 1
		if _lum(img.get_pixelv(pi)) < _lum(img.get_pixelv(pp)) - RULE_DARKER:
			dark += 1
	return [0.0 if n == 0 else float(dark) / float(n), n]

## The framebuffer at this view with the style tunable `border_width_frac` at 0, then the override dropped again (so the
## look returns to the tier's value). Repainted the way `app.gd`'s direct repaints do (`map_view.texture =
## bridge.color_texture()`, which emits `color_texture_rebuilt`, the frame layer's cue), not through
## `ViewportHost.refresh()`, which also resets the view: the view must not move between the two grabs.
func _border0() -> Image:
	var host = _app.viewport
	_app.bridge.set_appearance({"border_width_frac": 0.0})
	host.map_view.texture = _app.bridge.color_texture()
	await _frames(20)
	var img0 := await _settled()
	_app.bridge.drop_appearance_overrides(PackedStringArray(["border_width_frac"]))
	host.map_view.texture = _app.bridge.color_texture()
	await _frames(20)
	return img0

## The four sides' shares at the current view, printed; returns the sides that show the frame. `m` is read before the
## border-0 grab (which reads no margin).
func _sides_showing(img: Image, img0: Image, m: float, label: String) -> Array:
	var rect: Rect2 = _app.viewport.overlay.displayed_rect()
	var shown: Array = []
	for side in 4:
		var r := _side_share(img, img0, rect, m, side)
		print("  %s side %s: %d frame samples, %.0f %% with the rule darker than the paper" % [label, ["top", "bottom", "left", "right"][side], int(r[1]), 100.0 * float(r[0])])
		if int(r[1]) >= 8 and float(r[0]) >= SIDE_SHARE:
			shown.append(side)
	return shown

## The frame's margin in overlay-local units (`viewport_host._plate_rect`'s growth).
func _margin_local(rect: Rect2) -> float:
	var cells := int(_app.bridge.plate_margin_cells()) if _app.bridge.has_method("plate_margin_cells") else 0
	return float(cells) * rect.size.x / float(_gw)

## Check 7's measure at the current view: the framebuffer with the overlay shown and hidden, and the pixels that differ
## (overlay ink) counted outside the plate grown by 3 px (the scissor's edge lands on a fractional pixel) and inside it
## shrunk by 3 px (the control), within the map view (`_view_px`), and how much of the outside ink lies west of the plate
## (index 2: the west-edge leg's measure, which leaves out a pin head that rises past the plate's top edge). The shown frame is saved as `<label>.png`. Under
## `--mutate noclip` the overlay's clip is switched off first (the overlay re-lays it at its next content draw, which
## the hide and show may cause, so it is switched off per call). Returns [outside, inside, west].
func _ink_outside_plate(label: String, force_noclip: bool = false) -> Array:
	var host = _app.viewport
	var ov: Control = host.overlay
	if _mutate == "noclip" or force_noclip:
		RenderingServer.canvas_item_set_clip(ov.get_canvas_item(), false)
	## A coach toast is shell chrome, not overlay ink, but it changes between the two captures below: wait it out first.
	await Util.wait_no_coach(self, _app)
	await _frames(4)
	var shown := await _settled()
	shown.save_png(_out.path_join(label + ".png"))
	ov.visible = false
	await _frames(4)
	var bare := await _settled()
	ov.visible = true
	await _frames(4)
	var plate: Rect2 = host._plate_rect(ov.displayed_rect())
	## The top edge is the SCISSOR's: the plate's plus the pin-head allowance (`_plate_scissor_rect`), where a first-row
	## pin's head may rise. Names are held inside the plate itself by check 8's box test, so this leg still sees ink on
	## the other three sides and a stray thing past the top allowance.
	var up: float = ov._plate_clip_rect(ov.displayed_rect()).position.y - ov._plate_scissor_rect(ov.displayed_rect()).position.y
	plate = Rect2(plate.position - Vector2(0.0, up), plate.size + Vector2(0.0, up))
	var a := _px(plate.position)
	var b := _px(plate.end)
	var pp := Rect2(Vector2(a), Vector2(b - a))
	var view := _view_px()
	var outside := 0
	var inside := 0
	var out_box := Rect2i()
	var out_any := false
	var west := 0
	for y in range(int(view.position.y), int(view.end.y)):
		for x in range(int(view.position.x), int(view.end.x)):
			var p := Vector2i(x, y)
			if not (_inside(shown, p) and _inside(bare, p)) or shown.get_pixelv(p) == bare.get_pixelv(p):
				continue
			if not pp.grow(3.0).has_point(Vector2(p)):
				outside += 1
				out_box = Rect2i(p, Vector2i.ONE) if not out_any else out_box.expand(p)
				out_any = true
				if float(p.x) < pp.position.x - 3.0:
					west += 1
			elif pp.grow(-3.0).has_point(Vector2(p)):
				inside += 1
	print("  %s: plate at framebuffer %s in view %s; overlay ink %d px outside the plate (in %s), %d inside, %d of the outside ink west of it" % [label, pp, view, outside, out_box, inside, west])
	return [outside, inside, west]

## Check 8's measure: the names' footprints against the plate, in the overlay's local px. Returns [checked, cut, slid]:
## region and other generated or hand labels the live pass kept (`_label_local_box`, the box `_draw_labels` inks at), and
## the settlement plan's placed names (`en["box"]`), `cut` those not wholly inside the plate, `slid` the labels whose box
## differs from `_label_unclamped_box` (the nudge moved them). Reads `_labels` and the plan as the overlay left them.
func _name_boxes_vs_plate() -> Array:
	var ov: Control = _app.viewport.overlay
	var rect: Rect2 = ov.displayed_rect()
	var plate: Rect2 = ov._plate_clip_rect(rect).grow(0.01)
	var checked := 0
	var cut := 0
	var slid := 0
	for lb: Dictionary in ov._labels:
		if String(lb.get("text", "")).is_empty() or ov._label_hidden(lb) or lb.has(ov.LIVE_CULL_KEY) or lb.has(ov.LIVE_LINE_KEY):
			continue
		var box: Rect2 = ov._label_local_box(lb, rect)
		checked += 1
		if not plate.encloses(box):
			cut += 1
			print("    cut label '%s' box %s plate %s" % [lb["text"], box, plate])
		if box != ov._label_unclamped_box(lb, rect):
			slid += 1
	var L: Dictionary = ov._layers.get("settlements", {})
	if not L.is_empty() and L["plan"][int(L["front"])] != null:
		for en: Dictionary in L["plan"][int(L["front"])]["entries"]:
			if bool(en["dot"]) or not (en.get("box") is Rect2):
				continue
			checked += 1
			if not plate.encloses(en["box"]):
				cut += 1
				print("    cut name '%s' box %s plate %s" % [en.get("name", ""), en["box"], plate])
	print("  names: %d checked, %d cut, %d slid inside by the nudge" % [checked, cut, slid])
	return [checked, cut, slid]

## A real two-finger / trackpad pan (`InputEventPanGesture`, which `ViewportHost` takes on every form) that brings the
## plate's west edge to `frac` of the view's width: `move_view_to` keeps the plate covering, a user's pan does not.
func _pan_plate_west_to(frac: float) -> void:
	var host = _app.viewport
	var ov = host.overlay
	var plate_l: float = host._camera.position.x + host._plate_rect(ov.displayed_rect()).position.x * host._zoom
	var pg := InputEventPanGesture.new()
	pg.position = host.get_global_transform_with_canvas() * (host.size * 0.5)
	pg.delta = Vector2(-(frac * host.size.x - plate_l), 0.0)
	_vp.push_input(pg)
	await _frames(12)

## A real click (or tap) at `local` in the overlay's own space (`_poiclick_probe.gd`'s pattern: on the phone the stamped
## mouse twin then the touch, since `push_input` into a SubViewport does no emulation of its own).
func _click(local: Vector2) -> void:
	var ov: Control = _app.viewport.overlay
	var at: Vector2 = ov.get_global_transform_with_canvas() * local
	for down in [true, false]:
		if _touch:
			## The engine's order (`MISTAKES.md`, "Send a finger from a probe through `push_input`"): the stamped mouse
			## twin first, then the touch (`_finger_helper.gd`).
			var em := InputEventMouseButton.new()
			em.button_index = MOUSE_BUTTON_LEFT
			em.pressed = down
			em.position = at
			em.global_position = at
			em.device = InputEvent.DEVICE_ID_EMULATION
			_vp.push_input(em)
			var t := InputEventScreenTouch.new()
			t.index = 0
			t.pressed = down
			t.position = at
			_vp.push_input(t)
		else:
			var mm := InputEventMouseMotion.new()
			mm.position = at
			_vp.push_input(mm)
			var ev := InputEventMouseButton.new()
			ev.button_index = MOUSE_BUTTON_LEFT
			ev.pressed = down
			ev.position = at
			ev.global_position = at
			_vp.push_input(ev)
		await _frames(2)
	await _frames(4)

func _ready() -> void:
	get_tree().create_timer(900.0).timeout.connect(func() -> void:
		push_error("plateframe probe watchdog")
		get_tree().quit(2))
	if DisplayServer.get_name() == "headless":
		push_error("_plateframe_probe must be windowed")
		get_tree().quit(2)
		return
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		match args[i]:
			"--out": _out = args[i + 1]
			"--seed": _seed = int(args[i + 1])
			"--gw": _gw = int(args[i + 1])
			"--gh": _gh = int(args[i + 1])
			"--mutate": _mutate = args[i + 1]
			"--before": _before = true; i -= 1
			"--force-touch": _touch = true; i -= 1
			"--density": pass
			"--vp":
				var wh: PackedStringArray = args[i + 1].split("x")
				_vp_size = Vector2i(int(wh[0]), int(wh[1]))
			_:
				push_error("unknown argument " + args[i])
				get_tree().quit(2)
				return
		i += 2
	if _out == "" or not ["", "cover", "paper", "noclip", "exportleak"].has(_mutate):
		push_error("--out <dir> is required; --mutate is cover, paper, noclip or exportleak")
		get_tree().quit(2)
		return
	DirAccess.make_dir_recursive_absolute(_out)
	_vp = SubViewport.new()
	_vp.size = _vp_size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	_app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(_app)
	await get_tree().create_timer(1.0).timeout
	var bridge = _app.bridge
	bridge.generate({"seed": _seed, "width_km": 800.0, "grid_w": _gw, "grid_h": _gh, "archetype": "", "villages": true})
	while bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	if _app.open_project_dialog:
		_app.open_project_dialog.hide()
	await _frames(8)
	var host = _app.viewport
	var ov = host.overlay
	host.settlement_selected.connect(func(d, idx): _sel_s.append(idx))

	print("\n== 1. the frame exists, outside the map ==")
	var mc := int(bridge.plate_margin_cells()) if bridge.has_method("plate_margin_cells") else 0
	_ok(mc > 0, "plate_margin_cells() > 0 under the default look (%d)" % mc)
	var strips: Array = bridge.plate_frame_images() if bridge.has_method("plate_frame_images") else []
	var want := [Vector2i(_gw + 2 * mc, mc), Vector2i(_gw + 2 * mc, mc), Vector2i(mc, _gh), Vector2i(mc, _gh)]
	var got: Array = strips.map(func(im): return Vector2i(im.get_width(), im.get_height()))
	_ok(strips.size() == 4 and got == want, "plate_frame_images() is four strips sized %s (%s)" % [want, got])

	print("\n== 2. fit shows the frame ==")
	host.reset_view()
	await _frames(10)
	if _mutate == "cover":
		## The pre-LA reset: the MAP covers the view, so the frame lies past the view's edges on the tight axis.
		var rect0: Rect2 = ov.displayed_rect()
		var cover: float = maxf(host.size.x / rect0.size.x, host.size.y / rect0.size.y)
		host._zoom_at(host.size * 0.5, cover / host._zoom)
		host.move_view_to(float(_gw) * 0.5, float(_gh) * 0.5)
		await _frames(10)
	var rect: Rect2 = ov.displayed_rect()
	var m := _margin_local(rect)
	var band: Control = null
	if _mutate == "paper" and m > 0.0:
		## The old frame, faked: the frame's paper over the map's outer `m` cells, inside the map (where the frame used
		## to be), as four bands in the overlay's own space; the colour is the frame's paper read off the framebuffer.
		var pre := await _grab()
		var paper_px := _px(Vector2(rect.position.x + rect.size.x * 0.5, rect.position.y - m + 0.5 * rect.size.x / float(_gw)))
		var paper_c: Color = pre.get_pixelv(paper_px) if _inside(pre, paper_px) else Color(0.9, 0.85, 0.7)
		band = Control.new()
		band.mouse_filter = Control.MOUSE_FILTER_IGNORE
		ov.add_child(band)
		for r in [Rect2(rect.position, Vector2(rect.size.x, m)), Rect2(Vector2(rect.position.x, rect.end.y - m), Vector2(rect.size.x, m)), Rect2(rect.position, Vector2(m, rect.size.y)), Rect2(Vector2(rect.end.x - m, rect.position.y), Vector2(m, rect.size.y))]:
			var cr := ColorRect.new()
			cr.color = paper_c
			cr.mouse_filter = Control.MOUSE_FILTER_IGNORE
			cr.position = r.position
			cr.size = r.size
			band.add_child(cr)
		await _frames(6)
	var fit := await _settled()
	fit.save_png(_out.path_join("fit.png"))
	var fit0 := await _border0()
	fit0.save_png(_out.path_join("fit_border0.png"))
	var shown := _sides_showing(fit, fit0, m, "reset")
	var opposite := (shown.has(0) and shown.has(1)) or (shown.has(2) and shown.has(3))
	## Graded on the desktop form only. On the phone form the reset (cover) puts the tight axis's two edges under the app
	## bar and the bottom sheet, as it put the map's own edges there before Ruling LA (a); the frame is reported there and
	## check 2b (contain) is the phone's frame check.
	if _touch:
		print("  NOTE  phone form: reset's tight-axis frame lies under the app bar and the sheet (reported, not graded): %s" % [shown])
	else:
		_ok(opposite, "after reset_view() the frame's rule shows on two opposite sides (the tight axis): %s" % [shown])

	print("\n== 3. the map's edge is terrain, not paper ==")
	## Each sample pairs a point in the map's outer `m` cells with the frame's paper just outside it at the same place
	## along the edge; only pairs whose paper point is the frame's (`_framed`) count, so chrome over the edge is skipped.
	var near := 0
	var n := 0
	var cpx: float = rect.size.x / float(_gw)
	for side in 4:
		for t in 48:
			var f := (float(t) + 0.5) / 48.0
			for depth in [0.5, 2.5, 5.0, 8.0]:
				if float(depth) * cpx >= m:
					continue
				var at: Vector2
				var paper_at: Vector2
				match side:
					0:
						at = Vector2(rect.position.x + f * rect.size.x, rect.position.y + depth * cpx)
						paper_at = Vector2(at.x, rect.position.y - m + 0.5 * cpx)
					1:
						at = Vector2(rect.position.x + f * rect.size.x, rect.end.y - depth * cpx)
						paper_at = Vector2(at.x, rect.end.y + m - 0.5 * cpx)
					2:
						at = Vector2(rect.position.x + depth * cpx, rect.position.y + f * rect.size.y)
						paper_at = Vector2(rect.position.x - m + 0.5 * cpx, at.y)
					_:
						at = Vector2(rect.end.x - depth * cpx, rect.position.y + f * rect.size.y)
						paper_at = Vector2(rect.end.x + m - 0.5 * cpx, at.y)
				var pa := _px(at)
				var pp := _px(paper_at)
				if not (_inside(fit, pa) and _view_px().has_point(Vector2(pa)) and _framed(fit, fit0, pp)):
					continue
				n += 1
				var a: Color = fit.get_pixelv(pa)
				var b: Color = fit.get_pixelv(pp)
				if absf(a.r - b.r) + absf(a.g - b.g) + absf(a.b - b.b) < PAPER_NEAR:
					near += 1
	var share := 0.0 if n == 0 else float(near) / float(n)
	_ok(n >= 40 and share < PAPER_SHARE_BAR, "the map's outer %d cells are terrain: %.0f %% of %d edge-band samples are the frame's paper (bar %.0f %%)" % [mc, 100.0 * share, n, 100.0 * PAPER_SHARE_BAR])

	print("\n== 4. border 0 is the same map ==")
	## Overlay hidden for this check's two grabs: with border 0 the overlay has no plate to slide an edge name into
	## (`MapOverlay._into_plate`), so a name there stands where it always stood and differs from the framed view by design;
	## this check is about the map's own pixels, which the frame must never touch.
	ov.visible = false
	await _frames(4)
	fit = await _settled()
	fit0 = await _border0()
	ov.visible = true
	await _frames(4)
	var view := _view_px()
	var map_px := Rect2(Vector2(_px(rect.position)), Vector2(_px(rect.end) - _px(rect.position))).intersection(view)
	var map_diff := 0
	var frame_diff := 0
	var map_n := 0
	for y in range(int(view.position.y), int(view.end.y), 2):
		for x in range(int(view.position.x), int(view.end.x), 2):
			var p := Vector2i(x, y)
			if not _inside(fit, p):
				continue
			var differs := fit.get_pixelv(p) != fit0.get_pixelv(p)
			## Two pixels in from the map's edge on each side: the boundary pixel blends frame and map.
			if map_px.grow(-2.0).has_point(Vector2(p)):
				map_n += 1
				if differs:
					map_diff += 1
			elif not map_px.grow(2.0).has_point(Vector2(p)) and differs:
				frame_diff += 1
	_ok(map_n > 1000 and map_diff == 0, "with border 0 every sampled framebuffer pixel over the map is unchanged (%d of %d differ)" % [map_diff, map_n])
	_ok(_before or frame_diff > 50, "control: with border 0 the frame's pixels outside the map do change (%d differ)" % frame_diff)
	if band != null:
		band.queue_free()
		await _frames(4)

	print("\n== 2b. zoomed to contain, the whole plate shows ==")
	## Contain: the whole plate inside the view at the largest zoom that holds it (95 %), so a cell is over a pixel
	## on every form (at `ZOOM_MIN` on the phone a cell is about a pixel and the frame's outer cell aliases).
	var plate: Rect2 = host._plate_rect(ov.displayed_rect()) if host.has_method("_plate_rect") else ov.displayed_rect()
	var contain: float = 0.95 * minf(host.size.x / plate.size.x, host.size.y / plate.size.y)
	host._zoom_at(host.size * 0.5, contain / host._zoom)
	host.move_view_to(float(_gw) * 0.5, float(_gh) * 0.5)
	await _frames(10)
	var out_img := await _settled()
	out_img.save_png(_out.path_join("zoomed_out.png"))
	var out0 := await _border0()
	var all4 := _sides_showing(out_img, out0, _margin_local(ov.displayed_rect()), "zoomed out")
	_ok(all4.size() == 4, "zoomed to contain the plate, the frame's rule shows on all four sides: %s" % [all4])

	print("\n== 7a. zoomed out, nothing draws past the plate ==")
	## The scissor is a safety net now that names slide inside the plate (`_into_plate`), so no label reaches past it and
	## `--mutate noclip` alone would stay green. A stray 4 x 200 px child of the overlay, stood just past the plate's west
	## edge (the view keeps a gap there at the contain zoom), is ink only the scissor can hide: with it off this leg reds.
	var stray := ColorRect.new()
	stray.color = Color(1.0, 0.0, 1.0)
	stray.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var plate7: Rect2 = host._plate_rect(ov.displayed_rect())
	stray.position = Vector2(plate7.position.x - 8.0 / host._zoom, plate7.get_center().y)
	stray.size = Vector2(4.0, 200.0) / host._zoom
	ov.add_child(stray)
	await _frames(4)
	var ink := await _ink_outside_plate("ink_zoomed_out")
	stray.queue_free()
	await _frames(4)
	_ok(int(ink[1]) > 500, "control: zoomed out, the overlay draws ink inside the plate (%d px)" % int(ink[1]))
	_ok(int(ink[0]) == 0, "zoomed out, no label or pin ink lies outside the plate (%d px)" % int(ink[0]))
	var nb0 := _name_boxes_vs_plate()
	_ok(nb0[0] > 5 and nb0[1] == 0, "zoomed out, every name lies wholly inside the plate (%d checked, %d cut)" % [nb0[0], nb0[1]])

	print("\n== 5. the edge town ==")
	var places: Array = bridge.settlements()
	## No coordinate is pinned: the case was a town at (8, 49), which left that cell when the craters began to wear by their own age
	## (`805a023f6`, 2026-12-23). West, because check 7b pans past the west edge. `mc` is the old frame's band.
	var k := -1
	for j in places.size():
		if k < 0 or int(places[j]["x"]) < int(places[k]["x"]):
			k = j
	_ok(k >= 0 and int(places[k]["x"]) < mc, "a town stands within %d cells of the west edge, where the old frame lay (#%d at x %d)" % [mc, k, int(places[k]["x"]) if k >= 0 else -1])
	if k >= 0:
		var s: Dictionary = places[k]
		host.reset_view()
		await _frames(4)
		host._zoom_at(host.size * 0.5, 4.0)
		host.move_view_to(float(s["x"]), float(s["y"]))
		await _frames(12)
		rect = ov.displayed_rect()
		var interior: Rect2 = ov._interior_rect(rect)
		var lp: Vector2 = ov._settle_pos(s, rect)
		var pick: Dictionary = ov._pick_mark(lp, interior, rect)
		print("  town #%d %s (%s) at local %s; pick %s" % [k, String(s.get("name", "")), String(s.get("kind", "")), lp, pick])
		_ok(interior.has_point(lp), "town #%d's marker point lies inside the map's interior" % k)
		_ok(int(pick.get("s", -1)) == k, "town #%d's pin is the hit target at its point" % k)
		var x4 := await _grab()
		x4.save_png(_out.path_join("edge_town_x4.png"))
		_sel_s.clear()
		await _click(lp)
		_ok(_sel_s.has(k), "a real %s on town #%d fires settlement_selected for it (%s)" % ["tap" if _touch else "click", k, _sel_s])
		var after_click := await _grab()
		after_click.save_png(_out.path_join("edge_town_selected.png"))
		if _touch and _app.has_method("_set_sheet_open"):
			_app._set_sheet_open("right", false)
			await _frames(4)
		host.reset_view()
		await _frames(4)
		var steps := 0
		while steps < 90 and ov._urban_layout_alpha(ov.displayed_rect()) < 0.99:
			host.zoom_step(1.35)
			host.move_view_to(float(s["x"]), float(s["y"]))
			steps += 1
		host.move_view_to(float(s["x"]), float(s["y"]))
		await _frames(60)
		var deep := await _grab()
		deep.save_png(_out.path_join("edge_town_plan.png"))
		_ok(ov._urban_draw_list.has(k), "zoomed in (%d steps), town #%d's plan is drawn (draw list %s)" % [steps, k, ov._urban_draw_list])

		print("\n== 7b. x4 at the edge town, panned past the plate's west edge, nothing draws past it ==")
		## Check 5's click left the town's card open (desktop: a `PopupPanel`, which takes the next input); close it so
		## the pan below reaches the map. The probe's own housekeeping, not part of a graded check.
		for pop in _vp.find_children("*", "Popup", true, false):
			if (pop as Window).visible:
				(pop as Window).hide()
		await _frames(4)
		host.reset_view()
		await _frames(4)
		host._zoom_at(host.size * 0.5, 4.0)
		host.move_view_to(float(s["x"]), float(s["y"]))
		await _frames(8)
		## A real two-finger / trackpad pan (`InputEventPanGesture`, which `ViewportHost` takes on every form) that brings
		## the plate's west edge to 30 % of the view's width: `move_view_to` keeps the plate covering, a user's pan does not.
		await _pan_plate_west_to(0.3)
		var plate_after: float = host._camera.position.x + host._plate_rect(ov.displayed_rect()).position.x * host._zoom
		_ok(plate_after > 0.1 * host.size.x and plate_after < 0.6 * host.size.x, "the pan brought the plate's west edge into the view (at %.0f of %.0f)" % [plate_after, host.size.x])
		var ink4 := await _ink_outside_plate("ink_edge_town_x4")
		_ok(int(ink4[1]) > 100, "control: at x4 the overlay draws ink inside the plate (%d px)" % int(ink4[1]))
		_ok(int(ink4[0]) == 0, "at x4 by the edge town, no label or pin ink lies outside the plate (%d px)" % int(ink4[0]))
		var nb4 := _name_boxes_vs_plate()
		_ok(nb4[1] == 0, "at x4 by the edge town, every name lies wholly inside the plate (%d checked, %d cut)" % [nb4[0], nb4[1]])
		_sel_s.clear()
		await _click(ov._settle_pos(s, ov.displayed_rect()))
		_ok(_sel_s.has(k), "after the pan, a real %s on town #%d still selects it (%s)" % ["tap" if _touch else "click", k, _sel_s])

	print("\n== 8. x1.6 at the west edge, no name is cut ==")
	## Where an edge label reaches the edge (the verifier's 613 px, 2026-12-20): fit, x1.6 on the label nearest the west
	## edge, the plate's west edge panned to 30 % of the view. The scissor is switched OFF for this leg (even without
	## `--mutate noclip`): a name the scissor would cut then draws past the plate and is counted.
	for pop in _vp.find_children("*", "Popup", true, false):
		if (pop as Window).visible:
			(pop as Window).hide()
	if _touch and _app.has_method("_set_sheet_open"):
		_app._set_sheet_open("right", false)
	host.reset_view()
	await _frames(6)
	var west: Dictionary = {}
	for lb: Dictionary in ov._labels:
		if not String(lb.get("text", "")).is_empty() and not ov._label_hidden(lb) and not lb.has(ov.LIVE_LINE_KEY) and (west.is_empty() or float(lb["x"]) < float(west["x"])):
			west = lb
	_ok(not west.is_empty(), "a generated or hand label exists to centre the x1.6 leg on")
	if not west.is_empty():
		print("  west-most label '%s' at cell (%.1f, %.1f)" % [west["text"], float(west["x"]), float(west["y"])])
		host._zoom_at(host.size * 0.5, 1.6 / host._zoom)
		host.move_view_to(float(west["x"]), float(west["y"]))
		await _frames(8)
		await _pan_plate_west_to(0.3)
		var ink16 := await _ink_outside_plate("ink_x16_west_noclip", true)
		_ok(int(ink16[1]) > 100, "control: at x1.6 the overlay draws ink inside the plate (%d px)" % int(ink16[1]))
		## West of the plate only: a pin whose head rises past the plate's top edge (a pin on the map's first row) is cut by
		## the scissor and is not a name (listed in the evidence README as the open edge case).
		_ok(int(ink16[2]) == 0, "at x1.6 with the scissor off, no label ink lies west of the plate: no name is cut at the west edge (%d px; %d outside in all)" % [int(ink16[2]), int(ink16[0])])
		var nb16 := _name_boxes_vs_plate()
		_ok(nb16[2] > 0, "control: at x1.6 at least one name was slid inside the plate by the nudge (%d)" % int(nb16[2]))
		_ok(nb16[1] == 0, "at x1.6, every name lies wholly inside the plate (%d checked, %d cut)" % [nb16[0], nb16[1]])

	print("\n== 10. a first-row pin draws whole ==")
	## Verifier 2026-12-20: a pin on the map's first row lost up to ~15 px of its head to the plate scissor (the frame band is
	## thinner than a floored head on the phone). The topmost drawn (non-dot) settlement pin is centred at the contain zoom
	## with the plate's top edge in view; its head must reach past the plate's top edge (control: otherwise the leg is
	## vacuous) and the overlay's ink must fill the head's whole height there (framebuffer pixels the overlay changes, in the
	## strip between the head's top and the plate's top edge). The mutant is a scratch-copy literal one (see the header).
	for pop in _vp.find_children("*", "Popup", true, false):
		if (pop as Window).visible:
			(pop as Window).hide()
	if _touch and _app.has_method("_set_sheet_open"):
		_app._set_sheet_open("right", false)
	host.reset_view()
	await _frames(6)
	## The contain zoom first (the plan the pins are drawn from is laid out at the zoom the leg measures at).
	var pl10: Rect2 = host._plate_rect(ov.displayed_rect())
	## 0.6 of the contain zoom: a pin is a fixed number of SCREEN px and the frame band shrinks with the zoom, so zoomed out
	## the head rises past the plate on the desktop form too (at the contain zoom a desktop head just fits: control below).
	var contain10: float = 0.6 * 0.95 * minf(host.size.x / pl10.size.x, host.size.y / pl10.size.y)
	host._zoom_at(host.size * 0.5, contain10 / host._zoom)
	host.move_view_to(float(_gw) * 0.5, float(_gh) * 0.5)
	await _frames(12)
	## A zoom re-lays the pins in the background and the old layout stays on screen until the new one lands
	## (`_pump_builds`): settle first, so the plan read below is the one the grabs show.
	await _settled()
	## The drawn pin whose head rises highest (`_settlement_pin_geom`, tilt and lift included): the plan's own entries, so
	## it is where the pin is drawn.
	var r10: Rect2 = ov.displayed_rect()
	var sc10: float = (r10.size.x / ov.PIN_SCALE_REF_PX) * ov._civ_zoom_k()
	var Lt: Dictionary = ov._layers.get("settlements", {})
	var top_s: Dictionary = {}
	var head := Vector2.ZERO
	var rh := 0.0
	if not Lt.is_empty() and Lt["plan"][int(Lt["front"])] != null:
		for en: Dictionary in Lt["plan"][int(Lt["front"])]["entries"]:
			if bool(en["dot"]):
				continue
			var cand: Dictionary = ov._settlements[int(en["i"])]
			var g: Dictionary = ov._settlement_pin_geom(int(en["i"]), cand, en["pos"], r10, sc10)
			if top_s.is_empty() or float(g["head"].y) - float(g["r"]) < head.y - rh:
				top_s = cand
				head = g["head"]
				rh = float(g["r"])
	_ok(not top_s.is_empty(), "a drawn pin stands on the map's first rows (%s at y %s)" % [top_s.get("name", "?"), top_s.get("y", "?")])
	if not top_s.is_empty():
		var head_top: float = head.y - rh
		var plate_top: float = ov._plate_clip_rect(r10).position.y
		var rise: float = plate_top - head_top
		print("  pin '%s' head %s radius %.1f, head top %.1f, plate top %.1f: rises %.1f local px past the plate" % [top_s["name"], head, rh, head_top, plate_top, rise])
		var rise_px: float = rise * host._zoom * _kpx()
		_ok(rise_px > 6.0, "control: the first-row pin's head rises past the plate's top edge (%.1f framebuffer px)" % rise_px)
		await _frames(4)
		var shown10 := await _settled()
		shown10.save_png(_out.path_join("first_row_pin.png"))
		ov.visible = false
		await _frames(4)
		var bare10 := await _settled()
		ov.visible = true
		await _frames(4)
		## The strip above the plate's top edge down the head's centre line (+-0.15 head radius, from 0.9 radius above the
		## centre: all of it is head, where a wider box would take in the circle's corners), less 2 px at the plate edge
		## (the scissor's rounding); ink = pixels the overlay changes; a whole head is over 90 % ink there, a cut one 0 %.
		var a10 := _px(Vector2(head.x - rh * 0.15, head.y - rh * 0.9))
		var b10 := _px(Vector2(head.x + rh * 0.15, plate_top))
		var ink10 := 0
		var n10 := 0
		for y in range(a10.y, b10.y - 2):
			for x in range(a10.x, b10.x):
				var p10 := Vector2i(x, y)
				if _inside(shown10, p10) and _inside(bare10, p10):
					n10 += 1
					if shown10.get_pixelv(p10) != bare10.get_pixelv(p10):
						ink10 += 1
		print("  head strip %s .. %s: %d of %d px are overlay ink" % [a10, b10, ink10, n10])
		_ok(n10 > 10 and ink10 > 0.9 * n10, "the first-row pin's head draws whole above the plate's top edge (%d of %d px are ink)" % [ink10, n10])

	print("\n== 6. exports grow by the margin ==")
	var wg = bridge.world_gen
	var p1 := _out.path_join("export_framed.png")
	var p0 := _out.path_join("export_border0.png")
	var p2 := _out.path_join("export_mono_framed.png")
	var r1: Dictionary = wg.export_image(p1, {"width": 2048})
	var r0: Dictionary = wg.export_image(p0, {"width": 2048, "style": {"tunables": {"border_width_frac": 0.0}}})
	var r2: Dictionary = wg.export_raster_png(p2, 2048, false)
	var big := int(r1.get("margin_px", -1))
	print("  framed %s; border 0 %s; monolithic %s" % [r1, r0, r2])
	var i1 := Image.load_from_file(p1)
	var i0 := Image.load_from_file(p0)
	var i2 := Image.load_from_file(p2)
	var w := int(r1.get("width", 0))
	var h := int(r1.get("height", 0))
	_ok(bool(r1.get("ok", false)) and big > 0, "export_image under the default look reports margin_px > 0 (%d)" % big)
	_ok(i1 != null and i1.get_size() == Vector2i(w + 2 * big, h + 2 * big), "the framed export is the map plus the margin on each side (%s, map %dx%d)" % [i1.get_size() if i1 else "none", w, h])
	_ok(bool(r0.get("ok", false)) and int(r0.get("margin_px", -1)) == 0 and i0 != null and i0.get_size() == Vector2i(w, h), "with border_width_frac 0 the export is the map alone (%s, margin %d)" % [i0.get_size() if i0 else "none", int(r0.get("margin_px", -1))])
	if i1 != null and i0 != null and big > 0 and i0.get_size() == Vector2i(w, h):
		i1.convert(Image.FORMAT_RGB8)
		i0.convert(Image.FORMAT_RGB8)
		var region := i1.get_region(Rect2i(big, big, w, h))
		var differ := 0
		var d1 := region.get_data()
		var d0 := i0.get_data()
		for b in mini(d1.size(), d0.size()):
			if d1[b] != d0[b]:
				differ += 1
		_ok(d1.size() == d0.size() and differ == 0, "the framed export's map region is the border-0 export byte for byte (%d of %d bytes differ)" % [differ, d0.size()])
		## The corner, for the evidence: the frame and the map's first cells.
		i1.get_region(Rect2i(0, 0, mini(600, i1.get_width()), mini(400, i1.get_height()))).save_png(_out.path_join("export_framed_corner.png"))
		i0.get_region(Rect2i(0, 0, mini(600, w), mini(400, h))).save_png(_out.path_join("export_border0_corner.png"))
	## Plate frame follow-ups item 5: the pre-run estimate prices the file actually written (map plus margin).
	var est: Dictionary = wg.export_image_estimate({"width": 2048})
	var est0: Dictionary = wg.export_image_estimate({"width": 2048, "style": {"tunables": {"border_width_frac": 0.0}}})
	print("  estimate framed %s; border 0 %s" % [est, est0])
	_ok(int(est.get("margin_px", -1)) == big and int(est.get("pixels", 0)) == (w + 2 * big) * (h + 2 * big), "export_image_estimate reports the written margin (%d) and prices the framed file's pixels (%d, want %d)" % [int(est.get("margin_px", -1)), int(est.get("pixels", 0)), (w + 2 * big) * (h + 2 * big)])
	_ok(int(est0.get("margin_px", -1)) == 0 and int(est0.get("pixels", 0)) == w * h and int(est.get("file_bytes", 0)) > int(est0.get("file_bytes", 0)), "with border 0 the estimate is the map alone, and the framed file is priced larger (%d > %d bytes)" % [int(est.get("file_bytes", 0)), int(est0.get("file_bytes", 0))])
	_ok(bool(r2.get("ok", false)) and int(r2.get("margin_px", -1)) == big and i2 != null and i2.get_size() == Vector2i(w + 2 * big, h + 2 * big), "export_raster_png writes the same padded size (%s, margin %d)" % [i2.get_size() if i2 else "none", int(r2.get("margin_px", -1))])
	await _check_export_labels()
	_check_symbol_cap()
	_finish()

## Check 9. Plate frame follow-ups, edge-name slide item 1 (verifier 2026-12-20): `_plate_cells` was copied into the export
## copy, so names near the image edge slid toward a plate outside the image (2 labels at 2048x1536). Builds an export copy of
## the live overlay under the frame (`copy_state_from` + `prepare_export` at 2048 px's gain) and one from the same overlay
## with its margin zeroed (border 0), sized as the export lays the overlay out, and compares every label's box. Both copies
## are never put in the tree: `_label_local_box` reads only the label, the font and `size`.
func _check_export_labels() -> void:
	print("\n== 9. an export copy slides no name ==")
	## Check 10 runs first and leaves the view zoomed (0.6 of contain), which culls the edge labels this check needs; reset
	## it so the control reads the default view (Sonnet verifier 2026-12-20 on `4ac91223`: phone 0 slid -> 2 after a reset).
	_app.viewport.reset_view()
	await _frames(12)
	await _settled()
	var ov: Control = _app.viewport.overlay
	var live_cells: int = int(ov._plate_cells)
	_ok(live_cells > 0, "control: the live overlay under the default look has a plate margin (%d cells)" % live_cells)
	var live_w: float = ov.displayed_rect().size.x
	var gain := 2048.0 / live_w
	var gw: int = int(ov._gw)
	var gh: int = int(ov._gh)
	var copies: Array = []
	for cells in [live_cells, 0]:
		ov._plate_cells = cells
		var cp: Control = ov.get_script().new()
		cp.copy_state_from(ov)
		cp.size = Vector2(2048.0, 2048.0 * float(gh) / float(gw))
		cp.prepare_export(gain, {"labels": true})
		if _mutate == "exportleak":
			cp._plate_cells = live_cells
		copies.append(cp)
	ov._plate_cells = live_cells
	var framed: Control = copies[0]
	var bare: Control = copies[1]
	var rect: Rect2 = framed.displayed_rect()
	## The edge label (2026-12-21, OUTSTANDING "check 9's control red on the phone form"): which world labels lie near the map's
	## edge depends on the form's opening view (the phone read 0 before the view was reset, 2 after), so the control below rested
	## on luck. One label is set up at the edge on every form: a copy of the first drawable world label, anchored at the map's
	## west edge (grid x 0, mid-height). Its box is centred on its point, so it crosses the plate's west edge whenever half its
	## width exceeds the margin (asserted, not assumed). Both copies get it, so the equality check must also leave it unmoved.
	var edge_lb := {}
	for lb: Dictionary in framed._labels:
		if not String(lb.get("text", "")).is_empty() and not framed._label_hidden(lb) and not lb.has(framed.LIVE_CULL_KEY) and not lb.has(framed.LIVE_LINE_KEY):
			edge_lb = lb.duplicate()
			break
	if not edge_lb.is_empty():
		edge_lb.erase(framed.LIVE_SHIFT_KEY)
		edge_lb["x"] = 0.0
		edge_lb["y"] = float(gh) * 0.5
		edge_lb["text"] = "Edge %s" % String(edge_lb["text"])
		framed._labels.append(edge_lb)
		bare._labels.append(edge_lb.duplicate())
	## The plate the live margin would give this copy (`_plate_clip_rect`'s rule: the map grown by the margin's cells).
	var live_plate: Rect2 = rect.grow(float(live_cells) * rect.size.x / float(gw))
	var edge_box: Rect2 = framed._label_unclamped_box(edge_lb, rect) if not edge_lb.is_empty() else Rect2()
	_ok(edge_box.has_area() and not live_plate.encloses(edge_box), "control: the set-up edge label's box %s crosses the live plate %s" % [edge_box, live_plate])
	var n := 0
	var differ := 0
	var slid := 0
	for lb: Dictionary in framed._labels:
		if String(lb.get("text", "")).is_empty() or framed._label_hidden(lb) or lb.has(framed.LIVE_CULL_KEY) or lb.has(framed.LIVE_LINE_KEY):
			continue
		n += 1
		var a: Rect2 = framed._label_local_box(lb, rect)
		if a != bare._label_local_box(lb, rect):
			differ += 1
		if a != framed._label_unclamped_box(lb, rect):
			slid += 1
	print("  %d labels at 2048 px (gain %.2f); %d differ from the border-0 copy, %d slid" % [n, gain, differ, slid])
	_ok(n >= 5, "control: the export copy holds labels to compare (%d)" % n)
	_ok(differ == 0 and slid == 0, "the framed export copy's label boxes equal the border-0 copy's: %d differ, %d slid" % [differ, slid])
	## The settlement plan's names go through the same `_into_plate`: a box poking out past the corner stays where it is.
	var poke := Rect2(rect.position - Vector2(40, 30), Vector2(120, 30))
	_ok(framed._into_plate(poke, rect) == poke, "the export copy's settlement-name path moves no box (%s)" % [framed._into_plate(poke, rect)])
	## Control: with the margin the live overlay holds, the same copy slides at least one label, so the equality above could fail.
	framed._plate_cells = live_cells
	var would := 0
	for lb: Dictionary in framed._labels:
		if String(lb.get("text", "")).is_empty() or framed._label_hidden(lb) or lb.has(framed.LIVE_CULL_KEY) or lb.has(framed.LIVE_LINE_KEY):
			continue
		if framed._label_local_box(lb, rect) != framed._label_unclamped_box(lb, rect):
			would += 1
	_ok(would >= 1, "control: handed the live plate margin, the export-sized copy slides >= 1 label (%d)" % would)
	for cp in copies:
		cp.free()

## Check 11. Ruling LA (al) (owner, 2026-12-20): an export past 8K keeps 8K's symbol size. For exports of 2048, 4096, 8192,
## 16384 and 32768 px (the shell's `ExportOverlay.layout` + `symbol_gain` + `prepare_export`, as `setup` runs them) it reads,
## on the copy, a zoom label's and a fixed label's box size, settlement pin head radii (tiers 4 and 9) and the way-stroke scale. Bars: (a) at 16K and 32K each
## equals the 8K value (label box +-1 px, head radius +-1 px, way scale +-1 %); (b) at 2048 and 4096 the gain is the old
## uncapped `size.x / live_w` of the layout (an export under 8K is unchanged) and 8K's gain is the same formula; (c) control:
## 8K's label and head are larger than 2048's, so a cap that flattened everything would fail; (d) icons, landmark marks, border lines and (through
## the way scale) sea lanes are capped too: manual icon radius, continental landmark radius and border stroke width at 16K and
## 32K equal 8K's +-1 px (mutants `--mutate`-free: the source's three readers uncapped one at a time, each reds its own bar
## alone). The mutant (the source's
## `SYMBOL_CAP_EXPORT_W` raised) reds (a) alone. Copies are never put in the tree, as in check 9.
func _check_symbol_cap() -> void:
	print("\n== 11. exports past 8K keep 8K's symbol size ==")
	var ov: Control = _app.viewport.overlay
	var live_w: float = ov.displayed_rect().size.x
	var gw: int = int(ov._gw)
	var gh: int = int(ov._gh)
	## One label of each size mode: "zoom" labels grow with the rect (`_sym_w`), "fixed" ones with the gain.
	var lb_ref := {}
	var lb_fixed := {}
	for lb: Dictionary in ov._labels:
		if String(lb.get("text", "")).is_empty() or ov._label_hidden(lb) or lb.has(ov.LIVE_CULL_KEY) or lb.has(ov.LIVE_LINE_KEY):
			continue
		if lb["size_mode"] == "fixed":
			if lb_fixed.is_empty():
				lb_fixed = lb
		elif lb_ref.is_empty():
			lb_ref = lb
	_ok(not lb_ref.is_empty() and not lb_fixed.is_empty(), "control: a zoom label and a fixed label to measure")
	var res := {}
	for w: int in [2048, 4096, 8192, 16384, 32768]:
		var h := int(round(float(w) * float(gh) / float(gw)))
		var lay := ExportOverlay.layout(w, h, gw, gh)
		var gain := ExportOverlay.symbol_gain(lay, live_w)
		var cp: Control = ov.get_script().new()
		cp.copy_state_from(ov)
		cp.size = lay["size"]
		cp.prepare_export(gain, {"labels": true}, ExportOverlay.symbol_cap_w(lay))
		var rect: Rect2 = cp.displayed_rect()
		var box: Rect2 = cp._label_local_box(lb_ref, rect) if not lb_ref.is_empty() else Rect2()
		var fbox: Rect2 = cp._label_local_box(lb_fixed, rect) if not lb_fixed.is_empty() else Rect2()
		res[w] = {"gain": gain, "box": box.size, "fbox": fbox.size, "head": cp._pin_head_r(4.0, rect), "head9": cp._pin_head_r(9.0, rect), "way": float(cp._way_scale),
			## Verifier of `5068848d`: the rest of the symbols the cap covers, each through the function the draw and the hit test
			## share: a manual icon's radius, a continental landmark mark's radius, and a border line's stroke width (the
			## gain times its base px). Sea lanes read `_way_scale` ("way" above): `_draw_sea_route`'s widths are `under_w` /
			## `dash_w` times it, so the way read is the sea-lane read.
			"icon": cp._icon_radius({"scale": 1.0}), "lm": cp._landmark_radius({"class": "continental", "importance": 0.5}),
			"border": cp.BORDER_LINE_PX * cp._border_line_gain(), "uncapped": (lay["size"] as Vector2).x / live_w}
		if w <= 8192:
			## An export at or under 8K is unchanged: the same copy with NO cap (what it was before LA (al)) measures the same.
			var cp0: Control = ov.get_script().new()
			cp0.copy_state_from(ov)
			cp0.size = lay["size"]
			cp0.prepare_export(gain, {"labels": true})
			var r0: Rect2 = cp0.displayed_rect()
			_ok(cp0._label_local_box(lb_ref, r0).size == box.size and cp0._label_local_box(lb_fixed, r0).size == fbox.size and cp0._pin_head_r(4.0, r0) == res[w]["head"] and cp0._pin_head_r(9.0, r0) == res[w]["head9"], "%d px: boxes and heads are bit-identical to the uncapped copy's" % w)
			cp0.free()
		print("  %5d px: gain %.3f (uncapped %.3f), zoom label box %s, fixed label box %s, head r %.2f / tier-9 %.2f, way scale %.3f" % [w, gain, res[w]["uncapped"], box.size, fbox.size, res[w]["head"], res[w]["head9"], res[w]["way"]])
		cp.free()
	for w: int in [2048, 4096, 8192]:
		_ok(is_equal_approx(float(res[w]["gain"]), float(res[w]["uncapped"])), "%d px: the gain is the layout's own size.x / live width, unchanged (%.4f vs %.4f)" % [w, res[w]["gain"], res[w]["uncapped"]])
	var b: Dictionary = res[8192]
	_ok((b["box"] as Vector2).x > (res[2048]["box"] as Vector2).x and float(b["head"]) > float(res[2048]["head"]), "control: 8K's label and pin head are larger than 2048's")
	for w: int in [16384, 32768]:
		var r: Dictionary = res[w]
		_ok(absf((r["box"] as Vector2).x - (b["box"] as Vector2).x) <= 1.0 and absf((r["box"] as Vector2).y - (b["box"] as Vector2).y) <= 1.0, "%d px: the label box %s equals 8K's %s (+-1 px)" % [w, r["box"], b["box"]])
		_ok(absf((r["fbox"] as Vector2).x - (b["fbox"] as Vector2).x) <= 1.0 and absf((r["fbox"] as Vector2).y - (b["fbox"] as Vector2).y) <= 1.0, "%d px: the fixed label box %s equals 8K's %s (+-1 px)" % [w, r["fbox"], b["fbox"]])
		_ok(absf(float(r["head"]) - float(b["head"])) <= 1.0 and absf(float(r["head9"]) - float(b["head9"])) <= 1.0, "%d px: the pin head radii %.2f / %.2f equal 8K's %.2f / %.2f (+-1 px)" % [w, r["head"], r["head9"], b["head"], b["head9"]])
		_ok(absf(float(r["way"]) / float(b["way"]) - 1.0) <= 0.01, "%d px: the way-stroke scale %.3f equals 8K's %.3f" % [w, r["way"], b["way"]])
		_ok(absf(float(r["icon"]) - float(b["icon"])) <= 1.0, "%d px: the manual icon radius %.2f equals 8K's %.2f (+-1 px)" % [w, r["icon"], b["icon"]])
		_ok(absf(float(r["lm"]) - float(b["lm"])) <= 1.0, "%d px: the landmark mark radius %.2f equals 8K's %.2f (+-1 px)" % [w, r["lm"], b["lm"]])
		_ok(absf(float(r["border"]) - float(b["border"])) <= 1.0, "%d px: the border line width %.2f equals 8K's %.2f (+-1 px)" % [w, r["border"], b["border"]])
	_ok(float(b["icon"]) > float(res[2048]["icon"]) and float(b["lm"]) > float(res[2048]["lm"]) and float(b["border"]) > float(res[2048]["border"]), "control: 8K's icon, landmark mark and border line are larger than 2048's, so the equalities above are not a flat zero")

func _finish() -> void:
	print("  settled grabs that ran out of tries: %d" % _unsettled)
	print("RESULT: %s (%d failed) checks=%d" % ["PASS" if _fails == 0 else "FAIL", _fails, _checks])
	get_tree().quit(0 if _fails == 0 else 1)
