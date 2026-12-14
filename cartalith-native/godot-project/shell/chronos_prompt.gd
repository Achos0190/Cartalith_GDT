extends AcceptDialog
## "Timelines in your vault", the quiet form (Ruling GT, design option C "The prompt in this option"; `CHRONOS_TIMELINE_DESIGN.md`
## s.4.3, s.6; CT-4, CT-5, CT-7). Opened only by pressing the passive badge on the strip (`chronos_items.gd`); never automatically
## (Ruling GE).
##
## **One line per timeline**: a status dot, the note's name (no path), the event count and the span or a plain verdict. One line
## opens at a time and shows **a preview on the shared axis**: hollow dashed marks where its events would land, over the filled
## marks already on the timeline, so duplicates and gaps are seen at a glance. **One segmented choice, applied on click** with an
## Undo line: Keep and Ignore apply at once; Link applies at once for a note already linked to a map item and otherwise (like
## Import) opens its entity picker first, which is why those two are marked "...". The epoch offset, Re-sync and Compare founding
## sit behind "More". The footer keeps one bulk action, "Leave the rest as they are" (Keep for every undecided timeline; there is
## no bulk Import, design s.4.3).
##
## **Defaults** (design s.4.3): a note already linked to a map item reads "already live on the timeline" and defaults to Link
## (no action: the strip already shows it live); an unlinked or private note defaults to Keep, the one choice that changes
## nothing and loses nothing.
##
## **It never edits a note.** Every action is a call on `WorldGen`: `timeline_decide` (the decision row and, for Import, the
## imported events), `vault_attach` (the existing knowledge-link flow) and `timeline_decide_undo`. The window does not block the
## map (`exclusive = false`).
##
## **Drawn as the mockup draws it** (fixed 2026-11-28, owner: "the timeline import and how it looked don't seem to work or look
## as the mockup"): a line is a status dot (filled `text_secondary` for a timeline that is live or decided, an accent ring for one
## that is new), the note's name in medium ink, a warn-outlined "private" pill, the count and verdict right-aligned and faint,
## then a chevron (or an accent "Show" for a linked note); the detail is indented under it with a caption, the preview on the
## strip's own track WITH its period bands, one JOINED segmented control whose lit segment is the current choice, and the
## verdict sentence with "More: epoch offset, re-sync, compare founding" as an accent link; the footer is a soft rule, "Leave the
## rest as they are" as an accent link and a filled accent "Done" (`.pr`, `.row`, `.segs`, `.pr-f`, `.btn.acc`).
## **Undo of a Link takes the link back too** (the same pass): the prompt's Link makes a knowledge link (`vault_attach`) before
## it records the decision, and Undo only reverted the decision, so the note stayed live on the timeline. A decision, its undo
## and the bulk Keep mark the world dirty, as `vault_attach` does, so a save carries them.

const ChronosLanes := preload("res://shell/chronos_lanes.gd")

var _shell: Node = null
var _cands: Array = []
var _on_change: Callable = Callable()
var _existing: Array = []
var _choice: Dictionary = {}
var _entity_pick: Dictionary = {}
var _offset_pick: Dictionary = {}
var _status: Dictionary = {}
var _undo: Dictionary = {}
var _cards: VBoxContainer = null
var _open_key := ""
var _summary: Label = null
## The list's scroll, sized to the list by `fit` (finding R8).
var _scroll: ScrollContainer = null
## Per card key: the last re-sync's undo token, and the founding year a "set" replaced (`{index, was}`).
var _resync_undo: Dictionary = {}
var _founded_undo: Dictionary = {}
## The strip's period bands and track (`chronos_items.gd`) when the prompt opened; `_strip()` reads them live.
var _bands: Array = []
var _lo := 0
var _hi := 1
## Per card key: the link id this prompt's Link made (so its Undo removes it), and the line's dot and meta label (so a
## decision updates the line in place).
var _made_link: Dictionary = {}
var _line_parts: Dictionary = {}

## The tap-target height in physical px: 44 dp on the phone (`DccTheme.PHONE_TAP_MIN` scaled by the phone's
## unit, as `DccShell._ptap` does), the shell's own button role elsewhere. Shared with `chronos_items.gd`
## so a chip on the strip and a chip in the prompt cannot disagree (the phone's chips were `btn_min_h`, which
## is below 44 dp there).
static func tap_h() -> int:
	if DccTheme.is_phone():
		return ceili(DccTheme.PHONE_TAP_MIN * DccTheme.phone_scale())
	return DccTheme.role_px("btn_min_h")

## The tap height INSIDE this prompt: 44 units on the phone, where the prompt is a content-scaled window
## (`ChronosItems._open_prompt` gives it the phone's scale, so 44 units are 44 dp), and `tap_h()` elsewhere. `tap_h()`
## itself is in physical px for the strip, which is not scaled; used here it would be scaled twice (about 115 dp).
## 6T pass 2026-12-13 (defect 4): the prompt was drawn at desktop size on the phone, 150 dp wide with 5 dp text.
## A button's height floor inside this prompt. Off the phone the larger of its own floor and `_tap()`. On the phone the
## shell's factories (`DccWidgets.text_button`) have already set a floor in PHYSICAL px (44 dp x the phone's scale), which
## this content-scaled window would scale a second time: the footer's "Leave the rest as they are" stood 115 dp tall and
## pushed Done to 300 px (1080 x 2340 at 2.8125, 2026-12-13), so there the floor is `_tap()` units outright.
static func _tap_floor(h: float) -> float:
	return float(_tap()) if DccTheme.is_phone() else maxf(h, float(_tap()))

static func _tap() -> int:
	return DccTheme.PHONE_TAP_MIN if DccTheme.is_phone() else tap_h()

