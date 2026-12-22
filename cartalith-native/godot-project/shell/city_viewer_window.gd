extends AcceptDialog
class_name CityViewerWindow

## The City Viewer (`GUI_GAP_REGISTER.md` UM-02) — the reference's
## `cityViewerModal` with its `cvCanvas`, `cvLegend`, `cvInfoPanel` and
## `cvCloseBtn`, ported as far as this port's engine can fill it.
##
## **It shows a whole town.** `run_layout` became a caller of the reference's
## own `generate()` on 2026-09-02 — all 29 stages, in its own order — so this
## window draws the site, the streets by class, the blocks and the lots, the
## districts tinted on those lots, the buildings inside them, the wall circuit
## and its gates, the market squares and the farmland outside.
##
## The disclosure discipline is unchanged and now says less: the info panel is
## still read off the engine's own `stages` array, so it cannot drift from what
## actually ran, and it still names what is generated but not drawn (the
## crossings, the civic buildings; places of worship are drawn since
## 2026-10-25, Ruling CY item 1). What
## it no longer has to say is that the *drawing* is ahead of the generator — the
## rooftop-is-a-whole-parcel stand-in is gone.
##
## The canvas's wheel-zoom and drag-pan are the reference's (`_cvZoomAt` and
## its pointer-drag handler); the initial fit is `_umDrawLayoutPreview`'s
## fit-to-*built-mass* box, which is now literally that — the wall ring first
## and the blocks second, which are the reference's own first two choices, with
## the street graph's extent still there as the third for a town that produced
## neither.
##
## ## Nothing draws this window; here is what it derives from instead
##
## `design/dcc-environment-2026-08-31/README.md`, verbatim: the two DCC files
## specify the shell frame and its information architecture and *"do not specify
## the dedicated windows: Faction roster, Place editor, City viewer, Data
## manager, Vault, Travel library, Asset library."* Each choice below therefore
## names the canvas vocabulary it came from:
##
## - **The legend row** — `05-right-dock-and-bars.md` §1.8, the paint legend,
##   which is the *only* legend the canvases draw. See `_swatch`.
## - **The key/value read row** — `06-phone.md` §6.7's Inspector drawer and
##   §6.6's `read` row type. See `_field`.
## - **`§`-headed noun-phrase section titles** — `DccTheme.header()`'s `§ TITLE`,
##   the L3 sigil the DCC Environment markup uses (`§ TOOLS`, `§ LAYERS`,
##   `§ RESULTS`, `§ BRUSH · GLOBAL`), and §6.6's `head` rows (`STATUS`,
##   `RECENT WORLDS`, `STORAGE LOCATIONS`). Every one of those is a noun
##   phrase, which is why `§ WHAT PRODUCED THIS` became `§ STAGES` on
##   2026-09-05: a question is not a label in this vocabulary. The words it
##   carried are in the section's own notes, unchanged.
## - **The phone header's title/subtitle voice** — §6.6's `_moreTitle()` table.
##
## **Open, and deliberately not resolved here.** On a phone, is this a window or
## a `moreStack` sub-screen? §6.6's `_moreTitle()` answers that for **three** of
## those seven windows and no more: the Data manager, the Travel library and the
## Asset library each get a sub-screen (`data`, `travel`, `assets`, plus their
## own leaves), reached by a `nav` row on the `root` screen. There is no row for
## the Vault, and none for the city viewer, the place editor or the faction
## roster — and §6.6's own `civ` screen, which is where an urban surface would
## sit, lists the three place tools, Landmark generation and the Journey Planner
## and nothing else. The stack exists and these three are not in it. That
## silence is not authority to rebuild them as sheets, so the window shape is
## unchanged.

## `preload`, not the `UrbanLayoutDraw` global class name -- a global name
## only resolves once the editor has rescanned and written
## `.godot/global_script_class_cache.cfg`, so a fresh clone or an editor-less
## run would fail to parse this file. `viewport_host.gd`'s `OVERLAY_SCRIPT`
## and `layers_popover.gd`'s `FLOW_FX_SCRIPT` are here for the same reason.
const DRAW := preload("res://shell/urban_layout_draw.gd")
## PC-7: the non-blocking, follow-until-pinned rules shared by the five context windows.
const ContextWindow := preload("res://shell/context_window.gd")
## CL-1 / CL-2: the teardrop pin, shared with the map overlay (`shell/pin_marker.gd`).
const PinMarker := preload("res://shell/pin_marker.gd")
## Head radius of a viewer pin, in px per UI unit (18 px across on the desktop, 18 dp on the phone; the scope's figure).
const PIN_HEAD_R := 9.0
## CL-8: the title's size as a share of the canvas width (clamped 24 to 48 px at the call): about 40 px on the
## 1560 px-wide window the probe frames, so the lettering reads without taking the plan.
const TITLE_CANVAS_SHARE := 0.026
## Slop (px) between a press and its release that still counts as a click rather than a pan.
const PIN_CLICK_SLOP := 6.0

## The engine bridge, set by `setup()`. Source of the settlement list and the
## per-settlement layouts; this window never mutates the world except through
## the Town plan setters (`_set_plan`, `_set_walls`).
var bridge: EngineBridge

## The plan canvas. Draws via `_draw_canvas`, takes wheel/drag/pinch via
## `_on_canvas_input`. Built in `setup()`; never null afterwards.
var _canvas: Control
## The companion column's information sections, cleared and refilled by
## `_rebuild_side`.
var _info: VBoxContainer
## The companion column's legend rows, cleared and refilled by `_rebuild_side`.
var _legend: VBoxContainer
## The settlement name above the canvas (hidden on phone, where the picker and
## the sheet header already say it).
var _title_label: Label
## The settlement dropdown; item ids are indices into `bridge.settlements()`.
var _picker: OptionButton

## Index of the shown settlement in `bridge.settlements()`; -1 means none.
var _index := -1
## The engine's `urban_layouts` result for `_index`; `{}` when the engine
## refused one (see `_no_layout_reason`). Drawing and the side column both
## return early on empty.
var _layout: Dictionary = {}
## The settlement's own row from `bridge.settlements()`; `{}` when none.
var _settlement: Dictionary = {}

## Canvas view state — `_zoom` multiplies the fit scale, `_pan` is a screen
## offset applied after it.
var _zoom := 1.0
## The last pinch the canvas applied, `[process frame, centre, factor]`: the repeat guard in the magnify arm of the canvas input.
var _last_magnify_sig: Array = []
## Screen-space pan offset of the canvas, applied after the fit scale (see the comment above);
## changed by `_zoom_by` and the drag handler, zeroed by `_reset_view`, read by `_draw_canvas`.
var _pan := Vector2.ZERO
## The rectangle the last `_draw_canvas` drew the title in (CL-8), canvas px; empty when none was drawn.
var _title_rect := Rect2()
## The canvas size the view (`_zoom`, `_pan`) was last set against: `_pan` is in canvas pixels, so it means a fraction of THIS
## size. Kept separately because by the time a class swap captures the window the engine has already resized it to the new
## viewport (S4_INVENTORY.md section 18.3), and `_canvas.size` is then not what the user was looking at. Written by every
## writer of `_pan` (`_zoom_by`, the drag, `_reset_view`); zero before the first one.
var _view_canvas := Vector2.ZERO
const WindowRepresent := preload("res://shell/window_represent.gd")
## True while the mouse button is held on the canvas, set from the button state in
## `_on_canvas_input`; motion events pan only while it is set.
var _dragging := false
## Where the left press that may become a pin click went down, and how far the pointer has moved since (px).
var _press_pos := Vector2.ZERO
var _press_travel := 0.0

## Zoom clamp floor, a multiple of the fit scale. Labelled judgement: low enough
## to see the whole 1.7 x 1.25 km box inside a large frame, no lower.
const ZOOM_MIN := 0.25
## Zoom clamp ceiling, a multiple of the fit scale. Labelled judgement: enough to
## read a single building footprint, no higher.
const ZOOM_MAX := 12.0
## Zoom factor per wheel notch or per phone +/- button press. Labelled judgement
## (about 18 percent), a labelled judgement; `ViewportHost.ZOOM_WHEEL_STEP` is a
## separate 1.15, so the two canvases deliberately do not share a constant.
const ZOOM_STEP := 1.18

## The info panel's key column. Deliberately the same number as
## `right_dock.gd`'s `_FIELD_LABEL_W`, because that dock's Settlement context is
## this window's sibling surface -- the two draw the same settlement, and a
## reader moving between them should not see the value column jump.
const FIELD_KEY_W := 116

## Phone (§13). The canvas and its companion column cannot sit side by side at
## 393 dp -- the column alone is 264 of them -- so they stack, canvas over
## column, and the canvas takes a fixed band rather than the leftover height
## (which under a scrolling column is not a well-defined quantity).
var _phone := false
## Dp. Enough to read a street skeleton at the fit scale, and under 40% of the
## screen (330 / 852 = 38.7%) so the column below it still opens on real content
## rather than on a caption.
##
## **Corrected 2026-09-05: no canvas carries this number.** It used to read "and
## the design canvas's own figure". `design/` was grepped whole for `330`; every
## hit is one of base64 font data, an SVG path coordinate in
## `landmark-generation/Phone.dc.html`, a 330 px desktop submenu/annotation width
## in `landmark-generation/Submenu.dc.html`, or the `--ldW` left-dock width on
## the LAPTOP 1366 frame (`01-frame-and-tokens.md`, `04-left-dock.md`,
## `05-right-dock-and-bars.md`). None of them is a phone map band. The
## proportion argument above is the whole justification and always was --
## `asset_library_window.gd`'s `PHONE_SHEET_PREVIEW` cites exactly that half of
## this comment and is unaffected.
const PHONE_CANVAS_H := 330


## The host `setup()` was given (the shell), kept so the open path can tell the Back / Forward trail (`ContextWindow.arrived()`).
var _host_ref = null

