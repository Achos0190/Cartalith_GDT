extends Node
## Story menus probe (`STORY_MENUS_PROPOSAL.md`, Ruling CK, 2026-10-18).
##
## Asserts the menu structure the approved milestones build, on the live shell
## `menus.gd` builds, and saves a screenshot of each new or changed menu so the
## result can be compared with `design/story-menus-2026-10-17/` by eye:
##
##   SM-1  the Data menu is titled World, with RECORDS / TECHNICAL bands, the
##         Import ▸ / Export ▸ / Sources & validation ▸ submenus holding every
##         `DataManagerWindow.ROUTES` row exactly once, Places… and Timeline
##         pressing through to CIVIL, and Places without notes… live (SM-5) and
##         opening the vault panel's section. Tablet: one World menu, pipeline
##         rows first, Data's rows below.
##   SM-2  an eighth menu, Story, after World (tablet ☰ · File · World · Story):
##         TIME / JOURNEYS / CONFLICTS & CAMPAIGNS / NOTES with the proposal's
##         §3.3 rows; the three rows SM-2 drew disabled now live with their ids
##         (SM-5 Places without notes…, SM-6 Saved journeys… and Conflicts…),
##         each pressed through to its window over the generated world; Ctrl+Shift+T and Ctrl+Shift+N bound through
##         `_bind_accelerator` (rebindable, listed by the shortcuts dialog, no
##         collision anywhere on the bar); Travel library moved here from World;
##         every enabled row pressed through to its destination over a small
##         generated world; the "this place" rows disabled with a reason until a
##         settlement is current, and the campaigns readout and place rows
##         answering "generating" mid-generation rather than reading the engine.
##         Phone: the MORE root's STORY section and its four band screens.
##   SM-3  File ▸ Export ▸ (FOR THE TABLE Player map… Ctrl+Shift+E / DM / full
##         map…, SHARE Export map image… plus the two disabled writers, DATA
##         the four Export routes); World ends on the "Export is in File ▸
##         Export" signpost; every route id 400+i still maps to route i; the
##         presets set the dialog's layer switches (Player: Journey routes off,
##         the rest on; DM: all on) and the Player row's tooltip says it hides
##         whole layers only.
##   SM-4  the CIVIL context card: Open in city viewer… and Open/Attach note
##         renamed; Add event to timeline here ▸ Battle · Siege · Front · Arrow
##         (Battle recorded at once, Front arms the Conflict tool), its tip
##         naming the gap; Plan journey from here / Journey to here driving a
##         real route into the planner; on the phone one Add event row and the
##         peek sheet's chips in A8's order. Screenshots of the card / sheet.
##   SM-7  Ctrl+Shift+M is used once on the bar, by Window ▸ Session mode, and
##         is rebindable. The mode's behaviour is `_sessionmode_probe.gd`'s.
##   PC-9  (`PC_SHELL_PROPOSAL.md` §3.8, Rulings DX and DY, 2026-11-01): the menu
##         above is titled Records on every bar; its Timeline row is the signpost
##         "Timeline is in Story ▸ Timeline" and Story's Places without notes is a
##         signpost to Records. File's second row is Generate world on the desktop;
##         the tablet's bar is ☰ · File · World · Records · Story, World holding
##         only the WORLD domain's rows (Generate world first) and File no Generate
##         world row. The SM-1/SM-2 lines above describe the bar before PC-9.
##
## The expected row lists are written here as literals (the proposal's §3
## tables), never read back from `menus.gd`, so a reordering or a dropped row
## there fails here.
##
## Run WINDOWED (menus are drawn and captured; `--headless` delivers no
## texture), from `godot-project/`:
##
##   Godot_v4.7.1-stable_win64_console.exe --path . _storymenus_probe.tscn -- --vp 1366x768 --out C:/abs/dir
##   ... _storymenus_probe.tscn -- --vp 1920x1080 --out C:/abs/dir
##   ... _storymenus_probe.tscn -- --force-touch --vp 2560x1600 --out C:/abs/dir   (tablet)
##   ... _storymenus_probe.tscn -- --force-touch --vp 1080x2340 --out C:/abs/dir   (phone)
##
## `--vp WxH` sizes the host SubViewport (default 1366x768); `--force-touch`
## is `dcc_shell.gd`'s own override and picks tablet or phone from the size;
## `--out DIR` is where the PNGs go (omitted: no screenshots, checks still run).
##
## Result: an assertion. Prints `STORY ok  |FAIL  <check>` rows, `STORY SHOT
## <path>` per saved capture, and `STORY RESULT <n> checks, <f> failed (<form>)`.
## Exit 0 when nothing failed, 1 when a check failed, 2 when the shell could not
## be measured (no extension, no menu bar).

var app: Node
var _vp: SubViewport
var _checks := 0
var _fails := 0
var _out := ""
var _form := "desktop"
## The World popup, kept by `_sm2` for its Places without notes… press.
var world_p: PopupMenu

## World's rows below the head row, as the proposal's §3.2 table lists them
## (separators by caption). Travel library… closed RECORDS until SM-2 moved it.
## IA-3 (Ruling IK): no signposts; World data tables… and Name styles… close RECORDS; RULES and TOWN LAYOUTS
## bands; Import moved to File; SOURCES & VALIDATION is Definitions alone (the five gap routes left, Q5).
## Ruling JK (2026-12-07, `LABEL_MANAGER_SCOPE.md` Q1): Label manager… closes RECORDS, after Name styles…
## (`menus.gd::ID_LABEL_MANAGER`); this list lacked it until 2026-12-19, so the probe sat red on main.
const WORLD_ROWS: Array = ["⧉ Data manager", "|RECORDS", "Factions…", "Places…",
	"Markdown vault…", "Browse & edit a note…", "Places without notes…",
	"World data tables…", "Name styles…", "Label manager…", "|RULES", "Settlement types…", "Generation rules…",
	"|TOWN LAYOUTS", "Check frozen towns…", "Re-lay all frozen towns…", "|SOURCES & VALIDATION", "Definitions"]

## File ▸ Export ▸'s rows, the proposal's §3.1 table in A2's order. The DATA
## band is the four `ROUTES` Export rows as `_add_route_rows` labels them.
## Ruling JV (2026-12-08): Print sheet (PDF)… follows Export map image… in SHARE (`menus.gd::ID_EXPORT_PRINT_SHEET`);
## this list lacked it until 2026-12-19.
const FILE_EXPORT_ROWS: Array = ["|FOR THE TABLE", "Player map…", "DM / full map…",
	"|SHARE", "Export map image…", "Print sheet (PDF)…",
	"|DATA", "Maps   tiles", "GIS / GeoJSON   .geojson", "World Data   map + atlas", "Assets   .zip"]

