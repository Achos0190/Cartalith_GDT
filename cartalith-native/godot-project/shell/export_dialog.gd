extends AcceptDialog
## **The single-image export dialog** (`EXPORT_SCOPE.md` §7, milestone E5):
## `File ▸ Export ▸ Export map image…` (`menus.gd`, `ID_EXPORT_MAP_IMAGE`; also
## `Player map…` / `DM / full map…`, which open it with a layer preset, SM-3),
## opened by `DccApp.open_export_dialog()`. One flat PNG or JPEG of the whole map --
## the owner's *"a user generated monolithic image of the map ... just to be
## used outside of Cartalith in an image viewer"* (2026-09-06, top of the
## scope) -- at a ladder width, with the overlays Ruling AZ lists, in the
## colour space Ruling CB allows, written by `ExportOverlay.run`
## (`shell/export_overlay.gd`, E4) with progress and cancel.
##
## What it must never do:
##   * call `WorldGen` while a generation holds it -- every engine read goes
##     through `_estimate()`, which refuses while `bridge.generating`, and the
##     export itself only through `ExportOverlay.run`'s gated
##     `EngineBridge.export_session_*` wrappers;
##   * offer a size the device cannot hold without saying why: a size whose
##     largest band would not fit in reported free memory is disabled with the
##     figures (`size_refusal`), never silently clamped to a smaller one;
##   * invent a number: a measured time is shown only for the two widths it was
##     measured at, and a field the engine omits (`file_bytes`, free memory) is
##     dashed with its reason, not shown as 0;
##   * leave an export running behind a closed window: hiding the dialog
##     cancels it (`ExportOverlay.cancel`, which removes the partial file).
##
## One script with inline phone/desktop branches, the shape `DccApp.
## open_storage_locations()` and the other hand-built windows use:
## `DccWidgets.phone_window` decides, a phone gets a titled header and a
## scrolling body, and `DccWidgets.phone_present` opens it full-screen.
##
## **FORMAT (2026-10-18, E5 remainder).** PNG (default, ruling 26) or JPEG
## (Ruling AZ: "offer JPEG alongside PNG"), sent as `format`; a JPEG also sends
## `quality` from the QUALITY slider, which is shown only for JPEG (a quality on
## a PNG is refused by the engine, `export_options.rs::format_with_quality`).
## Every size is re-priced for the chosen format and quality: the engine's
## `file_bytes` for JPEG comes from measured JPEG exports
## (`export_raster_core.rs::estimate_jpeg_file_bytes`) and is labelled an estimate.
## The destination's extension follows the format (`.png` / `.jpg`). BigTIFF,
## which the engine also writes, is not offered: no owner asked for it in the
## dialog and it cannot carry Display P3 (labelled judgement).
##
## **Look override (2026-10-13).** The STYLE picker lists `Current look` plus
## `EngineBridge.looks()` (`WorldGen::list_looks`, the engine's own names,
## none invented). `Current look` sends no `style` key (the export reproduces
## the screen); a named look sends `style: {look: name}` (`export_options.rs::
## ExportStyle`), which the engine layers on a COPY of the appearance
## (`appearance_rebased`) and never writes to the session. The Render
## workspace's `STYLE_PRESETS` are NOT offered: they also set Painter (NPR)
## state, which `ExportStyle` (look/preset/ramp/tunables) cannot carry.
##
## **Overwrite confirmation (2026-10-13).** Export on an existing destination
## asks first through `DccWidgets.confirm` (the shell's text confirmation, which
## has a phone body); Cancel returns here with nothing written. The partial-file
## cleanup in `ExportOverlay` never sees a declined export because none starts.
##
## **PRINT SHEET (PDF), Ruling JV (2026-12-08).** A third FORMAT row, opened by
## `File ▸ Export ▸ Print sheet (PDF)…` (`select_format("pdf")`). The SIZE list
## gives way to a PAGE choice (A4/A3/A2/Letter, landscape or portrait); the map
## is exported exactly as a JPEG would be (same content, look and quality
## slider; sRGB only, the PDF declares DeviceRGB) at the ladder width
## `WorldGen::print_sheet_plan` picks for 300 dpi, to a temporary `.jpg` beside
## the destination, and `WorldGen::export_print_sheet` lays the page out around
## it (title, date, scale, scale bar, the world's biome legend;
## `print_sheet.rs`). The temporary file is removed on every exit path.

## Emitted when an export started from this dialog ends, with
## `ExportOverlay.run`'s dictionary (`ok`, `path`, ..., or `error` and
## `cancelled`). The probes wait on it.
signal export_finished(result: Dictionary)

const EXPORT_OVERLAY := preload("res://shell/export_overlay.gd")
const WindowRepresent := preload("res://shell/window_represent.gd")

## The widths offered when the engine cannot list its own (`export_raster_widths`,
## `export_raster_core.rs::BAKE_WIDTHS`) -- the same five rungs, copied so a dialog
## over an older binary still draws; the engine's list wins when present.
const FALLBACK_WIDTHS: Array[int] = [2048, 4096, 8192, 16384, 32768]

## The width the dialog selects first when it is affordable: 16K, the size the
## owner asked for first (*"a png at 16k or even 32k"*, 2026-08-25). Labelled
## judgement -- the request names both; 16K is the cheaper of the two.
const DEFAULT_WIDTH := 16384