## `host` is the `DccApp` this window is parented to, needed for the phone
## treatment. Defaulted rather than added to the call site because `app.gd` is
## shared and this is the only fact this window wants from it -- the parent is
## already the right object, and `setup()` is called after `add_child()` at
## every one of its call sites.
func setup(b: EngineBridge, host = null) -> void:
	bridge = b
	title = "City viewer"
	size = Vector2i(940, 660)
	min_size = Vector2i(620, 440)
	## The reference's `cvCloseBtn`. `AcceptDialog` already supplies exactly
	## one OK button; renaming it is the whole control.
	ok_button_text = "Close"
	if host == null:
		host = get_parent()
	_host_ref = host
	## Also turns `wrap_controls` off -- on with a canvas child that has no
	## natural size, which is the worst possible combination of the two.
	_phone = DccWidgets.phone_window(self, host)
	## PW-3 (`POPOUT_WINDOWS_SCOPE.md`, Ruling DK Q2): the "Pop out / Dock" button in the button row. Desktop
	## form only. A move re-shows this node and never calls `open()`, so the chosen place and the canvas
	## stay as they were.
	PopoutHost.add_toggle_button(self)
	## PC-7 (`PC_SHELL_PROPOSAL.md` §3.6): on the desktop the viewer no longer blocks the map, and it
	## shows the selected settlement until its FOLLOWING chip pins it (`follow_selection()`). The
	## phone and the tablet keep the modal window (`ContextWindow.applies()`).
	ContextWindow.make_context(self, host, true)

	var outer: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	outer.add_theme_constant_override("separation", 0)
	add_child(outer)

	var left := VBoxContainer.new()
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if not _phone:
		left.size_flags_vertical = Control.SIZE_EXPAND_FILL
	left.add_theme_constant_override("separation", 4)
	outer.add_child(left)

	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 8)
	_title_label = DccTheme.label("—", "text", DccTheme.FS_BODY)
	_title_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	## The picker is the wide control on a phone, and the name is already in the
	## header above it -- so phone drops the label rather than letting two
	## variable-width strings fight over 393 dp.
	_title_label.visible = not _phone
	head.add_child(_title_label)
	_picker = OptionButton.new()
	if _phone:
		_picker.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_picker.clip_text = true
	else:
		_picker.custom_minimum_size.x = 200
	_picker.item_selected.connect(_on_pick)
	DccWidgets.style_popup(_picker.get_popup())
	head.add_child(_picker)
	## CL-1 (Ruling EW Q2): the town look. Two rows, the same two `DccSettings.CITY_LOOKS` the map's town layer
	## and the export read, so choosing here changes every surface. Kept beside Fit, not in the side column,
	## so it is one reach from the plan it changes.
	_look_picker = OptionButton.new()
	_look_picker.name = "LookPicker"
	_look_picker.tooltip_text = "How the town plan is drawn. Map look: terrain ground, dark roofs, stone wall and a full citadel. Ink plan: the original ink-and-parchment drawing. This is the look the map's town layer and exports use too."
	_look_picker.add_item("Map look", 0)
	_look_picker.add_item("Ink plan", 1)
	_look_picker.select(0 if DccSettings.city_look() == "map" else 1)
	_look_picker.item_selected.connect(_on_look_picked)
	DccWidgets.style_popup(_look_picker.get_popup())
	head.add_child(_look_picker)
	var reset := Button.new()
	reset.text = "Fit"
	reset.focus_mode = Control.FOCUS_NONE
	reset.pressed.connect(_reset_view)
	head.add_child(reset)
	## A wheel is the only zoom the desktop canvas offers, and a phone has none.
	## Pinch is wired below and is the gesture people reach for first, but it is
	## also the one a single thumb cannot make -- so the two explicit steps are
	## here as well, at the canvas's own 44 dp icon-button size.
	if _phone:
		_zoom_button(head, "+", 1.0)
		_zoom_button(head, "−", -1.0)
	left.add_child(head)
	if _phone:
		## The row keeps its height whether or not the badge shows, so freezing a town never moves the plan under the
		## reader's thumb (measured: without it the canvas slid down a row when a town froze, `town_save_drive.gd`).
		var slot := Control.new()
		slot.name = "FrozenBadgeRow"
		slot.custom_minimum_size.y = 30.0   ## two lines of FS_SMALL (11): one line measured 14 px on 450x975; a longer rules line may wrap
		left.add_child(slot)
		_badge_top = DccTheme.label("", "text", DccTheme.FS_SMALL)
		_badge_top.name = "FrozenBadge"
		_badge_top.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		_badge_top.visible = false
		_badge_top.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		slot.add_child(_badge_top)
	## TL-6 (`TOWN_LAYOUT_SAVE_SCOPE.md` §6): the frozen-town banner above the plan -- the mismatch line, the timeline
	## chip, the re-lay's before/after and its report. Hidden when there is nothing to say; non-modal.
	_banner = VBoxContainer.new()
	_banner.name = "FrozenBanner"
	_banner.add_theme_constant_override("separation", 4)
	_banner.visible = false
	left.add_child(_banner)

	_canvas = Control.new()
	_canvas.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if _phone:
		_canvas.custom_minimum_size.y = PHONE_CANVAS_H
	else:
		_canvas.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_canvas.clip_contents = true
	_canvas.mouse_filter = Control.MOUSE_FILTER_STOP
	_canvas.draw.connect(_draw_canvas)
	_canvas.gui_input.connect(_on_canvas_input)
	left.add_child(_canvas)

	var side := VBoxContainer.new()
	if _phone:
		side.size_flags_vertical = Control.SIZE_EXPAND_FILL
	else:
		side.custom_minimum_size.x = 264
	side.add_theme_constant_override("separation", 0)
	outer.add_child(side)

	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	side.add_child(scroll)
	var pad := MarginContainer.new()
	for s in ["left", "top", "right", "bottom"]:
		pad.add_theme_constant_override("margin_" + s, 10)
	scroll.add_child(pad)
	var side_body := VBoxContainer.new()
	side_body.add_theme_constant_override("separation", 4)
	side_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pad.add_child(side_body)

	## `cvLegend` and `cvInfoPanel`, in the reference's own order.
	_legend = VBoxContainer.new()
	_legend.add_theme_constant_override("separation", 2)
	side_body.add_child(_legend)
	side_body.add_child(DccTheme.rule())
	_info = VBoxContainer.new()
	_info.add_theme_constant_override("separation", 2)
	side_body.add_child(_info)

	if _phone:
		## Subtitle in §6.6 `_moreTitle()`'s voice -- lower case, `·`-separated,
		## naming what the screen holds. It read "urban morphology", which is the
		## subsystem's name rather than the screen's contents; the canvas's own
		## subtitles are contents lists (`timeline · layers`).
		DccWidgets.phone_head(outer, "City viewer", "plan · legend · stages")

	bridge.generation_finished.connect(func(_ok: bool): if visible: _reload())
	bridge.world_loaded.connect(func(): if visible: _reload())
	## An `urban_*` switch moved (`EngineBridge.urban_params_changed`, 2026-11-17, `990cf7fd`'s follow-up): the town on
	## screen was laid out under the old switches, so an open viewer re-asks the engine (`urban_layouts` keeps no cache)
	## and keeps the user's zoom and pan, as a year move does. `forget_all_urban_layouts` does the same for the map.
	if bridge.has_signal("urban_params_changed"):
		bridge.urban_params_changed.connect(func(): if visible and not bool(bridge.generating): _reload(true))
	## PC-7 (finding: no window listened to the year). The town is the engine's at the year shown
	## (its class and population come from the snapshot `civ_goto_year` loaded), so a move of the year
	## re-reads it while the window is open, keeping the user's zoom and pan (`_reload(true)`).
	## Coalesced to one read per frame (`_year_queued`), since a scrub or Animate moves the year many
	## times a second. Desktop only, like the rest of PC-7.
	if ContextWindow.applies(host) and host.has_signal("timeline_changed"):
		host.timeline_changed.connect(_on_year_moved)
	## PC-7's leftover (§3.6, one host with a back stack): the Back / Forward row above the content, last, once the
	## content exists (`ContextWindow.attach_nav()`).
	ContextWindow.attach_nav(self, host)


## The town-look dropdown (`DccSettings.CITY_LOOKS` order: map first here, ink second).
var _look_picker: OptionButton

# -- Frozen towns (TOWN_LAYOUT_SAVE_SCOPE.md TL-6/TL-7, Rulings GZ and HA) ---------------------------------------------
#
# A town a user pinned is frozen: `urban_layouts` serves its stored layout, whatever the rules have become since, and
# nothing replaces it but the user's explicit "Re-lay with current rules", which shows the before and after first.

## The banner above the plan (`setup()`).
var _banner: VBoxContainer
## Ruling HL: on the phone the Frozen badge lives here, under the title row, so it is visible without
## scrolling the side column (TL-6 had put it in the scroll). Null on desktop/tablet, where the side
## column is a pane of its own and keeps the badge in the Frozen town section.
var _badge_top: Label
## The re-lay preview while one is open: `bridge.town_relay_preview()`'s `{ok, before, after, report}`; `{}` otherwise.
var _preview: Dictionary = {}
## Which side of the preview the plan shows.
var _preview_after := true
## The settlement index whose mismatch banner the user dismissed with Keep (this session); -1 none.
var _kept_index := -1
## The last re-lay's report line, shown until the next reload of another town.
var _relay_note := ""
## Touch forms' minimum button height in dp (the project's 44 dp rule, `_zoom_button`).
const TOUCH_MIN_DP := 44.0

## A banner or section button: `DccWidgets.action`, raised to 44 dp on touch forms.
func _frozen_button(parent: Control, text: String, on_press: Callable, primary := false) -> Button:
	var b := DccWidgets.action(parent, text, on_press, primary)
	if _phone or DccTheme.is_tablet():
		b.custom_minimum_size.y = maxf(b.custom_minimum_size.y, TOUCH_MIN_DP)
	return b

## The badge text for a frozen town (scope §6): "Frozen · year 412 · pop 2 207 · rules v1 (current v1)".
static func frozen_badge(st: Dictionary) -> String:
	var parts := ["Frozen"]
	if st.has("year"):
		parts.append("year %d" % int(st["year"]))
	if st.has("pop"):
		parts.append("pop " + DccUnits.thousands(int(st["pop"])))
	if st.has("rules_version"):
		parts.append("rules v%d (current v%d)" % [int(st["rules_version"]), int(st.get("rules_version_now", 0))])
	return " · ".join(parts)

## The Frozen town section of the side column: the badge, Re-lay and, for a town not frozen, Freeze this town.
func _build_frozen_section() -> void:
	if _badge_top != null:
		_badge_top.visible = false
	if _index < 0 or not bridge.has_method("town_state"):
		return
	var st := bridge.town_state(_index)
	if st.is_empty():
		return
	var sec := DccWidgets.section(_info, "Frozen town")
	sec.name = "FrozenSection"
	if st.has("damaged"):
		DccWidgets.note(sec, "This town's saved layout is damaged (%s). It is drawn from the rules until you freeze it again." % String(st["damaged"]))
		_frozen_button(sec, "Freeze this town", _freeze_now)
		return
	if not bool(st.get("frozen", false)):
		DccWidgets.note(sec, "Not frozen: this town is drawn from the rules each time. Placing a pin, label, icon or measurement in it freezes it, so later rule changes cannot move it under your marks.")
		_frozen_button(sec, "Freeze this town", _freeze_now).name = "FreezeTown"
		return
	if _badge_top != null:
		_badge_top.text = frozen_badge(st)
		_badge_top.visible = true
	else:
		var badge := DccTheme.label(frozen_badge(st), "text", DccTheme.FS_SMALL)
		badge.name = "FrozenBadge"
		badge.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		sec.add_child(badge)
	var marks := int(st.get("anchors", 0))
	var det := int(st.get("detached", 0))
	var tail := "%d point%s of interest anchored to it." % [marks, "" if marks == 1 else "s"]
	if det > 0:
		tail += " %d did not find a match at the last re-lay and stay where they were." % det
	DccWidgets.note(sec, tail)
	_frozen_button(sec, "Re-lay with current rules", _relay_open, true).name = "RelayButton"

## "Freeze this town" (Ruling HA Q10).
func _freeze_now() -> void:
	if bridge.town_freeze(_index):
		_reload(true)

## Rebuilds the banner from the town's state: the preview when one is open, else the cheap tier's reasons and the
## timeline chip for a frozen town (scope §6's "Mismatch banner", §5's chip), else the last re-lay's report.
func _refresh_banner() -> void:
	for n in _banner.get_children():
		_banner.remove_child(n)
		n.queue_free()
	var lines: Array[String] = []
	if not _preview.is_empty():
		_build_preview_banner()
		_banner.visible = true
		return
	var st: Dictionary = bridge.town_state(_index, true) if _index >= 0 and bridge.has_method("town_state") else {}
	if bool(st.get("frozen", false)) and _kept_index != _index:
		var reasons: Array = Array(st.get("reasons", PackedStringArray()))
		if not reasons.is_empty():
			lines.append("Since this town was drawn: " + "; ".join(reasons) + ".")
		if bool(st.get("chip", false)):
			lines.append("Drawn at pop %s, year %d; this year pop %s." % [DccUnits.thousands(int(st.get("pop", 0))), int(st.get("year", 0)), DccUnits.thousands(int(st.get("pop_now", 0)))])
	if lines.is_empty() and _relay_note == "":
		_banner.visible = false
		return
	if _relay_note != "":
		var rn := DccTheme.label(_relay_note, "text_secondary", DccTheme.FS_SMALL)
		rn.name = "RelayReport"
		rn.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		_banner.add_child(rn)
	if not lines.is_empty():
		var msg := DccTheme.label("\n".join(lines), "text", DccTheme.FS_SMALL)
		msg.name = "MismatchText"
		msg.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		_banner.add_child(msg)
		## Phone: the two buttons stack (scope §6); elsewhere they sit in a row.
		var row: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)
		_banner.add_child(row)
		_frozen_button(row, "Re-lay", _relay_open, true).name = "BannerRelay"
		_frozen_button(row, "Keep", func(): _kept_index = _index; _refresh_banner()).name = "BannerKeep"
	_banner.visible = true