## Story's rows, the proposal's §3.3 table in the mockup's (A2) order. The
## campaigns row is a live readout; its text is normalised to `Campaigns*`.
## PC-4: the political row is "…of the selection" once the Context panel has Inspect.
## PC-6: the assistant row is "Ask the assistant about the selection" once the panel has Ask.
const STORY_ROWS: Array = ["|TIME", "Timeline", "Political history of the selection",
	"Faction history…", "|JOURNEYS", "Journey planner", "Saved journeys…", "Travel library…",
	"|CONFLICTS & CAMPAIGNS", "Conflicts…", "Campaigns*",
	"|NOTES", "Note for the selection", "Places without notes is in Records", "Ask the assistant about the selection"]
## The rows SM-2 drew disabled, built by SM-5/SM-6: row -> the id it must carry
## (written as literals, not read from `DccMenus`, so a renumbered id fails here).
## PC-9: Story's Places without notes… is a signpost now; id 731 is Records' row (checked there).
const STORY_BUILT: Dictionary = {"Saved journeys…": 732, "Conflicts…": 733}
## LLM-3's row in the NOTES band: the assistant panel (id 901, a literal so a renumbering fails here).
const STORY_LLM3_ID := 901

## The tablet canvas's own World rows (`menus.gd::_world`), which must stay on
## top and unchanged (Q2: "nothing already in the tablet World menu moves").
## PC-9 (Ruling DY): the tablet's World menu is these rows and nothing else; "Run pipeline" is
## "Generate world" since Ruling DX PQ11.
## IA-7 (Ruling IK, `menus.gd::_world`): the short bar's World menu opens with File's WORLD band
## (`_build_world_band`), so New world… and New world from selection… lead it; red on the old list until 2026-12-01.
const TABLET_WORLD_HEAD: Array = ["New world…", "Generate world", "Reset generation parameters",
	"Reset one stage", "New world from selection…", "|", "Generation pipeline", "Sculpt", "|", "Seed & size…"]

const DESKTOP_TITLES: Array = ["File", "Edit", "Assets", "Records", "Story", "Preferences", "Window", "Help"]
const TABLET_TITLES: Array = ["☰", "File", "World", "Records", "Story"]

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame

func _arg(name: String, dflt: String) -> String:
	var args := OS.get_cmdline_user_args()
	var i := args.find(name)
	if i >= 0 and i + 1 < args.size():
		return String(args[i + 1])
	return dflt

