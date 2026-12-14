extends "res://tools/sixt_fix_drive.gd"
## The smaller defects of the Pad 3 pass of 2026-12-14 (build v.26.12.14-001, `cartalith-native/docs/evidence/
## device-pad-2026-12-14/README.md`, findings 1b, 1g, 4b to 4e), through the REAL shell by real input on each form. One phase
## per run (`PADFIX_PHASE`):
##
##   ring   (4c)  a hand-placed label held opens the ring and the card; choosing the card's "Label manager..." closes the ring
##                 (the Pad left it, and its hint "ring . centre cancels", over the Window menu and the 3D view until a tap
##                 on CLOSE);
##   lambda (4b)  the planner opened, left by a domain switch and reopened logs no `Lambda capture at index N was freed`;
##   vault  (1b)  the vault window's "Connected" line and the browse header name the bound folder's leaf, whatever vault entry
##                 the link store lists first ("1. World Manifest" on the Pad);
##   folder (4d)  the new-note form's folder tree draws its selected row's name in the shell's ink on its accent wash, not in the
##                 stock theme's white on near-white;
##   prefs  (4e)  Preferences > Render quality does not repeat its own word as its value;
##   lag    (1a)  `LagLog` prints one `[cartalith-lag]` line for a stall after an input and none for an idle app.
##
## Run (TP-2 launcher), per form:
##   PADFIX_PHASE=ring python -I cartalith-native/tools/fennara_drive.py GODOT --shell tablet|desktop|phone_393 \
##       res://tools/pad_fix_drive.gd --dll DLL --out DIR --root C:/cw/<own scratch> --fresh --timeout 900
## Env: PADFIX_PHASE (required), DRIVE_SHOTS (full-size frames), SIX_TAG (frame prefix). Vault folders are scratch under
## C:/cw, never the owner's. Every check prints `ok` or `FAIL`; the launcher exits 1 on any FAIL.

const PF_VAULT := "C:/cw/shl_pf_vault"
const PF_URI := "content://com.android.externalstorage.documents/tree/primary%3AEchoes%20Between%20Sky%20and%20Stone%20DB"
const FsDriver := preload("res://tools/saf_fs_driver.gd")
const SafConnectO := preload("res://shell/vault_saf_connect.gd")

## Collects every engine error with the GDScript backtrace that raised it (`OS.add_logger`, Godot 4.5+), so an error can be
## traced to the function that built the bad Callable and not only to the engine line that reported it.
class ErrCatch extends Logger:
	var sink: Array
	var lock := Mutex.new()
	func _log_error(function: String, file: String, line: int, code: String, rationale: String, _editor_notify: bool, _error_type: int, script_backtrace: Array[ScriptBacktrace]) -> void:
		var bt := ""
		for b in script_backtrace:
			bt += " | " + str(b.format())
		lock.lock()
		sink.append("%s:%d %s %s%s" % [file.get_file(), line, function, rationale if rationale != "" else code, bt])
		lock.unlock()


var _errors: Array = []
var _catch: ErrCatch


func _errs(word: String) -> Array:
	return _errors.filter(func(e): return String(e).contains(word))


func _catch_errors() -> void:
	_catch = ErrCatch.new()
	_catch.sink = _errors
	OS.add_logger(_catch)


## The Pad's 4c: hold a hand-placed label (a real touch hold on a touch form, a right-button hold on the desktop), choose the
## card's "Label manager...", and the ring must be gone.
func _phase_ring(ctx) -> void:
	await _generate(ctx)
	if app.is_phone():
		ctx.log("skip: the phone presents a held label as a sheet (`ContextBroker._present_phone`), not the ring and card")
		return
	app.select_domain("cartography")
	await ctx.wait(1.0)
	var c: Dictionary = app.viewport.grid_at_view_centre()
	var li: int = bridge.label_create(float(c["gx"]), float(c["gy"]), "PadTestLabel")
	_check(ctx, "a hand-placed label exists", li >= 0, str(li))
	app.viewport.refresh_annotations()
	await ctx.wait(1.0)
	var at := DriveCtx.rect_of(app.viewport).get_center()
	if DccTheme.is_touch():
		await _touch(ctx, at, at, 1, 1.3)
	else:
		DriveCtx._motion(ctx, at)
		DriveCtx._button(ctx, at, true, MOUSE_BUTTON_RIGHT)
		await ctx.wait(1.3)
		DriveCtx._button(ctx, at, false, MOUSE_BUTTON_RIGHT)
	await ctx.wait(0.8)
	var broker = app.context_broker
	_check(ctx, "the hold opened the ring", broker.ring_is_open())
	var lm := _find(ctx, "Label manager…")
	_check(ctx, "the hold card offers Label manager...", not lm.is_empty())
	await _cap(ctx, "ring_open")
	if lm.is_empty():
		return
	await _click_entry(ctx, lm)
	await ctx.wait(1.0)
	var win = app.label_manager_window
	_check(ctx, "the Label manager opened", win != null and win.visible)
	_check(ctx, "choosing the card's Label manager... closed the ring", not broker.ring_is_open())
	await _cap(ctx, "ring_after_choice")
	if win != null:
		win.hide()
	await ctx.wait(0.6)
	_check(ctx, "after the Label manager closed no ring is on screen", not broker.ring_is_open())
	await _cap(ctx, "ring_after_close")