## The before/after banner: which side is shown, the changed share, the re-attach count, and Show before / after,
## Apply and Cancel. The plan itself shows `_preview`'s side (`_shown_layout`).
func _build_preview_banner() -> void:
	var rep: Dictionary = _preview.get("report", {})
	var det := int(rep.get("detached_count", 0))
	var att := int(rep.get("attached", 0)) + int(rep.get("ground", 0))
	var txt := "Re-lay preview, showing %s: %d%% of the buildings change. %d of %d pins follow their places%s." % [
		"AFTER (current rules)" if _preview_after else "BEFORE (frozen)",
		int(round(100.0 * float(rep.get("changed_share", 0.0)))), att, att + det,
		"" if det == 0 else "; %d find no match and would stay where they are" % det]
	var l := DccTheme.label(txt, "text", DccTheme.FS_SMALL)
	l.name = "PreviewText"
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_banner.add_child(l)
	var row: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	_banner.add_child(row)
	_frozen_button(row, "Show before" if _preview_after else "Show after", _flip_preview).name = "PreviewFlip"
	_frozen_button(row, "Apply", _relay_apply, true).name = "PreviewApply"
	_frozen_button(row, "Cancel", _relay_cancel).name = "PreviewCancel"

## Opens the re-lay's before/after (scope §5: Apply or Cancel; nothing changes until Apply).
func _relay_open() -> void:
	var p := bridge.town_relay_preview(_index)
	if not bool(p.get("ok", false)):
		_relay_note = "This town could not be laid out with the current rules, so it stays as it is."
		_refresh_banner()
		return
	_preview = p
	_preview_after = true
	_relay_note = ""
	_layout = _preview["after"]
	_canvas.queue_redraw()
	_refresh_banner()

## Flips the plan between the frozen town and today's (tap; no swipe needed on the phone, scope §6).
func _flip_preview() -> void:
	if _preview.is_empty():
		return
	_preview_after = not _preview_after
	_layout = _preview["after"] if _preview_after else _preview["before"]
	_canvas.queue_redraw()
	_refresh_banner()

## Cancel: back to the frozen town; nothing changed.
func _relay_cancel() -> void:
	_preview = {}
	_reload(true)

## Apply: one undo step (the engine's `town_relay_apply`); the saved measurements in the town follow it too (Ruling
## HA Q6, `right_dock.gd::follow_town_relay`). The report names every pin that found no match; none is deleted.
func _relay_apply() -> void:
	var host = _host_ref if _host_ref != null else get_parent()
	if host != null and "right_dock_ctrl" in host and host.right_dock_ctrl != null and host.right_dock_ctrl.has_method("follow_town_relay"):
		host.right_dock_ctrl.follow_town_relay(_index)
	var r := bridge.town_relay_apply(_index)
	_preview = {}
	if bool(r.get("ok", false)):
		var det: Array = r.get("detached", [])
		_relay_note = "Re-laid with current rules. %d pin%s followed %s place%s." % [int(r.get("attached", 0)) + int(r.get("ground", 0)),
			"" if int(r.get("attached", 0)) + int(r.get("ground", 0)) == 1 else "s", "its" if int(r.get("attached", 0)) + int(r.get("ground", 0)) == 1 else "their",
			"" if int(r.get("attached", 0)) + int(r.get("ground", 0)) == 1 else "s"]
		if not det.is_empty():
			var names: Array[String] = []
			for d in det:
				names.append("%s %s" % [String((d as Dictionary).get("what", "")), String((d as Dictionary).get("name", ""))])
			_relay_note += " %d did not find a matching %s and %s left in place: %s." % [det.size(), String((det[0] as Dictionary).get("kind", "feature")),
				"was" if det.size() == 1 else "were", ", ".join(names)]
	_reload(true)

## Ruling HA Q5: a Town plan or place-editor edit to a frozen town never silently applies to its drawing. Returns
## true when the town is frozen and the question was asked (the caller does nothing more); the answer Yes re-lays it
## with the new settings, No keeps the frozen drawing (the setting stays recorded). `then` runs after either answer.
static func ask_relay_frozen(parent: Node, b, index: int, then: Callable = Callable()) -> bool:
	if b == null or not b.has_method("town_state") or not bool(b.town_state(index).get("frozen", false)):
		return false
	## One question at a time: a slider (the place editor's age) writes on every step.
	var open_q = parent.get_meta("frozen_ask", null)
	if open_q != null and is_instance_valid(open_q):
		return true
	var dlg := ConfirmationDialog.new()
	parent.set_meta("frozen_ask", dlg)
	dlg.title = "Frozen town"
	dlg.dialog_text = "This town is frozen. Re-lay it with the new settings? Pins will follow."
	dlg.ok_button_text = "Re-lay"
	dlg.cancel_button_text = "Keep the frozen town"
	dlg.confirmed.connect(func():
		b.town_relay_apply(index)
		if then.is_valid():
			then.call())
	dlg.canceled.connect(func():
		if then.is_valid():
			then.call())
	dlg.visibility_changed.connect(func(): if not dlg.visible: dlg.queue_free())
	parent.add_child(dlg)
	dlg.popup_centered()
	return true

## Look dropdown handler: stores the choice, then redraws the plan and rebuilds the legend (whose swatches
## follow the look). Row 0 is the map look, row 1 the ink plan. The map's own town layer re-reads the setting on
## its next draw; nothing else needs telling.
func _on_look_picked(item: int) -> void:
	DccSettings.set_city_look("map" if item == 0 else "ink")
	_canvas.queue_redraw()
	_rebuild_side()


## One 44 dp step of the wheel, for the pointer gesture a phone does not have.
## `dir` is +1 or -1; the zoom is anchored on the canvas centre, which is the
## only fixed point a button press has.
func _zoom_button(parent: Control, glyph: String, dir: float) -> Button:
	var b := Button.new()
	b.text = glyph
	b.focus_mode = Control.FOCUS_NONE
	b.custom_minimum_size = Vector2(44, 44)
	b.pressed.connect(func(): _zoom_by(pow(ZOOM_STEP, dir), _canvas.size * 0.5))
	parent.add_child(b)
	return b


## The pan correction that keeps `anchor` fixed while the scale changes,
## factored out of the wheel handler so the pinch gesture and the two buttons
## use the identical relation rather than three copies of it.
func _zoom_by(factor: float, anchor: Vector2) -> void:
	var before := _zoom
	_zoom = clampf(_zoom * factor, ZOOM_MIN, ZOOM_MAX)
	if is_equal_approx(before, _zoom):
		return
	var centre := _canvas.size * 0.5
	var k := _zoom / before
	_pan = (_pan + centre - anchor) * k - centre + anchor
	_view_canvas = _canvas.size
	_canvas.queue_redraw()


## True while a year re-read is queued for the next idle frame (`_on_year_moved`).
var _year_queued := false

## PC-7. `timeline_changed`: one re-read per frame while visible, none while a generation runs.
func _on_year_moved() -> void:
	if not visible or _year_queued:
		return
	_year_queued = true
	(func() -> void:
		_year_queued = false
		if visible and not bool(bridge.generating):
			_reload(true)).call_deferred()

## PC-7. Called by `ContextWindow` when the selection moves while this viewer is visible and
## FOLLOWING: a settlement selection shows that town; any other kind (or none) leaves the viewer on
## its town. It holds no change of its own to lose (its Town plan setters write at once), so it has
## no `held_changes()`.
func follow_selection(sel: Dictionary) -> void:
	if String(sel.get("kind", "")) != "settlement":
		return
	var idx := int(sel.get("id", -1))
	if idx < 0 or idx == _index:
		return
	_index = idx
	_refill_picker()
	_reload()

## Opens on one settlement, by its index in `bridge.settlements()`.
func open(index: int) -> void:
	## PC-7: every open follows again; the caller named the town.
	ContextWindow.reset_on_open(self)
	_index = index
	_refill_picker()
	_reload()
	if not DccWidgets.phone_present(self, get_parent()):
		## PW-3: re-decides native versus docked for this open.
		PopoutHost.prepare(self)
		popup_centered()
		## PC-7's leftover: the open is a visit on the Back / Forward trail (`ContextNav`).
		ContextWindow.arrived(self, _host_ref)


## PC-7's leftover (`ContextNav`): the town this viewer shows and whether it was pinned.
func context_state() -> Dictionary:
	return {"index": _index, "pinned": not ContextWindow.is_following(self)}


## Re-opens on a `context_state()` through `open()`.
func context_restore(st: Dictionary) -> void:
	open(int(st.get("index", -1)))
	if bool(st.get("pinned", false)):
		ContextWindow.pin(self)


## The words for this visit on the trail: the town it showed.
func context_label(st: Dictionary) -> String:
	var all: Array = bridge.settlements() if bridge != null else []
	var i := int(st.get("index", -1))
	return "City: %s" % String((all[i] as Dictionary).get("name", "?")) if i >= 0 and i < all.size() else "City"


## Rebuilds the dropdown from `bridge.settlements()` and selects `_index`.
## Called only from `open()`; item ids are list indices, never settlement ids.
func _refill_picker() -> void:
	_picker.clear()
	var places := bridge.settlements()
	for i in places.size():
		var s: Dictionary = places[i]
		_picker.add_item("%s (%s)" % [String(s.get("name", "?")), String(s.get("kind", "?"))], i)
		if i == _index:
			_picker.select(_picker.item_count - 1)


## Dropdown handler: switches to the picked settlement and reloads. `item` is a
## row position, converted to the stored index through the item id.
func _on_pick(item: int) -> void:
	_index = _picker.get_item_id(item)
	_reload()


## Re-asks the engine for this settlement's layout, resets the camera and rebuilds
## the column. Also run when a generation finishes or a world loads while the
## window is open, so it can never show a layout from a replaced world.
## `keep_view` (PC-7, a year move): the camera keeps the user's zoom and pan, because the town is the
## same town in another year and resetting the view on every step of a scrub would throw away where
## the user was looking.
func _reload(keep_view := false) -> void:
	_layout = {}
	_settlement = {}
	## A reload ends a re-lay preview (TL-6): the plan shown is the engine's again.
	_preview = {}
	var places := bridge.settlements()
	if _index >= 0 and _index < places.size():
		_settlement = places[_index]
		var got := bridge.urban_layouts(PackedInt32Array([_index]))
		if got.size() > 0:
			_layout = got[0]
	_title_label.text = String(_settlement.get("name", "—"))
	if keep_view:
		_canvas.queue_redraw()
	else:
		_reset_view()
	_rebuild_side()


## The Fit button: zoom back to 1x of the fit scale and clear the pan.
func _reset_view() -> void:
	_zoom = 1.0
	_pan = Vector2.ZERO
	_view_canvas = Vector2.ZERO
	_canvas.queue_redraw()


# -- the canvas ---------------------------------------------------------------

## The model-metre box the view fits. `_umDrawLayoutPreview` fits the *built
## mass* (wall ring, else building footprints) precisely so the long approach
## roads running to the box edge do not shrink the town to a speck.
##
## All three of its choices are available now and this is its order exactly
## (reference lines 22909-22911, repeated verbatim at 23003-23005 for the
## interactive viewer's own camera): the wall ring, else the building
## footprints, else the graph. The street-graph fallback below is the third; the
## site box under it is the reference's `if(!(maxx>minx))` guard.
##
## **The wall crops extramural buildings, and that is the reference's own
## trade-off, not an oversight.** A riverside suburb outside the circuit runs
## off the frame at the opening fit, exactly as the approach roads do — the
## comment at line 22906 accepts it in those words. The canvas pans and zooms,
## so nothing is unreachable.
##
## The box is then grown to the nearest water by [`fit_with_water`] and padded by 8 %.
## Static and pure over `layout` (`urban_layouts()`' own dictionary): the right dock's
## town thumbnail fits the same box (S-04), so the preview shows what this view shows.
static func fit_box(layout: Dictionary) -> Rect2:
	var lo := Vector2(INF, INF)
	var hi := Vector2(-INF, -INF)
	var ring: PackedVector2Array = layout.get("wall_ring", PackedVector2Array())
	for p in ring:
		lo = lo.min(p)
		hi = hi.max(p)
	if not (hi.x > lo.x and hi.y > lo.y):
		for b: PackedVector2Array in layout.get("buildings", []) as Array:
			for p in b:
				lo = lo.min(p)
				hi = hi.max(p)
	if not (hi.x > lo.x and hi.y > lo.y):
		var streets: Dictionary = layout.get("streets", {})
		for cls in streets.keys():
			var segs: PackedVector2Array = streets[cls]
			for p in segs:
				lo = lo.min(p)
				hi = hi.max(p)
	if not (hi.x > lo.x and hi.y > lo.y):
		return Rect2(Vector2.ZERO,
			Vector2(float(layout.get("wm", 1700.0)), float(layout.get("hm", 1250.0))))
	var built := Rect2(lo, hi - lo)
	return _padded(fit_with_water(built, layout))


