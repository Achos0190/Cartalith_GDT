extends Control
## The timeline ladder's drawing: L0 (a minimal strip) and L1 (four lanes) over one year axis (Ruling GT,
## `design/timeline-designs-2026-11-22/timeline_designs.html` option C; `CHRONOS_TIMELINE_DESIGN.md` s.10 build note
## "Ruling GT"). It replaces `chronos_spans.gd`'s bars-only lane.
##
## **It owns no data and no clock.** `chronos_items.gd` hands it the track (`lo`, `hi` = the strip's `tl_range()`), the
## period bands, the events, the L0 landmarks and the cursor; a click or tap answers through `on_pick(item)` (the
## strip's one year writer), `on_cluster(items)` (L1 with a pointer: more than one mark under it, so L2 filtered to them;
## the phone's finger takes the nearest mark instead),
## `on_expand()` (L0: a press that hit no landmark) and `on_swipe(dir)` (phone: -1 up a level, +1 down).
##
## **L0** draws a 20 px band row of the periods (with their names where they fit), at most `LANDMARKS_MAX` landmark
## ticks reaching 4 px past it, the cursor with its year chip, and the axis. No chips, no text but the band names, the
## cursor's year and the axis years.
## **L1** adds one row of lanes per `LANES` entry (plus `Ownership` when the strip hands it rows for a selection) under a
## row of era names: every event is one mark, points apart from ranges, packed into at most `SUB_ROWS_MAX` sub-rows so
## overlapping marks do not hide each other; a label is drawn only where it fits before the next mark of its sub-row
## (never wrapped, never overlapping): right of a point, above a range's start. **The mark's shape says where it came
## from** and its colour says nothing, except that a vault `#colour` tag colours that mark only (T10). The mockup's legend:
## generated = a filled disc / filled pill; a live note = a ring; an imported copy = a hollow diamond; **both, shown once**
## = a ring with a dot; a vault range = a hollow pill. All in `text_secondary` (`--sec`), hollow marks filled with
## `panel`; a conflict is not coloured (the mockup's L1 draws War of Two Tides like any other range).
## **Geometry and ink are the mockup's** (`timeline_designs.html` option C, its L0 and L1 SVGs read at 1:1 px, fixed
## 2026-11-28 after the owner's report that the strip did not look like it): neutral alternating period bands
## (`--band0`/`--band1`, never the accent), an accent cursor with a filled accent year chip at its top (`.cur`,
## `.cur-chip`), dim landmark ticks with no head (`.tick`), a baseline axis with faint centred years (`.ax`, `.t-faint`),
## lane titles right-aligned in the gutter (`.t-dim`) over a soft rule at each lane's foot (`.lane-rule`).
## **It draws nothing it was not given**, and an item it cannot place (no year) is not drawn rather than drawn at 0.