## `existing` is the strip's events (for the preview's filled marks); `bands`, `lo` and `hi` its period bands and track (the
## preview's shared axis).
func setup(shell: Node, cands: Array, on_change: Callable, existing: Array = [], bands: Array = [], lo: int = 0, hi: int = 1) -> void:
	_shell = shell
	_cands = cands.duplicate()
	_on_change = on_change
	_existing = existing
	_bands = bands
	_lo = lo
	_hi = maxi(hi, lo + 1)
	title = "Timelines in your vault"
	exclusive = false
	# never wider than the screen it opens on: a content that asks for more wraps or clips inside, never off the edge
	max_size = Vector2i(mini(760, int(shell.get_viewport_rect().size.x) - 16) if shell != null else 760, 620)
	# The phone's prompt is content-scaled (`ChronosItems._open_prompt`) and `max_size` is in screen pixels, so 760 x 620
	# held a 1080 px screen to 290 dp and wrapped each line to 115 dp (1080 x 2340 at 2.8125, 2026-12-13): there the cap is
	# the screen less 8 px each side.
	if shell != null and DccTheme.is_phone():
		max_size = Vector2i(shell.get_viewport_rect().size) - Vector2i(16, 16)
	name = "ChronosPrompt"
	ok_button_text = "Done"
	# AcceptDialog resets the minimum size of every Button in its own button row when its theme applies
	# (see `context_window.gd`, "The holder is not a Button"), so its Done could never reach 44 dp: the
	# stock button is hidden and a Done of our own sits in the content, where its height holds.
	get_ok_button().hide()
	# closed by Done, the title bar's close or Esc, the prompt is freed: `ChronosItems._open_prompt` makes a new one each
	# time, and a hidden one left behind (2026-12-06) piled up under the shell and took the name, so the next was
	# "ChronosPrompt2"
	visibility_changed.connect(func():
		if not visible:
			queue_free())
	var pad := MarginContainer.new()
	for side in ["left", "right", "top", "bottom"]:
		pad.add_theme_constant_override("margin_" + side, 8)
	add_child(pad)
	var root := VBoxContainer.new()
	root.add_theme_constant_override("separation", 8)
	pad.add_child(root)
	_summary = DccTheme.mono_label("", "text_bright", DccTheme.FS_BODY, 0, true) # `.pr-h`: ink, weight 500
	_summary.name = "PromptSummary"
	## Finding R8 (2026-12-12): the title bar and this header both said how many timelines there are. The title bar is the
	## shell's window rule, so on the desktop and tablet it carries the count (`_build_cards`) and the header goes. The
	## phone keeps the header: its title bar is drawn by the parent viewport at 1x, too small to read (the reason
	## `DccWidgets.phone_window` drops it), so the header is the only readable place for the count there.
	_summary.visible = shell != null and shell.has_method("is_phone") and shell.is_phone()
	root.add_child(_summary)
	var scroll := ScrollContainer.new()
	_scroll = scroll
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	# The body must leave room for the title bar, the summary, the bulk row and the Done button inside the
	# window, or Done lands below the fold (it did at 450x975 and at 1280x800): the scroll's own minimum is
	# a share of the viewport, never a fixed 340.
	scroll.custom_minimum_size = Vector2(0, mini(340, int(_view_h() * 0.35)))
	root.add_child(scroll)
	## Finding R9 (2026-12-12): on the tablet a line's "Show" (its last control, right-aligned) touched the list's scrollbar.
	## The lines stop 10 px short of the scroll's right edge (judgement: past the 8 px spacing floor between targets), so
	## there is a gap whether or not the bar is shown.
	var gutter := MarginContainer.new()
	gutter.name = "CardsGutter"
	gutter.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	gutter.add_theme_constant_override("margin_right", 10)
	scroll.add_child(gutter)
	_cards = VBoxContainer.new()
	_cards.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_cards.add_theme_constant_override("separation", 6)
	gutter.add_child(_cards)
	_cards.minimum_size_changed.connect(func(): fit_to_list.call_deferred())
	# the footer (`.pr-f`): a soft rule, the one bulk action as an accent link, a filled accent Done at the right
	root.add_child(_rule())
	var bulk := HBoxContainer.new()
	bulk.name = "Footer"
	bulk.add_theme_constant_override("separation", 8)
	root.add_child(bulk)
	var keep_all := _link(bulk, "Leave the rest as they are", func(): _bulk("keep"))
	keep_all.name = "KeepAll"
	keep_all.tooltip_text = "Keep every timeline you have not decided: the notes and the map stay as they are."
	bulk.add_child(DccTheme.spacer())
	var done := Button.new()
	done.name = "Done"
	done.text = "Done"
	done.focus_mode = Control.FOCUS_NONE
	done.add_theme_font_override("font", DccTheme.mono())
	done.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
	for st in ["normal", "hover", "pressed"]:
		var sb := StyleBoxFlat.new()
		sb.bg_color = DccTheme.c("accent_hover" if st != "normal" else "accent")
		sb.set_corner_radius_all(4)
		sb.content_margin_left = 10
		sb.content_margin_right = 10
		done.add_theme_stylebox_override(st, sb)
	for fc in ["font_color", "font_hover_color", "font_pressed_color"]:
		done.add_theme_color_override(fc, DccTheme.c("accent_ink"))
	done.pressed.connect(func(): hide())
	bulk.add_child(done)
	for b in [keep_all, done]:
		(b as Button).custom_minimum_size.y = _tap_floor((b as Button).custom_minimum_size.y)
	_build_cards()

## Finding R8 (2026-12-12): the window was a fixed 760 x 560, so a short list left half of it empty. It is now as tall as its
## list: the scroll's minimum is the lines' own height, capped at 420 px or 55 % of the screen's height (judgement: the
## old window's list band was about 420 px; the cap keeps the footer and Done on screen on a 852 px phone), and the window
## takes its contents' height, keeping its width. A line that opens grows it downward; its top stays where it is (the line
## just pressed must not move under the pointer) unless the bottom would leave the screen, when it moves up just enough.
## Called when the lines' minimum changes and once after the popup. Must never make the window wider than it was.
func fit_to_list() -> void:
	if _scroll == null or _cards == null or not is_inside_tree():
		return
	## The list's cap is in this window's own units: the screen's height over the content scale (1 off the phone).
	var k := maxf(content_scale_factor, 1.0)
	var cap := minf(420.0, _view_h() / k * 0.55)
	## The scroll's own panel style takes margins off its viewport (6 px above and below in the shell's theme, measured on the
	## tablet form: scroll 159 px, content 159 px, viewport 147 px). A scroll sized to the bare content left the viewport
	## 12 px short, so two lines still drew a scrollbar with its thumb at 89-92 % of the track (the Pad 2026-12-13 and 12-14,
	## `g04_prompt_crop`): R8's "as tall as its list" was met for the band and never for the bar. Add the margins.
	var sb := _scroll.get_theme_stylebox("panel")
	var chrome := sb.get_minimum_size().y if sb != null else 0.0
	_scroll.custom_minimum_size.y = minf(_cards.get_combined_minimum_size().y + chrome, cap)
	if not visible:
		return
	var h := int(get_contents_minimum_size().y)
	size = Vector2i(size.x, h)
	var bottom := int(_view_h()) - 8
	if position.y + h > bottom:
		position.y = maxi(8, bottom - h)

## What the preview draws against, read when a card opens rather than when the prompt did: an Import or Link moves the
## strip's track, bands and events (Ruling HF) while the prompt stays open, and a card opened after one previewed on the
## old axis (phone, 2026-11-28: 3333..4447 after the import made it 3000..4769). From the visible ladder's `_bands` and
## `_events` and the shell's `tl_range()`; the values `setup` was handed when there is no ladder.
func _strip() -> Dictionary:
	var out := {"bands": _bands, "events": _existing, "lo": _lo, "hi": _hi}
	if _shell == null:
		return out
	for n in _shell.find_children("ChronosItems", "VBoxContainer", true, false):
		if (n as Control).is_visible_in_tree():
			out["bands"] = n.get("_bands")
			out["events"] = n.get("_events")
			break
	if _shell.has_method("tl_range"):
		var r: Dictionary = _shell.tl_range()
		out["lo"] = int(r["min"])
		out["hi"] = int(r["max"])
	return out