## `box` with the reference's 8 % added on every side, the frame both pictures show.
static func _padded(box: Rect2) -> Rect2:
	var pad := box.size * 0.08
	return Rect2(box.position - pad, box.size + pad * 2.0)

## `fit_box` of the town this window shows.
func _fit_box() -> Rect2:
	return fit_box(_layout)


## How far from the built mass a stretch of water may be and still pull the opening frame out to it, as a share of the
## built mass's longer side. **A labelled judgement, not a measurement**: on seed 483920 at 384 x 288 the nearest water
## sat 1 to 218 m outside the frame of 37 of 221 river-kind towns (median 31 m, against frames 150-210 m wide), and a
## quarter of a frame is the most that still reads as "the same place". How far the margin round that water may grow
## the frame is `WATER_FIT_MIN_TOWN`'s limit. Water farther away than this is left outside (the canvas pans and zooms).
const WATER_FIT_MAX_GAP := 0.6

## The same bound for a river drawn from the map's strokes. **A labelled judgement, for the owner's eye** (Ruling LC item 25,
## step LC-25): the map's river may pass farther off than the town model's, and `Viknordness` (seed 1200), the town that ruling
## is about, has it 309 m from a built mass 405 m long, 0.76 of it. At 0.8 the houses keep at least about 55 % where the river is
## that far (59 % for that town), under `WATER_FIT_MIN_TOWN`, through `WATER_FIT_MIN_SHOWN_M`. At `WATER_FIT_MAX_GAP`'s 0.6 those towns open
## without any water.
const DRAWN_FIT_MAX_GAP := 0.8

## The share of a picture that must be drawn water for that picture to show its water well: then the frame is not refitted to the
## drawn river. **Owner decision** (Ruling LC item 25, continued 2026-12-22): "only where it helps", zoom out only where the
## river hardly shows. The number is a labelled judgement: over the 31 towns of seeds 483920 and 1200 whose frame the
## drawn river would move, the picture that shows least has at most 7.3 % or at least 14.9 %, and 10 % stands in that empty stretch, so a small
## change of a world flips few of them (`docs/evidence/refactor-r1.5-drawn-river-2026-12-22/README.md`).
const DRAWN_FIT_SHOWN := 0.1

## The two pictures that share the one frame, as width over height: the dock's square, and the City Viewer's canvas (about 5:3).
## One frame a town, not one a picture (S-04, Ruling LC item 18: the thumbnail previews the viewer), and not the canvas's live
## shape, or dragging the window's edge would make the town jump in size.
const FIT_SHAPES: Array[float] = [1.0, 5.0 / 3.0]

## The floor under that bound, in model metres, for a hamlet whose whole built mass is a few tens of metres across (on
## seed 483920 five frames are under 35 m wide) and for which 0.6 of its side is under a house-length. Labelled
## judgement: about three building depths; it lets a 28 m hamlet reach water 30 m off, which still keeps the town above
## a third of the frame.
const WATER_FIT_MIN_GAP_M := 30.0

## The part of the river's width kept beyond the nearest water point so the stroke shows whole, not as a sliver at the
## frame's edge. Labelled judgement: one river width each side of the nearest point.
const WATER_MARGIN_RIVER_W := 1.0

## The smallest size the houses may have in the frame, as a share of their size in a frame fitted to the built mass alone.
## **Owner decision** (Ruling LC item 24, 2026-12-22): beside a very wide river "part of the river shows and the houses keep
## at least about 60 % of their size". The whole margin above drew `Sahwahmarch` (seed 1200, 384 x 288) at 24 %. Applied to
## width and height apart, so it holds in the dock's square and in every canvas shape of the viewer.
const WATER_FIT_MIN_TOWN := 0.6

## The part of the margin that limit may not take, in model metres: the frame always reaches the nearest water and this
## much past it, else a hamlet of a few houses 25 m from its river would lose the river again. Labelled judgement: about
## one building depth. Only there may the houses fall below `WATER_FIT_MIN_TOWN` (seeds 483920 and 1200, 475 towns: two, at 58 and 59 %).
const WATER_FIT_MIN_SHOWN_M := 10.0


## `built` (the wall ring or the building mass) grown to the water, the one rule of both pictures: the frame of the town
## model's own river (`_grown_to_water`), and only where that shows little of the water the picture draws (`_water_shows`) the frame
## of the map's river instead. **Owner decision** (Ruling LC item 25, 2026-12-22, "only where it helps"): `Viknordness`, seed 1200, was
## framed to the model's river in the north while the drawn one runs in the west; a town whose water already shows keeps its
## frame to the last digit. Static and pure so a probe can drive it with a literal layout.
static func fit_with_water(built: Rect2, layout: Dictionary) -> Rect2:
	var grown := _grown_to_water(built, layout, false)
	if DRAW.SHORE.draws_map_river(layout) and not _water_shows(_padded(grown), layout):
		return _grown_to_water(built, layout, true)
	return grown


## `built` (model metres) grown to take in the NEAREST stretch of the layout's
## water when none of it lies inside `built`: a town whose identity is its river must show it at the opening frame, and
## the built mass alone left it 1-218 m outside for 37 of 221 river-kind towns on seed 483920 (OUTSTANDING_WORK.md
## "Town placement ... (d)"). Water counted: the sea and lake quads (`water_mask_runs`), and the river: with `strokes` the map's
## (`drawn_river`, which the layout must then carry), else the town model's `river` centreline and `water_poly` body. A stroke's margin is its own drawn width, any other water's is `river_w`. Returns `built` untouched when there is no water, when some water already
## touches it, or when the nearest water is farther than `WATER_FIT_MAX_GAP` (a drawn stroke: `DRAWN_FIT_MAX_GAP`) times its longer side (never less than `WATER_FIT_MIN_GAP_M`). Must never shrink
## `built`, and must never grow it by more than that gap plus `WATER_MARGIN_RIVER_W` river widths on one side, nor its width
## or height past 1 / `WATER_FIT_MIN_TOWN` of `built`'s own (but see `WATER_FIT_MIN_SHOWN_M`).
static func _grown_to_water(built: Rect2, layout: Dictionary, strokes: bool) -> Rect2:
	## A lambda captures a local number by value, so the running best lives in an array both lambdas share.
	var st: Array = [INF, Vector2.ZERO]
	var consider := func(p: Vector2) -> void:
		var q := Vector2(clampf(p.x, built.position.x, built.end.x), clampf(p.y, built.position.y, built.end.y))
		var d := q.distance_to(p)
		if d < float(st[0]):
			st[0] = d
			st[1] = p
	## A polyline or ring, sampled eight times per segment so a long segment passing the box reports where it passes,
	## not only its far vertices.
	var walk := func(pts: PackedVector2Array, closed: bool) -> void:
		var n := pts.size()
		for i in (n if closed else n - 1):
			var a := pts[i]
			var b := pts[(i + 1) % n]
			for t in 9:
				consider.call(a.lerp(b, float(t) / 8.0))
	if not strokes:
		walk.call(layout.get("river", PackedVector2Array()), false)
		walk.call(layout.get("water_poly", PackedVector2Array()), true)
	for run in layout.get("water_mask_runs", []):
		var quad: PackedVector2Array = run
		if quad.size() < 4:
			continue
		var r := Rect2(quad[0], quad[2] - quad[0]).abs()
		var inside := Vector2(clampf(r.get_center().x, built.position.x, built.end.x),
			clampf(r.get_center().y, built.position.y, built.end.y))
		consider.call(Vector2(clampf(inside.x, r.position.x, r.end.x), clampf(inside.y, r.position.y, r.end.y)))
	## How wide the nearest water is, and how far off it may be (a share of the longer side).
	var width := float(layout.get("river_w", 20.0))
	var reach := WATER_FIT_MAX_GAP
	if strokes:
		var ends: PackedVector2Array = layout["drawn_river"]
		var widths: PackedFloat32Array = layout["drawn_river_w"]
		for k in widths.size():
			var pair := _nearest_on_stroke(built, ends[2 * k], ends[2 * k + 1])
			var d := pair[0].distance_to(pair[1]) - widths[k] * 0.5
			if d < float(st[0]):
				## The bank, not the middle of the river: the band is a water body, as `water_poly` is.
				st = [d, pair[1].move_toward(pair[0], widths[k] * 0.5)]
				width = widths[k]
				reach = DRAWN_FIT_MAX_GAP
	var best: float = st[0]
	var best_pt: Vector2 = st[1]
	if best == INF or best <= 0.0:
		return built
	if best > maxf(maxf(built.size.x, built.size.y) * reach, WATER_FIT_MIN_GAP_M):
		return built
	var m := width * WATER_MARGIN_RIVER_W
	## The largest margin that keeps each axis within `most`: past the built mass on one side, on the other, or on both.
	var most := built.size / WATER_FIT_MIN_TOWN
	var limit := (most - (built.end - best_pt)).min(most - (best_pt - built.position)).min(most * 0.5)
	var margin := Vector2(m, m).min(limit.max(Vector2.ONE * WATER_FIT_MIN_SHOWN_M))
	return built.merge(Rect2(best_pt - margin, margin * 2.0))


## Whether both pictures of `FIT_SHAPES` show their water well when they show `frame`: in each, the drawn strokes or the sea and
## lake quads cover at least `DRAWN_FIT_SHOWN` of it. From the geometry, no pixel. The larger of the two and not their sum, because
## they overlap at a river's mouth. A stroke is counted without its round ends, and where two strokes overlap both count: a few
## points of a hundred, less than the room round the threshold. Must only be asked of a layout that `draws_map_river`.
static func _water_shows(frame: Rect2, layout: Dictionary) -> bool:
	var ends: PackedVector2Array = layout["drawn_river"]
	var widths: PackedFloat32Array = layout["drawn_river_w"]
	for shape in FIT_SHAPES:
		var h := maxf(frame.size.y, frame.size.x / shape)
		var size := Vector2(h * shape, h)
		var pic := Rect2(frame.get_center() - size * 0.5, size)
		var ring := PackedVector2Array([pic.position, Vector2(pic.end.x, pic.position.y), pic.end, Vector2(pic.position.x, pic.end.y)])
		var river := 0.0
		for k in widths.size():
			var a := ends[2 * k]
			var b := ends[2 * k + 1]
			var side := (b - a).orthogonal().normalized() * widths[k] * 0.5
			for part: PackedVector2Array in Geometry2D.intersect_polygons(PackedVector2Array([a + side, b + side, b - side, a - side]), ring):
				river += absf(_area(part))
		var sea := 0.0
		for quad: PackedVector2Array in layout.get("water_mask_runs", []):
			if quad.size() >= 4:
				sea += pic.intersection(Rect2(quad[0], quad[2] - quad[0]).abs()).get_area()
		if maxf(river, sea) < DRAWN_FIT_SHOWN * pic.get_area():
			return false
	return true


## The two nearest points `[in box, on the segment]` of `box` and the segment `a`-`b`; the same point twice where they touch.
## Exact, not sampled: a stroke may be hundreds of metres long beside a hamlet of thirty.
static func _nearest_on_stroke(box: Rect2, a: Vector2, b: Vector2) -> PackedVector2Array:
	if box.has_point(a):
		return PackedVector2Array([a, a])
	var c := [box.position, Vector2(box.end.x, box.position.y), box.end, Vector2(box.position.x, box.end.y)]
	var best := PackedVector2Array([Vector2(INF, INF), Vector2.ZERO])
	for i in 4:
		var got := Geometry2D.get_closest_points_between_segments(c[i], c[(i + 1) % 4], a, b)
		if got[0].distance_to(got[1]) < best[0].distance_to(best[1]):
			best = got
	return best


