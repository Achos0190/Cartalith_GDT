extends RefCounted
## Connecting an Android folder as the vault (Ruling AV; VE-6's Android half): the picker, the persisted
## grant, and the one place that builds a handler and hands it to `vault_connect_saf`. Static so the vault
## window, the launch-time restore (`vault_store.gd`) and the probe all go through the same three functions.
##
## Held without a `class_name`, like the other vault helpers, so no import pass is needed; callers
## `preload` it. Everything that touches Android is in `vault_saf_android.gd` and was not run on a device.

const Handler := preload("res://shell/vault_saf_handler.gd")
const AndroidDriver := preload("res://shell/vault_saf_android.gd")

## The handler the bridge's `Callable` points at. A `Callable` names a `RefCounted` object without owning
## it, so the connection would silently die with the handler; this static is what keeps it alive.
static var _live_handler = null


## True when this build should offer the Android folder grant instead of the in-app folder browser:
## on Android, with the OS dialog available. Desktop is never routed here (the in-app browser is the
## shell's chrome, and it works there).
static func should_use_picker() -> bool:
	return OS.get_name() == "Android" and DisplayServer.has_feature(DisplayServer.FEATURE_NATIVE_DIALOG_FILE)


## Raises Android's folder picker (`ACTION_OPEN_DOCUMENT_TREE` underneath). `on_picked(uri)` runs with the
## `content://` tree address; a cancel or an empty answer runs nothing. A picker that cannot be raised
## answers through `on_error(message)`, so it is never silent.
##
## **The callback handed to `DisplayServer` is a plain method `Callable` (`_on_dir_picked`), never a lambda**
## (6T pass 2026-12-13, defect 1). Android's `DisplayServerAndroid` keeps the last picker callback in a member
## until it is itself destroyed, which `Main::cleanup()` does after the GDScript language is gone. A lambda
## `Callable` holds a reference to its script, so dropping it there ran `GDScript`'s destructor against a
## freed `GDScriptLanguage`: every "Discard and exit" after a picker ended in `SIGSEGV` (`pthread_mutex_lock`
## on a null singleton's mutex at offset 0x188, in the function that prints "orphaned lambdas becoming invalid
## at destruction of script", read off `libgodot_android.so` build id 270121fe). A static method `Callable` names
## the script by id only, so its late destruction touches nothing. `on_picked` waits in `_pending_pick`, a static
## this script owns, which is released while the language is alive. Never pass a lambda, or a `bind()` of one,
## to a `DisplayServer` callback.
static func pick(title: String, on_picked: Callable, on_error: Callable) -> void:
	_pending_pick = on_picked
	var err := DisplayServer.file_dialog_show(title, "", "", false, DisplayServer.FILE_DIALOG_MODE_OPEN_DIR,
		PackedStringArray(), picker_callback())
	if err != OK:
		_pending_pick = Callable()
		if on_error.is_valid():
			on_error.call("the Android folder picker could not be opened (error %d)" % err)


## What `pick()` hands to `DisplayServer`: a standard (non-custom) `Callable` on this script, which
## `tools/saf_exit_drive.gd` asserts; see `pick()` for why it must never be a lambda.
static func picker_callback() -> Callable:
	return _on_dir_picked


## The `on_picked` of the pick in flight, waiting for the picker to answer. Emptied on every answer, so it
## never outlives one pick.
static var _pending_pick := Callable()


## The picker's answer: a cancel or an empty answer runs nothing; a folder runs the `on_picked` `pick()` kept.
static func _on_dir_picked(ok: bool, picked: PackedStringArray, _filter: int) -> void:
	var on_picked := _pending_pick
	_pending_pick = Callable()
	if not ok or picked.is_empty():
		return
	if on_picked.is_valid():
		on_picked.call(String(picked[0]))


## What to call an Android folder in the UI: the leaf of its decoded tree address (`.../tree/primary%3ADocuments%2FVault`
## is "Vault"), `"Android folder"` when there is none, and any other text unchanged. A `content://` address is never
## shown to a person (it names the owner's folders, and it was what the Pad's status line cut off, 2026-11-23); the
## engine names a SAF vault after its address when no name is given, and a project saved by an earlier build holds
## that name, so every place that draws a vault's name or root goes through this.
static func friendly_name(s: String) -> String:
	if not s.begins_with("content://"):
		return s
	var tail := s.get_slice("/tree/", 1) if s.contains("/tree/") else ""
	tail = tail.get_slice("/document/", 0).uri_decode()
	if tail.contains(":"):
		tail = tail.get_slice(":", 1)
	var leaf := tail.trim_suffix("/").get_file()
	return leaf if leaf != "" else "Android folder"