## The FORMAT picker's rows, `[engine name, label, note]`, PNG first (ruling 26's
## format, the default). The engine names are `export_options.rs::FORMAT_NAMES`'.
const FORMATS := [
	["png", "PNG", "Lossless: every line and letter exactly as rendered. The larger file."],
	["jpeg", "JPEG", "Smaller, and lossy: fine lines and lettering soften slightly, more at lower quality. Full-resolution colour (no 4:2:0 subsampling), so thin coloured routes keep their hue."],
	["pdf", "Print sheet (PDF)", "One printable page: the map with a title, the date, its scale, a scale bar and a biome legend. The map is embedded as a JPEG at about 300 dpi for the page, in sRGB."],
]
## The PAGE picker's rows for a print sheet, `[engine name, label]`
## (`print_sheet.rs::PAGES`' names).
const PAPERS := [["a4", "A4 (210 x 297 mm)"], ["a3", "A3 (297 x 420 mm)"], ["a2", "A2 (420 x 594 mm)"], ["letter", "Letter (8.5 x 11 in)"]]
## The file extension each format's destination gets.
const FORMAT_EXT := {"png": "png", "jpeg": "jpg", "pdf": "pdf"}
## Must equal `export_stream.rs::JPEG_QUALITY_DEFAULT` (90, a labelled judgement
## there); the slider starts here and the engine applies the same default when
## no `quality` is sent.
const JPEG_DEFAULT_QUALITY := 90

## What `EXPORT_SCOPE.md` §5 "E4 batches C and D" measured for a whole export
## with overlays (seed 20260906, 2048 x 1311 grid, towns, ways, labels, icons,
## borders; one run each on the dev desktop, RX 7800 XT): wall time, and the
## file it wrote (the estimated band peak, 942 MB at both, is shown from
## the live estimate instead). **One run, one machine**: shown
## as "measured once on a desktop", never as a prediction for this device.
const MEASURED := {
	16384: "Measured once on a desktop: 17.4 s, 68.6 MB file.",
	32768: "Measured once on a desktop: 112.2 s, 170.1 MB file.",
}
## The same run for a JPEG at quality 90 (`_exportfull_probe.gd -- --format
## jpeg`, seed 20260906, 2048 x 1311, the same content; 2026-10-18, median of
## three runs (18.0 .. 18.3 s), dev desktop). 32K was not run for JPEG, so no
## line is shown there.
const MEASURED_JPEG := {
	16384: "Measured once on a desktop (JPEG, quality 90): 18.2 s, 14.2 MB file.",
}

## `export_options.rs::SettlementTier::ALL`'s names, largest first, with the
## words the dialog shows. `"all"` adds the additive villages.
const TIERS := [["metropolis", "Metropolises"], ["capital", "Capitals and up"],
	["city", "Cities and up"], ["town", "Towns and up"], ["village", "Villages and up"],
	["hamlet", "Hamlets and up"], ["all", "Everything, with the extra villages"]]
## Ruling AZ (2026-09-28): "the user picks a minimum settlement tier (default
## towns)". Must equal `export_options.rs::SettlementTier::DEFAULT`'s name.
const DEFAULT_TIER := "town"

## The overlay switches, `[content key, label, default, tooltip]`. Ruling AZ's
## v1 overlays (settlements, labels, roads and ways, icons, borders) default on,
## since the owner listed them as the export's content; `routes` (journey
## routes, not in AZ's list) defaults off. Labelled judgement for the defaults.
const LAYERS := [
	["ways", "Roads and ways", true, "The road and way network."],
	["labels", "Labels", true, "Place names."],
	["icons", "Icons", true, "Landmark and settlement icons."],
	["territory", "Borders", true, "Faction territory and province lines."],
	["coast", "Coastline", false, "The coastline, traced from the drawn sea and lake edge. Off by default."],
	["routes", "Journey routes", false, "Planned journey routes. Off by default."],
	## CP-6 (`COLOUR_PAINT_SCOPE.md` §7, Ruling EA item 15): the project's colour paint (CARTO ▸ Colours) is part of the
	## terrain picture, so it exports by default, as the screen shows it. Off draws the unpainted terrain. With no
	## paint in the project the switch changes nothing.
	["colour_paint", "Colour paint", true, "The colour paint on the map (CARTO > Colours), as the screen shows it. Off exports the terrain unpainted. Changes nothing when the project has no paint."],
]

## SM-3 (`STORY_MENUS_PROPOSAL.md` §3.1, Ruling CK): the File ▸ Export ▸ FOR
## THE TABLE presets, `id -> {title, off, note}`. `off` lists the `LAYERS` keys
## the preset switches off; every other layer, and Settlements, is switched on.
## **Player hides Journey routes and nothing else, because that is all this
## dialog can hide by audience**: its switches are whole layers (Ruling HV added Coastline: both presets switch it on, as they
## do every key not in `off`, so a table map carries the shore line), and
## nothing in the engine or the save marks one place, label or icon DM-only
## (§7 risk 7: "do not relabel it safe for players"). The note says so in the
## dialog itself, not only on the menu row. DM is every switch on.
const PRESETS := {
	"player": {"title": "Player map", "off": ["routes"],
		"note": "For players: everything the map shows except Journey routes. Only whole layers can be hidden, so a secret place on a shown layer is still exported."},
	"dm": {"title": "DM / full map", "off": [],
		"note": "DM preset: every layer on, Journey routes included."},
}

var _app: Node = null
var _bridge: Node = null
## The preset line under CONTENT; hidden when the dialog was opened plainly.
var _preset_note: Label
var _phone := false
## The phone header's title label (`DccWidgets.phone_head`), kept so a change of title (a preset, the print sheet)
## reaches the header too; null off the phone.
var _phone_title: Label = null
var _presented_once := false