const LANES := ["Founding", "Conflict", "Journey", "Notes"]
## The lane names as the strip prints them: the desktop's, the tablet's shorter ones, and the phone's none
## (`design` s.C "Every level": unlabelled lanes on the phone; a tap shows one title below).
const LANE_TITLES := {"Founding": "Founding", "Conflict": "Conflict", "Journey": "Journey", "Notes": "From the vault", "Ownership": "Ownership"}
const LANE_TITLES_SHORT := {"Founding": "Founding", "Conflict": "Conflict", "Journey": "Journey", "Notes": "Vault", "Ownership": "Owners"}
## At most this many landmark ticks at L0 (Ruling GT, T5).
const LANDMARKS_MAX := 5
## Sub-rows a lane may grow to; marks that need a further one share the last (a labelled judgement: three rows keep the
## strip under a third of a phone window at 30 px).
const SUB_ROWS_MAX := 3
## The hit tolerance in px: a finger on touch (the design's "nearest item within 22 px"), a pointer otherwise.
const PICK_R_TOUCH := 22.0
const PICK_R_POINTER := 7.0
## A vertical drag this long, and clearly more vertical than horizontal, is a swipe (phone only).
const SWIPE_PX := 40.0
## Movement beyond this between press and release is a drag, not a click.
const DRAG_PX := 12.0
## A lane with no marks is this tall (px): its title and a rule, not a row of targets.
const EMPTY_LANE_H := 14.0
## The mockup's geometry, read off option C's SVGs at 1:1 px (L0's viewBox is 58 tall, L1's 182): the cursor's year chip
## is 13 px tall at the top (`.cur-chip`, `height="13"`); L0's band is 20 px (`y="18" height="20"`) with the landmark
## ticks 4 px past it on both sides (`y1="14" y2="42"`); L1's era names sit in a 14 px row at the top of the bands
## (bands from `y="14"`, names at `y="24"`, first lane from 28); a mark sits 12 px above its lane's foot (`cy="48"` in a
## lane 28..60) and a range label 8 px above the bar (`y="72"` over a bar centred at 80); the axis labels' baseline is
## 15 px under the axis (`y="57"` under 42) in 16 px of room.
const CHIP_H := 13.0
const BAND_L0 := 20.0
const TICK_OVER := 4.0
const ERA_ROW := 14.0
const MARK_FROM_FOOT := 12.0
const RANGE_LABEL_UP := 8.0
const AXIS_ROOM := 16.0
## The mockup's period washes (`--band0`/`--band1`): black at .035 and .075 on the light palette, white at .025 and .06
## on the dark one. Alternating, so two neighbouring periods read as two.
const BAND_ALPHA_LIGHT := [0.035, 0.075]
const BAND_ALPHA_DARK := [0.025, 0.06]
## Chronos' eight named colours (README, "Colour is opt-in and small"), as the shell paints them. Anything else is read as hex.
const CHRONOS_COLOURS := {
	"red": Color("d9534f"), "orange": Color("e8913a"), "yellow": Color("d8b830"), "green": Color("4aa564"),
	"blue": Color("4a8fd9"), "purple": Color("8a63c9"), "grey": Color("8a8f98"), "pink": Color("d96fa8"),
}

var level := 0
var lo := 0
var hi := 1
var cursor_year := 0
## `[{name, from, to, color?, synthetic}]`, ordered; `synthetic` = centuries standing in for no `@` lines.
var bands: Array = []
## The marks of L1: every event of the model after the strip's filters.
var events: Array = []
## L0's at most five landmark items.
var landmarks: Array = []
var on_pick: Callable = Callable()
var on_cluster: Callable = Callable()
var on_expand: Callable = Callable()
var on_swipe: Callable = Callable()
var phone := false
var touch := false
var short_titles := false
## The item the strip last moved the year to, ringed in the accent.
var selected_key := ""

## `[{rect: Rect2, item: Dictionary, lane: String, row: int, label: String}]` in local px, rebuilt by `_layout()`;
## probes read it.
var marks: Array = []
## `{lane: Rect2}` the lanes' bands, for labels and hit rows.
var lane_rects: Dictionary = {}
var _plot_x0 := 0.0
var _plot_x1 := 1.0
var _press := Vector2.ZERO
var _pressing := false

## Names the canvas and makes it take the pointer (a press on it picks a mark, so it must not fall through to the map
## beneath).
func _init() -> void:
	name = "ChronosLanes"
	mouse_filter = Control.MOUSE_FILTER_STOP

## The mono font of the theme, the one the whole timeline strip is lettered in.
func _font() -> Font:
	return DccTheme.mono()

## The font size for the lanes: the theme role `fs_timeline`, never below 9 px (a labelled floor; judgement, source not
## recorded).
func _fs() -> int:
	return maxi(9, DccTheme.role_px("fs_timeline"))

## The width in pixels of `s` in the lane font, used to decide whether a label fits before a mark.
func _tw(s: String) -> float:
	return _font().get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, _fs()).x