## Draws the plan: panel, ground, then `DRAW.draw_layout` through a model-metre
## to screen transform fitted to `_fit_box()` with a 16 px margin, then `_zoom`
## and `_pan`. Draws nothing but the panel when there is no layout. Must not
## read the engine; it only paints `_layout`.
func _draw_canvas() -> void:
	var rect := Rect2(Vector2.ZERO, _canvas.size)
	_canvas.draw_rect(rect, DccTheme.c("panel"))
	if _layout.is_empty():
		return
	## `_umDrawLayoutPreview`'s land ground, so streets and water read against
	## something rather than against the shell's own panel colour. It is a
	## muted parchment rather than the reference's green: this is a drawn plan
	## viewed inside a dark tool window, and the whole map palette is built
	## around it (`urban_layout_draw.gd`'s header).
	DRAW.draw_ground(_canvas, rect, _layout)

	var vt := _view_transform()
	var view_scale: float = vt["scale"]
	var origin: Vector2 = vt["origin"]
	var to_screen := func(p: Vector2) -> Vector2: return origin + p * view_scale
	## `px_floor` is 1.0: this canvas draws straight into screen space.
	DRAW.draw_layout(_canvas, _layout, to_screen, view_scale, 1.0, 1.0, true, 1.0, true, false)
	## CL-8: the map look's title (the ink plan has none: `DRAW.draw_title` answers an empty rect there), clamped
	## inside this canvas so it is on screen at every zoom and pan. The town's box is the fit box in canvas pixels;
	## its top-left anchors the title. `_title_rect` is what was drawn (a probe reads it).
	var fb := _fit_box()
	_title_rect = DRAW.draw_title(_canvas, _layout, Rect2(to_screen.call(fb.position), fb.size * view_scale),
		rect, clampf(rect.size.x * TITLE_CANVAS_SHARE, 24.0, 48.0))
	## CL-1: the derived pins, a screen-space pass AFTER `draw_layout` (which the map's town layer and the export share
	## and which is screen-agnostic), so a pin keeps its size at every zoom and its tip stays on its place.
	var has_note := _settlement_has_note()
	var pr := PIN_HEAD_R * _pin_unit()
	var circles := DccSettings.markers_are_circles()
	var all_pins := _pins()
	var nudge := _pin_nudges(all_pins, vt, pr, circles)
	var lay := _pin_layout(all_pins, vt, pr, circles)
	## The circles' slide (CL-1): leaders first, so a moved disc covers its line's far end. Pins have no leaders: they stay on
	## their tips and tilt (Ruling FA, `tilt`).
	for i in nudge:
		var t: Vector2 = to_screen.call(all_pins[i]["at"])
		PinMarker.draw_leader(_canvas, t, t + (nudge[i] as Vector2), pr)
	## pin rings (FA follow-up): the stalks of the outer-ring pins, before every pin so each head covers every stalk.
	for i in lay:
		var lo0: Vector2 = lay[i]
		PinMarker.draw_stalk(_canvas, to_screen.call(all_pins[i]["at"]), lo0.x, lo0.y, pr)
	for i in all_pins.size():
		var pin: Dictionary = all_pins[i]
		## A user-placed POI (Ruling EW item 4) speaks for itself; every derived pin speaks for its town.
		var pin_note: bool = bool(pin["has_note"]) if pin.has("poi") else has_note
		var lo: Vector2 = lay.get(i, Vector2.ZERO)
		PinMarker.draw_styled(_canvas, (to_screen.call(pin["at"]) as Vector2) + (nudge.get(i, Vector2.ZERO) as Vector2),
			pr, String(pin["kind"]), pin_note, circles, 1.0, 1.0, PinMarker.INK, lo.x,
			DccSettings.marker_icon_set(), lo.y)   ## the owner's icon set when chosen (2026-11-15); the viewer always shows its pins (Ruling FC)


## The model-metre to canvas-px transform of the current view: `{scale, origin}`, `to_screen(p) = origin + p * scale`.
## The ONE place the fit, zoom and pan combine, so the draw above and the pin pick below cannot disagree.
func _view_transform() -> Dictionary:
	var box := _fit_box()
	var margin := 16.0
	var fit: float = minf((_canvas.size.x - 2.0 * margin) / maxf(1.0, box.size.x),
		(_canvas.size.y - 2.0 * margin) / maxf(1.0, box.size.y))
	var view_scale := fit * _zoom
	return {"scale": view_scale,
		"origin": (_canvas.size - box.size * view_scale) * 0.5 - box.position * view_scale + _pan}


## Pixels per dp: the phone's density-based scale, 1.0 on the desktop and tablet (the map overlay's `_pin_unit`).
func _pin_unit() -> float:
	return DccTheme.phone_scale() if DccTheme.is_phone() else 1.0


## Whether the town's settlement has a linked vault note, one engine call (`vault_entity_summary`; `link_count` is 0
## while the engine is generating or when the vault is not connected: absent is white, never a guessed orange). Every
## derived pin here shares it: a citadel or a church has no vault entity of its own, so the pin speaks for its town.
func _settlement_has_note() -> bool:
	var tid := int(_settlement.get("tid", 0))
	return tid != 0 and int(bridge.vault_entity_summary("settlement", tid).get("link_count", 0)) > 0


## The derived pins of the current layout: `[{kind, at}]` with `at` in model metres, from what the layout already holds
## (nothing is a new entity): the citadel (its keep, else its wall), one per place of worship (its first building), the
## harbour point, each market centre and one for the farmland (its largest field). A layout key that is absent draws no
## pin, never a pin at the origin. Wells are mapped by `PinMarker.pictogram_for` but not pinned: a town holds dozens.
func _pins() -> Array:
	var out: Array = []
	var keep: PackedVector2Array = _layout.get("citadel_keep", PackedVector2Array())
	var wall: PackedVector2Array = _layout.get("citadel_wall", PackedVector2Array())
	if keep.size() >= 3:
		out.append({"kind": "citadel", "at": _centroid(keep)})
	elif wall.size() >= 3:
		out.append({"kind": "citadel", "at": _centroid(wall)})
	for sv in _layout.get("worship_sites", []):
		var polys: Array = (sv as Dictionary).get("polys", [])
		if not polys.is_empty() and (polys[0] as PackedVector2Array).size() >= 3:
			out.append({"kind": "worship", "at": _centroid(polys[0])})
	if _layout.has("harbour_pt"):
		out.append({"kind": "harbour", "at": _layout["harbour_pt"]})
	for c in _layout.get("market_centers", PackedVector2Array()):
		out.append({"kind": "market", "at": c})
	var best: PackedVector2Array = PackedVector2Array()
	var best_area := 0.0
	for f in _layout.get("farmland", []):
		var fp: PackedVector2Array = f
		if fp.size() < 3:
			continue
		var a := absf(_area(fp))
		if a > best_area:
			best_area = a
			best = fp
	if best.size() >= 3:
		out.append({"kind": "farm", "at": _centroid(best)})
	out.append_array(_poi_pins())
	return out


## A user-placed POI counts as inside this town when it stands within this many metres of the layout's market anchor. Half
## of the map's site box (`MapOverlay.URBAN_SITE_BOX_KM`, 1.7 km): the layout is generated inside that box, so a POI
## farther out has no ground in this plan. A labelled judgement, not a measurement.
const POI_TOWN_RADIUS_M := 850.0

## The user-placed points of interest (Ruling EW item 4, CL-11) that stand inside this town, as pins:
## `[{kind, at, poi, id, has_note}]`, `kind` the POI's own kind key (so it takes its pictogram), `at` in model metres,
## `poi` its index in `poi_list()` (the selection handle). **The map's own town transform, inverted**
## (`MapOverlay._draw_urban_layouts`): map point = settlement cell + 0.5 + R(orient) * (model - pin) / metres-per-cell,
## so a POI's model point is `pin + R(-orient) * (map point - settlement cell - 0.5) * metres-per-cell`. `pin` is the
## market except where Ruling FK's harbour front moved it toward the sea (then the box centre); a layout without the key
## falls back to the market. Empty, never a guess, when the layout has no `market` anchor, the settlement has no cell,
## or the engine reports no cell size.
func _poi_pins() -> Array:
	var out: Array = []
	if _layout.is_empty() or not _layout.has("market") or not _settlement.has("x") or not _settlement.has("y"):
		return out
	var km: float = float(bridge.world_crs().get("cell_km", 0.0))
	if km <= 0.0:
		return out
	var m_per_cell := km * 1000.0
	var anchor: Vector2 = _layout.get("pin", _layout["market"])
	var rot := float(_layout.get("orient", 0.0))
	var c := cos(-rot)
	var s := sin(-rot)
	var base := Vector2(float(_settlement["x"]) + 0.5, float(_settlement["y"]) + 0.5)
	for p in bridge.poi_list():
		var pd: Dictionary = p
		var d := (Vector2(float(pd.get("x", 0.0)), float(pd.get("y", 0.0))) - base) * m_per_cell
		if d.length() > POI_TOWN_RADIUS_M:
			continue
		var at := anchor + Vector2(d.x * c - d.y * s, d.x * s + d.y * c)
		var linked := int(bridge.vault_entity_summary("poi", int(pd.get("id", 0))).get("link_count", 0)) > 0
		out.append({"kind": String(pd.get("kind", "")), "at": at, "poi": int(pd.get("index", -1)),
			"id": int(pd.get("id", 0)), "has_note": linked})
	return out


## The mean of a polygon's vertices: enough to put a pin on a building or a field (an area centroid is not needed).
static func _centroid(poly: PackedVector2Array) -> Vector2:
	var s := Vector2.ZERO
	for p in poly:
		s += p
	return s / float(maxi(poly.size(), 1))


## A polygon's signed area (shoelace), for choosing the largest field.
static func _area(poly: PackedVector2Array) -> float:
	var a := 0.0
	for i in poly.size():
		var p := poly[i]
		var q := poly[(i + 1) % poly.size()]
		a += p.x * q.y - q.x * p.y
	return a * 0.5


## The pins as `PinMarker` items under view transform `vt`: `{id: index in _pins(), r, pos: the TIP in canvas px}`.
func _pin_items(pins: Array, vt: Dictionary, pr: float) -> Array:
	var items: Array = []
	for i in pins.size():
		items.append({"id": i, "r": pr, "kind": String(pins[i]["kind"]),
			"pos": (vt["origin"] as Vector2) + (pins[i]["at"] as Vector2) * float(vt["scale"])})
	return items


## The CIRCLES-style slide of `pins` under view transform `vt`: `{pin index: screen offset}` for the discs that move
## (`PinMarker.fan_offsets`, the algorithm the map's landmarks use); `{}` for pins, which tilt instead (`_pin_tilts`, Ruling
## FA). Keyed on the pin's index in `_pins()`, which is stable across a pan, so it cannot jitter; read by the draw and by
## `pin_at`, so the picked disc is the drawn one.
func _pin_nudges(pins: Array, vt: Dictionary, pr: float, circles: bool) -> Dictionary:
	return PinMarker.fan_offsets(_pin_items(pins, vt, pr), circles)


## Ruling FA: the PIN-style tilt of `pins` under `vt`: `{pin index: radians about the tip}` for pins that overlap another
## (`PinMarker.tilt_angles`, the rule the map's landmarks share: a pair +/-45 degrees, three or more a fan); `{}` for circles.
## Read by the draw and by `pin_at`, so the picked head is the drawn one.
func _pin_tilts(pins: Array, vt: Dictionary, pr: float, circles: bool) -> Dictionary:
	return {} if circles else PinMarker.tilt_angles(_pin_items(pins, vt, pr), DccSettings.marker_icon_set())