## A soft rule (`--soft`), the line between the prompt's rows.
func _rule() -> Control:
	var r := ColorRect.new()
	r.color = DccTheme.c("line_soft")
	r.custom_minimum_size.y = 1
	r.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return r

## An accent text link (`.lnk`): a flat mono button in the accent, the prompt's quiet actions.
func _link(parent: Control, text: String, on_press: Callable) -> Button:
	var b := DccWidgets.text_button(parent, text, on_press)
	b.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
	b.add_theme_color_override("font_color", DccTheme.c("accent"))
	b.add_theme_color_override("font_hover_color", DccTheme.c("accent_hover"))
	b.custom_minimum_size.y = _tap_floor(b.custom_minimum_size.y)
	return b

## The shell viewport's height, or 600 px (judgement, source not recorded) when there is no shell, used to cap the
## dialog's height.
func _view_h() -> float:
	return float(_shell.get_viewport_rect().size.y) if _shell != null else 600.0

## The identity of one candidate timeline: its note path, its form and its ordinal in that note, joined by `|`. Per-line
## state (choice, open line, undo token) is keyed by it, so it must not depend on the display name.
func _key(c: Dictionary) -> String:
	return "%s|%s|%d" % [String(c["rel"]), String(c["form"]), int(c["ordinal"])]

## The choice a line starts on. A timeline already decided (or changed since) starts on that decision, so the lit segment
## is the current choice (the Pad's third pass, 2026-12-12: a reopened prompt lit "Keep in note" on a line whose meta read
## "decided: import"). Otherwise `link` for a note already linked to a map item that is not private, else `keep`. An
## undecided line never starts on `import`: importing changes the timeline, so it is only ever chosen by the user.
func _default_choice(c: Dictionary) -> String:
	var prev := String(c.get("previous", ""))
	if String(c.get("standing", "")) in ["decided", "changed"] and prev in ["link", "import", "keep", "ignore"]:
		return prev
	if bool(c.get("linked", false)) and not c.has("private"):
		return "link"
	return "keep"

## The engine bridge through the shell, or null without a shell. Callers must handle null, not assume a world.
func _bridge() -> Object:
	if _shell == null or not _shell.has_method("_find_engine_bridge"):
		return null
	return _shell._find_engine_bridge()

## Rebuilds every timeline line from `_cands` (freeing the old ones) and the summary count, or shows "No timelines
## found." for none. Called after any decision so the lines show the new standing.
func _build_cards() -> void:
	for ch in _cards.get_children():
		_cards.remove_child(ch)
		ch.queue_free()
	_summary.text = "%d timeline%s in your vault" % [_cands.size(), "" if _cands.size() == 1 else "s"]
	title = _summary.text # R8: the count in the title bar, the window rule (the header shows it on the phone only)
	if _cands.is_empty():
		_cards.add_child(DccTheme.mono_label("No timelines found.", "text_ghost", DccTheme.FS_SMALL, 0))
		title = _summary.text
		return
	for cd in _cands:
		_card(cd)

## The note's name for a line: the file stem, no path (design: "a status dot, the note name (no path)").
static func note_name(c: Dictionary) -> String:
	return String(c["rel"]).get_file().get_basename()

## The one-line verdict after the count: what the timeline already is, or its span.
func _verdict(c: Dictionary) -> String:
	var st := String(c.get("standing", "undecided"))
	if st == "decided":
		return "decided: %s" % String(c.get("previous", ""))
	if st == "changed":
		return "changed since you decided (was %s)" % String(c.get("previous", ""))
	if bool(c.get("linked", false)):
		return "already live on the timeline"
	if c.has("year_min"):
		return "%d to %d" % [int(c["year_min"]), int(c["year_max"])]  ## "to", not a dash: "-300–-20" read as "-300--20" on the 6T (2026-12-13)
	return ""

## Builds one timeline as a line (dot, name, private pill, count and verdict, chevron) and, when it is the open one, its
## detail beneath. The choice for the line is created on first sight from `_default_choice` and kept in `_choice`, so a
## rebuild never resets what the user picked.
func _card(c: Dictionary) -> void:
	var key := _key(c)
	if not _choice.has(key):
		_choice[key] = _default_choice(c)
	var box := VBoxContainer.new()
	box.name = "Card_" + key.md5_text().substr(0, 8)
	box.add_theme_constant_override("separation", 4)
	_cards.add_child(box)
	box.add_child(_rule())
	var open_now := _open_key == key
	# the line (`.row`): dot, name, private pill, the count and verdict right-aligned and faint, the chevron or "Show"
	var row := HBoxContainer.new()
	row.name = "LineRow"
	row.add_theme_constant_override("separation", 8)
	row.mouse_filter = Control.MOUSE_FILTER_STOP
	box.add_child(row)
	var dot := Dot.new()
	dot.name = "Dot"
	row.add_child(dot)
	var line := Button.new()
	line.name = "Line"
	line.text = note_name(c)
	line.flat = true
	line.alignment = HORIZONTAL_ALIGNMENT_LEFT
	line.focus_mode = Control.FOCUS_NONE
	line.custom_minimum_size.y = float(_tap())
	line.add_theme_font_override("font", DccTheme.mono(0, true))
	line.add_theme_font_size_override("font_size", DccTheme.FS_BODY)
	line.add_theme_color_override("font_color", DccTheme.c("text_bright"))
	line.add_theme_color_override("font_hover_color", DccTheme.c("accent"))
	line.add_theme_color_override("font_pressed_color", DccTheme.c("accent"))
	line.tooltip_text = "%s (%s). Press to see where its events would land." % [String(c["rel"]), String(c["form_label"])]
	row.add_child(line)
	if c.has("private"):
		row.add_child(_pill("private", "warn"))
	var meta := DccTheme.mono_label("", "text_faint", DccTheme.FS_SMALL, 0)
	meta.name = "Meta"
	meta.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	meta.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	meta.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART # a phone wraps it under itself rather than widening the window
	row.add_child(meta)
	var show := bool(c.get("linked", false)) and not open_now
	var chev := DccTheme.mono_label("Show" if show else ("▾" if open_now else "▸"), "accent" if show else "text_faint", DccTheme.FS_SMALL, 0)
	chev.name = "Chevron"
	row.add_child(chev)
	_line_parts[key] = {"dot": dot, "meta": meta}
	_refresh_line(c)
	var toggle := func():
		_open_key = "" if _open_key == key else key
		_build_cards()
	line.pressed.connect(toggle)
	row.gui_input.connect(func(ev: InputEvent):
		if ev is InputEventMouseButton and (ev as InputEventMouseButton).button_index == MOUSE_BUTTON_LEFT and not (ev as InputEventMouseButton).pressed:
			toggle.call())
	var detail := VBoxContainer.new()
	detail.name = "Detail"
	detail.add_theme_constant_override("separation", 6)
	detail.visible = open_now
	var indent := MarginContainer.new() # `.detail{padding:4px 0 8px 15px}`
	indent.add_theme_constant_override("margin_left", 15)
	indent.add_theme_constant_override("margin_top", 4)
	indent.add_theme_constant_override("margin_bottom", 8)
	indent.visible = open_now
	indent.add_child(detail)
	box.add_child(indent)
	_status[key] = _detail(detail, c, key)

