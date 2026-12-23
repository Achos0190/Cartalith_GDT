extends Node
## INDEPENDENT verifier for the 2026-09-05 three-lane batch. Written to REFUTE,
## not to reproduce the lanes' own probes: every locator, every literal and
## every deletion here is derived from the shipped source rather than copied
## from `_structmove_probe.gd`, `_lanebpickers_probe.gd` or `_vaultgone_probe.gd`.
##
##   Godot_v4.7.1-stable_win64_console.exe --path . _vfy_batch0905_probe.tscn
##
## Result: `VFY  ok    <label>` / `VFY  FAIL  <label>   <detail>` per check and a final `VFY
##         DONE  N checks, M FAILED`; exit 1 when M > 0, else 0. `VFY  ABORT: the shell did not
##         build` and `VFY  ABORT: vault window absent` exit 2.

const SEED := 771203

var app: Node
var _fail := 0
var _n := 0

func _ok(label: String, cond: bool, detail: String = "") -> void:
	_n += 1
	if cond:
		print("VFY  ok    %s" % label)
	else:
		_fail += 1
		print("VFY  FAIL  %s   %s" % [label, detail])

func _frames(k: int) -> void:
	for i in k:
		await get_tree().process_frame

func _gather(n: Node, out: Array, cls: String) -> void:
	if n.is_class(cls) or (cls == "MenuButton" and n is MenuButton) \
			or (cls == "PopupMenu" and n is PopupMenu):
		out.append(n)
	for c in n.get_children(true):
		_gather(c, out, cls)

func _menu(title: String) -> PopupMenu:
	var out: Array = []
	_gather(app, out, "MenuButton")
	for mb in out:
		if String((mb as MenuButton).text) == title:
			return (mb as MenuButton).get_popup()
	return null

func _popup_named(nm: String) -> PopupMenu:
	var out: Array = []
	_gather(app, out, "PopupMenu")
	for p in out:
		if String((p as Node).name) == nm:
			return p
	return null

## Every row text in a popup and, recursively, in the popups its submenu items
## name. Written fresh so a row that merely moved into a child popup is still
## found -- the failure mode a flat "rows of this popup" check would miss.
func _rows_deep(p: PopupMenu, out: Array) -> Array:
	if p == null:
		return out
	for i in p.item_count:
		out.append(p.get_item_text(i))
		var sub := p.get_item_submenu(i)
		if sub != "":
			_rows_deep(_popup_named(sub), out)
	return out

## The drawn caption of a `DccWidgets.action()` button. `DccShell.phone_fit()` hands every such button to
## `DccWidgets.phone_pill()`, which sets `b.text = b.text.to_upper()` (the phone canvas's pills are upper case:
## `design/Cartalith Android Phone.dc.html`, `font:500 11px 'IBM Plex Mono';letter-spacing:.16em`). So on the
## phone the actions exist under their upper-case text; a mixed-case search read them as missing. Desktop and
## tablet keep the exact mixed-case literal, so a lost action or a changed caption still fails there.
func _form(t: String) -> String:
	return t.to_upper() if DccTheme.is_phone() else t

func _count_containing(rows: Array, needle: String) -> int:
	var k := 0
	for r in rows:
		if String(r).find(needle) >= 0:
			k += 1
	return k

func _texts(n: Node, out: Array) -> Array:
	if n is Label:
		out.append(String((n as Label).text))
	elif n is Button:
		out.append(String((n as Button).text))
	for c in n.get_children(true):
		_texts(c, out)
	return out

func _nodes_of(root: Node, out: Array, pred: Callable) -> Array:
	if pred.call(root):
		out.append(root)
	for c in root.get_children(true):
		_nodes_of(c, out, pred)
	return out

func _browsers(host: Node) -> Array:
	return _nodes_of(host, [], func(n): return n is DccBrowseDialog)

## Every visible confirmation card under `host`. Since 2026-09-05 the shell's
## confirmations (`app.gd::_confirm`, `asset_library_window.gd::_on_clear_library`)
## are `DccWidgets.modal_card(...)` -- a borderless `AcceptDialog`, never a
## `ConfirmationDialog` -- so this used to find nothing and every check built
## on it failed against a shell that was behaving (probe stale, found
## 2026-10-18). A card that was dismissed is `queue_free`d, so a card that is
## hidden or queued for deletion is not "up".
func _confirms(host: Node) -> Array:
	return _nodes_of(host, [], func(n): return n is AcceptDialog \
		and (n as AcceptDialog).visible and not n.is_queued_for_deletion())