var _sizes: OptionButton
var _size_note: Label
var _widths: Array[int] = []
## `export_image_estimate` per width from the last `refresh()`; `{}` where none.
var _estimates: Dictionary = {}
var _settle: CheckBox
var _tier: OptionButton
var _layer_boxes: Dictionary = {}
var _space: OptionButton
var _format: OptionButton
var _format_note: Label
## The QUALITY row (`DccWidgets.slider`'s parts); the row is visible only for JPEG.
var _quality_row: Control
var _quality: HSlider
var _look: OptionButton
## The SIZE section (hidden for a print sheet) and the PAGE section (shown only for one).
var _size_box: VBoxContainer
var _page_box: VBoxContainer
var _paper: OptionButton
var _orient: OptionButton
## The names behind `_look`'s rows after the first ("Current look"), from
## `EngineBridge.looks()` at build time.
var _look_names: Array = []
## The overwrite prompt while one is open (the probe answers it).
var _overwrite_dlg: ConfirmationDialog = null
var _path_label: Label
var _path := ""
var _go: Button
var _stop: Button
var _bar: ProgressBar
var _status: Label
var _runner: Node = null
## The overlay magnification the last export drew its marks at (`ExportOverlay.gain_used`), kept after the runner is
## freed for `tools/print_sheet_drive.gd`'s check. Never read to size anything.
var last_symbol_gain := 0.0
var _running := false

## True while a picture is being written. For the exit question (`DccApp._exit_words`).
func is_exporting() -> bool:
	return _running
## The last `bridge.generating` this dialog drew, so `_process` redraws only on a change.
var _was_generating := false

## Builds the window's contents for `app` (a `DccApp`). Call once, before
## `add_child`; `present()` opens it.
func setup(app: Node) -> void:
	_app = app
	_bridge = app.bridge
	title = "Export map image"
	size = Vector2i(620, 600)
	_phone = DccWidgets.phone_window(self, app)
	## `AcceptDialog` lays out only its FIRST child (`open_storage_locations` says why).
	var host := VBoxContainer.new()
	host.add_theme_constant_override("separation", 0)
	add_child(host)
	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 8)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	if _phone:
		_phone_title = DccWidgets.phone_head(host, "Export map image", "one flat PNG or JPEG of the whole map")
	host.add_child(scroll)
	scroll.add_child(body)

	body.add_child(_heading("FORMAT"))
	_format = OptionButton.new()
	_format.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for f in FORMATS:
		_format.add_item(String(f[1]))
	_format.select(0)
	_format.item_selected.connect(func(_i: int): _on_format_changed())
	body.add_child(_format)
	var q := DccWidgets.slider(body, "Quality", 1.0, 100.0, 1.0, float(JPEG_DEFAULT_QUALITY), "",
		func(_v: float): refresh(),
		"JPEG quality, 1 to 100. Higher keeps more detail and makes a larger file; 90 is the default.")
	_quality_row = q["row"]
	_quality = q["slider"]
	_quality_row.visible = false
	_format_note = _note(String(FORMATS[0][2]))
	body.add_child(_format_note)

	_page_box = VBoxContainer.new()
	_page_box.add_theme_constant_override("separation", 8)
	_page_box.visible = false
	body.add_child(_page_box)
	_page_box.add_child(_heading("PAGE"))
	var page_row: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	page_row.add_theme_constant_override("separation", 8)
	_paper = OptionButton.new()
	_paper.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for pp in PAPERS:
		_paper.add_item(String(pp[1]))
	_paper.select(0)
	_paper.item_selected.connect(func(_i: int): _redraw_state())
	page_row.add_child(_paper)
	_orient = OptionButton.new()
	_orient.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_orient.add_item("Landscape")
	_orient.add_item("Portrait")
	_orient.select(0)
	_orient.item_selected.connect(func(_i: int): _redraw_state())
	page_row.add_child(_orient)
	_page_box.add_child(page_row)

	_size_box = VBoxContainer.new()
	_size_box.add_theme_constant_override("separation", 8)
	body.add_child(_size_box)
	_size_box.add_child(_heading("SIZE"))
	_sizes = OptionButton.new()
	_sizes.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_sizes.item_selected.connect(func(_i: int): _redraw_state())
	_size_box.add_child(_sizes)
	_size_note = _note("")
	body.add_child(_size_note)

	body.add_child(_heading("CONTENT"))
	var srow := HBoxContainer.new()
	srow.add_theme_constant_override("separation", 8)
	_settle = _tick(srow, "Settlements", true)
	_settle.tooltip_text = "Settlement pins and plans, down to the tier on the right (towns by default)."
	_settle.toggled.connect(func(on: bool): _tier.disabled = not on or _running)
	_tier = OptionButton.new()
	_tier.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for t in TIERS:
		_tier.add_item(String(t[1]))
	_tier.select(_tier_index(DEFAULT_TIER))
	srow.add_child(_tier)
	body.add_child(srow)
	## Two columns on a pointer, one on a phone (412 dp has no room for two).
	var grid := GridContainer.new()
	grid.columns = 1 if _phone else 2
	grid.add_theme_constant_override("h_separation", 16)
	for l in LAYERS:
		## Owner, 2026-12-08: the layer list is a touch checklist too; `tick_box` gives its rows 44 on a tablet or a phone.
		var cb := _tick(grid, String(l[1]), bool(l[2]))
		cb.tooltip_text = String(l[3])
		_layer_boxes[String(l[0])] = cb
	body.add_child(grid)
	_preset_note = _note("")
	_preset_note.visible = false
	body.add_child(_preset_note)

	body.add_child(_heading("STYLE"))
	_look = OptionButton.new()
	_look.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_look.add_item("Current look")
	_look_names = _bridge.looks() if _bridge.has_method("looks") else []
	for n in _look_names:
		_look.add_item(String(n))
	_look.select(0)
	body.add_child(_look)
	body.add_child(_note("Current look exports what the map shows now. A named look is applied to the export only; the map on screen does not change."))

	body.add_child(_heading("COLOUR SPACE"))
	_space = OptionButton.new()
	var spaces: Array = _bridge.export_color_spaces() if _bridge.has_method("export_color_spaces") else ["sRGB"]
	for s in spaces:
		_space.add_item(String(s))
	_space.select(0)
	body.add_child(_space)
	## Ruling CB (2026-10-11) item 1: sRGB is the default and the file is tagged
	## as such; Display P3 stays an explicit choice.
	body.add_child(_note("sRGB suits any screen or viewer. Display P3 keeps wider colour for P3 displays and print workflows; a viewer that ignores the tag shows it slightly dull."))

	body.add_child(_heading("DESTINATION"))
	var prow: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	prow.add_theme_constant_override("separation", 8)
	_path_label = DccTheme.mono_label("No file chosen", "text_dim", DccTheme.FS_SMALL)
	_path_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if _phone:
		_path_label.autowrap_mode = TextServer.AUTOWRAP_ARBITRARY
	else:
		_path_label.clip_text = true
	prow.add_child(_path_label)
	DccWidgets.action(prow, "Choose…", _choose_path)
	body.add_child(prow)

	body.add_child(DccTheme.rule())
	_bar = ProgressBar.new()
	_bar.min_value = 0.0
	_bar.max_value = 1.0
	_bar.step = 0.0
	_bar.show_percentage = false
	_bar.custom_minimum_size.y = 8
	body.add_child(_bar)
	_status = _note("")
	body.add_child(_status)
	var arow := HBoxContainer.new()
	arow.add_theme_constant_override("separation", 8)
	arow.alignment = BoxContainer.ALIGNMENT_END
	_stop = DccWidgets.action(arow, "Cancel export", cancel_export)
	_go = DccWidgets.action(arow, "Export", start_export, true)
	body.add_child(arow)

	## Hiding the window while an export runs cancels it (header: never leave
	## an export running behind a closed window).
	visibility_changed.connect(func():
		if not visible and _running and _runner != null:
			_runner.cancel())