func _check(name: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	print("STORY %s  %s%s" % ["ok  " if cond else "FAIL", name,
		("  -- " + detail) if detail != "" else ""])
	if not cond:
		_fails += 1

func _menu_button(title: String) -> MenuButton:
	for ch in app.menu_bar_row.get_children():
		if ch is MenuButton and (ch as MenuButton).text == title:
			return ch
	return null

## A popup's rows as strings: an item's text, a separator as `|` plus its caption.
func _rows(p: PopupMenu) -> Array:
	var out: Array = []
	for i in p.item_count:
		if p.is_item_separator(i):
			out.append("|" + p.get_item_text(i))
		else:
			out.append(p.get_item_text(i))
	return out

func _index_of(p: PopupMenu, text: String) -> int:
	for i in p.item_count:
		if not p.is_item_separator(i) and p.get_item_text(i) == text:
			return i
	return -1

func _sub(p: PopupMenu, title: String) -> PopupMenu:
	var i := _index_of(p, title)
	if i < 0 or p.get_item_submenu(i) == "":
		return null
	return p.get_node_or_null(NodePath(p.get_item_submenu(i))) as PopupMenu

func _shot(name: String) -> void:
	if _out == "":
		return
	await RenderingServer.frame_post_draw
	var img := _vp.get_texture().get_image()
	if img == null:
		_check("capture %s returned an image" % name, false)
		return
	var path := _out.path_join("story_%s_%s.png" % [_form, name])
	img.save_png(path)
	print("STORY SHOT %s" % path)

func _close_popups(n: Node) -> void:
	if n is PopupMenu and (n as PopupMenu).visible:
		(n as PopupMenu).hide()
	for c in n.get_children(true):
		_close_popups(c)

func _ready() -> void:
	var wd := Timer.new()
	wd.wait_time = 240.0
	wd.one_shot = true
	add_child(wd)
	wd.timeout.connect(func():
		print("STORY WATCHDOG TIMEOUT")
		get_tree().quit(3))
	wd.start()
	await _frames(2)
	if not ClassDB.class_exists("WorldGen"):
		print("STORY FATAL extension did not load")
		get_tree().quit(2)
		return
	_out = _arg("--out", "")
	if _out != "":
		DirAccess.make_dir_recursive_absolute(_out)
	var parts: PackedStringArray = _arg("--vp", "1366x768").split("x")
	var vw := int(parts[0])
	var vh := int(parts[1])
	DisplayServer.window_set_size(Vector2i(mini(vw, 1600), mini(vh, 1000)))
	_vp = SubViewport.new()
	_vp.size = Vector2i(vw, vh)
	_vp.transparent_bg = false
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.6).timeout
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	if "phone_project_picker" in app and app.phone_project_picker != null:
		app.phone_project_picker.hide()
	await _frames(6)
	if app.get("menu_bar_row") == null:
		print("STORY FATAL no menu bar")
		get_tree().quit(2)
		return
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_form += "_%dx%d" % [vw, vh]
	print("STORY form=%s touch=%s" % [_form, str(DccTheme.is_touch())])

	var titles: Array = []
	for ch in app.menu_bar_row.get_children():
		if ch is MenuButton:
			titles.append((ch as MenuButton).text)
	## `tablet` here is the tablet's SHORT bar (☰ · File · World · Records · Story). MS-7 (Ruling DY PQ6):
	## a tablet from 1 180 dp of width (`DccTheme.TABLET_WHOLE_BAR_DP`, a literal here) gets the PC's eight
	## menus whole, so at 1280 or 2560 wide it is checked as the desktop bar. This probe's host viewport is
	## 1 dp per px, so `vw` is the width in dp. It was red there until 2026-12-01.
	var tablet := DccTheme.is_tablet() and vw < 1180
	var want_titles: Array = TABLET_TITLES if tablet else DESKTOP_TITLES
	_check("menu bar titles are %s" % str(want_titles), titles == want_titles, str(titles))
	_check("no menu is titled Data any more", not titles.has("Data"), str(titles))

	## The bar must fit: every MenuButton's drawn rect inside the viewport. On
	## a pointer the bar shares its row with the readout cluster, so each
	## button is also checked against its row's visible rect (`MISTAKES.md`:
	## assert the drawn rect against the container's VISIBLE rect).
	if not DccTheme.is_phone():
		var row_rect: Rect2 = (app.menu_bar_row as Control).get_global_rect()
		for ch in app.menu_bar_row.get_children():
			if ch is MenuButton:
				var r: Rect2 = (ch as Control).get_global_rect()
				_check("menu '%s' is drawn inside the %dpx-wide window" % [(ch as MenuButton).text, vw],
					r.position.x >= 0.0 and r.end.x <= float(vw) and row_rect.encloses(r),
					"rect=%s row=%s" % [str(r), str(row_rect)])

	## PC-9 / Ruling DY: the records menu is titled Records on every bar.
	var world_mb := _menu_button("Records")
	_check("a Records menu exists", world_mb != null)
	if world_mb == null:
		_finish()
		return
	var world := world_mb.get_popup()
	world.about_to_popup.emit()
	var rows := _rows(world)
	if tablet:
		var wmb := _menu_button("World")
		var wrows: Array = []
		if wmb != null:
			wmb.get_popup().about_to_popup.emit()
			wrows = _rows(wmb.get_popup())
		var head_norm := wrows.map(func(s): return "|" if String(s).begins_with("|") else s)
		_check("tablet World holds the WORLD domain's rows and nothing else (Ruling DY)",
			head_norm == TABLET_WORLD_HEAD, str(wrows))
	_check("Records' rows are the proposal's §3.2 list, in order (PC-9 signpost)", rows == WORLD_ROWS, str(rows))
	## Ruling DY: Generate world sits in File, directly after New world…, except on the
	## tablet's short bar, whose World menu holds it.
	var fmb := _menu_button("File")
	var frows: Array = _rows(fmb.get_popup()) if fmb != null else []
	if tablet:
		_check("tablet File has no Generate world row (World holds it)", not frows.has("Generate world"), str(frows))
	else:
		var gi := frows.find("New world…")
		_check("File's row after New world… is Generate world",
			gi >= 0 and gi + 1 < frows.size() and frows[gi + 1] == "Generate world", str(frows.slice(0, 4)))
		var gidx := _index_of(fmb.get_popup(), "Generate world")
		_check("File ▸ Generate world is id 710 with Ctrl+R",
			gidx >= 0 and fmb.get_popup().get_item_id(gidx) == 710
				and fmb.get_popup().get_item_accelerator(gidx) == (KEY_MASK_CTRL | KEY_R),
			"idx=%d" % gidx)

	## Every Data-manager route exactly once, across World's two submenus and
	## File ▸ Export ▸ (SM-3), each row's id naming ITS route: id 400+i must
	## carry `ROUTES[i]`'s label (a build-order id would renumber them).
	var seen := {}
	var file_mb := _menu_button("File")
	var fexp: PopupMenu = _sub(file_mb.get_popup(), "Export") if file_mb != null else null
	_check("File ▸ Export is a submenu (SM-3)", fexp != null)
	## IA-3: Import is File's (Q2), and Definitions sits in Records itself; the five Sources & validation gap
	## routes were deleted from `ROUTES` (2026-12-01, with Import ▸ Maps), so "every route once" means every route.
	var fimp: PopupMenu = _sub(file_mb.get_popup(), "Import") if file_mb != null else null
	_check("File ▸ Import is a submenu (IA-3)", fimp != null)
	_check("Records has no Import ▸ or Sources & validation ▸ submenu (IA-3)", _sub(world, "Import") == null and _sub(world, "Sources & validation") == null)
	var route_pops: Array = [fexp, fimp, world]
	var no_engine := ["import_maps", "sources_external", "sources_connected", "sources_registry", "val_check", "val_repair"]
	var mislabelled: Array = []
	for sp in route_pops:
		if sp == null:
			continue
		for i in (sp as PopupMenu).item_count:
			var id: int = (sp as PopupMenu).get_item_id(i)
			if not (sp as PopupMenu).is_item_separator(i) and id >= DccMenus.ID_DATA_ROUTE_FIRST \
					and id < DccMenus.ID_DATA_ROUTE_FIRST + DataManagerWindow.ROUTES.size():
				seen[id] = int(seen.get(id, 0)) + 1
				var want_label := String(DataManagerWindow.ROUTES[id - DccMenus.ID_DATA_ROUTE_FIRST]["label"])
				if not (sp as PopupMenu).get_item_text(i).begins_with(want_label):
					mislabelled.append("%d=%s" % [id, (sp as PopupMenu).get_item_text(i)])
	var leaked: Array = []
	for r in DataManagerWindow.ROUTES:
		if no_engine.has(String(r["id"])) or String(r["kind"]) == "gap":
			leaked.append(r["id"])
	var once := seen.size() == DataManagerWindow.ROUTES.size() and leaked.is_empty() 		and seen.values().all(func(v): return v == 1)
	_check("every DataManagerWindow route row appears exactly once, and no engine-less route is listed (%d routes)" % DataManagerWindow.ROUTES.size(),
		once, str([seen, leaked]))
	_check("route id 400+i carries ROUTES[i]'s label", mislabelled.is_empty(), str(mislabelled))
	_check("World has no Export ▸ submenu any more (SM-3)", _sub(world, "Export") == null)
	if fexp != null:
		await _sm3(fexp)

	var pwn := _index_of(world, "Places without notes…")
	_check("World ▸ Places without notes… is live (SM-5), id 731, with a tooltip",
		pwn >= 0 and not world.is_item_disabled(pwn) and world.get_item_id(pwn) == 731
			and world.get_item_tooltip(pwn).findn("Not built") < 0 and world.get_item_tooltip(pwn) != "",
		world.get_item_tooltip(pwn) if pwn >= 0 else "missing")

	## Places… and Timeline press through to CIVIL. Start from WORLD so the
	## press has to switch the domain.
	app.select_domain("world")
	await _frames(3)
	world.id_pressed.emit(DccMenus.ID_PLACES)
	await _frames(4)
	_check("Places… switches to CIVIL", app.active_domain() == "civilization", app.active_domain())
	app.select_domain("world")
	await _frames(3)
	## PC-9 (finding M3) made Records' Timeline row a signpost and IA-3 removed it; no row carries 722.
	_check("Records has no Timeline row or signpost and no row carries 722",
		_index_of(world, "Timeline is in Story ▸ Timeline") < 0 and world.get_item_index(DccMenus.ID_WORLD_TIMELINE) < 0)
	app.select_domain("world")
	await _frames(3)

	await _sm2()

	## Screenshots: the World menu open, then its Import ▸ submenu beside it.
	if not DccTheme.is_phone():
		world_mb.show_popup()
		await _frames(4)
		await _shot("world")
		var imp := _sub(world, "Import")
		if imp != null:
			imp.popup(Rect2i(Vector2i(int(world.position.x + world.size.x), int(world.position.y)), Vector2i.ZERO))
			await _frames(4)
			await _shot("world_import")
		_close_popups(app)
		await _frames(3)
		var story_mb := _menu_button("Story")
		if story_mb != null:
			story_mb.show_popup()
			await _frames(4)
			await _shot("story")
			_close_popups(app)
			await _frames(3)
		## SM-3: File open with its Export ▸ submenu beside it.
		var file_mb2 := _menu_button("File")
		if file_mb2 != null:
			file_mb2.show_popup()
			await _frames(4)
			var fpop := file_mb2.get_popup()
			var fx := _sub(fpop, "Export")
			if fx != null:
				fx.popup(Rect2i(Vector2i(int(fpop.position.x + fpop.size.x), int(fpop.position.y)), Vector2i.ZERO))
				await _frames(4)
			await _shot("file_export")
			_close_popups(app)
			await _frames(3)
	else:
		var pm = app.get("_phone_menu")
		_check("the phone has a PhoneMenu", pm != null)
		if pm != null:
			pm.open()
			await _frames(4)
			await _shot("more")
			## MS-4: the four STORY band rows are the STORY tab's screen (`open_story()`), not MENU's root.
			pm.open_story()
			await _frames(4)
			var root_txt: Array = []
			_labels(pm._screen_body, root_txt)
			## MS-6: the STORY sheet draws four segments (chips) over the shown band, not four drill rows.
			for cap in ["TIME", "JOURNEYS", "CONFLICTS", "NOTES"]:
				_check("the STORY sheet draws the segment '%s'" % cap, root_txt.has(cap), str(root_txt))
			pm.open()
			pm._push(pm._menu_popup("Records", false), "Records", pm.SCREEN_LEVEL)
			await _frames(4)
			await _shot("more_data")
			## Every Story row lands on its band's screen.
			var smb := _menu_button("Story")
			var story_p: PopupMenu = smb.get_popup() if smb != null else null
			var band_txt: Array = []
			for r in pm.STORY_ROWS:
				pm.open()
				pm._push_screen("story", String(r["band"]))
				await _frames(4)
				_labels(pm._screen_body, band_txt)
				if String(r["band"]) == "JOURNEYS":
					await _shot("more_story_journeys")
			if story_p != null:
				for i in story_p.item_count:
					if story_p.is_item_separator(i):
						continue
					var t := story_p.get_item_text(i)
					_check("phone STORY screens draw '%s'" % t, band_txt.has(t), "")
			pm.close()
			await _frames(3)
	_finish()