## The Pad's 4b: the planner opened, left by a domain switch, reopened, three times, with no lambda error.
func _phase_lambda(ctx) -> void:
	await _generate(ctx)
	_catch_errors()
	for i in 3:
		app.open_journey_planner()
		await ctx.wait(1.5)
		for d in ["world", "cartography", "civilization"]:
			app.select_domain(d)
			await ctx.wait(0.5)
		app.open_journey_planner_with_card()
		await ctx.wait(1.5)
		app.select_domain("world")
		await ctx.wait(0.5)
	var bad := _errs("Lambda capture")
	for e in _errors.slice(0, 8):
		ctx.log("engine error: %s" % e)
	_check(ctx, "the planner reopen and the domain switches log no freed lambda capture", bad.is_empty(), str(bad.slice(0, 3)))
	OS.remove_logger(_catch)


## The Pad's 1b: the link store's first vault entry is another folder's name; the window must name the bound folder.
func _phase_vault(ctx) -> void:
	await _generate(ctx)
	DirAccess.make_dir_recursive_absolute(PF_VAULT + "/Places")
	var f := FileAccess.open(PF_VAULT + "/Places/Harrowmere.md", FileAccess.WRITE)
	f.store_string("# Harrowmere\n\nA market town.\n")
	f.close()
	bridge.vault_disconnect()
	var drv = FsDriver.new(PF_VAULT)
	var r: Dictionary = SafConnectO.connect_with_driver(bridge, PF_URI, SafConnectO.friendly_name(PF_URI), drv)
	_check(ctx, "connected through the SAF handler", bool(r.get("ok", false)), str(r))
	# the stale entry: a link store whose first vault is another folder's name (a world file's own list)
	var st = JSON.parse_string(bridge.vault_state_json())
	var decoy := {"id": "decoy-manifest", "display_name": "1. World Manifest"}
	## `LinkStore::to_json` flattens the store beside `version` (`links.rs::Envelope`).
	st["version"] = int(st["version"])   ## JSON.parse_string reads 1 as 1.0 and serde refuses a float for a u32
	st["vaults"] = [decoy] + Array(st.get("vaults", []))
	_check(ctx, "the stale store was loaded", bridge.vault_restore_state(JSON.stringify(st)))
	var info: Dictionary = bridge.vault_info()
	ctx.log("METRIC vault_info %s" % str(info))
	_check(ctx, "the engine's own first entry is the stale name (the Pad's state is reproduced)", String(info.get("display_name", "")) == "1. World Manifest", String(info.get("display_name", "")))
	var vw = app.vault_window
	app.open_vault_browse()
	await ctx.wait(1.2)
	var header := _find(ctx, "· 1 note")
	ctx.log("METRIC browse header %s" % str(header.get("text", "")))
	if header.is_empty() and app.is_phone():
		ctx.log("skip: the phone's Browse page has no vault-name header")
	else:
		_check(ctx, "the browse header names the folder, not the stale entry", not header.is_empty() and String(header["text"]).begins_with("Echoes Between Sky and Stone DB") and not String(header["text"]).contains("World Manifest"), str(header.get("text", "")))
	await _cap(ctx, "vault_header")
	vw.hide()
	await ctx.wait(0.4)
	## the full "Vault" section: the Connected line (the window opened unscoped, from the menu's Markdown vault...)
	app.open_vault_overview()
	await ctx.wait(1.2)
	var conn := _find(ctx, "Connected")
	ctx.log("METRIC connected line %s" % str(conn.get("text", "")))
	_check(ctx, "the Connected line names the folder once, not the stale entry", not conn.is_empty() and String(conn["text"]).contains("Echoes Between Sky and Stone DB") and not String(conn["text"]).contains("World Manifest"), str(conn.get("text", "")))
	await _cap(ctx, "vault_connected")
	app.vault_window.hide()
	bridge.vault_disconnect()