## `DccWidgets.tick_box`'s drawn box (Godot's own unticked one is 1.8 to 1 on this window's ground, measured
## 2026-12-27) with the theme's padding and focus ring and Tab reach, as the plain box it replaces: this list is not
## tightened by the change.
func _tick(parent: Control, text: String, on: bool) -> CheckBox:
	var cb := DccWidgets.tick_box(parent, text, on)
	cb.focus_mode = Control.FOCUS_ALL
	for state in ["normal", "hover", "pressed", "hover_pressed", "disabled", "focus"]:
		cb.remove_theme_stylebox_override(state)
	return cb

## A small tracked section heading, the shell's §-header style.
func _heading(text: String) -> Label:
	return DccTheme.mono_label(text, "text_dim", DccTheme.FS_HEADER, 1)

## A wrapping note. No hard minimum width: on a phone that would push the
## window past the screen (`MISTAKES.md`, "Read a layout that overflows").
func _note(text: String) -> Label:
	var l := DccTheme.label(text, "text_ghost", DccTheme.FS_MICRO)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return l

## The index of the size tier named `tier_name` in `TIERS`, or 0 (the first tier) when the name is unknown.
func _tier_index(tier_name: String) -> int:
	for i in TIERS.size():
		if TIERS[i][0] == tier_name:
			return i
	return 0

## The live map's layer switch behind each export switch that has one (`ViewportHost.layer_visible`'s keys). The
## export's `icons` draws landmarks with the hand-placed icons, so it follows the Landmarks layer; `labels`,
## `routes` and `colour_paint` have no live switch and keep what the user last set. There is no Rivers switch: an
## export always draws them, as the screen does (Ruling KU; the checkbox went with Ruling KW (a), and a saved bag that
## still carries a `rivers` key is skipped by `represent_restore`, which keeps only the keys that have a box).
const SCREEN_LAYERS := {"ways": "roads", "territory": "territory", "coast": "coast", "icons": "landmarks"}

## Owner, 2026-12-08: an export opened plainly (no preset) starts from what the screen shows -- every switch with a
## live layer behind it (`SCREEN_LAYERS`, plus Settlements and its tier) is set from that layer. Does nothing without a map view
## or while an export runs.
func match_screen() -> void:
	var vp: Node = _app.get("viewport") if _app != null else null
	if _running or vp == null or not vp.has_method("layer_visible"):
		return
	for k in SCREEN_LAYERS:
		if _layer_boxes.has(k):
			(_layer_boxes[k] as CheckBox).button_pressed = bool(vp.layer_visible(SCREEN_LAYERS[k]))
	_settle.button_pressed = bool(vp.layer_visible("settlements"))
	## The tier: the smallest settlement class the screen shows (its per-class filter, `_hidden_settlement_kinds`), so
	## the export draws the same kinds of pin; unchanged when the overlay does not say.
	var hidden = vp.overlay.get("_hidden_settlement_kinds") if vp.get("overlay") != null else null
	if hidden is Dictionary:
		var last := -1
		for i in TIERS.size() - 1:
			if not (hidden as Dictionary).has(String(TIERS[i][0])):
				last = i
		if last >= 0:
			_tier.select(last)

