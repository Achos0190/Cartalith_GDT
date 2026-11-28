extends SceneTree
## VE-4's SAF side (`OUTSTANDING_WORK.md`, 2026-11-28): the handler's write is atomic, and a read-only grant is refused
## before anything is touched. Logic only, against `_vesaf_probe.gd`'s `FakeDriver` (a document tree in a dictionary,
## with the rename / move / plain provider modes), extended here with failures injected at named documents. Nothing
## here says anything about a real provider: the device lines are in the evidence README. Reads the fake tree back
## after every write, never the handler's own claim.
##
##   Godot_v4.7.2-stable_win64_console.exe --headless --path . --script res://_vesafwrite_probe.gd [-- --mutate KIND]
##
## Exit 0 = every check held, 1 = a check failed, 2 = could not run. `--mutate` is accepted only to say what the
## external mutants (`cartalith-native/docs/evidence/vault-rows-2026-11-28/mutants.py`) change; it does nothing here.

const Handler := preload("res://shell/vault_saf_handler.gd")
const Connect := preload("res://shell/vault_saf_connect.gd")
const VE := preload("res://_vesaf_probe.gd")

var _fails := 0
var _checks := 0


## `FakeDriver` plus: writes to a document with a name in `cut_names` truncate it and then fail (a write cut off
## half way); the nth `rename` (1-based) in `fail_rename_nth` answers `ok: false`; `read_only` is what `writable()`
## answers (`null` = the driver has no such answer).
class Drv:
	extends VE.FakeDriver
	var cut_names: Array = []
	var fail_rename_nth := 0
	var renames := 0
	var read_only = null

	func write_text(id: String, text: String) -> Dictionary:
		if docs.has(id) and docs[id]["name"] in cut_names:
			docs[id]["text"] = ""
			return {"ok": false, "error": "the write was cut off"}
		return super(id, text)

	func rename(id: String, new_name: String) -> Dictionary:
		renames += 1
		if renames == fail_rename_nth:
			return {"ok": false, "error": "the provider refused to rename it"}
		return super(id, new_name)

	func writable() -> Dictionary:
		if read_only == null:
			return {"ok": false, "error": "cannot tell"}
		return {"ok": true, "value": not bool(read_only)}

	func prepare() -> Dictionary:
		return {"ok": true}

	func persist_grant() -> Dictionary:
		return {"ok": true}

	func diagnose() -> String:
		return "fake"

	## Every document name in the tree that starts with a dot: the temp and backup siblings.
	func hidden() -> Array:
		var out: Array = []
		for k in docs:
			if String(docs[k]["name"]).begins_with("."):
				out.append(docs[k]["name"])
		return out


func _ok(cond: bool, what: String) -> void:
	_checks += 1
	if cond:
		print("  ok: ", what)
	else:
		_fails += 1
		print("  FAIL: ", what)


func _write(d: Drv, rel: String, text: String) -> Dictionary:
	return Handler.new(d)._saf_dispatch("write", [rel, text])