## One call to replace everything the canvas shows.
func set_model(p_level: int, p_lo: int, p_hi: int, p_cursor: int, p_bands: Array, p_events: Array, p_landmarks: Array) -> void:
	level = p_level
	lo = p_lo
	hi = maxi(p_hi, p_lo + 1)
	cursor_year = p_cursor
	bands = p_bands
	events = p_events
	landmarks = p_landmarks
	_layout()
	queue_redraw()

## Moves the cursor year and redraws; nothing else about the canvas changes, so a cursor drag costs only a redraw and no
## re-layout.
func set_cursor(y: int) -> void:
	cursor_year = y
	queue_redraw()

## Maps a year to an x on the plot. Needs `hi > lo`, which `set_data` guarantees by widening a degenerate range.
func _x(year: float) -> float:
	return _plot_x0 + (year - float(lo)) / float(hi - lo) * (_plot_x1 - _plot_x0)

## The year an item ends: its `end_year`; the track's end for an open-ended item (but never before its start); its start
## for a point.
func _end_of(it: Dictionary) -> float:
	if it.has("end_year"):
		return float(it["end_year"])
	if bool(it.get("open_end", false)):
		return maxf(float(hi), float(it["start_year"]))
	return float(it["start_year"])

## True for an item that has an end or is open-ended; false for a point event. Decides bar versus dot.
func _is_range(it: Dictionary) -> bool:
	return it.has("end_year") or bool(it.get("open_end", false))

## A lane's height: the design's "30 px lanes for touch"; 28 with a pointer (the mockup's 32 less the 4 px the desktop
## strip cannot spare under the map, a labelled judgement), room for a range's label above its bar.
func _lane_h() -> float:
	return 30.0 if touch else 28.0

## The pitch of a lane's further sub-rows: a whole lane with a pointer (a range's label sits above its bar, so a second
## row needs the same room); a bare 22 px mark row on touch, where only the first row carries labels (a labelled judgement
## for room: with 30 px labelled sub-rows the tablet's L1 strip in `tools/ladder_drive.gd` ended 3 px above a 1000 px
## window's foot, 2026-11-28; 22 px rows give it 19).
func _sub_h() -> float:
	return 22.0 if touch else _lane_h()

## An empty lane's height: `EMPTY_LANE_H`, or the title's own type plus 4 px where that is taller. On the tablet the
## title is 13 px type, so in 14 px lanes three empty lanes' titles stood touching ("Founding / Conflict / Journey" as one
## block, 2026-12-12 frames against the mockup's separate lanes); the desktop's 10 px type keeps 14. Never shorter than
## `EMPTY_LANE_H`.
func _empty_h() -> float:
	return maxf(EMPTY_LANE_H, float(_fs()) + 4.0)

## Whether sub-row `r` draws labels: never on the phone, only the first row on touch, every row with a pointer.
func _labelled(r: int) -> bool:
	return not phone and (r == 0 or not touch)

## Where the axis baseline sits for a canvas `h` tall: `AXIS_ROOM` above its foot.
func _axis_y(h: float) -> float:
	return h - AXIS_ROOM

## The lanes this model draws: the four of the design, then Ownership only when the strip gave it rows.
func lane_names() -> Array:
	var out: Array = LANES.duplicate()
	for it in events:
		if String((it as Dictionary).get("lane", "")) == "Ownership":
			out.append("Ownership")
			break
	return out