## Sets the content switches for `preset` (a `PRESETS` key) and names it in the
## title and the preset note; `""` or an unknown key clears the title and note
## and leaves the switches as the user last set them (Export map image…). Does
## nothing while an export runs: the switches are disabled then, and changing
## them under a running export would misdescribe the file being written.
func apply_preset(preset: String) -> void:
	if _running:
		return
	if not PRESETS.has(preset):
		title = "Export map image"
		_preset_note.visible = false
		match_screen()
		return
	var spec: Dictionary = PRESETS[preset]
	var off: Array = spec["off"]
	_settle.button_pressed = true
	for k in _layer_boxes:
		(_layer_boxes[k] as CheckBox).button_pressed = not off.has(String(k))
	title = "Export map image · %s" % String(spec["title"])
	_sync_phone_head()
	_preset_note.text = String(spec["note"])
	_preset_note.visible = true

## Re-prices every size against the world as it is now and opens the window.
func present() -> void:
	refresh()
	if _phone and not _presented_once:
		## `1.0`: `phone_present` applies the scale as `content_scale_factor`
		## (`open_storage_locations` says why not `phone_scale()` here).
		_app.phone_fit(self, 1.0)
	_presented_once = true
	if not DccWidgets.phone_present(self, _app):
		popup_centered()

## The engine's estimate for an export at `width` with the dialog's content,
## or `{}` while a generation holds the engine, before a world exists, or on a
## binary without `export_image_estimate`.
func _estimate(width: int) -> Dictionary:
	if _bridge == null or bool(_bridge.generating) or not bool(_bridge.has_world):
		return {}
	if not _bridge.world_gen.has_method("export_image_estimate"):
		return {}
	var o := {"width": width}
	o.merge(_format_options())
	return _bridge.world_gen.export_image_estimate(o)

## The engine name of the chosen format (`FORMATS`), `"png"` before setup.
func format_name() -> String:
	if _format == null or _format.selected < 0:
		return "png"
	return String(FORMATS[_format.selected][0])

## The `format` / `quality` keys for the chosen format: `quality` only for a
## JPEG (the engine refuses it on a PNG). A print sheet's map is a JPEG.
func _format_options() -> Dictionary:
	var f := format_name()
	if f == "pdf":
		f = "jpeg"
	var o := {"format": f}
	if f == "jpeg":
		o["quality"] = int(_quality.value)
	return o

## Switches the FORMAT picker to `kind` and re-prices: `"pdf"` for the Print
## sheet row; `"image"` leaves PNG or JPEG as the user last set them but leaves
## a print sheet for PNG (the image rows must not open a PDF form). Does nothing
## while an export runs.
func select_format(kind: String) -> void:
	if _running:
		return
	var want := -1
	if kind == "pdf":
		want = FORMATS.size() - 1
	elif format_name() == "pdf":
		want = 0
	if want >= 0 and want != _format.selected:
		_format.select(want)
		_on_format_changed()
	if format_name() == "pdf":
		title = "Print sheet (PDF)"
	elif title == "Print sheet (PDF)":
		title = "Export map image"
	_sync_phone_head()

## The phone header follows the window title, and its subtitle the format (the header is built once in `setup`).
func _sync_phone_head() -> void:
	if _phone_title == null:
		return
	_phone_title.text = title.to_upper()
	var col := _phone_title.get_parent()
	if col.get_child_count() > 1:
		(col.get_child(1) as Label).text = "one printable page, as a PDF" if format_name() == "pdf" else "one flat PNG or JPEG of the whole map"

## The `{page, landscape}` of the PAGE picker, as `print_sheet_plan` and
## `export_print_sheet` take them.
func page_options() -> Dictionary:
	return {"page": String(PAPERS[_paper.selected][0]), "landscape": _orient.selected == 0}

## Shows the quality row for JPEG only, swaps the destination's extension to the
## format's, and re-prices every size for the new format.
func _on_format_changed() -> void:
	var f := format_name()
	_quality_row.visible = f == "jpeg" or f == "pdf"
	_page_box.visible = f == "pdf"
	_size_box.visible = f != "pdf"
	if f == "pdf":
		## The PDF declares DeviceRGB, so the picture must be sRGB.
		for i in _space.item_count:
			if _space.get_item_text(i) == "sRGB":
				_space.select(i)
	_format_note.text = String(FORMATS[_format.selected][2])
	if _path != "":
		var ext := _path.get_extension().to_lower()
		if ext in ["png", "jpg", "jpeg", "pdf"] and ext != FORMAT_EXT[f] and not (f == "jpeg" and ext == "jpeg"):
			set_destination(_path.get_basename() + "." + String(FORMAT_EXT[f]))
	refresh()

## The measured-run line for `width` in the chosen format, or `""`.
func _measured(width: int) -> String:
	if format_name() == "pdf":
		return ""
	return String((MEASURED_JPEG if format_name() == "jpeg" else MEASURED).get(width, ""))

## Why an export priced by `est` (`export_image_estimate`) cannot run on this
## device, or `""`. The session renders band by band, so the bound is the
## largest band's peak (`band_peak_bytes`: the band's pixels at
## `export_raster_core.rs::PEAK_BYTES_PER_PIXEL` = 23 bytes, measured 2026-09-06)
## against the free memory the platform reports (`memory_available`). When the
## platform reports none, the key is absent and nothing is refused -- the
## engine's own gate still applies at `export_session_begin`.
static func size_refusal(est: Dictionary) -> String:
	if est.is_empty():
		return "Not priced: no world, or a generation is running."
	if not bool(est.get("ok", true)):
		return String(est.get("error", "the app cannot make an image with these options"))
	if est.has("band_affordable") and not bool(est["band_affordable"]):
		return "Needs about %.2f GB of working memory for its largest band; %.2f GB is free." % [
			float(est.get("band_peak_bytes", 0)) / 1e9, float(est.get("memory_available", 0)) / 1e9]
	return ""