## Every Label and Button text under `n`, depth first.
func _labels(n: Node, out: Array) -> void:
	if n is Label:
		out.append((n as Label).text)
	elif n is Button:
		out.append((n as Button).text)
	for c in n.get_children():
		_labels(c, out)

## A popup's rows with the campaigns readout normalised (its text is live).
func _story_rows(p: PopupMenu) -> Array:
	return _rows(p).map(func(s): return "Campaigns*" if String(s).begins_with("Campaigns") else s)

## Every accelerator under `p`, deep: `[menu path, accel]`.
func _all_accels(p: PopupMenu, path: String, out: Array) -> void:
	for i in p.item_count:
		var a := p.get_item_accelerator(i)
		if a != 0:
			out.append([path + " > " + p.get_item_text(i), a])
		var sub := p.get_item_submenu(i)
		if sub != "":
			var sp := p.get_node_or_null(NodePath(sub)) as PopupMenu
			if sp != null:
				_all_accels(sp, path + " > " + p.get_item_text(i), out)

## SM-3's checks on File ▸ Export ▸ (see the header). Runs before any world
## exists, so the dialog rows are first seen refused with "No world".
func _sm3(fexp: PopupMenu) -> void:
	fexp.about_to_popup.emit()
	_check("File ▸ Export's rows are the proposal's §3.1 list, in order",
		_rows(fexp) == FILE_EXPORT_ROWS, str(_rows(fexp)))
	var pl := _index_of(fexp, "Player map…")
	var dm := _index_of(fexp, "DM / full map…")
	_check("Player map… carries Ctrl+Shift+E, rebindable",
		pl >= 0 and fexp.get_item_accelerator(pl) == (KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_E)
			and app.menus.is_rebindable_shortcut(DccMenus.ID_EXPORT_PLAYER))
	var accs: Array = []
	for ch in app.menu_bar_row.get_children():
		if ch is MenuButton:
			_all_accels((ch as MenuButton).get_popup(), (ch as MenuButton).text, accs)
	var users := accs.filter(func(e): return int(e[1]) == (KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_E))
	_check("Ctrl+Shift+E is used by exactly one row on the whole bar", users.size() == 1, str(users))
	var listed: Array = app.shortcuts_dialog._collect_from_menus()
	_check("Help ▸ Keyboard shortcuts lists Player map…",
		listed.any(func(e): return String(e[2]) == "Player map…"), "")
	## IA-3 (Q5): the unbuilt VTT writer left the menu (a backlog row). The print sheet came back built (Ruling JV)
	## and shares the image rows' no-world refusal.
	_check("VTT battle map (grid + walls)… is not in File ▸ Export (IA-3)", _index_of(fexp, "VTT battle map (grid + walls)…") < 0)
	var ps := _index_of(fexp, "Print sheet (PDF)…")
	_check("Print sheet (PDF)… is in File ▸ Export and refused with no world (Ruling JV)",
		ps >= 0 and fexp.is_item_disabled(ps) and fexp.get_item_tooltip(ps).begins_with("No world"), str(ps))
	_check("no world: Player / DM are refused with the No-world reason",
		fexp.is_item_disabled(pl) and fexp.is_item_disabled(dm)
			and fexp.get_item_tooltip(pl).begins_with("No world"), fexp.get_item_tooltip(pl))
	fexp.popup_hide.emit()
	_check("closing File ▸ Export re-enables the preset rows for the keyboard",
		not fexp.is_item_disabled(pl))
	## The Player row's tooltip is honest about what it hides (§7 risk 7).
	var tip := String(DccMenus.EXPORT_PLAYER_TIP)
	_check("Player map…'s tooltip says it hides whole layers, not DM-only items",
		tip.findn("Journey routes") >= 0 and tip.findn("Only whole layers") >= 0 and tip.findn("still exported") >= 0, tip)
	## A refused press opens nothing and says why.
	fexp.id_pressed.emit(DccMenus.ID_EXPORT_PLAYER)
	await _frames(3)
	_check("Player map… with no world opens no dialog",
		app.export_dialog == null or not app.export_dialog.visible)