## pin rings (FA follow-up): `{pin index: Vector2(tilt radians, outer-ring lift px)}` for the pins that fan (`PinMarker.fan_layout`: from five
## pins on one place the rest stand on rings further out, and two fans that would collide merge into one); `{}` for circles. The
## draw and `pin_at` read this one answer, so the picked head is the drawn one.
func _pin_layout(pins: Array, vt: Dictionary, pr: float, circles: bool) -> Dictionary:
	return {} if circles else PinMarker.fan_layout(_pin_items(pins, vt, pr), DccSettings.marker_icon_set())


## The outer-ring lift (canvas px) of pin `i` of `_pins()` as drawn now; 0 for a pin on ring 0, a lone pin, a bad index and circles.
func pin_lift(i: int) -> float:
	var pins := _pins()
	if i < 0 or i >= pins.size() or _layout.is_empty():
		return 0.0
	var lay := _pin_layout(pins, _view_transform(), PIN_HEAD_R * _pin_unit(), DccSettings.markers_are_circles())
	return (lay.get(i, Vector2.ZERO) as Vector2).y


## The tilt (radians, about the tip) of pin `i` of `_pins()` as drawn now; `0.0` for a lone pin, a bad index and the circles
## style. What a probe reads, as it reads `pin_tip`.
func pin_tilt(i: int) -> float:
	var pins := _pins()
	if i < 0 or i >= pins.size() or _layout.is_empty():
		return 0.0
	return float(_pin_tilts(pins, _view_transform(), PIN_HEAD_R * _pin_unit(), DccSettings.markers_are_circles()).get(i, 0.0))


## The DRAWN tip (pin: always the exact place, Ruling FA) or centre (circle, slide included) of pin `i` of `_pins()` in canvas px; `Vector2.INF` for a bad index.
## What a probe reads to click a nudged pin and to check its leader's true end.
func pin_tip(i: int) -> Vector2:
	var pins := _pins()
	if i < 0 or i >= pins.size() or _layout.is_empty():
		return Vector2.INF
	var vt := _view_transform()
	var nudge := _pin_nudges(pins, vt, PIN_HEAD_R * _pin_unit(), DccSettings.markers_are_circles())
	return (vt["origin"] as Vector2) + (pins[i]["at"] as Vector2) * float(vt["scale"]) + (nudge.get(i, Vector2.ZERO) as Vector2)


## The pin under canvas point `pos`, as its index in `_pins()` (the nearest by `PinMarker.axis_distance`), or -1. The
## footprint is `PinMarker.hit` (head and stem) at the radius `_draw_canvas` draws, widened to the 44 dp floor on a touch
## form: the same two functions the map overlay's landmark pick uses.
func pin_at(pos: Vector2) -> int:
	if _layout.is_empty():
		return -1
	var vt := _view_transform()
	var pr := PIN_HEAD_R * _pin_unit()
	var pad := PinMarker.touch_pad(pr, _pin_unit()) if DccTheme.is_touch() else PinMarker.HIT_PAD
	var circles := DccSettings.markers_are_circles()   ## the footprint follows the drawn style (owner request 2026-11-14)
	var best := -1
	var best_d := INF
	var pins := _pins()
	var nudge := _pin_nudges(pins, vt, pr, circles)
	var lay := _pin_layout(pins, vt, pr, circles)
	for i in pins.size():
		var tip: Vector2 = (vt["origin"] as Vector2) + (pins[i]["at"] as Vector2) * float(vt["scale"]) \
			+ (nudge.get(i, Vector2.ZERO) as Vector2)   ## the drawn head, nudge included
		var lo: Vector2 = lay.get(i, Vector2.ZERO)
		var ang := lo.x   ## the drawn pin's tilt about its tip (Ruling FA) and its outer-ring lift (pin rings (FA follow-up))
		var pkind := String(pins[i]["kind"])
		var iset := DccSettings.marker_icon_set()   ## a textured pin is hit as the drawn texture (`PinMarker.shape`)
		if PinMarker.hit_styled(tip, pr, pos, pad, circles, ang, pkind, iset, lo.y):
			var d := PinMarker.rank_distance(tip, pr, pos, circles, ang, pkind, iset, lo.y)
			if d < best_d:
				best = i
				best_d = d
	return best


## True once a touch long press on a pin has opened the card for the press in progress (see `_start_touch_hold`).
var _hold_fired := false
## Bumped by every press and release, so a hold timer started for an earlier press knows it is stale.
var _hold_token := 0

## The long-press hold, ms: the map overlay's own figure per form (`MapOverlay.touch_hold_ms`: the phone's 480, the tablet's
## 500), so a hold means the same here as on the map.
func _hold_ms() -> int:
	return 500 if DccTheme.is_tablet() else 480

## Touch (Ruling EO, kept): a TAP selects and the Context panel follows (the viewer has no chips of its own); a LONG PRESS
## opens the information card (the card on a tablet, the peek sheet on the phone) for the pin under the finger. The hold
## fires only while the finger is still down, has not travelled past the click slop, and is still on the same pin.
func _start_touch_hold(token: int) -> void:
	await get_tree().create_timer(float(_hold_ms()) / 1000.0).timeout
	if token != _hold_token or not _dragging or _press_travel > PIN_CLICK_SLOP:
		return
	var i := pin_at(_press_pos)
	if i < 0:
		return
	_hold_fired = true
	_select_pin(i, true, "touch")


## Selects the town or POI that pin `i` of `_pins()` stands for (the Context panel follows) and, when `card`, opens the
## information card with its NOTE section through the shell's one broker path (`DccApp.open_viewer_marker_card`, which is
## `ContextBroker.resolve`, the path the map's own click takes). A user-placed POI selects itself; every derived pin
## selects this town, as before. `source` is `"click"` or `"touch"`, as the map's request carries.
func _select_pin(i: int, card: bool, source: String) -> void:
	var host = get_parent()
	if host == null or not host.has_method("select") or _index < 0 or i < 0:
		return
	var hit_pin: Dictionary = _pins()[i]
	var kind := "settlement"
	var id := _index
	if hit_pin.has("poi"):
		kind = "poi"
		id = int(hit_pin["poi"])
	host.select(kind, id)
	if card and host.has_method("open_viewer_marker_card"):
		## Docked, this dialog is embedded in the main window, so the pin's place in the main window's space is the
		## dialog's `position` plus the canvas transform. Popped out, the window IS its own viewport and the card opens
		## inside it (`ContextBroker._card_host`): the anchor is the canvas transform alone, in the window's coordinates.
		var anchor := _canvas.get_global_transform_with_canvas() * pin_tip(i)
		if PopoutHost.dialog_host(host, self) == host:
			anchor += Vector2(position)
		host.open_viewer_marker_card(kind, id, anchor, source, self)


## Canvas input: wheel zoom about the cursor, left/middle drag pan, and the
## Android pinch. Every handled event is accepted so the enclosing scroll
## container does not also act on it.
func _on_canvas_input(event: InputEvent) -> void:
	## Wheel zoom centred on the cursor, and middle/left drag to pan — the
	## reference's `_cvZoomAt` and its pointer-drag handler.
	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.button_index == MOUSE_BUTTON_WHEEL_UP or mb.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			if not mb.pressed:
				return
			## Keep the point under the cursor fixed: the pan correction is
			## the same relation `ViewportHost._zoom_at()` uses.
			_zoom_by(ZOOM_STEP if mb.button_index == MOUSE_BUTTON_WHEEL_UP else 1.0 / ZOOM_STEP,
				mb.position)
			_canvas.accept_event()
		elif mb.button_index == MOUSE_BUTTON_LEFT or mb.button_index == MOUSE_BUTTON_MIDDLE:
			_dragging = mb.pressed
			## CL-3 (the viewer's half): a left press that releases within `PIN_CLICK_SLOP` of where it went down, on a
			## pin, selects this town (the one `select`; the Context panel follows, Note tab included). A press that
			## travels further was a pan and selects nothing.
			if mb.button_index == MOUSE_BUTTON_LEFT:
				if mb.pressed:
					_press_pos = mb.position
					_press_travel = 0.0
					_hold_fired = false
					_hold_token += 1
					if DccTheme.is_touch() and pin_at(_press_pos) >= 0:
						_start_touch_hold(_hold_token)
				elif _hold_fired:
					_hold_fired = false   ## the long press already opened the card: its lift selects and opens nothing
				elif _press_travel <= PIN_CLICK_SLOP and pin_at(_press_pos) >= 0:
					_hold_token += 1
					_select_pin(pin_at(_press_pos), not DccTheme.is_touch(), "click")
			_canvas.accept_event()
	elif event is InputEventMouseMotion and _dragging:
		_press_travel += (event as InputEventMouseMotion).relative.length()
		_pan += (event as InputEventMouseMotion).relative
		_view_canvas = _canvas.size
		_canvas.queue_redraw()
		_canvas.accept_event()
	elif event is InputEventMagnifyGesture:
		## Android's two-finger pinch, which reaches here because
		## `project.godot` turns `pointing/android/enable_pan_and_scale_gestures`
		## on. Anchored on the gesture's own centre, exactly as the wheel is
		## anchored on the cursor -- so the street under the fingers stays under
		## them. `accept_event()` matters more here than anywhere else in this
		## file: without it the pinch keeps travelling and the ScrollContainer
		## underneath takes the second half of the gesture (the canvas's own
		## "one primary gesture per region" rule).
		var mg := event as InputEventMagnifyGesture
		## Godot 4.7.2 delivers a gesture sent through `Input.parse_input_event` (Android's gesture handler) twice in
		## one frame, so one pinch of factor f zoomed f squared (`ViewportHost._input`'s magnify arm, which this guard
		## copies). The repeat is the same frame, centre and factor; two genuine pinches in one frame differ and both apply.
		var sig := [Engine.get_process_frames(), mg.position, mg.factor]
		if sig == _last_magnify_sig:
			_canvas.accept_event()
			return
		_last_magnify_sig = sig
		_zoom_by(mg.factor, mg.position)
		_canvas.accept_event()


# -- legend and info panel ----------------------------------------------------