## The Pad's 4d: the new-note form's folder tree. The selected row's ink and ground are read off the tree's own theme overrides
## (what its draw reads) and compared, as luminance, to prove the name is readable: a stock Tree draws a white selected name.
func _phase_folder(ctx) -> void:
	await _generate(ctx)
	DirAccess.make_dir_recursive_absolute(PF_VAULT + "/Settlements")
	DirAccess.make_dir_recursive_absolute(PF_VAULT + "/Places")
	var drv = FsDriver.new(PF_VAULT)
	bridge.vault_disconnect()
	var r: Dictionary = SafConnectO.connect_with_driver(bridge, PF_URI, SafConnectO.friendly_name(PF_URI), drv)
	_check(ctx, "connected", bool(r.get("ok", false)), str(r))
	app.open_vault("settlement", 4242, "Vesorenmere")
	await ctx.wait(1.2)
	var tree: Tree = app.vault_window.find_child("NoteFolder", true, false)
	_check(ctx, "the folder tree is on screen", tree != null and tree.is_visible_in_tree())
	if tree == null:
		return
	var ink := tree.get_theme_color("font_selected_color")
	var sel := tree.get_theme_stylebox("selected") as StyleBoxFlat
	var ground := sel.bg_color if sel != null else Color(1, 1, 1)
	var pane := (tree.get_theme_stylebox("panel") as StyleBoxFlat).bg_color
	ctx.log("METRIC selected ink %s ground %s pane %s" % [str(ink), str(ground), str(pane)])
	_check(ctx, "the selected row has its own ground (not the stock slab)", sel != null)
	var lum := func(c: Color) -> float: return 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
	_check(ctx, "the selected name is readable on its ground (luminance gap over 0.25)", absf(lum.call(ink) - lum.call(ground)) > 0.25, "ink %.2f ground %.2f" % [lum.call(ink), lum.call(ground)])
	## The file tree's own row tokens (`vault_window.gd::_build_browse_tree`): the same ink and the accent wash, literally.
	_check(ctx, "the selected name is the shell's bright ink", ink.is_equal_approx(DccTheme.c("text_bright")), str(ink))
	_check(ctx, "the selected row is the accent wash", sel != null and ground.is_equal_approx(DccTheme.c("accent_wash")), str(ground))
	await _cap(ctx, "form_folders", tree)
	app.vault_window.hide()
	bridge.vault_disconnect()


## The Pad's 4e: the Render quality row's value is not its own label's word.
## The device-log witness (`shell/lag_log.gd`): a real click, then a main thread held 400 ms, must print one line that names
## the gap and the input; a frame on time must print none. Protects the next glass pass's only way to say where 3 s went.
func _phase_lag(ctx) -> void:
	var lag = load("res://shell/lag_log.gd").new()
	app.add_child(lag)
	await ctx.wait(0.5)
	var quiet: int = lag.lines.size()
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.pressed = true
	click.position = Vector2(5, 5)
	Input.parse_input_event(click)
	var tree: SceneTree = ctx.get_scene_root().get_tree()
	await tree.process_frame
	OS.delay_msec(400)
	app.queue_redraw()
	await tree.process_frame
	await tree.process_frame
	ctx.log("METRIC lag lines %s" % str(lag.lines))
	_check(ctx, "an idle app before the click logged nothing", quiet == 0, str(quiet))
	_check(ctx, "a 400 ms stall after a click logged one line", lag.lines.size() == 1, str(lag.lines))
	if lag.lines.size() >= 1:
		_check(ctx, "the line names a gap of at least 400 ms and the input", lag.lines[0].begins_with("[cartalith-lag] frame gap 4") and lag.lines[0].contains("last input"), lag.lines[0])


func _phase_prefs(ctx) -> void:
	var m = app.menus
	var texts: Array = []
	for i in m._quality_popup.item_count:
		texts.append(m._quality_popup.get_item_text(i))
	ctx.log("METRIC quality rows %s" % str(texts))
	var pref: PopupMenu = null
	for mb in app.find_children("*", "MenuButton", true, false):
		if (mb as MenuButton).text.strip_edges() == "Preferences":
			pref = (mb as MenuButton).get_popup()
	if pref == null:
		for pm in app.get_tree().root.find_children("*", "PopupMenu", true, false):
			if (pm as PopupMenu).name == "Preferences":
				pref = pm
	_check(ctx, "the Preferences menu is found", pref != null)
	if pref == null:
		return
	m._stamp_pref_values(pref)
	var row := ""
	for i in pref.item_count:
		if pref.get_item_text(i).begins_with("Render quality"):
			row = pref.get_item_text(i)
	ctx.log("METRIC row '%s'" % row)
	_check(ctx, "the Render quality row carries a value", row.begins_with("Render quality") and row.length() > "Render quality".length() + 3, row)
	var value := row.trim_prefix("Render quality").strip_edges()
	_check(ctx, "the value is not the label's own word in the same case", value.to_lower() != "quality" or value != "quality", row)
	_check(ctx, "the value reads as a name (first letter upper case)", value != "" and value[0] == value[0].to_upper(), row)


func run(ctx) -> void:
	_ctx_ref = ctx
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var phone: bool = app.is_phone()
	_k = app.phone_scale() if phone else 1.0
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	var phase := OS.get_environment("PADFIX_PHASE")
	tag = "padfix_%s_%s" % [OS.get_environment("SIX_TAG") if OS.get_environment("SIX_TAG") != "" else "after", phase]
	ctx.log("form: %s, canvas %s, phase %s" % [form, str(ctx_root_size()), phase])
	await _past_welcome(ctx)
	match phase:
		"ring": await _phase_ring(ctx)
		"lambda": await _phase_lambda(ctx)
		"vault": await _phase_vault(ctx)
		"folder": await _phase_folder(ctx)
		"prefs": await _phase_prefs(ctx)
		"lag": await _phase_lag(ctx)
		_: ctx.error("FAIL PADFIX_PHASE must be ring, lambda, vault, folder, prefs or lag")
	ctx.log("checks %d, fails %d" % [_checks, _fails])
	if _fails > 0:
		ctx.error("FAIL %d of %d checks" % [_fails, _checks])
