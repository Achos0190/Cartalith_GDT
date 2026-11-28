extends SceneTree
## Protects the 2026-11-23 fix for "connecting a vault doesn't work on the tablet" (evidence:
## `cartalith-native/docs/evidence/vault-pad-2026-11-23/`). The REAL Java driver (`shell/vault_saf_android.gd`) is run
## against fakes shaped like Godot 4.7.2's `JavaClassWrapper`: the fake `ContentResolver.query` has the two overloads
## the driver can reach and applies the wrapper's own argument rule (`java_class_wrapper.cpp`, `_call_method`: a
## `String` or `String[]` parameter accepts no `null`, an object parameter does). A call no overload accepts answers
## `null`, as the wrapper does, silently. Then the driver goes through the real handler and the real Rust
## `SafVaultProvider` (`vault_connect_saf`), as the vault window's Connect does after the picker.
##
## What it cannot prove: anything about a real provider. The device check is in the evidence README.
##
##   Godot_v4.7.2-stable_win64_console.exe --headless --path . --script res://_vaultpadsaf_probe.gd
##
## Exit 0 = every check held, 1 = a check failed, 2 = could not run. Mutant: put the 5-argument `query(..., null,
## null, null)` back in `vault_saf_android.gd::_query` (B1-B6 and B8 go red), or `perms.get(i)` back in
## `grant_is_held` (B7 goes red). `cartalith-native/docs/evidence/vault-pad-2026-11-23/mutants.py` runs both.

const Connect := preload("res://shell/vault_saf_connect.gd")
const Handler := preload("res://shell/vault_saf_handler.gd")
const AndroidDriver := preload("res://shell/vault_saf_android.gd")
## The mocked Java (moved to `tools/saf_fakes.gd` so the real-shell drive can use it).
const Fakes := preload("res://tools/saf_fakes.gd")

var _fails := 0
var _checks := 0


func _ok(cond: bool, what: String) -> void:
	_checks += 1
	if cond:
		print("  ok: ", what)
	else:
		_fails += 1
		print("  FAIL: ", what)


func _init() -> void:
	var bridge := EngineBridge.new()
	get_root().add_child(bridge)
	if not bridge.world_gen.has_method("vault_connect_saf"):
		print("  ABORT: the loaded extension has no vault_connect_saf; rebuild first")
		quit(2)
		return

	var java := Fakes.FakeJava.new()
	java.add("Places/Nareth.md", "# Nareth\n")

	# -- A. Positive control: the fake refuses what Godot's wrapper refuses, so a pass below means something --
	var cols := PackedStringArray(["document_id"])
	_ok(java.query("doc|" + Fakes.FakeJava.ROOT, cols, null, null, null) == null, "A1 control: 5 arguments with null Strings match no overload (answers null)")
	_ok(java.query("doc|" + Fakes.FakeJava.ROOT, cols, null, null) != null, "A2 control: the 4-argument overload with null objects answers a cursor")

	# -- B. The real driver over the fake, then the real handler and Rust provider --
	var drv = AndroidDriver.new("content://com.android.externalstorage.documents/tree/primary%3AScratch")
	drv._resolver = java
	drv._dc = java
	drv._tree = "tree"
	java.refused_calls = 0
	var av: Dictionary = drv.available()
	_ok(bool(av.get("ok", false)) and bool(av.get("value", false)), "B1: the driver reports the granted folder available (stat of the root went through query)")
	var kids: Dictionary = drv.children(Fakes.FakeJava.ROOT)
	_ok(bool(kids.get("ok", false)) and (kids["items"] as Array).size() == 1 and String(kids["items"][0]["name"]) == "Places", "B2: the root's listing names its one folder, Places")
	var r: Dictionary = Connect.connect_with_driver(bridge, "content://com.android.externalstorage.documents/tree/primary%3AScratch", "Scratch", drv)
	_ok(bool(r.get("ok", false)), "B3: the shell's connect binds the vault through vault_connect_saf: %s" % r.get("error", ""))
	var files: PackedStringArray = bridge.vault_list_files(0)
	_ok(Array(files) == ["Places/Nareth.md"], "B4: the connected vault lists exactly its one note: %s" % [files])
	var h := Handler.new(drv)
	var w: Dictionary = h._saf_dispatch("write", ["New/B.md", "hello"])
	_ok(bool(w.get("ok", false)) and java.docs.has(Fakes.FakeJava.ROOT + "/New/B.md") and String(java.docs[Fakes.FakeJava.ROOT + "/New/B.md"]["text"]) == "hello", "B5: a write creates the folder and the note and reads it back: %s" % w.get("error", ""))
	_ok(java.query_calls > 0 and java.refused_calls == 0, "B6: no query the driver made was refused (%d made, %d refused)" % [java.query_calls, java.refused_calls])

	_ok(drv.grant_is_held(), "B7: the persisted grant is found, so a saved vault reconnects at launch (grant_is_held)")
	_ok(drv.diagnose() == "root_id, stat and children all answered", "B8: the refusal diagnosis walks its three steps: %s" % drv.diagnose())

	# -- C. VE-4's read-only check reads the persisted grant (`writable`), through the same fake -----------------
	_ok(bool(drv.writable().get("value", false)), "C1: a grant with write permission reads writable")
	java.grant_writable = false
	_ok(drv.writable().get("ok", false) == true and drv.writable().get("value", true) == false, "C2: a grant Android gave read-only reads not writable (isWritePermission false)")

	bridge.vault_disconnect()
	print("vaultpadsaf probe: %d checks, %d failures" % [_checks, _fails])
	quit(0 if _fails == 0 else 1)