func _init() -> void:
	var OLD := "# Nareth\n\nThe old text, long enough that a cut-off leaves a visible hole.\n"
	var NEW := "# Nareth\n\nNew.\n"
	# -- A. rename-capable provider: temp, verify, swap ---------------------------------------------------------
	var d := Drv.new("rename")
	d.add("Places/Nareth.md", OLD)
	var r := _write(d, "Places/Nareth.md", NEW)
	_ok(bool(r.get("ok", false)) and d.text_of("Places/Nareth.md") == NEW, "A1: an existing note is replaced with exactly the new text: %s" % r.get("error", ""))
	_ok(d.hidden().is_empty(), "A2: no temp or backup sibling is left behind: %s" % [d.hidden()])
	_ok(d.calls.count("rename") == 2 and "create:.Nareth.md.cartalith-tmp" in d.calls, "A3: the write went through a temp sibling and two renames (%s)" % [d.calls])
	var listed: Dictionary = Handler.new(d)._saf_dispatch("list", [0])
	_ok(Array(listed["value"]) == ["Places/Nareth.md"], "A4: the vault listing shows the note once and no dot-file: %s" % [listed["value"]])

	# -- B. THE ATOMICITY CHECK: the write is cut off while the temp is being written -----------------------------
	d = Drv.new("rename")
	d.add("Places/Nareth.md", OLD)
	d.cut_names = [".Nareth.md.cartalith-tmp"]
	r = _write(d, "Places/Nareth.md", NEW)
	_ok(not bool(r.get("ok", true)), "B1: a cut-off write reports failure")
	_ok(d.text_of("Places/Nareth.md") == OLD, "B2: the original note is byte for byte what it was (a plain in-place 'wt' write would have left it empty)")
	_ok(d.hidden().is_empty(), "B3: the half-written temp is deleted: %s" % [d.hidden()])
	## the same cut-off aimed at the note itself, on a provider that cannot rename: the in-place write is the one that is hit
	d = Drv.new("plain")
	d.add("Places/Nareth.md", OLD)
	d.cut_names = ["Nareth.md"]
	r = _write(d, "Places/Nareth.md", NEW)
	_ok(not bool(r.get("ok", true)) and String(r.get("error", "")).contains(".Nareth.md.cartalith-tmp"), "B4: no-rename provider, in-place write cut off: the error names the temp that holds the new text: %s" % r.get("error", ""))
	var kept := ""
	for k in d.docs:
		if d.docs[k]["name"] == ".Nareth.md.cartalith-tmp":
			kept = String(d.docs[k]["text"])
	_ok(kept == NEW, "B5: ...and that temp really holds the new text, so nothing the person typed is lost")

	# -- C. a swap that fails half way is undone ----------------------------------------------------------------
	d = Drv.new("rename")
	d.add("Places/Nareth.md", OLD)
	d.fail_rename_nth = 2   ## the temp -> note rename fails, after the note was moved to its backup
	r = _write(d, "Places/Nareth.md", NEW)
	_ok(bool(r.get("ok", false)) and d.text_of("Places/Nareth.md") == NEW, "C1: second rename refused: the note is put back and the in-place write still lands: %s" % r.get("error", ""))
	_ok(d.hidden().is_empty(), "C2: nothing left over after the undo: %s" % [d.hidden()])
	d = Drv.new("rename")
	d.add("Places/Nareth.md", OLD)
	d.fail_rename_nth = 1   ## the first rename refuses: nothing was moved
	d.cut_names = []
	r = _write(d, "Places/Nareth.md", NEW)
	_ok(bool(r.get("ok", false)) and d.text_of("Places/Nareth.md") == NEW and d.hidden().is_empty(), "C3: first rename refused: falls to the in-place write, then cleans the temp")

	# -- D. plain provider, healthy; a new note; a stale temp; a provider that does not truncate -------------------
	d = Drv.new("plain")
	d.add("Places/Nareth.md", OLD)
	r = _write(d, "Places/Nareth.md", NEW)
	_ok(bool(r.get("ok", false)) and d.text_of("Places/Nareth.md") == NEW and d.hidden().is_empty(), "D1: no-rename provider: written in place behind a verified temp, temp removed")
	d = Drv.new("rename")
	r = _write(d, "New/B.md", "hello")
	_ok(bool(r.get("ok", false)) and d.text_of("New/B.md") == "hello" and d.hidden().is_empty(), "D2: a new note is created, verified and no sibling is made")
	d = Drv.new("rename")
	d.cut_names = ["B.md"]
	r = _write(d, "New/B.md", "hello")
	_ok(not bool(r.get("ok", true)) and d.text_of("New/B.md") == null, "D3: a new note whose write fails is deleted, not left empty under its real name")
	d = Drv.new("rename")
	d.add("Places/Nareth.md", OLD)
	d.add("Places/.Nareth.md.cartalith-tmp", "stale text from a crashed write")
	r = _write(d, "Places/Nareth.md", NEW)
	_ok(bool(r.get("ok", false)) and d.text_of("Places/Nareth.md") == NEW and d.hidden().is_empty(), "D4: a stale temp from an earlier crash is replaced, not appended to or leaked")
	d = Drv.new("rename")
	d.truncates = false
	d.add("Places/Nareth.md", OLD)
	r = _write(d, "Places/Nareth.md", NEW)
	_ok(bool(r.get("ok", false)) and d.text_of("Places/Nareth.md") == NEW, "D5: a provider that ignores the truncate flag cannot leave a tail: the swap writes a NEW file")

	# -- E. read-only grant ------------------------------------------------------------------------------------------
	d = Drv.new("rename")
	d.add("Places/Nareth.md", OLD)
	d.read_only = true
	var h := Handler.new(d)
	d.calls.clear()
	r = h._saf_dispatch("write", ["Places/Nareth.md", NEW])
	_ok(not bool(r.get("ok", true)) and String(r.get("error", "")).contains("read-only"), "E1: a write on a read-only grant is refused in words: %s" % r.get("error", ""))
	_ok(d.text_of("Places/Nareth.md") == OLD and d.calls.is_empty(), "E2: ...with the note untouched and no create/rename/delete call made (%s)" % [d.calls])
	_ok(not bool(h._saf_dispatch("move", ["Places/Nareth.md", "Places/X.md"]).get("ok", true)) and not bool(h._saf_dispatch("move_dir", ["Places", "Towns"]).get("ok", true)), "E3: a move and a folder move are refused too")
	_ok(h._saf_dispatch("can_move", [])["value"] == false, "E4: can_move is false, so rename is not offered")
	_ok(bool(h._saf_dispatch("read", ["Places/Nareth.md"]).get("ok", false)) and h._saf_dispatch("read", ["Places/Nareth.md"])["value"] == OLD, "E5: reading is untouched by it")
	d.read_only = false
	_ok(bool(h._saf_dispatch("write", ["Places/Nareth.md", NEW]).get("ok", false)) and d.text_of("Places/Nareth.md") == NEW, "E6 control: the same driver, grant writable, writes")
	d.read_only = null
	_ok(bool(Handler.new(d)._saf_dispatch("write", ["Places/Nareth.md", OLD]).get("ok", false)), "E7: a driver that cannot tell is taken as writable (the provider's own refusal then speaks)")

	# -- F. the connect says so ---------------------------------------------------------------------------------------
	var bridge := EngineBridge.new()
	get_root().add_child(bridge)
	if not bridge.world_gen.has_method("vault_connect_saf"):
		print("  ABORT: the loaded extension has no vault_connect_saf; rebuild first")
		quit(2)
		return
	d = Drv.new("rename")
	d.add("Places/Nareth.md", OLD)
	d.read_only = true
	var c: Dictionary = Connect.connect_android(bridge, "content://fake/tree/1", "Fake", d)
	_ok(bool(c.get("ok", false)) and String(c.get("warning", "")).contains("read-only"), "F1: connecting a read-only grant works and carries a read-only warning: %s" % c.get("warning", ""))
	var saved: Dictionary = bridge.vault_write_file("Places/Nareth.md", NEW, String(bridge.vault_read_file_for_edit("Places/Nareth.md").get("hash", "")))
	_ok(not bool(saved.get("ok", true)) and String(saved.get("error", "")).contains("read-only") and d.text_of("Places/Nareth.md") == OLD, "F2: through the real Rust provider a save is refused with that reason and the note is unchanged: %s" % saved.get("error", ""))
	bridge.vault_disconnect()

	# -- G. a note deleted outside is "missing" through the real Rust provider (the focus check reads it) -----------
	d = Drv.new("rename")
	d.add("Places/Nareth.md", OLD)
	_ok(bool(Connect.connect_android(bridge, "content://fake/tree/1", "Fake", d).get("ok", false)), "G0 control: the SAF vault connects")
	_ok(bool(bridge.vault_read_file_for_edit("Places/Nareth.md").get("ok", false)), "G1 control: the note reads while it exists")
	for k in d.docs.keys():
		if d.docs[k]["name"] == "Nareth.md":
			d.docs.erase(k)
	var gone: Dictionary = bridge.vault_read_file_for_edit("Places/Nareth.md")
	_ok(not bool(gone.get("ok", true)) and String(gone.get("kind", "")) == "missing", "G2: a note deleted behind the app's back reads as kind \"missing\", not \"io\": %s" % [gone])
	bridge.vault_disconnect()

	print("vesafwrite probe: %d checks, %d failures" % [_checks, _fails])
	quit(0 if _fails == 0 else 1)