## Greedy interval packing per lane, then labels where they fit. Sets `custom_minimum_size.y`.
func _layout() -> void:
	marks = []
	lane_rects = {}
	var w := maxf(size.x, 200.0)
	var gutter := 0.0
	if level >= 1 and not phone:
		# as wide as the widest lane title, right-aligned 8 px short of the plot (a fixed 58 px clipped the tablet's
		# "Founding" at its 13 px type to "Foundi", 2026-11-28)
		var titles: Dictionary = LANE_TITLES_SHORT if short_titles else LANE_TITLES
		for ln in lane_names():
			gutter = maxf(gutter, _tw(String(titles.get(ln, ln))) + 12.0)
	_plot_x0 = gutter + 4.0
	_plot_x1 = w - 8.0
	if level == 0:
		# the mockup's 58 px: chip, band, ticks, axis; already past the 44 px touch floor
		custom_minimum_size.y = CHIP_H + 5.0 + BAND_L0 + TICK_OVER + AXIS_ROOM
		return
	var y := CHIP_H + 1.0 + ERA_ROW
	for ln in lane_names():
		var lane: String = ln
		var rows_end: Array = []
		var lane_marks: Array = []
		var items: Array = events.filter(func(i): return String(i.get("lane", "")) == lane)
		items.sort_custom(func(a, b): return int(a["start_year"]) < int(b["start_year"]))
		for it in items:
			var d: Dictionary = it
			var x0 := maxf(_x(float(d["start_year"])), _plot_x0)
			var x1 := maxf(minf(_x(_end_of(d)), _plot_x1), x0 + 8.0) if _is_range(d) else x0 + 8.0
			x0 -= 4.0 if not _is_range(d) else 0.0
			var r := -1
			for i in rows_end.size():
				if float(rows_end[i]) + 2.0 <= x0:
					r = i
					break
			if r < 0:
				if rows_end.size() < SUB_ROWS_MAX:
					rows_end.append(0.0)
					r = rows_end.size() - 1
				else:
					r = SUB_ROWS_MAX - 1
			rows_end[r] = maxf(float(rows_end[r]), x1)
			lane_marks.append({"x0": x0, "x1": x1, "item": d, "row": r, "lane": lane, "label": ""})
		var nrows := maxi(1, rows_end.size())
		# a lane with nothing in it keeps its title but not its height (the tablet's strip is short of room)
		var lh := _lane_h() + float(nrows - 1) * _sub_h() if not items.is_empty() else _empty_h()
		lane_rects[lane] = Rect2(0.0, y, w, lh)
		# labels, only where they end before the next mark of their sub-row: right of a point, above a range's start
		for r in nrows:
			var row_marks: Array = lane_marks.filter(func(m): return int(m["row"]) == r)
			# How far the marks before this one reach. Only the last sub-row can hold marks that overlap (the overflow of
			# `SUB_ROWS_MAX`), and there a label that cleared the NEXT mark was still drawn under an EARLIER one that ran
			# past it ("Ledger entry 4420" with two bars across its first letters, 2026-12-12 frames). In every other
			# sub-row the packing already keeps each mark 2 px clear of the one before, so this changes nothing there.
			var prev_end := -INF
			for i in row_marks.size():
				var m: Dictionary = row_marks[i]
				var lim: float = float((row_marks[i + 1] as Dictionary)["x0"]) - 4.0 if i + 1 < row_marks.size() else _plot_x1
				var title := String((m["item"] as Dictionary)["title"])
				var from := float(m["x0"]) if _is_range(m["item"]) else float(m["x1"]) + 4.0
				# where the packing placed it: a point's `x0` was moved 4 px left afterwards, its `x1` is 8 px past that place
				var placed := float(m["x0"]) if _is_range(m["item"]) else float(m["x1"]) - 8.0
				if _labelled(r) and lim - from >= _tw(title) and placed >= prev_end + 2.0:
					m["label"] = title
				prev_end = maxf(prev_end, float(m["x1"]))
		for m in lane_marks:
			var rr := int((m as Dictionary)["row"])
			# a mark sits MARK_FROM_FOOT above its row's foot, so the row's top holds a range's label; the phone centres it
			var foot := y + _lane_h() + float(rr) * _sub_h()
			var cy := foot - MARK_FROM_FOOT if _labelled(rr) else foot - _sub_h() * 0.5
			marks.append({"rect": Rect2(float(m["x0"]), cy - 8.0, float(m["x1"]) - float(m["x0"]), 16.0),
				"item": m["item"], "lane": m["lane"], "row": rr, "label": m["label"], "cy": cy})
		y += lh
	custom_minimum_size.y = y + 2.0 + AXIS_ROOM