## The line's dot and its "N events · verdict", from the candidate's standing now (called again after every decision).
func _refresh_line(c: Dictionary) -> void:
	var parts: Dictionary = _line_parts.get(_key(c), {})
	if parts.is_empty():
		return
	var st := String(c.get("standing", "undecided"))
	var n := int(c["count"])
	(parts["dot"] as Dot).settled = st == "decided" or (bool(c.get("linked", false)) and st != "changed")
	(parts["dot"] as Dot).queue_redraw()
	var v := _verdict(c)
	(parts["meta"] as Label).text = "%d event%s%s" % [n, "" if n == 1 else "s", (" · " + v) if v != "" else ""]

## A small outlined pill (`.pill.warn`): the "private" mark on a line.
func _pill(text: String, token: String) -> Control:
	var p := PanelContainer.new()
	p.name = "Pill"
	var sb := StyleBoxFlat.new()
	sb.draw_center = false
	sb.set_border_width_all(1)
	sb.border_color = DccTheme.c(token)
	sb.set_corner_radius_all(10)
	sb.content_margin_left = 7
	sb.content_margin_right = 7
	p.add_theme_stylebox_override("panel", sb)
	p.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	p.mouse_filter = Control.MOUSE_FILTER_IGNORE
	p.add_child(DccTheme.mono_label(text, token, DccTheme.FS_TINY, 0))
	return p

## The status dot (`.dot-ok` / `.dot-new`): 7 px, filled `text_secondary` once the timeline is live or decided, an accent
## ring while it is new.
class Dot extends Control:
	var settled := false
	## A 9 px square (room for the 7 px disc) that does not take the pointer, so a press on the dot reaches its line.
	func _init() -> void:
		custom_minimum_size = Vector2(9, 9)
		size_flags_vertical = Control.SIZE_SHRINK_CENTER
		mouse_filter = Control.MOUSE_FILTER_IGNORE
	## Draws a filled disc (3.5 px radius, `text_secondary`) when settled, otherwise an accent ring (3 px radius, 1.5 px
	## line). Colours come from theme tokens, never literals.
	func _draw() -> void:
		var c := size * 0.5
		if settled:
			draw_circle(c, 3.5, DccTheme.c("text_secondary"))
		else:
			draw_arc(c, 3.0, 0.0, TAU, 16, DccTheme.c("accent"), 1.5)

## The detail of the open line (`.detail`): a caption, the preview on the shared axis, the joined segmented choice with its
## picker, the verdict sentence with "More" as a link, the result line with its Undo, and the More box.
func _detail(box: VBoxContainer, c: Dictionary, key: String) -> Label:
	# autowrap BEFORE the text: set after, the first layout read the one-line width (561 px) and the dialog, which grows
	# but never shrinks, took it (phone 450x975, 2026-11-28: a 620 px prompt with Undo and Done off the screen)
	var cap := DccTheme.mono_label("", "text_faint", DccTheme.FS_SMALL, 0)
	cap.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	cap.text = "Preview: where its events would land (hollow), against what is already there (filled)"
	box.add_child(cap)
	var pv := Preview.new()
	pv.name = "Preview"
	var s := _strip()
	pv.setup(s["events"], c.get("events", []), s["bands"], int(s["lo"]), int(s["hi"]))
	box.add_child(pv)
	# one segmented choice (`.segs`): joined, the current choice lit with the wash and an accent border
	var row := HBoxContainer.new()
	row.name = "Choices"
	row.add_theme_constant_override("separation", 0)
	box.add_child(row)
	var labels := {"link": "Link to…", "import": "Import…", "keep": "Keep in note", "ignore": "Ignore"}
	if bool(c.get("linked", false)):
		labels["link"] = "Show live"
	var words := ["link", "import", "keep", "ignore"]
	var chips := {}
	for i in words.size():
		var w: String = words[i]
		var chip := Button.new()
		chip.name = "Choice_" + w
		chip.text = String(labels[w])
		chip.focus_mode = Control.FOCUS_NONE
		chip.add_theme_font_override("font", DccTheme.mono())
		chip.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
		chip.custom_minimum_size.y = float(_tap())
		row.add_child(chip)
		chips[w] = chip
	var paint := func(lit: String):
		for i in words.size():
			_seg_paint(chips[words[i]], words[i] == lit, i == 0, i == words.size() - 1)
	paint.call(String(_choice[key]))
	# the entity picker: only when Link (an unlinked note) or Import is chosen
	var pick := HFlowContainer.new()
	pick.name = "Picker"
	pick.add_theme_constant_override("h_separation", 6)
	pick.visible = false
	box.add_child(pick)
	var opt := OptionButton.new()
	opt.name = "Entity"
	opt.custom_minimum_size.y = float(_tap())
	_fill_entities(opt, c)
	pick.add_child(opt)
	_entity_pick[key] = opt
	var go := DccWidgets.chip(pick, "Apply", func(): pass, true)
	go.name = "Apply"
	go.custom_minimum_size.y = _tap_floor(go.custom_minimum_size.y)
	# the verdict sentence, then "More" as a link on the same line (`.c-meta` + `.lnk`)
	var vrow := HFlowContainer.new()
	vrow.name = "VerdictRow"
	vrow.add_theme_constant_override("h_separation", 6)
	box.add_child(vrow)
	var verdict := DccTheme.mono_label("", "text_faint", DccTheme.FS_SMALL, 0)
	verdict.name = "Verdict"
	# the sentence can be long (founding comparison plus duplicates): wrap it, or it widens the whole card past a phone's window
	verdict.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	verdict.custom_minimum_size.x = 120.0
	vrow.add_child(verdict)
	# The sentence takes its own one-line width, capped at the row's. An autowrap Label in a flow container is laid out at
	# its MINIMUM width, so at the bare 120 px above the sentence stood as a three-line column ("0 events agree / with a
	# founding / year · 2 disagree") beside the "More" link on every form (2026-12-12 frames against the mockup, whose
	# sentence runs on one line with "More" after it). 120 px stays the floor before the row has a size; never wider than
	# the row, so a long sentence still wraps inside a phone's window instead of widening the card.
	var fit := func():
		var one_line := verdict.get_theme_font("font").get_string_size(verdict.text, HORIZONTAL_ALIGNMENT_LEFT, -1, verdict.get_theme_font_size("font_size")).x
		verdict.custom_minimum_size.x = maxf(120.0, minf(ceilf(one_line) + 2.0, vrow.size.x))
	var say := func():
		verdict.text = _verdict_sentence(c, key)
		# no sentence, no room: an empty one still held its 120 px floor, so "More" stood a third of the way along the
		# line with nothing before it (a linked note's card, 2026-12-12 frames)
		verdict.visible = verdict.text != ""
		fit.call()
	vrow.resized.connect(fit)
	# the result of the last choice and its Undo, on one line
	var res := HBoxContainer.new()
	res.name = "Result"
	res.add_theme_constant_override("separation", 8)
	box.add_child(res)
	var stl := DccTheme.mono_label("", "accent", DccTheme.FS_SMALL, 0)
	stl.name = "Standing"
	stl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	stl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	res.add_child(stl)
	var undo := _link(res, "Undo", func(): pass)
	undo.name = "Undo"
	undo.visible = _undo.has(key) # a card rebuilt by opening another line keeps its Undo
	var warn := DccTheme.mono_label("", "warn", DccTheme.FS_SMALL, 0)
	warn.name = "Warning"
	warn.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	box.add_child(warn)
	# An empty line takes no room. The result line and the warning are empty until a choice is made, and each still held
	# a blank text row, which left a band of nothing between the sentence and the next timeline (about 50 px on the
	# desktop, 80 on the phone; 2026-12-12 frames against the mockup, where the next line follows the sentence). Called
	# after everything in this card that writes either label; it must never hide a line that has text or a live Undo.
	var tidy := func():
		res.visible = stl.text != "" or undo.visible
		warn.visible = warn.text != ""
	undo.pressed.connect(func():
		_do_undo(key, stl, undo)
		tidy.call())
	var st := String(c.get("standing", "undecided"))
	if st == "decided":
		stl.text = "decided: %s" % String(c.get("previous", ""))
	elif st == "changed":
		stl.text = "changed since you decided (was %s)" % String(c.get("previous", ""))
	_offset_pick[key] = _more(box, vrow, c, key, stl)
	# the duplicate count depends on the entity and the offset, so they refresh the sentence too
	opt.item_selected.connect(func(_i): say.call())
	(_offset_pick[key] as SpinBox).value_changed.connect(func(_v): say.call())
	go.pressed.connect(func():
		_apply(c, key, stl, undo, warn)
		tidy.call())
	for word in chips:
		var w2: String = word
		(chips[w2] as Button).pressed.connect(func():
			_choice[key] = w2
			stl.text = ""
			paint.call(w2)
			warn.text = ""
			if c.has("private") and (w2 == "import" or w2 == "link"):
				warn.text = "This note is private (%s); its events will be saved in the project file, flagged private, and left out of the assistant and of exports." % String(c["private"])
			match w2:
				"keep", "ignore":
					pick.visible = false
					_apply(c, key, stl, undo, warn)
				"link":
					if bool(c.get("linked", false)):
						pick.visible = false
						_apply(c, key, stl, undo, warn)
					else:
						pick.visible = true
						go.text = "Link"
				"import":
					pick.visible = true
					go.text = "Import"
			say.call()
			tidy.call())
	say.call()
	tidy.call()
	return stl

