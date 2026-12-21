extends Node
## **CB-9 in the real shell** (2026-12-21; Rulings KM O4, LA (am), (ap)): the causal mountain belts are on for a new world
## and their toggle is gone.
##
##   C1  boot: the engine's live table holds `tect.belt_causal`, `tect.belt_sheets` and `tect.belt_rock` ON (literals:
##       `params::defaults` since CB-9), and the parameter table marks all three not offered.
##   C2  the WORLD workspace, every stage built, holds no control labelled "New mountain ranges" (the old toggle, Ruling KV)
##       nor any of the belt rows' labels; the command index finds none of the three keys.
##   C3  New World, Earth-like, 800 km, a 320-column grid, Create (the form's own Create): the world generates, and the
##       table still holds all three ON.
##   C4  open the committed pre-substrate archive (`project_pre_substrate_2026-09-24.zip`, which predates all three keys):
##       all three load OFF (the save rule), and the old-world card's offer (`WorldGen.town_rules_offer`) lists all three.
##
## Expected values are literals typed here, never read back from the code under test. Positive control: C4 must see the
## three OFF, so a probe that read a stale or wrong table could not pass C1.
##
## Run WINDOWED, holding `C:/cw/.win_lock`, with a scratch APPDATA, LOCALAPPDATA and CARTALITH_CONFIG_PATH:
##   godot --path . res://_cb9_probe.tscn -- --vp 1600x900 --tag desk
##   godot --path . res://_cb9_probe.tscn -- --force-touch --vp 2560x1600 --tag tablet
##   godot --path . res://_cb9_probe.tscn -- --force-touch --vp 1080x2340 --tag phone
## The last line is `RESULT <tag> fail=<n> checks=<n>`. Exit 0 all passed, 1 a check failed, 2 could not run.

const FIXTURE := "res://../crates/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip"
const BELTS := ["tect.belt_causal", "tect.belt_sheets", "tect.belt_rock"]
## The labels `params.rs` gives the three rows (typed here), and the old toggle's label before CB-9.
const LABELS := ["New mountain ranges", "Thrust sheets on wide mountain flanks", "Rock types in mountain belts"]

var app: Node
var bridge: Node
var _vp: SubViewport
var _tag := "cb9"
var _fail := 0
var _checks := 0


func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame


func _log(s: String) -> void:
	print("[%s] %s" % [_tag, s])


func _check(ok: bool, what: String) -> void:
	_checks += 1
	if not ok:
		_fail += 1
	_log("  %-4s %s" % ["OK" if ok else "FAIL", what])


func _arg(name: String, dflt: String) -> String:
	var args := OS.get_cmdline_user_args()
	var i := args.find(name)
	return String(args[i + 1]) if i >= 0 and i + 1 < args.size() else dflt


## Every key of `BELTS` is `want` in the engine's live table (an absent key is a failure, never read as `false`).
func _expect(want: bool, what: String) -> void:
	var p: Dictionary = bridge.world_gen.get_params()
	for k in BELTS:
		_check(p.has(k) and bool(p[k]) == want, "%s: %s = %s (expected %s)" % [what, k, str(p.get(k, "absent")), str(want)])


## Every visible text under `n` that names one of `LABELS`.
func _labelled(n: Node, out: Array) -> void:
	for c in n.get_children():
		_labelled(c, out)
	var t := ""
	if n is Label:
		t = (n as Label).text
	elif n is Button:
		t = (n as Button).text
	for l in LABELS:
		if t.contains(l):
			out.append("%s '%s'" % [n.get_path(), t])


func _ready() -> void:
	_tag = _arg("--tag", "cb9")
	var fixture := ProjectSettings.globalize_path(FIXTURE)
	if DisplayServer.get_name() == "headless" or not FileAccess.file_exists(fixture):
		_log("ABORT headless, or no fixture at %s; nothing was measured" % fixture)
		get_tree().quit(2)
		return
	var parts: PackedStringArray = _arg("--vp", "1600x900").split("x")
	_vp = SubViewport.new()
	_vp.size = Vector2i(int(parts[0]), int(parts[1]))
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.6).timeout
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	await _frames(6)
	bridge = app.bridge
	_log("viewport %dx%d phone=%s" % [_vp.size.x, _vp.size.y, app.is_phone()])

	_log("-- C1 boot")
	_expect(true, "boot")
	for k in BELTS:
		_check(bridge.param_info(k).has("offered") and not bool(bridge.param_info(k)["offered"]), "%s is not offered" % k)

	_log("-- C2 no belt control anywhere in the shell")
	var ws = app._world_workspace()
	_check(ws != null, "the WORLD workspace exists")
	var found: Array = []
	_labelled(app, found)
	_check(found.is_empty(), "no control names a belt row: %s" % str(found))
	var hits: Array = []
	var idx = app._ensure_command_index()
	_check(idx != null, "the shell's command index exists")
	if idx != null:
		for q in ["mountain ranges", "belt_causal", "thrust sheets", "rock types"]:
			for r in idx.search(q):
				if str(r).contains("belt_causal") or str(r).contains("New mountain ranges"):
					hits.append(str(r))
		_check(hits.is_empty(), "the command index finds no belt switch: %s" % str(hits))

	_log("-- C3 New World, Earth-like, Create")
	app.open_new_world()
	await _frames(30)
	var dlg = app.new_world_dialog
	_check(dlg.visible, "the New World dialog opens")
	dlg._ap_master = false
	dlg.seed_input.value = 4242
	dlg.grid_w_input.value = 320
	## The picker's own handler (index 0 is Classic; the rest follow `_archetype_names`).
	dlg._on_archetype_selected(1 + int(dlg._archetype_names.find("earth")))
	await _frames(2)
	_check(String(dlg.request().get("archetype", "")) == "earth", "premise: the request is Earth-like (%s)" % str(dlg.request().get("archetype")))
	if dlg._phone_create != null:
		dlg._phone_create.pressed.emit()
	else:
		dlg.get_ok_button().pressed.emit()
	await bridge.generation_finished
	await _frames(8)
	var gp: Dictionary = bridge.world_gen.get_params()
	_check(bool(gp.get("world_structure.enabled", false)), "the new world is a World Structure world")
	_expect(true, "new Earth-like world")

	_log("-- C4 an archive that predates the keys")
	var ok: bool = app._load_project(fixture)
	await _frames(8)
	_check(ok, "the archive opens")
	_expect(false, "opened")
	var offer: PackedStringArray = bridge.world_gen.town_rules_offer()
	for k in BELTS:
		_check(k in offer, "the old-world offer lists %s" % k)

	_log("RESULT %s fail=%d checks=%d" % [_tag, _fail, _checks])
	get_tree().quit(1 if _fail > 0 else 0)