## On a resize, re-lays the marks out and redraws, so labels are re-decided for the new width.
func _notification(what: int) -> void:
	if what == NOTIFICATION_RESIZED:
		_layout()
		queue_redraw()

## The colour of an item: its own `color` (a Chronos colour name or a valid HTML colour), else `fallback`. An unknown or
## invalid name falls back, it is never turned into a made-up colour. Static so L2's table tints its marks with the same
## rule (`ChronosItems._fill_table`, finding R2).
static func _tint(it: Dictionary, fallback: Color) -> Color:
	var c := String(it.get("color", ""))
	if c == "":
		return fallback
	if CHRONOS_COLOURS.has(c.to_lower()):
		return CHRONOS_COLOURS[c.to_lower()]
	if Color.html_is_valid(c):
		return Color.html(c)
	return fallback

## How a mark is drawn is where it came from (see the file header); returns "gen", "note", "imported" or "both".
static func origin_of(it: Dictionary) -> String:
	var s := String(it.get("source", ""))
	if s == "Imported":
		return "both" if bool(it.get("also_linked", false)) else "imported"
	if s == "Note":
		return "note"
	return "gen"

## Draws the whole canvas: period bands behind everything, the axis with year ticks, the lanes with their marks and
## labels, the cursor line and the count line. Pure drawing from state set by `set_data`; it changes nothing.
func _draw() -> void:
	var f := _font()
	var fs := _fs()
	var w := maxf(size.x, 200.0)
	var h := maxf(size.y, custom_minimum_size.y)
	var ay := _axis_y(h)
	# the bands' vertical extent: L0's 20 px row, L1's whole lane block under the chip
	var by0 := CHIP_H + 5.0 if level == 0 else CHIP_H + 1.0
	var by1 := by0 + BAND_L0 if level == 0 else ay - 2.0
	# period bands, behind everything; alternating neutral washes so adjacent periods read as two (`--band0/1`)
	var alphas: Array = BAND_ALPHA_DARK if DccTheme.is_dark() else BAND_ALPHA_LIGHT
	var wash := DccTheme.c("line") # pure white on dark, pure black on light: the mockup's band ink
	var era_font := DccTheme.mono(1)
	for i in bands.size():
		var b: Dictionary = bands[i]
		var x0 := clampf(_x(float(b["from"])), _plot_x0, _plot_x1)
		var x1 := clampf(_x(float(b["to"])), _plot_x0, _plot_x1)
		if x1 - x0 < 1.0:
			continue
		var col := Color(wash, float(alphas[i % 2]))
		if String(b.get("color", "")) != "":
			col = Color(_tint(b, col), 0.18)
		draw_rect(Rect2(x0, by0, x1 - x0, by1 - by0), col)
		var nm := String(b.get("name", "")).to_upper()
		var efs := maxi(8, fs - 2)
		if nm != "" and not phone and era_font.get_string_size(nm, HORIZONTAL_ALIGNMENT_LEFT, -1, efs).x + 10.0 <= x1 - x0:
			var ey := by0 + 13.0 if level == 0 else CHIP_H + 11.0
			draw_string(era_font, Vector2(x0 + 5.0, ey), nm, HORIZONTAL_ALIGNMENT_LEFT, x1 - x0 - 5.0, efs, DccTheme.c("text_faint"))
	if level == 0:
		# landmark ticks: dim, 1.5 px, 4 px past the band on both sides, no head (`.tick`)
		for it in landmarks:
			var d: Dictionary = it
			var x := _x(float(d["start_year"]))
			draw_line(Vector2(x, by0 - TICK_OVER), Vector2(x, by1 + TICK_OVER), _tint(d, DccTheme.c("text_dim")), 1.5)
	else:
		# lane titles right-aligned in the gutter, a soft rule at each lane's foot (`.t-dim`, `.lane-rule`)
		for ln in lane_rects:
			var r: Rect2 = lane_rects[ln]
			draw_line(Vector2(_plot_x0, r.end.y), Vector2(_plot_x1, r.end.y), DccTheme.c("line_soft"), 1.0)
			if not phone:
				var titles: Dictionary = LANE_TITLES_SHORT if short_titles else LANE_TITLES
				var ty := r.position.y + _lane_h() - MARK_FROM_FOOT + fs * 0.35 if r.size.y > _empty_h() else r.position.y + r.size.y * 0.5 + fs * 0.35
				draw_string(f, Vector2(0.0, ty), String(titles.get(ln, ln)), HORIZONTAL_ALIGNMENT_RIGHT, _plot_x0 - 8.0, fs, DccTheme.c("text_dim"))
		for m in marks:
			_draw_mark(m, f, fs)
	# axis: a baseline, 4 px ticks, faint centred years that do not collide (`.ax`, `.t-faint`)
	var line := DccTheme.c("line")
	draw_line(Vector2(_plot_x0, ay), Vector2(_plot_x1, ay), line, 1.0)
	var span := float(hi - lo)
	var step := _nice_step(span / 6.0)
	var t := ceilf(float(lo) / step) * step
	var last_x := -1000.0
	while t <= float(hi):
		var x := _x(t)
		draw_line(Vector2(x, ay), Vector2(x, ay + 4.0), line, 1.0)
		var s := str(int(t))
		var tw := _tw(s)
		var lx := clampf(x - tw * 0.5, 0.0, w - tw)
		if lx > last_x + 6.0:
			draw_string(f, Vector2(lx, ay + 15.0), s, HORIZONTAL_ALIGNMENT_LEFT, -1, fs - 1, DccTheme.c("text_faint"))
			last_x = lx + tw
		t += step
	_draw_cursor(f, fs, w, ay)