## Presses a preset with a world loaded and reads the dialog's switches back.
func _sm3_presets() -> void:
	var fexp := _sub(_menu_button("File").get_popup(), "Export")
	fexp.about_to_popup.emit()
	var pl := _index_of(fexp, "Player map…")
	_check("with a world: Player map… is enabled", not fexp.is_item_disabled(pl), fexp.get_item_tooltip(pl))
	fexp.popup_hide.emit()
	## `coast` (the export's own province line, `1d00869f`) is on in both presets: the Player preset hides Journey
	## routes only (`EXPORT_PLAYER_TIP`). This list missed it until IA-3's run of the probe (stale since that commit).
	for preset in [["player", DccMenus.ID_EXPORT_PLAYER, {"ways": true, "labels": true,
			"icons": true, "territory": true, "coast": true, "routes": false, "colour_paint": true}],
			["dm", DccMenus.ID_EXPORT_DM, {"ways": true, "labels": true,
			"icons": true, "territory": true, "coast": true, "routes": true, "colour_paint": true}]]:
		fexp.id_pressed.emit(int(preset[1]))
		await _frames(4)
		var d = app.export_dialog
		var got := {}
		if d != null:
			for k in d._layer_boxes:
				got[String(k)] = (d._layer_boxes[k] as CheckBox).button_pressed
		_check("%s preset opens the dialog with switches %s" % [preset[0], str(preset[2])],
			d != null and d.visible and got == preset[2] and d.title.findn(String(d.PRESETS[preset[0]]["title"])) >= 0,
			"visible=%s got=%s title=%s" % [d != null and d.visible, str(got), d.title if d != null else ""])
		if String(preset[0]) == "player":
			await _shot("export_player")
		if d != null:
			d.hide()
		await _frames(2)
	## A plain Export map image… clears the preset title and keeps the switches.
	fexp.id_pressed.emit(DccMenus.ID_EXPORT_MAP_IMAGE)
	await _frames(4)
	var d2 = app.export_dialog
	_check("Export map image… opens the dialog without a preset title",
		d2 != null and d2.visible and d2.title == "Export map image", d2.title if d2 != null else "")
	if d2 != null:
		d2.hide()
	await _frames(2)

## The row of `rows` with id `id`, or `{}`.
func _row_id(rows: Array, id: String) -> Dictionary:
	for r in rows:
		if String((r as Dictionary).get("id", "")) == id:
			return r
	return {}

## The context request a right-click (or a phone long-press) on settlement
## `i` makes, built through the broker so `form` and `armed_tool` are live.
func _settlement_req(i: int) -> Dictionary:
	var s: Dictionary = app.bridge.settlements()[i]
	var raw := {"gx": float(s.get("x", 0)) + 0.5, "gy": float(s.get("y", 0)) + 0.5,
		"screen_pos": Vector2(480, 320), "hits": [{"kind": "settlement", "id": i}], "source": "mouse"}
	return app.context_broker.build_request(raw)

## SM-4's checks (see the header) over the probe's generated world.
func _sm4() -> void:
	var bridge = app.bridge
	var setts: Array = bridge.settlements()
	if setts.size() < 2:
		_check("SM-4 needs two settlements", false, str(setts.size()))
		return
	var civ: Node = null
	for ws in app._workspaces:
		if ws.has_method("_story_ctx_rows"):
			civ = ws
	_check("the CIVIL workspace provides the story rows", civ != null)
	if civ == null:
		return
	app.select_domain("civilization")
	app.arm_tool("inspect")
	await _frames(3)
	var phone := DccTheme.is_phone()
	var req := _settlement_req(0)
	var rows: Array = app.context_broker.collect(req)
	var nm := String(setts[0].get("name", ""))
	_check("card: Open in city viewer… replaces Open city layout",
		String(_row_id(rows, "civ.open_city_layout").get("label", "")) == "Open in city viewer…",
		String(_row_id(rows, "civ.open_city_layout").get("label", "")))
	## Ruling FJ: the settlement's note is ONE row, `note.open` (the retired `civ.vault_note` and its "Attach note to X…" are gone),
	## reading `Note…` while no note is linked and `Open note` once one is.
	var vn := String(_row_id(rows, "note.open").get("label", ""))
	_check("card: the one note row reads Note… / Open note, and civ.vault_note is gone",
		(vn == "Note…" or vn == "Open note") and _row_id(rows, "civ.vault_note").is_empty(), vn)
	var ev := _row_id(rows, "civ.add_event")
	_check("card: Add event is in Place here", String(ev.get("section", "")) == "place", str(ev.get("section")))
	if not phone:
		var kids: Array = ev.get("children", [])
		_check("card: Add event to timeline here ▸ Battle · Siege · Front · Arrow",
			kids.map(func(k): return String(k["label"])) == ["Battle", "Siege", "Front", "Arrow"],
			str(kids.map(func(k): return String(k["label"]))))
		_check("card: Add event's tooltip names where other events go",
			String(ev.get("tip", "")).findn("Political history") >= 0, String(ev.get("tip", "")))
		## Battle: recorded at once, at this cell, in the cursor's year.
		var before: int = bridge.conflict_list().size()
		if kids.size() == 4:
			(kids[0]["callable"] as Callable).call()
			await _frames(3)
			var after: Array = bridge.conflict_list()
			_check("Add event ▸ Battle records one battle at the cursor's year",
				after.size() == before + 1 and String(after[after.size() - 1].get("kind", "")) == "battle"
					and int(after[after.size() - 1].get("start_year", -999)) == int(bridge.get_civ_year()),
				"%d -> %d %s" % [before, after.size(), str(after[after.size() - 1]) if not after.is_empty() else ""])
			(kids[2]["callable"] as Callable).call()
			await _frames(3)
			_check("Add event ▸ Front arms the Conflict tool, kind front, first point placed",
				String(app.armed_tool) == "conflict" and String(civ.get("_conflict_kind")) == "front"
					and (civ.get("_conflict_points") as PackedVector2Array).size() == 1,
				"%s %s %d" % [app.armed_tool, civ.get("_conflict_kind"), (civ.get("_conflict_points") as PackedVector2Array).size()])
	else:
		_check("phone: Add event is one row, no submenu, chip 2",
			not ev.has("children") and int(ev.get("chip", 0)) == 2 and String(ev.get("chip_label", "")) == "Add event", str(ev.keys()))
		(ev["callable"] as Callable).call()
		await _frames(3)
		_check("phone: Add event arms the Conflict tool with the first point here",
			String(app.armed_tool) == "conflict" and (civ.get("_conflict_points") as PackedVector2Array).size() == 1)
	app.arm_tool("inspect")
	await _frames(2)

	var jf := _row_id(rows, "civ.journey_from")
	var jt := _row_id(rows, "civ.journey_to")
	_check("card: Plan journey from here is an enabled Go row",
		bool(jf.get("enabled", false)) and String(jf.get("section", "")) == "go")
	_check("card: Journey to here is disabled with its reason while no start is pending",
		not bool(jt.get("enabled", true)) and String(jt.get("reason", "")).begins_with("Pick a start first"),
		String(jt.get("reason", "")))

	## Screenshot the card (desktop/tablet) or the phone peek sheet, for a
	## settlement, before the journey legs change the armed tool.
	if not phone:
		app.context_broker.present(req, rows)
		await _frames(6)
		await _shot("card")
		if app.context_broker.card != null:
			app.context_broker.card.hide()
		await _frames(2)
	else:
		var pm = app.get("_phone_menu")
		pm.close()
		await _frames(2)
		pm.peek_card(req, rows, Callable())
		await _frames(6)
		var chips: PackedStringArray = pm.peek_chip_labels()
		var note_chip := "Open note" if vn.begins_with("Open note") else "Note"
		_check("phone peek chips are the four story verbs in A8's order",
			Array(chips) == [note_chip, "Add event", "Journey from here", "City viewer"], str(chips))
		await _shot("peek")
		pm._dismiss_peek_card()
		await _frames(3)

	## Journey: from settlement 0 to its nearest other settlement.
	var s0: Dictionary = setts[0]
	var best := 1
	var best_d := INF
	for i in range(1, setts.size()):
		var d := Vector2(float(setts[i]["x"]), float(setts[i]["y"])).distance_to(Vector2(float(s0["x"]), float(s0["y"])))
		if d < best_d:
			best_d = d
			best = i
	(jf["callable"] as Callable).call()
	await _frames(3)
	_check("Plan journey from here arms Route with this cell as its first stop",
		String(app.armed_tool) == "route" and (civ._infra._route_points as PackedVector2Array).size() == 1,
		"%s %d" % [app.armed_tool, (civ._infra._route_points as PackedVector2Array).size()])
	var rows2: Array = app.context_broker.collect(_settlement_req(best))
	var jt2 := _row_id(rows2, "civ.journey_to")
	_check("with a start pending, Journey to here is enabled", bool(jt2.get("enabled", false)))
	var rc: int = bridge.route_count()
	if bool(jt2.get("enabled", false)):
		(jt2["callable"] as Callable).call()
		await _frames(4)
		var civ_panel: Control = app._workspace_panels.get("civilization")
		var opened: bool = (jpv_window().visible and app.viewport.visible) if jpv_window() != null 			else (civ_panel != null and not civ_panel.visible)
		if jpv_window() != null:
			jpv_window().hide()
		_check("Journey to here commits the route and opens the planner on it (desktop: its window; touch: the swap)",
			bridge.route_count() == rc + 1 and opened,
			"routes %d -> %d" % [rc, bridge.route_count()])
	app.select_domain("world")
	await _frames(3)

