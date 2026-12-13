extends SceneTree
## Protects the SAF handler's listing cache (`shell/vault_saf_handler.gd`, 2026-12-13), the fix for the large-vault
## freeze on the Pad 3 (`cartalith-native/docs/evidence/device-pad-2026-12-12/README.md`, "Third pass", finding 1):
## every vault op walked its path through fresh folder listings, so an action over N notes asked the provider for
## O(N x depth) listings. The real handler runs over `tools/saf_fs_driver.gd`, a driver answered from a real scratch
## folder that counts its calls, and then through the real Rust `SafVaultProvider` (`vault_connect_saf`).
##
## What it protects: (L) a listing is asked once per folder, not once per op; (I) every way the folder can change under
## the cache is still seen -- a note added, deleted, edited or recreated outside Cartalith, the app's own writes and
## moves, and `forget` -- and (B) the conflict and deleted-note refusals the vault window's banners are built on still
## fire through the bridge. What it cannot prove: anything about Android's provider (the Pad pass in the evidence does).
##
##   APPDATA=<scratch> LOCALAPPDATA=<scratch> Godot_v4.7.2-stable_win64_console.exe --headless --path . \
##       --script res://_vsafcache_probe.gd -- --vault C:/cw/<scratch vault dir>
##
## The vault dir is emptied and filled with 210 notes in 11 folders. Exit 0 = every check held, 1 = a check failed,
## 2 = could not run. Mutants (each turns named checks red): `_children` never returning the kept listing (L1, L2);
## `_mutate` not dropping the folders it listed (I5); no re-list on a miss (I1); `_retry_fresh` not retrying (I2);
## `forget` not clearing (I6); `missing` retried in `_retry_fresh` (L3).

const Connect := preload("res://shell/vault_saf_connect.gd")
const Handler := preload("res://shell/vault_saf_handler.gd")
const FsDriver := preload("res://tools/saf_fs_driver.gd")
const URI := "content://com.android.externalstorage.documents/tree/primary%3AProbeVault"

var _fails := 0
var _checks := 0
var _vault := ""


func _ok(cond: bool, what: String) -> void:
	_checks += 1
	if cond:
		print("  ok: ", what)
	else:
		_fails += 1
		print("  FAIL: ", what)


func _put(rel: String, text: String) -> void:
	DirAccess.make_dir_recursive_absolute((_vault + "/" + rel).get_base_dir())
	var f := FileAccess.open(_vault + "/" + rel, FileAccess.WRITE)
	f.store_string(text)
	f.close()


## 10 region folders of 20 notes each plus 10 notes at the top: 210 notes, 11 folders including the root. Every note
## links to two others, so the backlink index has real work.
func _make_vault() -> void:
	if DirAccess.dir_exists_absolute(_vault):
		OS.move_to_trash(_vault)
	DirAccess.make_dir_recursive_absolute(_vault)
	for r in 10:
		for n in 20:
			_put("Places/Region %d/Town %d-%d.md" % [r, r, n], "# Town %d-%d\n\nSee [[Town %d-%d]] and [[Top %d]].\n" % [r, n, r, (n + 1) % 20, n % 10])
	for n in 10:
		_put("Top %d.md" % n, "# Top %d\n\n[[Town 0-%d]]\n" % [n, n])