## The cursor: an accent line under a filled accent chip carrying the year in `accent_ink` (`.cur`, `.cur-chip`,
## `.t-cur`). A year outside the track has no place on it, so the chip alone sits at that edge and points off it
## ("◂ 0"): the true year, never a line drawn at the wrong one.
func _draw_cursor(f: Font, fs: int, w: float, ay: float) -> void:
	var below := cursor_year < lo
	var above := cursor_year > hi
	var cs := ("◂ %d" % cursor_year) if below else (("%d ▸" % cursor_year) if above else str(cursor_year))
	var cfs := maxi(8, fs - 1)
	var ctw := _font().get_string_size(cs, HORIZONTAL_ALIGNMENT_LEFT, -1, cfs).x
	var cx := _x(float(clampi(cursor_year, lo, hi)))
	var acc := DccTheme.c("accent")
	if not below and not above:
		draw_line(Vector2(cx, CHIP_H + (3.0 if level == 0 else 1.0)), Vector2(cx, ay + 2.0), acc, 1.5)
	var cw := ctw + 12.0
	var chip := Rect2(clampf(cx - cw * 0.5, 0.0, w - cw), 0.0, cw, CHIP_H)
	var sb := StyleBoxFlat.new()
	sb.bg_color = acc
	sb.set_corner_radius_all(2)
	draw_style_box(sb, chip)
	draw_string(f, Vector2(chip.position.x + 6.0, CHIP_H - 3.0), cs, HORIZONTAL_ALIGNMENT_LEFT, -1, cfs, DccTheme.c("accent_ink"))

static func _nice_step(raw: float) -> float:
	var p := pow(10.0, floorf(log(maxf(raw, 1.0)) / log(10.0)))
	for m in [1.0, 2.0, 5.0, 10.0]:
		if p * m >= raw:
			return maxf(1.0, p * m)
	return maxf(1.0, p * 10.0)

## A rounded 6 px pill (`rx="3"`): filled, or hollow on the panel with a 1 px outline.
func _pill(bar: Rect2, col: Color, filled: bool) -> void:
	var sb := StyleBoxFlat.new()
	sb.set_corner_radius_all(3)
	sb.bg_color = col if filled else DccTheme.c("panel")
	if not filled:
		sb.set_border_width_all(1)
		sb.border_color = col
	draw_style_box(sb, bar)