## One segment of the joined control (`.seg`, `.seg.on`): a 1 px `line` border with the corners rounded only at the two ends;
## lit, the accent wash behind an accent border and ink text.
func _seg_paint(b: Button, on: bool, first: bool, last: bool) -> void:
	for st in ["normal", "hover", "pressed"]:
		var sb := StyleBoxFlat.new()
		sb.bg_color = DccTheme.c("accent_wash") if on else (DccTheme.c("line_soft") if st != "normal" else Color(0, 0, 0, 0))
		sb.set_border_width_all(1)
		sb.border_color = DccTheme.c("accent") if on else DccTheme.c("line")
		sb.corner_radius_top_left = 4 if first else 0
		sb.corner_radius_bottom_left = 4 if first else 0
		sb.corner_radius_top_right = 4 if last else 0
		sb.corner_radius_bottom_right = 4 if last else 0
		sb.content_margin_left = 10
		sb.content_margin_right = 10
		b.add_theme_stylebox_override(st, sb)
	for fc in ["font_color", "font_hover_color", "font_pressed_color"]:
		b.add_theme_color_override(fc, DccTheme.c("text_bright") if on else DccTheme.c("text_secondary"))

## One sentence for what the timeline would do to the map, from the founding comparison when the note is linked to a
## settlement (design: "1 event agrees with a founding year", never "0 duplicates" before an import could know it).
func _verdict_sentence(c: Dictionary, key: String) -> String:
	var b := _bridge()
	var pk := _picked(key)
	if b == null or pk.is_empty():
		return ""
	var parts: Array = []
	if String(pk["kind"]) == "settlement":
		var rows: Array = b.world_gen.timeline_founding_check(String(c["rel"]), String(c["form"]), int(c["ordinal"]), int(pk["id"]))
		var agree := 0
		var conflict := 0
		for r in rows:
			match String((r as Dictionary)["verdict"]):
				"agrees":
					agree += 1
				"conflict":
					conflict += 1
		if agree + conflict > 0:
			parts.append("%d event%s agree%s with a founding year · %d disagree%s" % [agree, "" if agree == 1 else "s", "s" if agree == 1 else "", conflict, "s" if conflict == 1 else ""])
	# Only an Import can duplicate, and only once an entity is named: the count is the import's own dedup test.
	if String(_choice.get(key, "")) == "import":
		var off: SpinBox = _offset_pick.get(key)
		var dup := int(b.world_gen.timeline_duplicates(String(c["rel"]), String(c["form"]), int(c["ordinal"]), String(pk["kind"]), int(pk.get("id", 0)), int(off.value) if off != null else 0))
		if dup > 0:
			parts.append("%d duplicate%s" % [dup, "" if dup == 1 else "s"])
	return " · ".join(parts)

## "More": the epoch offset, Re-sync and Compare founding (design: behind one disclosure). Returns the epoch SpinBox, which
## `_apply` reads for an Import. Neither action edits a note.
func _more(box: VBoxContainer, vrow: Container, c: Dictionary, key: String, stl: Label) -> SpinBox:
	var more := VBoxContainer.new()
	more.name = "MoreBox"
	more.visible = false
	more.add_theme_constant_override("separation", 4)
	var tog := _link(vrow, "More: epoch offset, re-sync, compare founding", func(): pass)
	tog.name = "More"
	tog.pressed.connect(func(): more.visible = not more.visible)
	box.add_child(more)
	var off := SpinBox.new()
	off.name = "EpochOffset"
	off.min_value = -100000
	off.max_value = 100000
	off.step = 1
	off.value = 0
	off.prefix = "epoch offset "
	## Finding R10 (2026-12-12): the field spanned the card's whole width for a number of a few digits. It keeps its text's
	## width (the line edit grows with what is typed) and stands at the start of the line.
	off.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	off.get_line_edit().expand_to_text_length = true
	off.tooltip_text = "Added to the note's years on Import. 0 means the note's year is the engine's year (year 0 is the generated world)."
	more.add_child(off)
	_extras(more, c, key, stl)
	return off

## The entity the card's picker names now: `{kind, id}`, or `{}` with none.
func _picked(key: String) -> Dictionary:
	var opt: OptionButton = _entity_pick.get(key)
	if opt == null or opt.item_count == 0 or opt.selected < 0:
		return {}
	return opt.get_item_metadata(opt.selected)