func _init() -> void:
	var args := OS.get_cmdline_user_args()
	var i := args.find("--vault")
	if i < 0 or i + 1 >= args.size():
		print("  ABORT: pass -- --vault <scratch dir>")
		quit(2)
		return
	_vault = args[i + 1].replace("\\", "/")
	_make_vault()
	var bridge := EngineBridge.new()
	get_root().add_child(bridge)
	if not bridge.world_gen.has_method("vault_connect_saf"):
		print("  ABORT: the loaded extension has no vault_connect_saf; rebuild first")
		quit(2)
		return

	var drv := FsDriver.new(_vault)
	var h := Handler.new(drv)
	var folders := 1 + 1 + 10   ## the root, Places, the ten regions

	# -- L. Listings are asked once per folder ---------------------------------------------------------------------
	var l0: Dictionary = h._saf_dispatch("list", [0])
	_ok(bool(l0.get("ok", false)) and (l0["value"] as PackedStringArray).size() == 210, "L0: the vault lists its 210 notes")
	_ok(int(drv.calls.get("children", 0)) == folders, "L0b: the first list asks one listing per folder (%d, want %d)" % [int(drv.calls.get("children", 0)), folders])
	drv.calls.clear()
	h._saf_dispatch("list", [0])
	for p in (l0["value"] as PackedStringArray):
		h._saf_dispatch("read", [p])
		h._saf_dispatch("meta", [p])
	_ok(int(drv.calls.get("children", 0)) == 0, "L1: a second list plus a read and a stat of all 210 notes asks no listing (%d)" % int(drv.calls.get("children", 0)))
	_ok(int(drv.calls.get("read", 0)) == 210 and int(drv.calls.get("stat", 0)) == 210, "L2: every read and stat still reaches the provider (%d reads, %d stats): text and times are never cached" % [int(drv.calls.get("read", 0)), int(drv.calls.get("stat", 0))])
	drv.calls.clear()
	for n in 30:
		h._saf_dispatch("exists", ["Places/Region 3/Nowhere %d.md" % n])
	_ok(int(drv.calls.get("children", 0)) <= 1, "L3: 30 `exists` of absent notes in one folder ask at most one re-listing (%d)" % int(drv.calls.get("children", 0)))

	# -- I. Every way the folder can change is still seen ---------------------------------------------------------
	_put("Places/Region 4/Added outside.md", "# outside\n")
	var r1: Dictionary = h._saf_dispatch("read", ["Places/Region 4/Added outside.md"])
	_ok(String(r1.get("value", "")) == "# outside\n", "I1: a note added outside Cartalith in a listed folder reads (the folder is re-listed on the miss)")
	DirAccess.remove_absolute(_vault + "/Places/Region 5/Town 5-3.md")
	var r2: Dictionary = h._saf_dispatch("read", ["Places/Region 5/Town 5-3.md"])
	_ok(not bool(r2.get("ok", true)) and bool(r2.get("missing", false)), "I2: a note deleted outside Cartalith reads as missing, not as an I/O error: %s" % str(r2))
	_ok(bool(h._saf_dispatch("exists", ["Places/Region 5/Town 5-4.md"]).get("value", false)), "I2b: its neighbour still exists")
	DirAccess.remove_absolute(_vault + "/Places/Region 5/Town 5-4.md")
	_ok(not bool(h._saf_dispatch("exists", ["Places/Region 5/Town 5-4.md"]).get("value", true)), "I3: `exists` answers false for a note deleted outside Cartalith after it was listed")
	_put("Places/Region 6/Town 6-1.md", "# changed outside\n")
	_ok(String(h._saf_dispatch("read", ["Places/Region 6/Town 6-1.md"]).get("value", "")) == "# changed outside\n", "I4: an outside edit reads as the new text")
	var w: Dictionary = h._saf_dispatch("write", ["Places/Region 7/Mine.md", "# mine\n"])
	var l5: PackedStringArray = h._saf_dispatch("list", [0])["value"]
	_ok(bool(w.get("ok", false)) and l5.has("Places/Region 7/Mine.md"), "I5: the app's own new note is listed after the write (the folders it touched were dropped)")
	_ok(not l5.has("Places/Region 7/.Mine.md.cartalith-tmp"), "I5b: no temp sibling listed")
	var mv: Dictionary = h._saf_dispatch("move", ["Places/Region 7/Mine.md", "Places/Region 8/Mine.md"])
	var l5m: PackedStringArray = h._saf_dispatch("list", [0])["value"]
	_ok(bool(mv.get("ok", false)) and l5m.has("Places/Region 8/Mine.md") and not l5m.has("Places/Region 7/Mine.md"), "I5c: a move is listed at its new place and not its old: %s" % str(mv))
	_put("Places/Region 9/Synced.md", "# synced\n")
	var before: PackedStringArray = h._saf_dispatch("list", [0])["value"]
	h.forget()
	drv.calls.clear()
	var after: PackedStringArray = h._saf_dispatch("list", [0])["value"]
	_ok(not before.has("Places/Region 9/Synced.md"), "I6a (the documented ceiling): a note synced in while the app stays in front is not in `list` before a forget")
	_ok(after.has("Places/Region 9/Synced.md") and int(drv.calls.get("children", 0)) == folders, "I6: after `forget` (return to the front, Refresh index) the list is walked afresh and has it (%d listings)" % int(drv.calls.get("children", 0)))

	# -- B. Through the bridge: the refusals the banners are built on ---------------------------------------------
	var bdrv := FsDriver.new(_vault)
	var c: Dictionary = Connect.connect_with_driver(bridge, URI, "ProbeVault", bdrv)
	_ok(bool(c.get("ok", false)), "B0: the vault binds through vault_connect_saf: %s" % c.get("error", ""))
	var rel := "Places/Region 2/Town 2-2.md"
	var e1: Dictionary = bridge.vault_read_file_for_edit(rel)
	var hash1 := String(e1.get("hash", ""))
	_put(rel, "# theirs\n")
	var wc: Dictionary = bridge.vault_write_file(rel, "# mine\n", hash1)
	_ok(not bool(wc.get("ok", true)) and String(wc.get("kind", "")) == "conflict", "B1: a save over an outside edit is refused as a conflict (the banner's trigger): %s" % str(wc))
	var e2: Dictionary = bridge.vault_read_file_for_edit(rel)
	DirAccess.remove_absolute(_vault + "/" + rel)
	var wm: Dictionary = bridge.vault_write_file(rel, "# mine\n", String(e2.get("hash", "")))
	_ok(not bool(wm.get("ok", true)) and String(wm.get("kind", "")) == "missing", "B2: a save over a note deleted outside is refused as missing (the deleted-note banner): %s" % str(wm))
	var rc: Dictionary = bridge.vault_create_file(rel, "# recreated\n")
	_ok(bool(rc.get("ok", false)), "B3: Recreate with mine writes the note back: %s" % str(rc))
	var w2: Dictionary = bridge.vault_write_file(rel, "# recreated, then edited\n", String(rc.get("hash", "")))
	_ok(bool(w2.get("ok", false)), "B4: the next save after Recreate is accepted (no stale 'not found'): %s" % str(w2))
	bdrv.calls.clear()
	bridge.vault_list_files(0)
	bridge.vault_list_files(0)
	_ok(int(bdrv.calls.get("children", 0)) <= folders, "B5: two list calls through the bridge ask at most one walk (%d listings)" % int(bdrv.calls.get("children", 0)))
	bridge.vault_disconnect()

	print("vsafcache probe: %d/%d checks held" % [_checks - _fails, _checks])
	quit(1 if _fails > 0 else 0)