## Draws one mark: a bar (with an arrowhead when open-ended) for a range, otherwise a symbol that shows its origin: a
## ring for a note event, a ring with a dot for a note that is also imported, a hollow diamond for an imported copy, a
## filled dot for the world's own.
func _draw_mark(m: Dictionary, f: Font, fs: int) -> void:
	var it: Dictionary = m["item"]
	var r: Rect2 = m["rect"]
	var cy: float = m["cy"]
	var col := _tint(it, DccTheme.c("accent") if String(it.get("source", "")) == "Ownership" else DccTheme.c("text_secondary"))
	var ground := DccTheme.c("panel")
	var o := origin_of(it)
	if _is_range(it):
		var bar := Rect2(r.position.x, cy - 3.0, maxf(r.size.x, 6.0), 6.0)
		_pill(bar, col, o == "gen")
		if bool(it.get("open_end", false)):
			draw_colored_polygon(PackedVector2Array([Vector2(bar.end.x, cy - 4.5), Vector2(bar.end.x + 4.0, cy), Vector2(bar.end.x, cy + 4.5)]), col)
	else:
		var c := Vector2(r.position.x + 4.0, cy)
		match o:
			"note", "both":
				draw_circle(c, 4.0, ground)
				draw_arc(c, 4.0, 0.0, TAU, 18, col, 1.4)
				if o == "both":
					draw_circle(c, 1.8, col)
			"imported":
				# the legend's imported copy: a 6 px square turned 45 degrees, hollow
				var d := PackedVector2Array([c + Vector2(0.0, -4.2), c + Vector2(4.2, 0.0), c + Vector2(0.0, 4.2), c + Vector2(-4.2, 0.0)])
				draw_colored_polygon(d, ground)
				d.append(d[0])
				draw_polyline(d, col, 1.4)
			_:
				draw_circle(c, 4.0, col)
	var lab: String = m["label"]
	if lab != "":
		var sel := String(it.get("key", "")) == selected_key
		var lf := DccTheme.mono(0, true) if sel else f
		var lc := DccTheme.c("accent") if sel else DccTheme.c("text")
		if _is_range(it):
			draw_string(lf, Vector2(r.position.x, cy - RANGE_LABEL_UP), lab, HORIZONTAL_ALIGNMENT_LEFT, -1, fs, lc)
		else:
			draw_string(lf, Vector2(r.position.x + 11.0, cy + fs * 0.35), lab, HORIZONTAL_ALIGNMENT_LEFT, -1, fs, lc)

## The marks under local point `p`: in `p`'s own sub-row, those whose extent grown by the pick radius reaches `p.x`.
func marks_at(p: Vector2) -> Array:
	var rad := PICK_R_TOUCH if touch else PICK_R_POINTER
	var out: Array = []
	if level == 0:
		for it in landmarks:
			var d: Dictionary = it
			if absf(_x(float(d["start_year"])) - p.x) <= rad:
				out.append(d)
		return out
	# the row `p` is in: the nearest mark row vertically within the lane under it
	var best_row := -1
	var best_lane := ""
	var best_dy := INF
	for m in marks:
		var dy := absf(float(m["cy"]) - p.y)
		if dy < best_dy:
			best_dy = dy
			best_row = int(m["row"])
			best_lane = String(m["lane"])
	if best_dy > _sub_h() * 0.75:
		return out
	for m in marks:
		if int(m["row"]) != best_row or String(m["lane"]) != best_lane:
			continue
		var r: Rect2 = m["rect"]
		if p.x >= r.position.x - rad and p.x <= r.end.x + rad:
			out.append(m["item"])
	return out