## CT-7's two actions (design s.4.5): **Re-sync** for a timeline already imported (added / removed / changed counts, each
## group taken or left, one undo) and the **founding comparison** for a settlement (the note's founding events against the
## settlement's own year; a conflict shows both years and offers "Set the settlement's founding year", never applied
## silently). Neither edits a note.
func _extras(box: VBoxContainer, c: Dictionary, key: String, stl: Label) -> void:
	var row := HFlowContainer.new()
	row.name = "Extras"
	row.add_theme_constant_override("h_separation", 6)
	box.add_child(row)
	var out := DccTheme.mono_label("", "text_ghost", DccTheme.FS_MICRO, 0)
	out.name = "ExtrasText"
	out.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	box.add_child(out)
	var acts := HFlowContainer.new()
	acts.name = "ExtrasActions"
	acts.add_theme_constant_override("h_separation", 6)
	box.add_child(acts)
	var resync := DccWidgets.segment(row, "Re-sync", func(): pass)
	resync.name = "Resync"
	resync.tooltip_text = "Compare the note's lines with the events imported from it: what was added, removed or changed. Nothing is applied until you choose."
	var found := DccWidgets.segment(row, "Compare founding", func(): pass)
	found.name = "FoundCheck"
	found.tooltip_text = "Compare the note's founding events with the chosen settlement's own founding year."
	for bt in [resync, found]:
		(bt as Button).custom_minimum_size.y = _tap_floor((bt as Button).custom_minimum_size.y)
	resync.pressed.connect(func(): _show_resync(c, key, out, acts))
	found.pressed.connect(func(): _show_founding(c, key, out, acts))

## The preview on the shared axis (design: "hollow dashed marks show where its events would land, over the filled marks
## already there"): **the strip's own track** with its period bands, widened only as far as this timeline reaches past it
## (a timeline not yet imported is not in the track, Ruling HF, and every hollow mark needs a place). The marks already
## there sit in the upper row, filled; the incoming ones in the lower row, dashed accent rings; then the axis with its
## years (`viewBox 0 0 520 44`: bands 4..26, filled at 10, hollow at 21, axis at 28, years at 43).
class Preview extends Control:
	var have: Array = []
	var incoming: Array = []
	var bands: Array = []
	var lo := 0.0
	var hi := 1.0
	## Gives the preview its data: the events already on the timeline (`existing`), the incoming ones (`inc`, with any
	## `@` period removed, since a period is a band and would cover the axis) and the strip's bands. The axis is the
	## strip's own track widened only as far as the incoming events reach, and the existing marks are cut to that axis. A
	## degenerate axis is widened by 1 so `_x` never divides by zero.
	func setup(existing: Array, inc: Array, p_bands: Array = [], track_lo: int = 0, track_hi: int = 0) -> void:
		# a Chronos `@` period (`period`, from `timelines_scan`) is a band, not an event: as a dashed range it covered the axis
		incoming = inc.filter(func(e): return not bool((e as Dictionary).get("period", false)))
		bands = p_bands
		lo = float(track_lo)
		hi = float(track_hi)
		var have_track := track_hi > track_lo
		for e in inc:
			var d: Dictionary = e
			var a := float(d.get("start", 0))
			var z := float(d.get("end", a))
			lo = minf(lo, a) if have_track else a
			hi = maxf(hi, z) if have_track else z
			have_track = true
		if hi <= lo:
			hi = lo + 1.0
		have = existing.filter(func(e): return float(e["start_year"]) >= lo and float(e["start_year"]) <= hi)
		custom_minimum_size = Vector2(160, 44)
		mouse_filter = Control.MOUSE_FILTER_IGNORE
	## Maps a year to an x on the axis, 10 px in from each edge. Needs `hi > lo`, which `setup` guarantees.
	func _x(y: float) -> float:
		return 10.0 + (y - lo) / (hi - lo) * maxf(size.x - 20.0, 1.0)
	## Draws the preview: period bands, the existing marks filled in the upper row, the incoming ones as dashed accent
	## outlines in the lower row (a ring when under 3 px wide, a box otherwise), then the axis with nice-step year ticks.
	## A year label is skipped when it would touch the previous one. Read-only: it draws and changes nothing.
	func _draw() -> void:
		var sec := DccTheme.c("text_secondary")
		var acc := DccTheme.c("accent")
		var f := DccTheme.mono()
		var alphas: Array = ChronosLanes.BAND_ALPHA_DARK if DccTheme.is_dark() else ChronosLanes.BAND_ALPHA_LIGHT
		for i in bands.size():
			var b: Dictionary = bands[i]
			var x0 := clampf(_x(float(b["from"])), 10.0, size.x - 10.0)
			var x1 := clampf(_x(float(b["to"])), 10.0, size.x - 10.0)
			if x1 - x0 >= 1.0:
				draw_rect(Rect2(x0, 4, x1 - x0, 22), Color(DccTheme.c("line"), float(alphas[i % 2])))
		for e in have:
			var d: Dictionary = e
			var x0 := _x(float(d["start_year"]))
			var x1 := _x(float(d["end_year"])) if d.has("end_year") else x0
			if x1 - x0 < 3.0:
				draw_circle(Vector2(x0, 10), 3.0, sec)
			else:
				draw_rect(Rect2(x0, 7, x1 - x0, 6), sec)
		for e in incoming:
			var d: Dictionary = e
			var x0 := _x(float(d["start"]))
			var x1 := _x(float(d["end"])) if d.has("end") else x0
			if x1 - x0 < 3.0:
				# `.m-ghost`: a dashed accent ring, drawn as short arcs
				for k in 6:
					draw_arc(Vector2(x0, 21), 3.5, k * TAU / 6.0, k * TAU / 6.0 + TAU / 10.0, 4, acc, 1.3)
			else:
				var r := Rect2(x0, 18, x1 - x0, 6)
				draw_dashed_line(r.position, Vector2(r.end.x, r.position.y), acc, 1.3, 2.0)
				draw_dashed_line(Vector2(r.position.x, r.end.y), r.end, acc, 1.3, 2.0)
				draw_line(r.position, Vector2(r.position.x, r.end.y), acc, 1.3)
				draw_line(Vector2(r.end.x, r.position.y), r.end, acc, 1.3)
		var line := DccTheme.c("line")
		draw_line(Vector2(10, 28), Vector2(size.x - 10, 28), line, 1.0)
		var step := ChronosLanes._nice_step((hi - lo) / 4.0)
		var t := ceilf(lo / step) * step
		var last_x := -1000.0
		while t <= hi:
			var x := _x(t)
			draw_line(Vector2(x, 28), Vector2(x, 32), line, 1.0)
			var s := str(int(t))
			var tw := f.get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, 9).x
			var lx := clampf(x - tw * 0.5, 0.0, size.x - tw)
			if lx > last_x + 6.0:
				draw_string(f, Vector2(lx, 43), s, HORIZONTAL_ALIGNMENT_LEFT, -1, 9, DccTheme.c("text_faint"))
				last_x = lx + tw
			t += step