## Rebuilds the legend and the info column from `_layout`. Swatches appear only
## for things this town has (plaza, wall), and every figure is read from the
## layout, never recomputed, so it cannot drift from what ran. With no layout it
## shows the reason from `_no_layout_reason` alone.
func _rebuild_side() -> void:
	for n in _legend.get_children():
		_legend.remove_child(n)
		n.queue_free()
	for n in _info.get_children():
		_info.remove_child(n)
		n.queue_free()

	_refresh_banner()
	if _layout.is_empty():
		DccWidgets.note(_info, _no_layout_reason())
		return

	var leg := DccWidgets.section(_legend, "Legend")
	## CL-1: in the map look the swatches take that look's own colours (a legend that shows the ink plan's
	## palette beside a map-look plan would be a lie), from the same constants the draw reads.
	var lk = DRAW._look_script()
	var map_look: bool = DRAW.look_is_map()
	var ground_c: Color = lk.ground_of(_layout)
	_swatch(leg, lk.ROOF if map_look else DRAW._roof_color(0.62), "Rooftops",
		"One per building footprint, each a slightly different weathered shade (buildBuildings).")
	_swatch(leg, lk.dirt_of(ground_c) if map_look else DRAW.BLOCK_GROUND, "Block ground",
		"The built interior between streets (buildBlocks).")
	## Only when the town has one: a site with no primary to widen gets no
	## plaza, and a swatch for a colour that is not on screen is a lie.
	if _layout.has("plaza") or not (_layout.get("markets", []) as Array).is_empty():
		_swatch(leg, lk.PLAZA if map_look else DRAW.PLAZA_GROUND, "Open squares",
			"The market place and the specialised markets, swept clear of lots.")
	## The wall is the ladder's verdict, so its swatch appears only when this
	## settlement was actually walled -- and in the colour its own style got.
	if _layout.has("wall_ring"):
		var wstyle := String(_layout.get("wall_style", "curtain"))
		var wcol: Color = DRAW.WALL_PALISADE if wstyle == "palisade" \
			else (DRAW.WALL_DITCH if wstyle == "ditch" else (lk.STONE if map_look else DRAW.WALL_STONE))
		_swatch(leg, wcol, "The circuit",
			"A %s wall with its gates (buildWall)." % wstyle)
	## Only when the town has one (a hamlet or a `"none"` rite builds none),
	## named by its own rite so the legend says which form is on screen.
	var worship: Array = _layout.get("worship_sites", [])
	if not worship.is_empty():
		_swatch(leg, DRAW.WORSHIP_ROOF, "Place of worship",
			"%s: %s (buildFaithSites)." % [_worship_label(worship[0]),
				String((worship[0] as Dictionary).get("prov", ""))])
	_swatch(leg, lk.STREET if map_look else DRAW.FILL_PRIMARY, "Primary streets",
		"The arterial backbone (buildPrimaries).")
	_swatch(leg, lk.STREET if map_look else DRAW.FILL_OTHER, "Streets and lanes", "Organic growth (grow).")
	_swatch(leg, DRAW.DISTRICT_FILL["market"], "District tints",
		"On the lots: market, burgher, artisan, riverside craft, harbour, suburb, "
		+ "agrarian (assignDistricts), and the faubourg: the poor quarter built "
		+ "against the wall's outer face. The swatch is the market tint; each district "
		+ "draws in its own.")
	_swatch(leg, ground_c.lerp(lk.FIELD_TONE, lk.FIELD_MIX) if map_look else DRAW.FARM_FIELD, "Farmland",
		"The strip or ring fields outside the town.")
	_swatch(leg, lk.SEA if map_look else DRAW.WATER, "Water", "The site's own water — the map's river or coast.")
	_swatch(leg, DRAW.MARKET, "Market anchor",
		"The point the town organises around.")
	_swatch(leg, DRAW.ROUTE_END, "Approach roads",
		"Where the roads running to the town meet the frame.")

	_build_frozen_section()
	_build_town_plan()

	var sec := DccWidgets.section(_info, "Settlement")
	_field(sec, "Name", String(_settlement.get("name", "—")))
	_field(sec, "Class", String(_settlement.get("kind", "—")).capitalize())
	_field(sec, "Population", str(int(_settlement.get("population", 0))))

	var site := DccWidgets.section(_info, "Site")
	_field(site, "Site kind", String(_layout.get("site_kind", "—")))
	_field(site, "Market placed by", String(_layout.get("market_prov", "—")))
	_field(site, "Real map water", "yes" if _layout.get("uses_real_water", false) else "no — synthetic")
	_field(site, "Real map relief", "yes" if _layout.get("uses_real_terrain", false) else "no — synthetic hills")
	_field(site, "Box", "%.0f × %.0f m" % [float(_layout.get("wm", 0)), float(_layout.get("hm", 0))])

	var gen := DccWidgets.section(_info, "Generation")
	_field(gen, "Target population", str(int(_layout.get("pop_target", 0))))
	## The head count `generate()` derives, 5.2 per built non-churchyard lot --
	## what the town actually houses, against what was asked for.
	_field(gen, "Housed", "%d in %d built lots"
		% [int(_layout.get("pop", 0)), int(round(float(_layout.get("pop", 0)) / 5.2))])
	_field(gen, "Inferred age", "%d years" % int(_layout.get("settlement_age_years", 0)))
	## `computeMetrics.totalLen` on the final graph, not `grow`'s own return --
	## the live network after the lane passes, `removeWaterCrossings`,
	## `privatizeAlleys` and `clearFortZone` have each removed edges from it.
	_field(gen, "Street network", "%.0f m live, %.0f m target"
		% [float(_layout.get("street_len_m", 0)), float(_layout.get("target_len_m", 0))])
	_field(gen, "Urban radius", "%.0f m" % float(_layout.get("max_rf_m", 0)))
	_field(gen, "Street segments", str(int(_layout.get("edge_count", 0))))
	_field(gen, "Blocks", str((_layout.get("blocks", []) as Array).size()))
	_field(gen, "Parcels", str((_layout.get("parcels", []) as Array).size()))
	_field(gen, "Buildings", str((_layout.get("buildings", []) as Array).size()))
	_field(gen, "Wall", "%s circuit, %d gates"
		% [String(_layout.get("wall_style", "—")),
			(_layout.get("wall_gates", PackedVector2Array()) as PackedVector2Array).size()] \
		if _layout.has("wall_ring") \
		else "none — %s on the wall ladder" % String(_layout.get("wall_spec", "?")))
	## Count and form, read off the sites themselves. "None" with its two
	## reasons rather than a bare 0: `generate` builds no site for a hamlet or
	## for a culture whose rite is none, and the layout does not say which.
	_field(gen, "Places of worship",
		("%d · %s" % [worship.size(), _worship_label(worship[0])]) if not worship.is_empty()
		else "none — a hamlet, or a culture with no rite")
	_field(gen, "Markets", str((_layout.get("markets", []) as Array).size()))
	_field(gen, "Farm plots", str((_layout.get("farmland", []) as Array).size()))

	## `§ STAGES`, not `§ WHAT PRODUCED THIS` (2026-09-05). Every section title
	## the canvases carry is a noun phrase -- `§ TOOLS`, `§ LAYERS`,
	## `§ RESULTS`, `§ BRUSH · GLOBAL` in the DCC Environment markup; `STATUS`,
	## `RECENT WORLDS`, `AUTOSAVE`, `STORAGE LOCATIONS` in `06-phone.md` §6.6's
	## `head` rows -- and none is a question. The section reads the engine's own
	## `stages` array, so `Stages` is also what it literally is. No other call
	## site used the old string (grepped repo-wide before the change).
	var stages := DccWidgets.section(_info, "Stages")
	var ran := ""
	for s in _layout.get("stages", PackedStringArray()) as PackedStringArray:
		ran += "· " + s + "\n"
	DccWidgets.note(stages, ran.strip_edges())
	## **Corrected 2026-09-05, and again 2026-09-24 (audit B14c).** The count
	## was hard-coded "Ten" after `urban_bridge.rs::layout_dict` grew to twelve
	## entries (details, harbour, crossings), so it is now read off the array.
	## And "all 29" hid the three stages this port adds to
	## `cartalith_urban::generate` (Ruling H's wall-side lots and courtyard
	## rings, Ruling I's citadel -- `generate.rs`'s own module doc). The
	## not-drawn list named the crossings as "one bridge field away" after
	## those fields arrived (2026-09-05; the water is released at them, but no
	## deck or ford band is drawn) and omitted the harbour works (`piers`,
	## `mole`, `harbour_defence`), which no layout key carries.
	var n_stage_lines := (_layout.get("stages", PackedStringArray()) as PackedStringArray).size()
	DccWidgets.note(stages,
		("%d lines above, and more stages behind them. The town is laid out by the "
			% n_stage_lines)
		+ "reference generator's own 29 stages, in its own order, plus three this "
		+ "port adds (lots built against both faces of the wall, courtyard blocks "
		+ "in the outer ring of an organic town, and a citadel on the wall of the "
		+ "largest organic towns). The lines "
		+ "above are the stages whose output is visible in this window, each "
		+ "saying what it actually produced.")
	DccWidgets.note(stages,
		"Some of the model's own layers are generated and not drawn: the river "
		+ "crossings (the plan leaves the water open where a road crosses it, but "
		+ "draws no bridge deck or ford band), the civic hall and games buildings, "
		+ "and the harbour's piers, mole and defences. Places of worship are drawn, "
		+ "each in its own rite's form. The "
		+ "hinterland clutter — garden and orchard trees, wells, the market cross, "
		+ "fences, the working yards' props — is drawn.")
	DccWidgets.note(stages,
		"Nothing on screen is ahead of the generator any more. A rooftop was a "
		+ "whole parcel until 2026-09-02; it is now buildBuildings' own "
		+ "footprint, with the grammar its district calls for and the ridge "
		+ "line the engine laid, and a lot with no roof on it is a lot the "
		+ "engine left empty.")
	## Gated on the wall ladder's own "none" (audit B14e), not on the ring's
	## absence: a rung above "none" whose circuit was not built is a different
	## case, and this sentence ("that is the ladder's verdict") would be false
	## for it. `um_wall_spec` is the ladder.
	if String(_layout.get("wall_spec", "")) == "none":
		DccWidgets.note(stages,
			"This settlement has no wall, and that is the wall ladder's verdict on "
			+ "its tier, function, threat, wealth, age and command of ground — "
			+ "not a missing stage. A town of 1,200 or 260 years gets stone; a "
			+ "hamlet on flat ground gets nothing.")

	## Legend and info are both rebuilt here, so this is where the touch fit
	## belongs -- see `place_editor_window.gd`'s own call for the reasoning.
	if _phone:
		var host := get_parent()
		if host != null and host.has_method("phone_fit"):
			host.phone_fit(self, 1.0)


## `§ TOWN PLAN` -- Ruling J (owner, 2026-09-12): *"a menu to modify city types
## and be able to regenerate a specific settlement at will."*
##
## **What "city type" means here, read at the symbols, not invented.** Two
## real generator inputs pick a town's plan: the culture profile
## (`cartalith_urban::CULTURE_PROFILES` -- medieval, venus) and the rule set
## (`DEFAULT_RULES` or a named preset, `market_town`). Both were world-level or
## hard-coded until this section; each is now also a per-settlement override
## stored beside walls and age in `place_extras`. The size tier (hamlet ..
## metropolis) is the place editor's Classification and is NOT repeated here --
## it moves territory and roads, which a town plan must not. Nor is the
## GDScript-only `SettlementTypeStore` (a drop-time field bundle).
##
## **New variant** (named Regenerate until Ruling HA Q5). `urban_layouts()` keeps no cache and is
## deterministic, so re-running it with unchanged inputs redraws the same town
## (`place_editor_window.gd::_build_layout`'s own finding). The button
## therefore bumps a stored `variant` that re-keys this settlement's seed and
## nothing else; "Original" returns to the position-derived seed. Every change
## here re-runs exactly this one settlement and drops exactly its entry in the
## map's town cache (`map_overlay.gd::forget_urban_layout`).
##
## No canvas draws this control: it is built from this window's own
## vocabulary -- a `§` section of `DccWidgets.choice` rows, the same helper
## `place_editor_window.gd`'s Settlement fabric uses for Walls.
func _build_town_plan() -> void:
	var d := bridge.civ_settlement_details(_index)
	var opts := bridge.urban_town_plan_options()
	if d.is_empty() or opts.is_empty():
		return
	var sec := DccWidgets.section(_info, "Town plan")

	var cultures: Array = opts.get("cultures", [])
	var cur_culture := String(d.get("culture", ""))
	if cur_culture == "":
		cur_culture = String(opts.get("default_culture", ""))
	## Items read the profile id ("Medieval", "Venus"); its full name -- up to
	## 48 characters -- is the item's tooltip, since the closed dropdown gets
	## about 100 px of this 264 px column.
	var c_names := []
	var c_sel := 0
	for i in cultures.size():
		c_names.append(String(cultures[i]["id"]).capitalize())
		if String(cultures[i]["id"]) == cur_culture:
			c_sel = i
	var c_ob := DccWidgets.choice(sec, "Culture", c_names, c_sel,
		func(i: int): _set_plan({"culture": String(cultures[i]["id"])}),
		"The culture profile the town is planned with. Unset, a town is planned as medieval: a faction's culture names its settlements but is not a town plan, so this is the only way to get another.")
	## Corrected 2026-09-24 (audit B14d), re-checked against the reference the
	## same day. Faction cultures DO exist (the roster's `culture`, which drives
	## naming since `c4435ee`). The reference passes that key into the town
	## generator, but it is a naming culture (common, imperial, ...) and
	## `resolveProfile` sends every one of them to medieval -- the same answer
	## `urban_adapter::run_layout` gets by passing only `PlaceOverrides::culture`.
	## The old text said no faction-culture table existed.
	for i in cultures.size():
		c_ob.set_item_tooltip(i, String(cultures[i]["name"]))
	_fit_column(c_ob)

	var r_ids := ["", "default"]
	var r_names := ["World rules", "Default rules"]
	for p in opts.get("rules_presets", []) as Array:
		r_ids.append(String(p["id"]))
		r_names.append(String(p["name"]))
	var r_sel := maxi(0, r_ids.find(String(d.get("rules_preset", ""))))
	var r_ob := DccWidgets.choice(sec, "Rule set", r_names, r_sel,
		func(i: int): _set_plan({"rules_preset": String(r_ids[i])}),
		"World rules follows the Generation rules window. Any other choice pins this settlement to that rule set, whatever the window says.")
	_fit_column(r_ob)

	## The same stored field the place editor's Settlement fabric edits, so the
	## two surfaces cannot disagree -- one field, two views.
	var walls := int(d.get("walls", -1))
	var w_ob := DccWidgets.choice(sec, "Walls", ["Auto", "No fortifications", "Fortified"],
		0 if walls < 0 else (1 if walls == 0 else 2),
		func(i: int): _set_walls(-1 if i == 0 else (0 if i == 1 else 1)),
		"Auto is _umWallSpec's verdict. The venus profile is meant to be unwalled; set No fortifications for it.")
	_fit_column(w_ob)

	var variant := int(d.get("variant", 0))
	var vrow := HBoxContainer.new()
	vrow.add_theme_constant_override("separation", 8)
	vrow.custom_minimum_size.y = DccTheme.role_px("row_min_h") if DccTheme.is_tablet() else 24
	var vkey := DccTheme.label("Variant", "text_secondary", DccTheme.FS_SMALL)
	vkey.custom_minimum_size.x = PLAN_KEY_W
	vrow.add_child(vkey)
	vrow.add_child(DccTheme.mono_label("original" if variant == 0 else "#%d" % variant, "text", DccTheme.FS_SMALL))
	sec.add_child(vrow)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	sec.add_child(row)
	## Ruling HA Q5: today's Regenerate is "New variant" (it re-keys the seed and draws a different town); the action
	## that keeps the settings and applies today's rules is the Frozen town section's "Re-lay with current rules".
	var regen := DccWidgets.action(row, "New variant", func(): _set_plan({"variant": variant + 1}), true)
	regen.name = "NewVariant"
	regen.tooltip_text = "Re-plan this settlement alone with a new seed: a different town. No other settlement, road or border is touched. A frozen town asks first."
	if variant != 0:
		DccWidgets.action(row, "Original", func(): _set_plan({"variant": 0}))