## Of the items `hit` (all under the finger), the one whose mark lies nearest `p` along the axis.
func _nearest(hit: Array, p: Vector2) -> Dictionary:
	var best: Dictionary = hit[0]
	var best_d := INF
	if level == 0:
		for it in hit:
			var dx := absf(_x(float((it as Dictionary)["start_year"])) - p.x)
			if dx < best_d:
				best_d = dx
				best = it
		return best
	for m in marks:
		if not hit.has(m["item"]):
			continue
		var r: Rect2 = m["rect"]
		var cx := clampf(p.x, r.position.x, r.end.x) if _is_range(m["item"]) else r.position.x + 4.0
		var d := Vector2(cx, float(m["cy"])).distance_to(p)
		if d < best_d:
			best_d = d
			best = m["item"]
	return best

## The tooltip for the point under the pointer: nothing over empty canvas, a count with "Press to list them" over several
## marks, else the one item's description.
func _get_tooltip(at_position: Vector2) -> String:
	var hit := marks_at(at_position)
	if hit.is_empty():
		return ""
	if hit.size() > 1:
		return "%d events here. Press to list them." % hit.size()
	return describe(hit[0])

## One line naming an item, where it came from and, for a note event that is also imported, both origins.
static func describe(it: Dictionary) -> String:
	var when := str(int(it["start_year"]))
	if it.has("end_year"):
		when += " to " + str(int(it["end_year"]))
	elif bool(it.get("open_end", false)):
		when += " to now"
	var src := String(it.get("source", ""))
	var origin := ""
	match origin_of(it):
		"note":
			origin = " · note (live)"
		"imported":
			origin = " · imported"
		"both":
			origin = " · note (live) + imported"
	if it.has("rel") and origin != "":
		origin += " · " + String(it["rel"]).get_file().get_basename()
	return "%s · %s (%s)%s" % [src if origin == "" else "Vault", String(it["title"]), when, origin]

## Turns a left press and release into a click, or on the phone a vertical swipe (changes the level through `on_swipe`).
## A movement beyond `DRAG_PX` is not a click, so a wobbling finger does not pick a mark. It consumes the press only,
## never other buttons.
func _gui_input(ev: InputEvent) -> void:
	if ev is InputEventMouseButton and (ev as InputEventMouseButton).button_index == MOUSE_BUTTON_LEFT:
		var mb := ev as InputEventMouseButton
		if mb.pressed:
			_press = mb.position
			_pressing = true
			accept_event()
			return
		if not _pressing:
			return
		_pressing = false
		accept_event()
		var d := mb.position - _press
		# a drag is not a click: past a finger's wobble the release ends the gesture, whether or not it was a swipe
		if d.length() > DRAG_PX and not (phone and absf(d.y) >= SWIPE_PX and absf(d.y) > 1.5 * absf(d.x)):
			return
		if phone and absf(d.y) >= SWIPE_PX and absf(d.y) > 1.5 * absf(d.x) and on_swipe.is_valid():
			on_swipe.call(-1 if d.y < 0.0 else 1)
			return
		_click(mb.position)

## A click or tap at `p`: on the phone, or at L0, one mark is picked as the nearest of those hit; a single hit goes to
## `on_pick`; several (on a pointer) go to `on_cluster`; an empty click at L0 expands the strip through `on_expand`.
func _click(p: Vector2) -> void:
	var hit := marks_at(p)
	# a finger on the phone takes the nearest mark (design: "a tap on a lane picks the nearest item within 22 px", "a tap
	# shows one title below"); before 2026-11-28 a crowded spot opened a two-row cluster table instead. A pointer over
	# several close marks still opens them as a cluster at L2, and at L0 the nearest tick wins on every form.
	if hit.size() > 1 and (phone or level == 0):
		hit = [_nearest(hit, p)]
	if hit.size() == 1:
		if on_pick.is_valid():
			on_pick.call(hit[0])
	elif hit.size() > 1:
		if on_cluster.is_valid():
			on_cluster.call(hit)
	elif level == 0 and on_expand.is_valid():
		on_expand.call()