## **What the vault window calls the connected vault: the leaf of the folder it is bound to, not the stored name.**
## The Pad 2026-12-12, 12-13 and 12-14 drew "Connected - 1. World Manifest" (the browse header: "1. World Manifest · 199 notes")
## over a folder whose leaf is "Echoes Between Sky and Stone DB". `vault_info().display_name` is `store.vaults.first()`
## (`vault_bridge.rs::vault_info`), the link store's first vault entry, and the store carries every vault a world or an earlier
## connect ever named (`LinkStore::add_vault` puts the newest in front, but a store restored from a world file brings its own
## order), so that entry can be a different folder from the one bound now. Every connect in this build passes no name
## (`connect_android`, `_browse_vault`), so the stored name is the folder's leaf whenever it is right; the bound root is the
## ground truth and names itself. Falls back to the stored name only when nothing is bound (the "known but not connected on
## this device" line). Never shows a `content://` address (`friendly_name`).
static func vault_label(info: Dictionary) -> String:
	var root := String(info.get("root", ""))
	if bool(info.get("bound", false)) and root != "":
		var leaf := friendly_name(root).replace("\\", "/").trim_suffix("/").get_file()
		if leaf != "":
			return leaf
	return friendly_name(String(info.get("display_name", "")))


## Connects `tree_uri` through the Android driver: prepare, persist the grant, bind. A grant that
## cannot be persisted still connects (it works until the app closes) and says so in `warning`. `driver` is
## null in the app (the real `vault_saf_android.gd`); the probe passes a mocked one with the same methods.
## A refusal also carries `reason`, the sentence the vault window draws (`refusal_reason`): the failed step
## and the engine's text with every folder address removed.
static func connect_android(bridge, tree_uri: String, display_name: String = "", driver = null) -> Dictionary:
	if driver == null:
		driver = AndroidDriver.new(tree_uri)
	if display_name.strip_edges() == "":
		display_name = friendly_name(tree_uri)   ## never the address, which is what the engine would name it
	var ready: Dictionary = driver.prepare()
	if not bool(ready.get("ok", false)):
		ready["reason"] = refusal_reason(tree_uri, String(ready.get("error", "")), "the Android folder could not be opened")
		return ready
	var kept: Dictionary = driver.persist_grant()
	var r := connect_with_driver(bridge, tree_uri, display_name, driver)
	if bool(r.get("ok", false)) and not bool(kept.get("ok", false)):
		r["warning"] = "Android may forget this folder when the app closes: %s" % String(kept.get("error", "the grant was not persisted"))
	if bool(r.get("ok", false)) and driver.has_method("writable"):
		var wr: Dictionary = driver.writable()
		if bool(wr.get("ok", false)) and not bool(wr.get("value", true)):
			r["warning"] = "Android shared this folder read-only: notes open, but nothing can be saved or renamed. Connect it again and allow changes.%s" % ((" " + String(r["warning"])) if r.has("warning") else "")
	## One logcat line per attempt (tag `godot`), so the next device failure names its step: the 2026-11-23 failure
	## left no line at all, and the refusal went only to the status line. The engine's error text is not printed,
	## because it quotes the folder address; `diagnose()` names the step instead.
	if bool(r.get("ok", false)):
		print("[vault-saf] connect ok%s" % (" (grant not persisted)" if r.has("warning") else ""))
	else:
		var step: String = driver.diagnose()
		print("[vault-saf] connect refused: %s" % step)
		r["reason"] = refusal_reason(tree_uri, String(r.get("error", "")), step)
	return r


## The refusal sentence for the vault window: `step` (`diagnose()`'s step names, which carry no address) then the
## engine's own text with the folder address taken out. Never contains the address: the exact `tree_uri`, any
## `content://` run, and its percent-decoded form are all replaced, because the engine's text quotes the tree
## uri (`SafVaultProvider::describe`) and an error from Java can carry the decoded path.
static func refusal_reason(tree_uri: String, engine_text: String, step: String) -> String:
	var text := engine_text
	for addr in [tree_uri, tree_uri.uri_decode()]:
		if String(addr).length() > 0:
			text = text.replace(String(addr), "the folder")
	var rx := RegEx.new()
	rx.compile("content://\\S*")
	text = rx.sub(text, "the folder", true)
	text = text.strip_edges()
	var out := "Could not connect the folder: %s." % step.strip_edges().trim_suffix(".")
	if text != "" and not out.contains(text):
		out += " The vault said: %s" % text
	return out


## The shared tail: a handler over `driver`, held alive, bound through the bridge. The probe calls this
## with a fake driver; Android calls it with the real one.
static func connect_with_driver(bridge, tree_uri: String, display_name: String, driver) -> Dictionary:
	var handler = Handler.new(driver)
	_live_handler = handler
	var r: Dictionary = bridge.vault_connect_saf(tree_uri, display_name, Callable(handler, "_saf_dispatch"))
	if not bool(r.get("ok", false)):
		_live_handler = null
	return r


## Drops the live Android handler's kept folder listings (`vault_saf_handler.gd::forget`), so the next vault op lists
## the folder afresh. Called when the app comes back to the front (another app may have added, moved or deleted notes)
## and by the vault window's Refresh index / Rebuild. A no-op with no Android vault connected; never touches the vault.
static func forget_listings() -> void:
	if _live_handler != null:
		_live_handler.forget()


## Launch-time restore of a saved `content://` binding. Silent when Android no longer holds the grant (the
## panel then shows the vault as unbound, the same designed state a missing desktop folder leaves), and
## `false` in that case so the caller can say why.
static func restore(bridge, tree_uri: String, display_name: String) -> bool:
	if not tree_uri.begins_with("content://"):
		return false
	var driver = AndroidDriver.new(tree_uri)
	if not driver.grant_is_held():
		return false
	return bool(connect_with_driver(bridge, tree_uri, display_name, driver).get("ok", false))