## A card's button by its drawn text (the card has no `ok_button_text`).
func _card_button(card: Node, text: String) -> Button:
	return _button_named(card, text)

func _button_named(root: Node, text: String) -> Button:
	for b in _nodes_of(root, [], func(n): return n is Button):
		if String((b as Button).text) == text:
			return b
	return null


func _title_hits(idx: CommandIndex, q: String) -> int:
	var k := 0
	for r in idx.search(q):
		if String(r["title"]).to_lower().find(q) >= 0:
			k += 1
	return k

func _ready() -> void:
	DccWidgets.bake_offered = true  ## this probe covers the hidden bake controls (Ruling LC item 42)
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(1.0).timeout
	if app.get_script() == null or not app.has_method("open_journey_planner"):
		print("VFY  ABORT: the shell did not build")
		get_tree().quit(2)
		return
	var bridge = app.bridge
	bridge.generate({
		"seed": SEED, "width_km": 2400.0, "grid_w": 256, "grid_h": 192,
		"archetype": "", "villages": true, "sea_level": 0.45,
	})
	while bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await _frames(3)

	# =====================================================================
	# LANE A
	# =====================================================================
	## The Data menu is titled World since SM-1 (Ruling CK); same builder.
	## Records since Ruling DY (PC-9).
	var data := _menu("Records")
	_ok("A: a Records (was World, was Data) menu exists at all", data != null)
	var data_rows := _rows_deep(data, [])
	_ok("A1 gone: no `Journey planner` row anywhere under World (incl. submenus)",
		_count_containing(data_rows, "Journey planner") == 0, str(data_rows))
	_ok("A1 control: World still carries World data tables",
		_count_containing(data_rows, "World data") >= 1)

	## The whole MenuBar, deep. A row that moved to another menu instead of the
	## rail would show up here and would NOT be a vanished command.
	var all_menu_rows: Array = []
	for t in ["File", "Edit", "View", "World", "Records", "Story", "Assets", "Generate", "Preferences", "Window", "Help"]:
		var m := _menu(t)
		if m != null:
			_rows_deep(m, all_menu_rows)
	## **Reversed 2026-10-18, SM-2 (Ruling CK).** The 2026-09-05 move took the
	## planner off the Data menu and onto the CIVIL rail; SM-2 gives it ONE
	## menu row again, in Story ▸ JOURNEYS, as an additional entry point (the
	## rail node stays -- `_structmove_probe.gd` 1b still asserts it). So the
	## whole bar must now carry exactly one such row, and it must be Story's.
	_ok("A1 (whole menu bar, SM-2): `Journey planner` is exactly one row, in Story",
		_count_containing(all_menu_rows, "Journey planner") == 1
			and _count_containing(_rows_deep(_menu("Story"), []), "Journey planner") == 1,
		str(_count_containing(all_menu_rows, "Journey planner")))
	## **Reversed 2026-09-21, owner Ruling U.** `Refine detail` moved back onto
	## `Preferences ▸ Tiles & LOD ▸ Atlas cache` (`LARGE_ITEM_RULINGS.md`), so
	## it is now expected to show up in the whole-menu-bar walk again -- the
	## mirror of what this row checked when it was written.
	_ok("A2 present (whole menu bar): `Refine detail` is in a menu again",
		_count_containing(all_menu_rows, "Refine detail") > 0)

	## --- the command index, built the way the search field builds it -------
	var idx := CommandIndex.new()
	idx.build(app, bridge)
	## **TITLE matches only.** `CommandIndex.search()` also matches a row's
	## blurb, and counting those reported a false PASS for `Refine detail` on
	## 2026-09-05: the two hits were `Clear atlas cache now` and `Export
	## atlas`, whose tooltips were rewritten in that pass to point at the
	## row's new home. Ruling U put the row itself back on the menu bar, so
	## the title hit below now comes from the real `PopupMenu` row
	## (`_add_menu_commands()`'s own walk), not from `command_index.gd`'s
	## `EXTRAS` table, which no longer carries an entry for it.
	_ok("A: command index still finds `Journey planner`", _title_hits(idx, "journey planner") > 0,
		"%d title matches" % _title_hits(idx, "journey planner"))
	_ok("A: command index still finds `Refine detail`", _title_hits(idx, "refine detail") > 0,
		"%d title matches" % _title_hits(idx, "refine detail"))
	for kept in ["validate pack", "export pack", "pack metadata", "clear library"]:
		_ok("A control: `%s` is still indexed" % kept, _title_hits(idx, kept) > 0)
	## Nine EDIT/BATCH search terms the flatten dropped. Sampled, not all nine.
	## **Re-derived 2026-10-18 from `menus.gd`'s recorded 2026-09-05 decision**
	## (the "What this costs the command index" section above
	## `_build_asset_pack_submenu`): of the dropped rows only `Sprite sheet
	## slicer` and `Clear library` survive under their own title; `Collect into
	## set`, `Slot transform` and `Duplicate` measure a literal ZERO title
	## matches and were deliberately given no `EXTRAS` row (each is one click
	## past `⧉ Asset library`, which the index does find). This check used to
	## demand all four be findable, so it failed against a shell doing what the
	## decision says -- probe stale, not the shell. It now asserts the
	## survivor, and for the three that the window they live in is findable
	## (the decision's stated recourse); it does NOT assert their absence, so
	## adding an `EXTRAS` row later is not a failure.
	_ok("A3 index: `sprite sheet slicer` still findable",
		_title_hits(idx, "sprite sheet slicer") > 0,
		"%d title matches" % _title_hits(idx, "sprite sheet slicer"))
	for term in ["collect into set", "slot transform", "duplicate"]:
		_ok("A3 index: `%s` is covered by the window row `asset library` (decision: no own row)" % term,
			_title_hits(idx, "asset library") > 0,
			"%d title matches for `asset library`" % _title_hits(idx, "asset library"))

	## --- Help > Keyboard shortcuts -----------------------------------------
	app.shortcuts_dialog.open()
	await _frames(2)
	var sc_texts := _texts(app.shortcuts_dialog, [])
	_ok("A: Keyboard shortcuts lists Shift+J",
		_count_containing(sc_texts, "Shift+J") > 0 or _count_containing(sc_texts, "⇧J") > 0,
		"not listed among %d strings" % sc_texts.size())
	_ok("A control: it does list Esc", _count_containing(sc_texts, "Esc") > 0)
	app.shortcuts_dialog.hide()
	await _frames(1)

	## --- Shift+J still opens the planner ------------------------------------
	app.arm_tool("inspect")
	var ev := InputEventKey.new()
	ev.keycode = KEY_J
	ev.pressed = true
	ev.shift_pressed = true
	## Since IA's leftover Shift+J is Story > Journey planner's accelerator, so the key goes through the viewport (the menu bar), not
	## `app._unhandled_key_input`, which answers it on the phone only.
	app.get_viewport().push_input(ev)
	await _frames(3)
	## PC-8 (Ruling DY, PQ4): on the DESKTOP the planner opens in its own window, the map stays live and
	## nothing is armed or swapped; the tablet and the phone keep the swap. This probe predates PC-8 and
	## was red on the desktop until 2026-12-01, so each swap check carries its window-form equivalent.
	var in_win: bool = app.planner_in_window()
	var jwin = app.journey_planner_view.window()
	_ok("A1 accelerator: Shift+J arms the journey tool (desktop: opens the planner window, tool not armed)",
		(in_win and jwin != null and jwin.visible and String(app.armed_tool) != "journey")
			or (not in_win and String(app.armed_tool) == "journey"), "armed_tool=%s" % String(app.armed_tool))
	_ok("A1 accelerator: and it lit the CIVIL rail node it now lives on (swap form only)",
		in_win or String(app._domain_mode.get("civilization", "")) == "planner",
		str(app._domain_mode))
	if in_win:
		jwin.hide()
		await _frames(2)

	## negative control -- bare J must arm nothing
	app.arm_tool("inspect")
	var ev2 := InputEventKey.new()
	ev2.keycode = KEY_J
	ev2.pressed = true
	app._unhandled_key_input(ev2)
	await _frames(2)
	_ok("A1 control: bare J arms nothing", String(app.armed_tool) == "inspect",
		String(app.armed_tool))

	## --- the rail node itself ----------------------------------------------
	app.select_domain("world")
	await _frames(2)
	app._on_rail_node_pressed("civilization", "planner")
	await _frames(3)
	_ok("A1 new home: the CIVIL `planner` rail node opens the planner (desktop: its window)",
		(in_win and jwin.visible and String(app._active_domain) == "civilization")
			or (not in_win and String(app.armed_tool) == "journey" and String(app._active_domain) == "civilization"),
		"tool=%s domain=%s" % [String(app.armed_tool), String(app._active_domain)])

	## --- the sibling-node release Lane A claims to have fixed --------------
	app._on_rail_node_pressed("civilization", "landmarks")
	await _frames(3)
	_ok("A1 release: a sibling CIVIL node releases the journey takeover",
		String(app.armed_tool) != "journey", "still armed_tool=%s" % String(app.armed_tool))

	## --- Move 2, reversed 2026-09-21 (Ruling U): Refine detail back on
	## `Preferences ▸ Tiles & LOD ▸ Atlas cache`, gone from the WORLD bar -----
	var atlas := _popup_named("AtlasCache")
	_ok("A2: the Atlas cache submenu still exists", atlas != null)
	var refine_id := -1
	if atlas != null:
		var arows := _rows_deep(atlas, [])
		_ok("A2 new home: a Refine row is back in Atlas cache",
			_count_containing(arows, "Refine") > 0, str(arows))
		_ok("A2 control: Atlas cache still has Export/Import/Clear",
			_count_containing(arows, "Export") >= 1 and _count_containing(arows, "Import") >= 1
				and _count_containing(arows, "Clear") >= 1, str(arows))
		for i in atlas.item_count:
			if String(atlas.get_item_text(i)).findn("Refine") >= 0:
				refine_id = atlas.get_item_id(i)
				## Literals, never `== DccMenus.REFINE_TOOLTIP`: asserting a
				## constant against itself passes however the constant is
				## mutated.
				_ok("A2 new home: its tooltip is the shared refine text",
					String(atlas.get_item_tooltip(i)).find("does not become faster") >= 0
						and String(atlas.get_item_tooltip(i)).find("on screen") >= 0,
					String(atlas.get_item_tooltip(i)).substr(0, 60))
				break

	app.select_domain_mode("world", "generate")
	await _frames(3)
	var refine := _button_named(app, "Refine detail")
	_ok("A2 old home gone: no `Refine detail` button on the WORLD tool-options bar",
		refine == null)
	## Ruling DZ (PC-11): the bar holds tool settings only; the bake lives in the dock.
	var bake := _button_named(app.tool_options_row, "Bake ALL & finalize")
	_ok("A2 DZ: no Bake ALL & finalize button on the WORLD tool-options bar", bake == null)
	_ok("A2 DZ: the WORLD dock still holds Bake ALL levels & finalize",
		_button_named(app, _form("Bake ALL levels & finalize")) != null)

	if atlas != null and refine_id >= 0:
		app.set_status("hint", "", "text_dim")
		await _frames(2)
		atlas.id_pressed.emit(refine_id)
		await _frames(3)
		var st := _texts(app, [])
		_ok("A2 works: pressing it reaches menus.refine_current_view()",
			_count_containing(st, "nothing to refine at this zoom") > 0
				or _count_containing(st, "refined") > 0
				or _count_containing(st, "no world on screen") > 0,
			"no refine status sentence on screen")

	## --- Move 3: the flat nine ----------------------------------------------
	var ap := _popup_named("AssetPack")
	_ok("A3: the Asset pack submenu exists", ap != null)
	if ap != null:
		ap.about_to_popup.emit()
		await _frames(1)
		var aprows: Array = []
		for i in ap.item_count:
			aprows.append(ap.get_item_text(i))
		_ok("A3: exactly nine rows", ap.item_count == 9, "%d rows: %s" % [ap.item_count, str(aprows)])
		_ok("A3: no MB/GB invented on the FILLED row",
			_count_containing(aprows, "MB") == 0 and _count_containing(aprows, "GB") == 0, str(aprows))
		_ok("A3: FILLED counts slots", _count_containing(aprows, "slots") > 0, str(aprows))

	## --- the owner's binding consequence -------------------------------------
	var assets := _menu("Assets")
	var arows2 := _rows_deep(assets, [])
	_ok("A4: exactly ONE `Clear library` row in the whole Assets menu",
		_count_containing(arows2, "Clear library") == 1,
		"%d -- %s" % [_count_containing(arows2, "Clear library"), str(arows2)])
	_ok("A4: it is marked destructive",
		_count_containing(arows2, "Clear library…   destructive") == 1, str(arows2))
	## reachable and confirming, driven through the real dispatch
	var before_items := int(bridge.as_pack_info().get("total_items", -1))
	var ci := -1
	for i in assets.item_count:
		if String(assets.get_item_text(i)).find("Clear library") >= 0:
			ci = i
	_ok("A4: the row is enabled", ci >= 0 and not assets.is_item_disabled(ci), "index %d" % ci)
	if ci >= 0:
		assets.id_pressed.emit(assets.get_item_id(ci))
		await _frames(3)
		var cd := _confirms(app.asset_library_window)
		_ok("A4: pressing it raises a confirmation card", cd.size() >= 1, "%d dialogs" % cd.size())
		_ok("A4: and clears NOTHING until it is answered",
			int(bridge.as_pack_info().get("total_items", -1)) == before_items,
			"%d -> %d" % [before_items, int(bridge.as_pack_info().get("total_items", -1))])
		for d in cd:
			(d as AcceptDialog).canceled.emit()  ## the card's Cancel/Esc path
		await _frames(2)
		_ok("A4: dismissing it still clears nothing",
			int(bridge.as_pack_info().get("total_items", -1)) == before_items)

	# =====================================================================
	# LANE B -- save mode only. Open mode is the easy half.
	# =====================================================================
	var dm = app.data_manager_window
	var scratch := OS.get_environment("TEMP").replace("\\", "/") + "/cartalith-vfy-0905"
	if DirAccess.dir_exists_absolute(scratch):
		for f in DirAccess.get_files_at(scratch):
			DirAccess.remove_absolute(scratch + "/" + f)
	DirAccess.make_dir_recursive_absolute(scratch)

	## The five writing pickers, by the function that raises each.
	var save_sites := [
		["heightmap", func(): dm._pick_heightmap_destination(), "png", "heightmap.png", dm],
		["tiles .zip", func(): dm._pick_destination(), "zip", "region-tiles.zip", dm],
		["geojson", func(): dm._pick_geojson_destination(), "geojson", "world.geojson", dm],
		["map raster", func(): dm._pick_raster_destination(), "png", "map.png", dm],
		["asset pack .zip", func(): app.asset_library_window._on_export_pack(), "zip", "", app.asset_library_window],
	]
	dm._wd_tiled = false
	## `_on_export_pack()` returns before raising a picker while
	## `as_export_pack_bytes()` says *Library is empty*, so the eighth site is
	## unreachable without one imported item. Measured: without this the site
	## reports "0 browsers" and looks like a defect that is not there.
	var _img := Image.create(32, 32, false, Image.FORMAT_RGBA8)
	_img.fill(Color(0.2, 0.6, 0.9, 1.0))
	var _png := scratch + "/vfy_asset.png"
	_img.save_png(_png)
	var _slots: Array = bridge.as_family_slots("textures")
	if not _slots.is_empty():
		bridge.as_import_item(String((_slots[0] as Dictionary).get("uid", "")), "vfy",
			FileAccess.get_file_as_bytes(_png))
	## Since AP-2 (Ruling CQ Q8) a blank licence raises a confirmation card
	## before the picker; that card is `_packreport_probe.gd`'s to test. A
	## licence is set here so this site still measures the picker itself.
	var _pi: Dictionary = bridge.as_pack_info()
	bridge.as_set_pack_info(String(_pi.get("name", "")), String(_pi.get("author", "")), "CC0")
	_ok("B fixture: the library is non-empty, so the pack export can raise a picker",
		bool(bridge.as_export_pack_bytes().get("ok", false)),
		String(bridge.as_export_pack_bytes().get("error", "")))
	for site in save_sites:
		var label: String = site[0]
		var host: Node = site[4]
		for b in _browsers(host):
			(b as Node).free()
		(site[1] as Callable).call()
		await _frames(3)
		var bs := _browsers(host)
		_ok("B %s: exactly one browser opened" % label, bs.size() == 1, "%d" % bs.size())
		if bs.size() != 1:
			continue
		var d = bs[0]
		_ok("B %s: SAVE mode" % label, d._mode == DccBrowseDialog.PickKind.SAVE, str(d._mode))
		_ok("B %s: a filename field exists" % label, d._name_edit != null)
		_ok("B %s: the extension filter survived (%s)" % [label, site[2]],
			d._extensions.size() == 1 and String(d._extensions[0]) == String(site[2]),
			str(d._extensions))
		if String(site[3]) != "":
			_ok("B %s: the default name survived" % label,
				String(d._name_edit.text) == String(site[3]), String(d._name_edit.text))
		_ok("B %s: the foot hint is on screen and wider than 100 px" % label,
			d._foot_note != null and d._foot_note.visible and d._foot_note.size.x > 100.0,
			"note=%s w=%s" % [str(d._foot_note != null),
				("%.1f" % d._foot_note.size.x) if d._foot_note != null else "-"])
		## extension auto-append
		d.navigate(scratch)
		await _frames(2)
		d._name_edit.text = "vfy_noext"
		var appended: String = d._save_path()
		_ok("B %s: a name with no extension gets .%s appended" % [label, site[2]],
			appended.ends_with("." + String(site[2])), appended)
		## empty name -> Save disabled, and _confirm() returns without calling back
		d._name_edit.text = ""
		d._refresh_primary()
		_ok("B %s: an empty name disables Save" % label, d._primary.disabled)
		(d as Node).free()
		await _frames(1)

	## --- CANCEL must not hand the caller a path ------------------------------
	var runs_before: int = dm._runs.size()
	## The scratch dir legitimately holds `vfy_asset.png` (this probe's own
	## fixture, written above), so "no file appeared" compares against this
	## snapshot rather than demanding an empty directory -- the old `size() == 0`
	## failed against its own fixture (probe stale, found 2026-10-18).
	var files_before: Array = Array(DirAccess.get_files_at(scratch))
	dm._pick_geojson_destination()
	await _frames(3)
	var bs2 := _browsers(dm)
	if bs2.size() == 1:
		var dd = bs2[0]
		dd.navigate(scratch)
		await _frames(2)
		var cancel := _button_named(dd, "Cancel")
		_ok("B cancel: a Cancel button exists", cancel != null)
		if cancel != null:
			cancel.pressed.emit()
			await _frames(3)
		_ok("B cancel: nothing was exported", dm._runs.size() == runs_before,
			"%d -> %d" % [runs_before, dm._runs.size()])
		_ok("B cancel: no file appeared in the scratch dir",
			Array(DirAccess.get_files_at(scratch)) == files_before,
			"before=%s now=%s" % [str(files_before), str(DirAccess.get_files_at(scratch))])
		_ok("B cancel: the browser freed itself", _browsers(dm).size() == 0)

	## --- OVERWRITE: an existing file must interpose a confirm ---------------
	var victim := scratch + "/vfy_overwrite.geojson"
	var vf := FileAccess.open(victim, FileAccess.WRITE)
	vf.store_string("ORIGINAL-CONTENT-MUST-SURVIVE")
	vf.close()
	_ok("B overwrite: the victim file was written", FileAccess.file_exists(victim))
	var runs_b2: int = dm._runs.size()
	dm._pick_geojson_destination()
	await _frames(3)
	var bs3 := _browsers(dm)
	if bs3.size() == 1:
		var d3 = bs3[0]
		d3.navigate(scratch)
		await _frames(2)
		d3._name_edit.text = "vfy_overwrite"
		d3._refresh_primary()
		d3._confirm()
		await _frames(4)
		var cds := _confirms(app)
		var overwrite_prompt: AcceptDialog = null
		for c in cds:
			if String((c as AcceptDialog).title).find("Overwrite") >= 0:
				overwrite_prompt = c
		_ok("B overwrite: a confirm interposed", overwrite_prompt != null,
			"%d confirmation cards on the app, none titled Overwrite" % cds.size())
		_ok("B overwrite: the export did NOT run yet", dm._runs.size() == runs_b2,
			"%d -> %d" % [runs_b2, dm._runs.size()])
		var still := FileAccess.open(victim, FileAccess.READ)
		var body := still.get_as_text()
		still.close()
		_ok("B overwrite: the file is untouched while the prompt is up",
			body == "ORIGINAL-CONTENT-MUST-SURVIVE", body.substr(0, 40))
		if overwrite_prompt != null:
			_ok("B overwrite: its action button says Overwrite",
				_card_button(overwrite_prompt, "Overwrite") != null)
			## dismiss -> nothing happens
			overwrite_prompt.canceled.emit()
			await _frames(3)
			var s2 := FileAccess.open(victim, FileAccess.READ)
			var b2 := s2.get_as_text()
			s2.close()
			_ok("B overwrite: dismissing writes nothing",
				b2 == "ORIGINAL-CONTENT-MUST-SURVIVE" and dm._runs.size() == runs_b2)
		## now confirm for real
		dm._pick_geojson_destination()
		await _frames(3)
		var bs4 := _browsers(dm)
		if bs4.size() == 1:
			var d4 = bs4[0]
			d4.navigate(scratch)
			await _frames(2)
			d4._name_edit.text = "vfy_overwrite"
			d4._refresh_primary()
			d4._confirm()
			await _frames(4)
			var pr: AcceptDialog = null
			for c in _confirms(app):
				if String((c as AcceptDialog).title).find("Overwrite") >= 0:
					pr = c
			if pr != null:
				_card_button(pr, "Overwrite").pressed.emit()
				await _frames(5)
			## **Re-derived 2026-10-18 from `data_manager_window.gd::
			## _pick_geojson_destination`:** the picker's callback only ADOPTS
			## the destination (`_gis_dest`); its own hint says "nothing is
			## written until you press Export". The old check demanded the file
			## be replaced by the confirm alone, which is the pre-redesign shape
			## (probe stale). So: confirming must adopt the path and still leave
			## the file alone; the footer's Export (`_run_geojson_export_here`)
			## is what replaces it.
			var s3 := FileAccess.open(victim, FileAccess.READ)
			var b3 := s3.get_as_text()
			s3.close()
			_ok("B overwrite: confirming adopts the destination",
				String(dm._gis_dest).get_file() == "vfy_overwrite.geojson",
				"_gis_dest=%s" % String(dm._gis_dest))
			_ok("B overwrite: confirming alone writes nothing (Export does)",
				b3 == "ORIGINAL-CONTENT-MUST-SURVIVE", b3.substr(0, 40))
			dm._run_geojson_export_here()
			await _frames(4)
			var s4 := FileAccess.open(victim, FileAccess.READ)
			var b4 := s4.get_as_text()
			s4.close()
			_ok("B overwrite: Export then DOES replace it", b4 != "ORIGINAL-CONTENT-MUST-SURVIVE",
				"file unchanged after Export")

	# =====================================================================
	# LANE C -- three snapshot states, deleting the PNG myself
	# =====================================================================
	var vroot := OS.get_environment("TEMP").replace("\\", "/") + "/cartalith-vfy-vault"
	if DirAccess.dir_exists_absolute(vroot):
		OS.move_to_trash(ProjectSettings.globalize_path(vroot))
	DirAccess.make_dir_recursive_absolute(vroot + "/Locations")
	var nf := FileAccess.open(vroot + "/Locations/VfyTown.md", FileAccess.WRITE)
	nf.store_string("# VfyTown\n")
	nf.close()
	var conn: Dictionary = bridge.vault_connect(vroot, "VfyVault")
	_ok("C: the scratch vault binds", bool(conn.get("ok", false)), String(conn.get("error", "")))
	var setts: Array = bridge.settlements()
	if setts.is_empty():
		_ok("C: settlements exist", false)
		_finish()
		return
	var tid := int((setts[0] as Dictionary).get("tid", 0))
	app.open_vault("settlement", tid, String((setts[0] as Dictionary).get("name", "")))
	await _frames(3)
	var vw = app.vault_window
	if vw == null:
		print("VFY  ABORT: vault window absent")
		_finish_code(2)
		return

	var t1 := _texts(vw, [])
	var c1_none := _count_containing(t1, "○ not generated")
	var c1_tick := _count_containing(t1, "✓ .")
	var c1_gone := _count_containing(t1, "✕ .")
	_ok("C state 1 (never generated): every radius reads ○, none ticks, none gone",
		c1_none == 3 and c1_tick == 0 and c1_gone == 0,
		"○%d ✓%d ✕%d" % [c1_none, c1_tick, c1_gone])

	var snap: Dictionary = bridge.vault_snapshot("settlement", tid, "local", "", 128)
	_ok("C: the local snapshot writes", bool(snap.get("ok", false)), String(snap.get("error", "")))
	var rel := String(snap.get("rel", ""))
	var abs_png := vroot + "/" + rel
	_ok("C: the PNG is on disk", FileAccess.file_exists(abs_png), abs_png)
	vw._rebuild()
	await _frames(2)
	var t2 := _texts(vw, [])
	var c2_none := _count_containing(t2, "○ not generated")
	var c2_tick := _count_containing(t2, "✓ .")
	var c2_gone := _count_containing(t2, "✕ .")
	_ok("C state 2 (present): one ticks, two still ○, none gone",
		c2_none == 2 and c2_tick == 1 and c2_gone == 0,
		"○%d ✓%d ✕%d" % [c2_none, c2_tick, c2_gone])
	_ok("C state 2: its button says Regenerate local",
		_count_containing(t2, _form("Regenerate local")) == 1, str(t2))

	## MY OWN deletion, through DirAccess, behind the panel's back.
	var rc := DirAccess.remove_absolute(ProjectSettings.globalize_path(abs_png))
	_ok("C: I deleted the PNG myself", rc == OK and not FileAccess.file_exists(abs_png), "err=%d" % rc)
	vw._rebuild()
	await _frames(2)
	var t3 := _texts(vw, [])
	var c3_none := _count_containing(t3, "○ not generated")
	var c3_tick := _count_containing(t3, "✓ .")
	var c3_gone := _count_containing(t3, "✕ .")
	_ok("C state 3 (deleted): the tick is gone and the row is marked ✕",
		c3_none == 2 and c3_tick == 0 and c3_gone == 1,
		"○%d ✓%d ✕%d" % [c3_none, c3_tick, c3_gone])
	_ok("C state 3: the button is no longer Regenerate",
		_count_containing(t3, _form("Regenerate local")) == 0, str(t3))
	_ok("C state 3: it offers `Generate local again`, exactly once",
		_count_containing(t3, _form("Generate local again")) == 1,
		"%d" % _count_containing(t3, _form("Generate local again")))
	_ok("C: three states are three DISTINGUISHABLE renderings",
		("%d%d%d" % [c1_none, c1_tick, c1_gone]) != ("%d%d%d" % [c2_none, c2_tick, c2_gone])
			and ("%d%d%d" % [c2_none, c2_tick, c2_gone]) != ("%d%d%d" % [c3_none, c3_tick, c3_gone])
			and ("%d%d%d" % [c1_none, c1_tick, c1_gone]) != ("%d%d%d" % [c3_none, c3_tick, c3_gone]),
		"%d%d%d | %d%d%d | %d%d%d" % [c1_none, c1_tick, c1_gone, c2_none, c2_tick, c2_gone,
			c3_none, c3_tick, c3_gone])
	## and the Map checkbox is withdrawn
	var offered := false
	for fd in bridge.vault_export_fields("settlement", tid):
		if String((fd as Dictionary).get("key", "")) == "map_local":
			offered = true
	_ok("C: the Map checkbox is withdrawn for a deleted image", not offered)

	_finish()


func _finish() -> void:
	_finish_code(1 if _fail > 0 else 0)

func _finish_code(code: int) -> void:
	print("VFY  DONE  %d checks, %d FAILED" % [_n, _fail])
	get_tree().quit(code)