## One size's line in the list: dimensions and the estimated file size, or a
## dash with why when the engine gave no estimate.
static func size_text(width: int, est: Dictionary) -> String:
	if est.is_empty() or not bool(est.get("ok", true)):
		return "%s px wide  --  not priced" % DccUnits.thousands(width)
	var file := "file size --  (no model for this format)"
	if est.has("file_bytes"):
		## `file_bytes_extrapolated`: the engine's JPEG model was not measured at
		## this width (32K on the default grid); say so rather than present it
		## like the measured rungs.
		## One decimal under 10 MB: a small JPEG rounded to "0 MB" reads as empty.
		var mb := float(est["file_bytes"]) / 1e6
		file = ("about %.1f MB (estimate%s)" if mb < 10.0 else "about %.0f MB (estimate%s)") % [mb,
			", extrapolated" if bool(est.get("file_bytes_extrapolated", false)) else ""]
	## The file's size: the map plus the plate frame's margin on each side (Ruling LA (a); `margin_px` absent on an
	## older binary, which wrote no frame).
	var fm := 2 * int(est.get("margin_px", 0))
	return "%s x %s px  ·  %s" % [DccUnits.thousands(int(est["width"]) + fm), DccUnits.thousands(int(est["height"]) + fm), file]

## Re-reads the size ladder and each size's estimate, and redraws the list.
## Keeps the current selection when it is still enabled.
func refresh() -> void:
	var keep := _selected_width()
	_widths.clear()
	if _bridge != null and _bridge.world_gen != null and _bridge.world_gen.has_method("export_raster_widths"):
		for w in _bridge.world_gen.export_raster_widths():
			_widths.append(int(w))
	if _widths.is_empty():
		_widths = FALLBACK_WIDTHS.duplicate()
	_sizes.clear()
	_estimates.clear()
	for i in _widths.size():
		var w := _widths[i]
		var est := _estimate(w)
		_estimates[w] = est
		_sizes.add_item(size_text(w, est))
		var why := size_refusal(est)
		_sizes.set_item_disabled(i, why != "")
		_sizes.set_item_tooltip(i, why if why != "" else _measured(w))
	## The kept (else default) width when enabled; else the largest enabled
	## width below it; else the smallest enabled one.
	var want := keep if keep > 0 else DEFAULT_WIDTH
	var pick := -1
	for i in _widths.size():
		if _sizes.is_item_disabled(i):
			continue
		if _widths[i] <= want and (pick < 0 or _widths[i] > _widths[pick]):
			pick = i
	if pick < 0:
		for i in _widths.size():
			if not _sizes.is_item_disabled(i):
				pick = i
				break
	if pick >= 0:
		_sizes.select(pick)
	_redraw_state()

## The pixel width of the selected size, or 0 when none is selected. 0 is the "no size" value and must never be exported.
func _selected_width() -> int:
	if format_name() == "pdf" and _paper != null and _bridge != null and _bridge.world_gen != null \
			and _bridge.world_gen.has_method("print_sheet_plan"):
		var plan: Dictionary = _bridge.world_gen.print_sheet_plan(String(PAPERS[_paper.selected][0]), _orient.selected == 0)
		return int(plan.get("width", 0)) if bool(plan.get("ok", false)) else 0
	if _sizes == null or _sizes.selected < 0 or _sizes.selected >= _widths.size():
		return 0
	return _widths[_sizes.selected]

## The options dictionary `ExportOverlay.run` / `export_session_begin` take
## (`export_options.rs::ExportOptions`), from the dialog's controls.
func options() -> Dictionary:
	var content := {}
	for k in _layer_boxes:
		content[k] = (_layer_boxes[k] as CheckBox).button_pressed
	content["settlements"] = _settle.button_pressed
	if _settle.button_pressed:
		content["settlement_tier"] = String(TIERS[_tier.selected][0])
	var o := {"width": _selected_width(), "color_space": _space.get_item_text(_space.selected),
		"content": content}
	o.merge(_format_options())
	## Omit the key for "Current look" (MISTAKES.md: absent is not a value).
	if _look.selected > 0 and _look.selected - 1 < _look_names.size():
		o["style"] = {"look": String(_look_names[_look.selected - 1])}
	return o

## Why Export cannot be pressed now, or `""`. In order: running, generating,
## no world, no affordable size, no destination.
func export_refusal() -> String:
	if _running:
		return "An export is running."
	if _bridge == null or bool(_bridge.generating):
		return "A generation is running. The export snapshots a finished world; wait for it to finish."
	if not bool(_bridge.has_world):
		return "No world yet. Generate or open one first."
	if _selected_width() <= 0:
		return "No size fits in this device's free memory."
	var why := size_refusal(_estimates.get(_selected_width(), {}))
	if why != "":
		return why
	if _path == "":
		return "Choose where to save the image."
	return ""