## Removes and frees every child of `n`. Used to empty the action row before it is refilled.
func _clear(n: Node) -> void:
	for ch in n.get_children():
		n.remove_child(ch)
		ch.queue_free()

## Re-sync: asks the engine for the plan of what would be added, removed or changed on the map item the user picked, and
## shows it in `out` with its actions in `acts`. Without a picked map item or on an engine error it says so in `out`. It
## applies nothing itself.
func _show_resync(c: Dictionary, key: String, out: Label, acts: Container) -> void:
	_clear(acts)
	var b := _bridge()
	var pk := _picked(key)
	if b == null or pk.is_empty():
		out.text = "no map item to re-sync onto"
		return
	var plan: Dictionary = b.world_gen.timeline_resync_plan(String(c["rel"]), String(c["form"]), int(c["ordinal"]), String(pk["kind"]), int(pk.get("id", 0)))
	if not bool(plan.get("ok", false)):
		out.text = "re-sync unavailable: %s" % String(plan.get("error", ""))
		return
	var n_add := int(plan["added"])
	var n_rem := int(plan["removed"])
	var n_chg := int(plan["changed"])
	out.text = "Re-sync: %d added, %d removed (kept, marked source removed), %d changed since import." % [n_add, n_rem, n_chg]
	if n_add + n_rem + n_chg == 0:
		return
	var takes := {}
	for g in [["added", n_add], ["changed", n_chg], ["removed", n_rem]]:
		var cb := CheckBox.new()
		cb.name = "Take_" + String(g[0])
		cb.text = "take %s (%d)" % [g[0], g[1]]
		cb.button_pressed = int(g[1]) > 0
		cb.disabled = int(g[1]) == 0
		cb.custom_minimum_size.y = float(_tap())
		acts.add_child(cb)
		takes[g[0]] = cb
	var apply := DccWidgets.chip(acts, "Apply re-sync", func(): pass, true)
	apply.name = "ApplyResync"
	apply.custom_minimum_size.y = _tap_floor(apply.custom_minimum_size.y)
	apply.pressed.connect(func():
		var got: Dictionary = b.world_gen.timeline_resync_apply(String(c["rel"]), String(c["form"]), int(c["ordinal"]), String(pk["kind"]), int(pk.get("id", 0)),
			(takes["added"] as CheckBox).button_pressed, (takes["changed"] as CheckBox).button_pressed, (takes["removed"] as CheckBox).button_pressed)
		if not bool(got.get("ok", false)):
			out.text = "not applied: %s" % String(got.get("error", ""))
			return
		_resync_undo[key] = String(got["undo"])
		out.text = "Re-synced (one undo step)."
		_clear(acts)
		var undo := DccWidgets.segment(acts, "Undo re-sync", func(): pass)
		undo.name = "UndoResync"
		undo.custom_minimum_size.y = _tap_floor(undo.custom_minimum_size.y)
		undo.pressed.connect(func():
			var u: Dictionary = b.world_gen.timeline_resync_undo(String(_resync_undo.get(key, "")))
			out.text = "Re-sync undone." if bool(u.get("ok", false)) else "could not undo: %s" % String(u.get("error", ""))
			_clear(acts)
			if _on_change.is_valid():
				_on_change.call())
		if _on_change.is_valid():
			_on_change.call())

## Compare founding: asks the engine to compare the note's founding events with the picked settlement's founding year and
## shows the verdict in `out`. It needs a settlement, and says so in `out` otherwise. Read-only until an action is
## pressed.
func _show_founding(c: Dictionary, key: String, out: Label, acts: Container) -> void:
	_clear(acts)
	var b := _bridge()
	var pk := _picked(key)
	if b == null or pk.is_empty() or String(pk["kind"]) != "settlement":
		out.text = "Founding comparison needs a settlement chosen in the list above."
		return
	var tid := int(pk["id"])
	var rows: Array = b.world_gen.timeline_founding_check(String(c["rel"]), String(c["form"]), int(c["ordinal"]), tid)
	var lines: Array = []
	var conflict := {}
	for r in rows:
		var d: Dictionary = r
		match String(d["verdict"]):
			"agrees":
				lines.append("%s: %d agrees with the settlement's founding year." % [String(d["title"]), int(d["note_year"])])
			"conflict":
				lines.append("%s: the note says %d, the settlement was founded %s." % [String(d["title"]), int(d["note_year"]), str(int(d["founded"])) if d.has("founded") else "(no year recorded)"])
				if conflict.is_empty():
					conflict = d
	if lines.is_empty():
		out.text = "No founding event in this note to compare (compared at the note's own years)."
		return
	out.text = "\n".join(lines)
	if conflict.is_empty():
		return
	var index := -1
	var all: Array = b.settlements()
	for i in all.size():
		if int((all[i] as Dictionary).get("tid", -1)) == tid:
			index = i
	if index < 0:
		return
	var y := int(conflict["note_year"])
	var set_btn := DccWidgets.chip(acts, "Set the settlement's founding year to %d" % y, func(): pass, true)
	set_btn.name = "SetFounded"
	set_btn.custom_minimum_size.y = _tap_floor(set_btn.custom_minimum_size.y)
	set_btn.pressed.connect(func():
		var was: Dictionary = all[index]
		if not b.civ_edit_settlement(index, {"founded": y}):
			out.text = "could not set the founding year"
			return
		_founded_undo[key] = {"index": index, "was": int(was["founded"]) if was.has("founded") else null}
		out.text = "The settlement's founding year is now %d." % y
		_clear(acts)
		var undo := DccWidgets.segment(acts, "Undo founding year", func(): pass)
		undo.name = "UndoFounded"
		undo.custom_minimum_size.y = _tap_floor(undo.custom_minimum_size.y)
		undo.pressed.connect(func():
			var u: Dictionary = _founded_undo.get(key, {})
			if not u.is_empty():
				b.civ_edit_settlement(int(u["index"]), {"founded": int(u["was"])} if u["was"] != null else {"founded_clear": true})
			out.text = "Founding year restored."
			_clear(acts)))