## SM-2's checks (see the header). Runs on every form factor; generates a
## small world (256x192, as `_vfy_batch0905_probe.gd` does) for the
## press-through legs.
func _sm2() -> void:
	var story_mb := _menu_button("Story")
	_check("a Story menu exists", story_mb != null)
	if story_mb == null:
		return
	var story := story_mb.get_popup()
	story.about_to_popup.emit()
	_check("Story's rows are the proposal's §3.3 list, in order",
		_story_rows(story) == STORY_ROWS, str(_story_rows(story)))
	for t in STORY_BUILT:
		var i := _index_of(story, String(t))
		_check("Story ▸ %s is live with id %d and a tooltip (SM-5/SM-6)" % [t, STORY_BUILT[t]],
			i >= 0 and not story.is_item_disabled(i) and story.get_item_id(i) == int(STORY_BUILT[t])
				and story.get_item_tooltip(i) != "" and story.get_item_tooltip(i).findn("Not built") < 0,
			story.get_item_tooltip(i) if i >= 0 else "missing")
	var ai := _index_of(story, "Ask the assistant about the selection")
	_check("Story ▸ Ask the assistant about the selection (LLM-3's id 901, PC-6's form) is enabled with a tooltip that names the Ask tab and says it is off until turned on",
		ai >= 0 and not story.is_item_disabled(ai) and story.get_item_id(ai) == STORY_LLM3_ID
			and story.get_item_tooltip(ai).contains("Ask tab") and story.get_item_tooltip(ai).contains("Off until"),
		story.get_item_tooltip(ai) if ai >= 0 else "missing")
	var world := _menu_button("Records").get_popup()
	world_p = world
	_check("Travel library left Records, the old World (SM-2 moved it to Story)",
		_index_of(world, "Travel library…") < 0)

	## Accelerators: the two new ones are Ctrl+Shift+T / Ctrl+Shift+N, through
	## `_bind_accelerator` (so rebindable); Travel library keeps Shift+L; Journey
	## planner draws Shift+J (D-5, Ruling IK: the key moved from `app.gd` to the row, which is how it
	## is rebindable and listed; `app.gd` answers it on the phone only). The probe expected 0 until
	## 2026-12-01, a leftover of the row before `91776eb3`.
	var want_acc := {"Timeline": KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_T,
		"Note for the selection": KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_N,
		"Travel library…": KEY_MASK_SHIFT | KEY_L, "Journey planner": KEY_MASK_SHIFT | KEY_J}
	for t in want_acc:
		var i := _index_of(story, String(t))
		_check("Story ▸ %s accelerator is %s" % [t, OS.get_keycode_string(int(want_acc[t]))],
			i >= 0 and story.get_item_accelerator(i) == int(want_acc[t]),
			OS.get_keycode_string(story.get_item_accelerator(i)) if i >= 0 else "missing")
	for id in [DccMenus.ID_STORY_TIMELINE, DccMenus.ID_STORY_NOTES_HERE, DccMenus.ID_STORY_JOURNEY_PLANNER]:
		_check("id %d is rebindable (went through _bind_accelerator)" % id,
			app.menus.is_rebindable_shortcut(id))
	var accs: Array = []
	for ch in app.menu_bar_row.get_children():
		if ch is MenuButton:
			_all_accels((ch as MenuButton).get_popup(), (ch as MenuButton).text, accs)
	## SM-7's Ctrl+Shift+M joins the §3.5 set (Window ▸ Session mode; on the
	## tablet under ☰ ▸ Window, which `_all_accels` walks).
	for k in [KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_T, KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_N,
			KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_M]:
		var users := accs.filter(func(e): return int(e[1]) == k)
		_check("%s is used by exactly one row on the whole bar" % OS.get_keycode_string(k),
			users.size() == 1, str(users))
	var sess_users := accs.filter(func(e): return int(e[1]) == (KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_M))
	_check("Ctrl+Shift+M is Window ▸ Session mode (SM-7), rebindable",
		sess_users.size() == 1 and String(sess_users[0][0]).ends_with("Window > Session mode")
			and app.menus.is_rebindable_shortcut(DccMenus.ID_WIN_SESSION_MODE), str(sess_users))
	## The shortcuts dialog reads the live menus: both new keys must be listed.
	var listed: Array = app.shortcuts_dialog._collect_from_menus()
	for t in ["Timeline", "Note for the selection", "Journey planner"]:
		_check("Help ▸ Keyboard shortcuts lists Story ▸ %s" % t,
			listed.any(func(e): return String(e[0]) == "Story" and String(e[2]) == t), str(listed.size()))

	## No world yet: the place rows say so, and the readout prints no count.
	story.about_to_popup.emit()
	var pi := _index_of(story, "Political history of the selection")
	var ni := _index_of(story, "Note for the selection")
	_check("no world: the place rows are disabled with a reason",
		story.is_item_disabled(pi) and story.is_item_disabled(ni)
			and story.get_item_tooltip(ni) != "", story.get_item_tooltip(ni))
	var ci := -1
	for i in story.item_count:
		if story.get_item_text(i).begins_with("Campaigns"):
			ci = i
	_check("no world: the campaigns readout prints no count",
		ci >= 0 and story.get_item_text(ci).findn("no world") >= 0,
		story.get_item_text(ci) if ci >= 0 else "")
	## Closing the menu re-enables the accelerator rows (`menus.gd::_story`).
	story.popup_hide.emit()
	_check("closing Story re-enables the accelerator rows for the keyboard",
		not story.is_item_disabled(ni) and not story.is_item_disabled(pi))

	var bridge = app.bridge
	bridge.generate({"seed": 4242, "width_km": 2400.0, "grid_w": 256, "grid_h": 192,
		"archetype": "", "villages": true, "sea_level": 0.45})
	## Mid-generation gate: nothing may read the engine.
	await _frames(1)
	if bool(bridge.generating):
		story.about_to_popup.emit()
		_check("generating: the campaigns readout says so",
			story.get_item_text(ci).findn("generating") >= 0, story.get_item_text(ci))
		_check("generating: the place rows say a generation is running",
			story.is_item_disabled(ni) and story.get_item_tooltip(ni).findn("generation") >= 0,
			story.get_item_tooltip(ni))
		story.popup_hide.emit()
	else:
		_check("the generation was still running one frame in (gate leg reachable)", false)
	while bool(bridge.generating):
		await get_tree().create_timer(0.25).timeout
	await _frames(4)
	var setts: Array = bridge.settlements()
	_check("the probe world has settlements", setts.size() > 0, str(setts.size()))
	await _sm3_presets()
	await _sm4()

	## PC-4/PC-5: the note row gates on the one selection (`DccApp.selection`), which the earlier
	## `_sm3`/`_sm4` steps leave on a place; clear it so "nothing selected" is actually true here.
	app.select("", -1)
	await _frames(2)
	story.about_to_popup.emit()
	_check("world, nothing selected: Note for the selection is disabled with the no-place reason",
		story.is_item_disabled(ni) and story.get_item_tooltip(ni).findn("Nothing selected") >= 0,
		story.get_item_tooltip(ni))
	_check("world: the campaigns readout counts this year",
		story.get_item_text(ci).begins_with("Campaigns in year"), story.get_item_text(ci))
	story.popup_hide.emit()

	## Select the first settlement the way a map pick does.
	if setts.size() > 0:
		## PC-1/PC-4: the one selection path (the political row reads `DccApp.selection` since PC-4).
		app.select("settlement", 0)
		await _frames(2)
		story.about_to_popup.emit()
		_check("a settlement is current: both place rows are enabled",
			not story.is_item_disabled(pi) and not story.is_item_disabled(ni))
		story.popup_hide.emit()
		story.id_pressed.emit(DccMenus.ID_STORY_POLITICAL)
		await _frames(4)
		## PC-4: the row opens the Context panel's Inspect page at its history section, whose last
		## row opens the Place editor's Political tab (the row's shipped destination, one click on).
		## The phone has no docked Context panel: `app.open_context_tab` shows the right SHEET
		## (`phone_show_right_sheet`) and the history section lives behind it, so there the check is
		## that the sheet opened. The phone legs were red on this probe until 2026-12-01.
		var phone := DccTheme.is_phone()
		var hist: Node = app.right_dock_body.find_child("InspectHistory", true, false)
		_check("Political history of the selection opens Inspect at its history section (phone: the right sheet)",
			(phone and app.right_dock.visible)
				or (not phone and hist != null and (app._region_nodes[DccMenus.ID_WIN_RIGHT] as CanvasItem).visible),
			"history=%s" % str(hist))
		story.id_pressed.emit(DccMenus.ID_STORY_NOTES_HERE)
		await _frames(4)
		## PC-5 (Ruling DY): the row is "Note for the selection" and opens the Context panel's Note
		## tab, not the vault window (the whole vault is Records ▸ Markdown vault…). Re-pointed
		## from the pre-PC-5 vault-window assertion, which tested a form the shell no longer builds.
		## Phone, PC-5 section 3.11: the Note tab IS the vault window at the note (`app._phone_open_note`).
		_check("Note for the selection opens the Context panel's Note tab (phone: the vault window)",
			(phone and app.vault_window.visible) or (not phone and app.right_dock_ctrl.current_tab() == "note"),
			str(app.right_dock_ctrl.current_tab()))
		## Owner, 2026-11-13: a place's note IS its vault note (the entity binding), never a separate
		## store. So bind a real file in a throw-away vault to settlement 0 and assert the row reaches
		## that file; then, for a settlement with no note, assert the row's tab offers Create and that
		## pressing it writes the file and binds it (`vault_links_for`).
		var vroot := OS.get_environment("TEMP").replace("\\", "/") + "/cartalith-sm-note-%d" % Time.get_ticks_msec()
		DirAccess.make_dir_recursive_absolute(vroot)
		var nf := FileAccess.open(vroot + "/SmNoteA.md", FileAccess.WRITE)
		nf.store_string("# SmNoteA

Bound text.
")
		nf.close()
		var vconn: Dictionary = bridge.vault_connect(vroot, "SmVault")
		var s0: Dictionary = setts[0]
		var t0 := int(s0.get("tid", 0))
		_check("note rows: the throw-away vault binds and settlement 0 attaches SmNoteA.md",
			bool(vconn.get("ok", false)) and t0 != 0
				and bool(bridge.vault_attach("settlement", t0, String(s0.get("name", "")), "SmNoteA.md", "").get("ok", false)),
			str(vconn))
		app.select("settlement", 0)
		await _frames(2)
		story.id_pressed.emit(DccMenus.ID_STORY_NOTES_HERE)
		var got := false
		for _f in 120:
			await _frames(1)
			if phone:
				## Phone: the window opens on the first linked note (`open_for` preselects `_pick_file`).
				if app.vault_window.visible and String(app.vault_window._pick_file) == "SmNoteA.md":
					got = true
					break
			elif app.vault_window.is_docked() and app.vault_window.docked_path() == "SmNoteA.md":
				got = true
				break
		_check("Note for the selection reaches the place's bound vault note (SmNoteA.md)", got,
			str(app.vault_window.docked_path()) + " pick=" + str(app.vault_window._pick_file))
		_check("... and the binding is the vault's own link, not a second store",
			not bridge.vault_links_for("settlement", t0).is_empty())
		if setts.size() > 1:
			var s1: Dictionary = setts[1]
			var t1 := int(s1.get("tid", 0))
			_check("note rows: settlement 1 has no note before the row is pressed",
				t1 != 0 and bridge.vault_links_for("settlement", t1).is_empty())
			app.select("settlement", 1)
			await _frames(2)
			story.id_pressed.emit(DccMenus.ID_STORY_NOTES_HERE)
			await _frames(6)
			var cb := app.find_child("NoteCreate", true, false) as Button
			## Phone: no Note tab, so no Create button; the vault window opens on the unbound place
			## (its attach flow) and nothing is created by looking.
			_check("a place with no note: the row's Note tab offers Create (nothing created by looking; phone: the vault window opens, nothing bound)",
				((cb != null and cb.is_visible_in_tree()) or (phone and app.vault_window.visible))
					and bridge.vault_links_for("settlement", t1).is_empty())
			var cpath := app.find_child("NotePath", true, false) as LineEdit
			if cb != null and cpath != null:
				var crel := cpath.text
				cb.pressed.emit()
				await _frames(10)
				_check("pressing Create writes the file in the vault and binds it to the place",
					FileAccess.file_exists(vroot + "/" + crel)
						and not bridge.vault_links_for("settlement", t1).is_empty(), crel)
		app.select("", -1)
		await _frames(2)

	story.id_pressed.emit(DccMenus.ID_STORY_FACTION_HISTORY)
	await _frames(4)
	_check("Faction history… opens the Factions window", app.faction_roster_window.visible)
	app.faction_roster_window.hide()
	app.select_domain("world")
	await _frames(3)
	story.id_pressed.emit(DccMenus.ID_STORY_TIMELINE)
	await _frames(4)
	_check("Story ▸ Timeline switches to CIVIL", app.active_domain() == "civilization", app.active_domain())
	app.select_domain("world")
	await _frames(3)
	## IA-3 (Q6): Story ▸ Draw a conflict is gone; its old title is an alias row that arms the tool.
	_check("Story has no Draw a conflict row (IA-3)", story.get_item_index(DccMenus.ID_STORY_DRAW_CONFLICT) < 0)
	var cidx := CommandIndex.new()
	cidx.build(app, app.bridge)
	var draw: Dictionary = {}
	for r in cidx.all():
		if String(r["title"]) == "Draw a conflict":
			draw = r
	_check("the \"Draw a conflict\" alias is a tool row", String(draw.get("kind", "")) == "tool", str(draw.get("kind", "missing")))
	_check("and running it arms the CIVIL Conflict tool", not draw.is_empty() and cidx.run_search(draw) == "")
	await _frames(4)
	_check("Draw a conflict (alias) arms the CIVIL Conflict tool",
		app.active_domain() == "civilization" and String(app.armed_tool) == "conflict",
		"%s / %s" % [app.active_domain(), app.armed_tool])
	app.arm_tool("inspect")
	await _frames(2)
	story.id_pressed.emit(DccMenus.ID_TRAVEL_LIBRARY)
	await _frames(4)
	_check("Travel library… opens its window", app.travel_library_window.visible)
	app.travel_library_window.hide()
	## SM-5 / SM-6: the three rows SM-2 drew disabled, pressed through.
	## PC-9: Story's row is a signpost to this one, so only Records' row is pressed.
	var psi := _index_of(story, "Places without notes is in Records")
	_check("Story ▸ Places without notes is a signpost (PC-9, finding M3)",
		psi >= 0 and story.is_item_disabled(psi) and story.get_item_metadata(psi) == DccMenus.META_SIGNPOST)
	world_p.id_pressed.emit(DccMenus.ID_PLACES_WITHOUT_NOTES)
	await _frames(4)
	_check("Records ▸ Places without notes… opens the vault panel on its section",
		app.vault_window.visible and app.vault_window.find_child("PlacesWithoutNotes", true, false) != null)
	app.vault_window.hide()
	story.id_pressed.emit(DccMenus.ID_SAVED_JOURNEYS)
	await _frames(4)
	_check("Story ▸ Saved journeys… opens its window",
		app.saved_journeys_window != null and app.saved_journeys_window.visible)
	if app.saved_journeys_window != null:
		app.saved_journeys_window.hide()
	story.id_pressed.emit(DccMenus.ID_CONFLICTS_LIST)
	await _frames(4)
	## SM-4's Battle leg recorded at least one conflict on desktop and tablet.
	var cw = app.conflicts_window
	var cf_rows: int = 0 if cw == null else cw.find_children("*", "BoxContainer", true, false).filter(func(n): return n.has_meta("conflict_id")).size()
	_check("Story ▸ Conflicts… opens its window listing every conflict (%d in the store)" % bridge.conflict_list().size(),
		cw != null and cw.visible and cf_rows == bridge.conflict_list().size(), "rows=%d" % cf_rows)
	if cw != null:
		cw.hide()
	story.id_pressed.emit(DccMenus.ID_STORY_JOURNEY_PLANNER)
	await _frames(4)
	var civ_panel: Control = app._workspace_panels.get("civilization")
	## PC-8 (2026-11-08): on the desktop the planner opens in its own window and the dock is not swapped.
	var pw: Window = jpv_window()
	if pw != null:
		_check("Journey planner opens the planner (desktop, PC-8: in its own window, the map still shown)",
			pw.visible and app.viewport.visible, app.active_domain())
		pw.hide()
	else:
		_check("Journey planner opens the planner (CIVIL, the planner swaps the dock panel out)",
			app.active_domain() == "civilization" and civ_panel != null and not civ_panel.visible,
			app.active_domain())
	app.select_domain("world")
	await _frames(3)


func _finish() -> void:
	print("STORY RESULT %d checks, %d failed (%s)" % [_checks, _fails, _form])
	get_tree().quit(1 if _fails > 0 else 0)


## PC-8: the planner's own window on the desktop, or null where the planner keeps the swap (and on a tree
## before PC-8, which has no `in_window()`).
func jpv_window() -> Window:
	var jpv = app.journey_planner_view
	return jpv.window() if jpv.has_method("in_window") and jpv.in_window() else null