## Enables and labels everything from the current state; the reason Export is
## off goes on its tooltip and on the status line.
func _redraw_state() -> void:
	if _go == null:
		return
	var why := export_refusal()
	_go.disabled = why != ""
	_go.tooltip_text = why
	_stop.disabled = not _running
	for c in [_sizes, _settle, _space, _look, _format, _paper, _orient]:
		c.disabled = _running
	_space.disabled = _running or format_name() == "pdf"
	_quality.editable = not _running
	_tier.disabled = _running or not _settle.button_pressed
	for k in _layer_boxes:
		(_layer_boxes[k] as CheckBox).disabled = _running
	var w := _selected_width()
	var note := _measured(w)
	if format_name() == "pdf":
		note = "The map is exported %d px wide for this page (about 300 dpi)." % w
	elif note == "":
		note = "Not measured at this width%s." % (" as a JPEG" if format_name() == "jpeg" else "")
	var est: Dictionary = _estimates.get(w, {})
	if est.has("bands"):
		note = "%d band%s, largest band about %.2f GB in memory. %s" % [int(est["bands"]),
			"" if int(est["bands"]) == 1 else "s", float(est.get("band_peak_bytes", 0)) / 1e9, note]
	if not est.has("memory_available") and not est.is_empty():
		note += " This device does not report free memory, so no size is refused here."
	_size_note.text = note
	if not _running:
		_status.text = why

## Polls `bridge.generating`: a generation can start or end while the window
## is open, and the sizes are re-priced when it ends.
func _process(_d: float) -> void:
	if _bridge == null or not visible:
		return
	var g := bool(_bridge.generating)
	if g != _was_generating:
		_was_generating = g
		if not g:
			refresh()
		else:
			_redraw_state()

## Opens the shell's save picker (`DccBrowseDialog.choose_save_path`, as
## `menus.gd::_export_atlas` does) under the `exports` storage root.
func _choose_path() -> void:
	var ext: String = FORMAT_EXT[format_name()]
	var fname := ("map_%s.pdf" % String(PAPERS[_paper.selected][0])) if ext == "pdf" else "map_%d.%s" % [_selected_width(), ext]
	DccBrowseDialog.choose_save_path(_app, "Export map image", ext,
		DccSettings.storage_root("exports"),
		"One %s of the whole map. You are asked before an existing file is replaced." % {"jpg": "JPEG", "png": "PNG", "pdf": "print sheet (PDF)"}[ext],
		fname, func(p: String): set_destination(p))

## Sets the file the export writes (an absolute OS path; its extension is the
## chosen format's, `FORMAT_EXT`, and follows a later format change).
func set_destination(p: String) -> void:
	_path = p
	_path_label.text = p if p != "" else "No file chosen"
	_path_label.tooltip_text = p
	_redraw_state()

## Starts the export with the dialog's options. Returns at once; the result
## arrives on `export_finished`. Does nothing while `export_refusal()` says why.
func start_export() -> void:
	if export_refusal() != "":
		return
	if FileAccess.file_exists(_path):
		if _overwrite_dlg != null and is_instance_valid(_overwrite_dlg):
			return
		## This dialog is an exclusive child of the root; Godot allows one, so the
		## prompt (a root child too) would be refused ("parent window already has
		## another exclusive child"). Drop exclusivity while the prompt, itself
		## exclusive, is up; both callbacks restore it.
		exclusive = false
		_overwrite_dlg = DccWidgets.confirm(_app, "Replace file?",
			"%s already exists. Exporting will replace it." % _path.get_file(), "Replace",
			_on_overwrite_yes, _on_overwrite_no)
		return
	_begin_export()

## The user agreed to replace the existing file: restores the dialog's exclusivity and starts the export.
func _on_overwrite_yes() -> void:
	_overwrite_dlg = null
	_restore_exclusive()
	_begin_export()

## The user declined to replace the file: restores the dialog's exclusivity and says nothing was replaced. Nothing is
## written.
func _on_overwrite_no() -> void:
	_overwrite_dlg = null
	_restore_exclusive()
	_status.text = "Not replaced. Choose another file or press Export again."

## Puts exclusivity back one frame later: `DccWidgets.confirm` runs its callback
## before the prompt is freed, and Godot refuses a second exclusive child while
## the first still exists (the 2026-10-17 probe run printed exactly that error).
func _restore_exclusive() -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	if is_instance_valid(self):
		exclusive = true