## Fills the entity picker with **the world** first (owner report 2026-12-06, Android: a timeline could only be bound to a
## place, never taken as the world's own), then the world's settlements and factions, each carrying its kind, id and label
## as metadata (the world's carries no id: it is no item), and preselects the target of this timeline's saved Link or
## Import to the world (so its Re-sync names the world), else the note's existing link, else the shell's current
## selection, else the first settlement as before (the world when there is none). Does nothing without a bridge.
func _fill_entities(opt: OptionButton, c: Dictionary) -> void:
	var b := _bridge()
	if b == null:
		return
	opt.add_item("the world (its own timeline)")
	opt.set_item_metadata(0, {"kind": "world", "label": "the world"})
	var sel: Variant = _shell.get("selection")
	var want := -1
	var linked := _existing_link(b, String(c["rel"]))
	var i := 0
	for s in b.settlements():
		var sd: Dictionary = s
		opt.add_item("settlement \u00b7 %s" % String(sd.get("name", "")))
		opt.set_item_metadata(opt.item_count - 1, {"kind": "settlement", "id": int(sd.get("tid", 0)), "label": String(sd.get("name", ""))})
		if not linked.is_empty() and String(linked.get("entity_kind", "")) == "settlement" and int(linked.get("entity_id", -1)) == int(sd.get("tid", 0)):
			want = opt.item_count - 1
		elif linked.is_empty() and sel is Dictionary and String((sel as Dictionary).get("kind", "")) == "settlement" and int((sel as Dictionary).get("id", -2)) == i:
			want = opt.item_count - 1
		i += 1
	for fa in b.get_factions():
		var fd: Dictionary = fa
		opt.add_item("faction \u00b7 %s" % String(fd.get("name", "")))
		opt.set_item_metadata(opt.item_count - 1, {"kind": "faction", "id": int(fd.get("id", 0)), "label": String(fd.get("name", ""))})
		if not linked.is_empty() and String(linked.get("entity_kind", "")) == "faction" and int(linked.get("entity_id", -1)) == int(fd.get("id", 0)):
			want = opt.item_count - 1
	if String(c.get("decided_kind", "")) == "world":
		want = 0
	if want >= 0:
		opt.select(want)
	else:
		opt.select(1 if opt.item_count > 1 else 0)

## Applies the card's choice **on click** (Ruling GT, T7) and shows the one-line result with its Undo. One decision is one
## undo step (`timeline_decide_undo`).
func _apply(c: Dictionary, key: String, stl: Label, undo: Button, warn: Label) -> void:
	var b := _bridge()
	if b == null:
		return
	var word := String(_choice[key])
	var kind := ""
	var id := 0
	if word == "link" or word == "import":
		var linked_id := _existing_link(b, String(c["rel"]))
		if word == "link" and bool(c.get("linked", false)) and not linked_id.is_empty():
			kind = String(linked_id["entity_kind"])
			id = int(linked_id["entity_id"])
		else:
			var opt: OptionButton = _entity_pick[key]
			if opt.item_count == 0:
				stl.text = "no map item to bind to"
				return
			var md: Dictionary = opt.get_item_metadata(opt.selected)
			kind = String(md["kind"])
			id = int(md.get("id", 0)) # the world has no id; the engine ignores this argument for it and stores none
			# a Link to the world is a decision only: no knowledge link (the world is no map item to attach a note to)
			if word == "link" and linked_id.is_empty() and kind != "world":
				var att: Dictionary = b.vault_attach(kind, id, String(md["label"]), String(c["rel"]), "")
				if not bool(att.get("ok", false)):
					stl.text = "could not link: %s" % String(att.get("error", ""))
					return
				_made_link[key] = String(att.get("link_id", "")) # this Link's own link: its Undo removes it
	var off: SpinBox = _offset_pick[key]
	var got: Dictionary = b.world_gen.timeline_decide(String(c["rel"]), String(c["form"]), int(c["ordinal"]), word, kind, id, int(off.value))
	if not bool(got.get("ok", false)):
		stl.text = "not applied: %s" % String(got.get("error", ""))
		return
	var msg: String = {"keep": "Kept in the note", "ignore": "Ignored", "link": "Linked", "import": "Imported"}[word]
	if kind == "world":
		msg += " to the world's timeline"
	if word == "import":
		msg += ": added %d, already on the timeline %d" % [(got["added"] as PackedInt64Array).size(), int(got["duplicates"])]
	# An Import that added nothing (every event was already on the timeline) keeps the Undo of the step before it. Its own
	# token holds no rows, so taking it left a first import with no way back: Import, Import again ("added 0, already on
	# the timeline 21"), Undo said "undone" and all 21 events stayed (`tools/vault_copy_import_drive.gd`, 2026-12-12).
	# With no earlier token (an import from an earlier session) the new one is taken as before.
	if not (word == "import" and (got["added"] as PackedInt64Array).is_empty() and _undo.has(key)):
		_undo[key] = String(got["undo"])
	c["standing"] = "decided"
	c["previous"] = word
	undo.visible = true
	stl.text = msg
	if got.has("private_warning"):
		warn.text = String(got["private_warning"])
	if b.has_method("mark_world_dirty"):
		b.mark_world_dirty() # the decision and the imported events are saved with the world (`vault.json`)
	_refresh_line(c)
	if _on_change.is_valid():
		_on_change.call()

## The knowledge link already attached to the note at `rel`, or an empty Dictionary. An empty result means "not linked",
## never a link to something.
func _existing_link(b: Object, rel: String) -> Dictionary:
	for l in b.vault_all_links():
		if String((l as Dictionary).get("path", "")) == rel:
			return l
	return {}

## Undoes the decision recorded under `key` through the engine's undo token. When that line had made its own knowledge
## link it detaches it too; a link that existed before the prompt is never touched. The `undone` text is shown only when
## the engine accepted the undo.
func _do_undo(key: String, stl: Label, undo: Button) -> void:
	var b := _bridge()
	if b == null or not _undo.has(key):
		return
	var got: Dictionary = b.world_gen.timeline_decide_undo(String(_undo[key]))
	if bool(got.get("ok", false)):
		# a Link made its own knowledge link before the decision; undoing the decision alone left the note live on the
		# timeline (2026-11-28), so the link goes too. A link that existed before the prompt is never touched.
		if String(_made_link.get(key, "")) != "":
			b.vault_detach(String(_made_link[key]))
			_made_link.erase(key)
		stl.text = "undone"
		for c in _cands:
			if _key(c) == key:
				(c as Dictionary)["standing"] = "undecided"
				(c as Dictionary)["previous"] = ""
				_refresh_line(c)
		undo.visible = false
		_undo.erase(key)
		if b.has_method("mark_world_dirty"):
			b.mark_world_dirty()
		if _on_change.is_valid():
			_on_change.call()

## The footer action: applies `word` (Keep) to every undecided timeline, marks each decided, flags the world dirty, calls
## the change hook and rebuilds the lines with the count. It skips decided ones and never imports; there is no bulk
## import by design.
func _bulk(word: String) -> void:
	var b := _bridge()
	if b == null:
		return
	var n := 0
	for c in _cands:
		var cd: Dictionary = c
		if String(cd.get("standing", "undecided")) == "decided":
			continue
		var got: Dictionary = b.world_gen.timeline_decide(String(cd["rel"]), String(cd["form"]), int(cd["ordinal"]), word, "", 0, 0)
		if bool(got.get("ok", false)):
			n += 1
			cd["standing"] = "decided"
			cd["previous"] = word
	if n > 0 and b.has_method("mark_world_dirty"):
		b.mark_world_dirty()
	if _on_change.is_valid():
		_on_change.call()
	_build_cards()
	_summary.text += "  ·  %s applied to %d" % [word, n]