## The Town plan's key column. Its four keys are single short words, and the
## section body is ~197 px wide (measured), so `FIELD_KEY_W`'s 116 would leave a
## dropdown 73 px -- "Medie" -- where this leaves ~125.
const PLAN_KEY_W := 64

## A `DccWidgets.choice` row sized for this 264 px column. This column sits
## under a horizontally-disabled ScrollContainer, which folds a child's minimum
## width into its own (MISTAKES.md): at the helper's defaults -- a 132 px label
## and a dropdown as wide as its longest item -- the Town plan widened the
## whole column and squeezed the plan from 676 to 436 px of 940. So: a short
## key, and the dropdown takes what is left, ellipsising rather than growing.
func _fit_column(ob: OptionButton) -> void:
	ob.clip_text = true
	ob.fit_to_longest_item = false
	ob.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	var key := ob.get_parent().get_child(0) as Control
	key.custom_minimum_size.x = PLAN_KEY_W
	key.size_flags_horizontal = Control.SIZE_FILL


## Applies Town plan fields (culture, rule set, variant) to this settlement and,
## if the engine accepted them, regenerates it on the next idle frame.
func _set_plan(fields: Dictionary) -> void:
	if bridge.civ_set_town_plan(_index, fields):
		## A frozen town asks first (Ruling HA Q5): Re-lay applies the new settings, Keep leaves the frozen drawing.
		if not ask_relay_frozen(self, bridge, _index, func(): _reload(true)):
			_regenerate.call_deferred()


## Writes the wall override (-1 auto, 0 none, 1 fortified) through the same
## stored field the place editor edits, then regenerates if accepted.
func _set_walls(w: int) -> void:
	if bridge.civ_edit_settlement(_index, {"walls": w}):
		if not ask_relay_frozen(self, bridge, _index, func(): _reload(true)):
			_regenerate.call_deferred()


## Re-runs this one settlement's layout, keeping the camera, and drops only its
## entry from the map's town cache.
func _regenerate() -> void:
	var got := bridge.urban_layouts(PackedInt32Array([_index]))
	_layout = got[0] if got.size() > 0 else {}
	var host := get_parent()
	if host != null and "viewport" in host and host.viewport != null:
		host.viewport.forget_urban_layout(_index)
	_canvas.queue_redraw()
	_rebuild_side()


## The sentence the info column shows when there is no layout: no world, no
## selection, or the engine's open-water refusal. Always a reason, never blank.
func _no_layout_reason() -> String:
	if not bridge.has_world:
		return "No world yet — generate one first."
	if _settlement.is_empty():
		return "No settlement selected."
	return ("No layout for this settlement. The engine refuses one when the "
		+ "settlement's own 1.7 × 1.25 km box is open water (a mid-lake or "
		+ "mid-sea pin has no shore to build on) — the reference's own "
		+ "`_umModelFor` refusal, which leaves the bare pin standing.")


## One legend row, against `05-right-dock-and-bars.md` §1.8's — the paint
## legend, which is the only legend the canvases draw:
##
## | canvas (`rdPaint` legend row) | here |
## |---|---|
## | `min-height:var(--row)` (28 px pointer, 44 px touch) | `role_px("row_min_h")` on tablet, 28 otherwise |
## | `gap:9px` | separation 9 |
## | swatch `10×10px; border-radius:3px` | a `Panel` at `DccTheme.flat(color, 3)` — a `ColorRect` cannot round a corner |
## | value name, `var(--body)` | `DccTheme.label(name, "text")` |
## | `padding:2px 4px` | the section's own body padding (`DccWidgets.section`) |
##
## **The name is a name now, and the sentence is the tooltip.** Every one of
## these rows used to be a whole clause of micro-text in `text_dim` — "Rooftops
## — one per building footprint, each a slightly different weathered shade" — in
## a 264 px column. The canvas's legend value is `temperate forest`: a name, at
## body ink, on one row. That is the part of this legend nobody had drawn, and
## deriving it is what the 2026-09-05 ruling asks for. Nothing was deleted; each
## sentence moved to the row's `tooltip_text`.
##
## **The canvas's fourth cell has no honest content here, so there is none.**
## Its row ends `spacer` + a per-value painted count at `var(--m2)`/`var(--dim)`.
## This legend's equivalent counts — blocks, parcels, buildings, markets, farm
## plots — are already rows of the `§ GENERATION` section a few lines below in
## the same column, and several swatches (Water, Market anchor, Approach roads)
## have no count at all. A column that is empty on a third of its rows and a
## duplicate on the rest is worse than no column: `MISTAKES`' rule is to omit
## the field rather than fill it with something plausible.
##
## **Not derived, because nothing settles it:** the canvas's legend rows are
## *interactive* (click arms that paint value, and the armed row takes
## `var(--wash)` behind it and `var(--acc)` ink). These rows arm nothing —
## there is no per-layer visibility toggle on this canvas to arm — so the
## armed/unarmed pair is left unimplemented rather than faked as a hover.
func _swatch(parent: Control, color: Color, name: String, tip: String = "") -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 9)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if DccTheme.is_tablet() else 28
	row.tooltip_text = tip
	## `Panel` over `ColorRect` for the 3 px radius the canvas specifies.
	## `mouse_filter` stays default so the row's own tooltip is what surfaces,
	## rather than the swatch swallowing the hover with no tooltip of its own.
	var sw := Panel.new()
	sw.add_theme_stylebox_override("panel", DccTheme.flat(color, 3))
	sw.custom_minimum_size = Vector2(10, 10)
	sw.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	sw.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(sw)
	var lb := DccTheme.label(name, "text", DccTheme.FS_SMALL)
	lb.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	lb.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	lb.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(lb)
	parent.add_child(row)


## One key/value readout, against the two read rows the canvases do specify:
## `06-phone.md` §6.7's Inspector drawer (`Key 9.5px mono, .14em, var(--dim)`;
## `value 11px mono, var(--ink), right`) and §6.6's `read` row type
## (`min-height:42px`; key `9.5px mono, .1em, var(--dim)`; value `10.5px mono`,
## right-aligned).
##
## Derived from them, and each is a change:
##
## - **The value is mono.** It was proportional. Both canvas read rows set every
##   value in mono, text ones included — §6.7 puts `lithology`, `biome` and
##   `Kess basin` there beside the numbers — and this panel is all readouts:
##   nothing in it is editable.
## - **The row has a height.** It had none, so a one-line row was as tall as its
##   font. `--row` is 28 px on a pointer and 44 on touch
##   (`01-frame-and-tokens.md`); `role_px("row_min_h")` is the shell's own name
##   for the second.
## - **The key column stays 116 px**, which is what `right_dock.gd`'s own
##   `_FIELD_LABEL_W` already is — the sibling surface this window's Settlement
##   block sits beside. It was already that number; stating it so a future
##   change moves both.
##
## **Not derived, because nothing settles it: what a read row does with a value
## too long for its column.** Every value in both canvas tables is short
## (`{slope}° · {aspect}°`, a biome name, a path), so their `right` alignment
## never has to wrap. Several values here are sentences — `no — synthetic
## hills`, `none — palisade on the wall ladder` — in a 264 px column against a
## 116 px key. Right-aligning them would wrap right-aligned prose, and
## ellipsising them would drop the half that carries the reason. So the
## alignment and the autowrap are **left exactly as they were**, and this
## paragraph is the record that the canvas's `right` was read and not applied.
## A worship site's display name: the generator's own `"name"` ("Temple",
## "Mosque"...), else its rite key capitalised -- `"name"` is absent for a rite
## outside the five the reference names (`FaithSite::name`), and the key is
## then the only true thing to show.
func _worship_label(site: Dictionary) -> String:
	return String(site.get("name", String(site.get("faith", "?")).capitalize()))


## Adds one key and value row to `parent`: the key in a fixed-width dim label, the value in a wrapping mono label. The
## row is the tablet's row height, else 28 px (judgement, source not recorded).
func _field(parent: Control, key: String, value: String) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if DccTheme.is_tablet() else 28
	var k := DccTheme.label(key, "text_dim", DccTheme.FS_SMALL)
	k.custom_minimum_size.x = FIELD_KEY_W
	k.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	row.add_child(k)
	var v := DccTheme.mono_label(value, "text", DccTheme.FS_SMALL)
	v.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	row.add_child(v)
	parent.add_child(row)

## MS-1 S4.5 (`window_represent.gd`): what a class swap carries across the window's rebuild: the town (`_index`, an index
## into `bridge.settlements()`, which a swap does not touch), the zoom (a multiple of the fit scale, so it means the same in
## any canvas) and the pan as a FRACTION of the canvas, because `_pan` is in canvas pixels and the canvas is a different size
## in the other class (a pixel pan would put the town off-centre). The canvas size is 0 before the first layout, so an unlaid
## window carries a zero pan (a real zero: it has not been dragged).
func represent_capture() -> Dictionary:
	var cs := _view_canvas
	var frac := Vector2(_pan.x / cs.x, _pan.y / cs.y) if cs.x > 0.0 and cs.y > 0.0 else Vector2.ZERO
	return {"open": visible, "index": _index, "zoom": _zoom, "pan": frac}

## The other half, on the NEW window. An open window opens onto the town (`open()` presents for the new class and resets the
## view), then, once the canvas has been laid out, the carried zoom and pan are applied. A closed one only keeps its town.
func represent_restore(bag: Dictionary) -> void:
	if bool(bag["open"]):
		open(int(bag["index"]))
		for k in 3:
			await get_tree().process_frame
		if not is_instance_valid(self):
			return
		_zoom = float(bag["zoom"])
		var frac: Vector2 = bag["pan"]
		_pan = Vector2(frac.x * _canvas.size.x, frac.y * _canvas.size.y)
		_view_canvas = _canvas.size
		_canvas.queue_redraw()
	else:
		_index = int(bag["index"])