## The export proper, after any overwrite confirmation. Never called for a
## declined prompt, so a declined overwrite writes nothing.
func _begin_export() -> void:
	if _running or export_refusal() != "":
		return
	_running = true
	_bar.value = 0.0
	_status.text = "Starting"
	_redraw_state()
	_runner = EXPORT_OVERLAY.new()
	add_child(_runner)
	## Ruling JV follow-up: a print sheet's marks keep their on-screen physical size on paper (`print_sheet.rs::
	## symbol_gain`); the plan omits the gain without a world, and the runner then keeps the image export's own.
	if format_name() == "pdf" and _bridge.world_gen.has_method("print_sheet_plan"):
		var page := page_options()
		var plan: Dictionary = _bridge.world_gen.print_sheet_plan(page["page"], page["landscape"])
		if plan.has("symbol_gain"):
			_runner.symbol_gain_override = float(plan["symbol_gain"])
	_runner.progress.connect(func(f: float, text: String):
		_bar.value = f
		_status.text = text)
	var vp = _app.viewport
	var t0 := Time.get_ticks_msec()
	## A print sheet: the map goes to a temporary JPEG beside the destination
	## (same volume, same permissions), then the page is laid out around it.
	var pdf := format_name() == "pdf"
	var target := (_path.get_basename() + ".map-tmp.jpg") if pdf else _path
	var r: Dictionary = await _runner.run(_bridge, target, options(), vp.overlay,
		[vp.territory_view, vp.province_view])
	last_symbol_gain = _runner.gain_used
	_runner.queue_free()
	_runner = null
	if pdf:
		if bool(r.get("ok", false)):
			_status.text = "Laying out the page"
			var opts := page_options()
			opts["date"] = Time.get_date_string_from_system()
			## Ruling LA (a): the picture carries the plate frame around the map, so the sheet measures its scale
			## across the map alone (`print_sheet.rs::Sheet::frame_px`).
			opts["margin_px"] = int(r.get("margin_px", 0))
			r = _bridge.world_gen.export_print_sheet(target, _path, opts)
		if FileAccess.file_exists(target):
			DirAccess.remove_absolute(target)
	_running = false
	if pdf and bool(r.get("ok", false)):
		var ip: Array = r["image_px"]
		_status.text = "Wrote the %s %s sheet, %.1f MB (map %d x %d px, %.0f dpi), in %.1f s: %s" % [
			_paper.get_item_text(_paper.selected).get_slice(" ", 0), _orient.get_item_text(_orient.selected).to_lower(),
			float(r.get("bytes", 0)) / 1e6, int(ip[0]), int(ip[1]), float(r.get("dpi", 0)),
			(Time.get_ticks_msec() - t0) / 1000.0, r.get("path", _path)]
	elif bool(r.get("ok", false)):
		## The file's size: the map plus the plate frame's margin on each side (Ruling LA (a)).
		var fm := 2 * int(r.get("margin_px", 0))
		_status.text = "Wrote %s x %s px, %.1f MB, in %.1f s: %s" % [int(r.get("width", 0)) + fm, int(r.get("height", 0)) + fm,
			float(r.get("bytes", 0)) / 1e6, (Time.get_ticks_msec() - t0) / 1000.0, r.get("path", _path)]
	elif bool(r.get("cancelled", false)):
		_bar.value = 0.0
		_status.text = "Cancelled. The partial file was removed."
	else:
		_bar.value = 0.0
		_status.text = "Export failed: %s" % r.get("error", "no reason given")
	var keep := _status.text
	_redraw_state()
	_status.text = keep
	export_finished.emit(r)

## Asks a running export to stop (`ExportOverlay.cancel`); it aborts at its
## next step and removes the partial file. Nothing when none is running.
func cancel_export() -> void:
	if _running and _runner != null:
		_runner.cancel()
		_status.text = "Cancelling"

## MS-1 S4.1 (`S4_INVENTORY.md` §5.3 and §8): an export in progress is held work -- the runner is a child of this dialog and
## freeing the dialog cancels it and removes the partial file -- so a class swap waits for it. `DccShell.quiescent_blockers()` asks
## this only while the dialog is visible. A pure query: it never exports, cancels or closes. **MS-1 S4.5 narrowed it:** it used to
## say "the export form is open" whenever the form was shown (Q-S4-2's default, because the chosen format and size were lost by a
## rebuild); `represent_capture()` now carries them, so only a running export holds the swap.
func quiescent_blockers() -> Array[String]:
	if _running:
		return ["an export is running"]
	return []

## MS-1 S4.5 (`window_represent.gd`, `S4_INVENTORY.md` section 18): everything the user chose on the form, read from the
## controls (the labelled option text where the option list can change, the index where it is a constant table). Not carried: the
## measured-run line and the estimates (re-derived by `refresh()` against the world as it is, which a swap does not change), the
## overwrite confirmation (a sub-dialog, the window's own business) and a running export (it holds the swap, above).
func represent_capture() -> Dictionary:
	var layers := {}
	for k in _layer_boxes:
		layers[k] = (_layer_boxes[k] as CheckBox).button_pressed
	return {"open": visible, "width": _selected_width(), "settle": _settle.button_pressed, "tier": _tier.selected,
		"layers": layers, "space": _space.get_item_text(_space.selected), "format": _format.selected,
		"quality": _quality.value, "look": _look.get_item_text(_look.selected), "path": _path,
		"title": title, "note": _preset_note.text, "note_on": _preset_note.visible,
		"paper": _paper.selected, "orient": _orient.selected,
		"scroll": WindowRepresent.scroll_value(_status)}

## The other half, on the NEW dialog. The format goes first (its change handler shows the quality row and re-prices), the size is
## picked by width after that, and a width the world no longer affords falls back as `refresh()` does. Open or closed, the choices
## are put back (a closed form reopened later must show them too, as it did before the swap).
func represent_restore(bag: Dictionary) -> void:
	_format.select(int(bag["format"]))
	_paper.select(int(bag.get("paper", 0)))
	_orient.select(int(bag.get("orient", 0)))
	_on_format_changed()
	for k in bag["layers"]:
		if _layer_boxes.has(k):
			(_layer_boxes[k] as CheckBox).button_pressed = bool(bag["layers"][k])
	_settle.button_pressed = bool(bag["settle"])
	_tier.select(int(bag["tier"]))
	for i in _space.item_count:
		if _space.get_item_text(i) == String(bag["space"]):
			_space.select(i)
	for i in _look.item_count:
		if _look.get_item_text(i) == String(bag["look"]):
			_look.select(i)
	_quality.value = float(bag["quality"])
	title = String(bag["title"])
	_preset_note.text = String(bag["note"])
	_preset_note.visible = bool(bag["note_on"])
	for i in _widths.size():
		if _widths[i] == int(bag["width"]) and not _sizes.is_item_disabled(i):
			_sizes.select(i)
	set_destination(String(bag["path"]))
	if bool(bag["open"]):
		present()
		await WindowRepresent.restore_scroll(_status, int(bag["scroll"]))
