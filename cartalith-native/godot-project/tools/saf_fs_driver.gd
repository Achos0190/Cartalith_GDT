extends RefCounted
## A desktop stand-in for the Android SAF driver (`shell/vault_saf_android.gd`): the same driver contract (documented on
## `shell/vault_saf_handler.gd`), answered from a real folder on disk, with a count of every call. It exists to measure
## how many folder listings (`children`) and document operations each vault action asks of the storage provider, which
## no desktop run could see before: a desktop vault is an `FsVault` in Rust and never reaches the handler.
## Written 2026-12-13 for the large-vault freeze on the Pad 3 (`cartalith-native/docs/evidence/device-pad-2026-12-12/`,
## "Third pass", finding 1); used by `_vsafcache_probe.gd` and `tools/vault_io_count_drive.gd`.
##
## Ids are `"root"` and `"root/<vault-relative path>"` (path-shaped, as `ExternalStorageProvider`'s are). Flags follow
## the provider: every document may be deleted, renamed and moved; a folder accepts children.
## What it must never do: answer a listing or a stat for a path that is not on disk (a stale id must fail, as Android's
## does), or touch anything outside `root_dir`.

const FLAG_SUPPORTS_DELETE := 4
const FLAG_DIR_SUPPORTS_CREATE := 8
const FLAG_SUPPORTS_RENAME := 64
const FLAG_SUPPORTS_MOVE := 256

var root_dir: String
## op name -> how many times it was called. `children` is the number the freeze was made of.
var calls := {}


func _init(p_root: String) -> void:
	root_dir = p_root.trim_suffix("/")


func _n(op: String) -> void:
	calls[op] = int(calls.get(op, 0)) + 1


func _path(id: String) -> String:
	return root_dir if id == "root" else root_dir + "/" + id.trim_prefix("root/")


static func _fail(msg: String) -> Dictionary:
	return {"ok": false, "error": msg}


func prepare() -> Dictionary:
	return {"ok": true}


func persist_grant() -> Dictionary:
	return {"ok": true}


func diagnose() -> String:
	return "fs stand-in"


func available() -> Dictionary:
	_n("available")
	return {"ok": true, "value": DirAccess.dir_exists_absolute(root_dir)}


func root_id() -> Dictionary:
	_n("root_id")
	return {"ok": true, "id": "root"}


func writable() -> Dictionary:
	return {"ok": true, "value": true}


func capabilities() -> Dictionary:
	_n("capabilities")
	children("root")   ## the Android driver lists the root here too
	return {"ok": true, "create": true, "delete": true}


func children(id: String) -> Dictionary:
	_n("children")
	var d := DirAccess.open(_path(id))
	if d == null:
		return _fail("the folder could not be listed")
	d.include_hidden = true
	var items: Array = []
	for n in d.get_directories():
		items.append({"id": "%s/%s" % [id, n], "name": n, "is_dir": true, "flags": FLAG_SUPPORTS_DELETE | FLAG_SUPPORTS_RENAME | FLAG_SUPPORTS_MOVE | FLAG_DIR_SUPPORTS_CREATE})
	for n in d.get_files():
		items.append({"id": "%s/%s" % [id, n], "name": n, "is_dir": false, "flags": FLAG_SUPPORTS_DELETE | FLAG_SUPPORTS_RENAME | FLAG_SUPPORTS_MOVE})
	return {"ok": true, "items": items}


func stat(id: String) -> Dictionary:
	_n("stat")
	var p := _path(id)
	if DirAccess.dir_exists_absolute(p):
		return {"ok": true, "modified": 0, "len": 0, "flags": FLAG_DIR_SUPPORTS_CREATE}
	if not FileAccess.file_exists(p):
		return _fail("the document is gone")
	var f := FileAccess.open(p, FileAccess.READ)
	var n := f.get_length() if f != null else 0
	return {"ok": true, "modified": FileAccess.get_modified_time(p), "len": n, "flags": FLAG_SUPPORTS_DELETE | FLAG_SUPPORTS_RENAME}


func read_text(id: String) -> Dictionary:
	_n("read")
	var p := _path(id)
	if not FileAccess.file_exists(p):
		return _fail("the note could not be opened")
	return {"ok": true, "text": FileAccess.get_file_as_string(p)}


func read_bytes(id: String) -> Dictionary:
	_n("read")
	var p := _path(id)
	if not FileAccess.file_exists(p):
		return _fail("the picture could not be opened")
	return {"ok": true, "bytes": FileAccess.get_file_as_bytes(p)}


func write_text(id: String, text: String) -> Dictionary:
	_n("write")
	var f := FileAccess.open(_path(id), FileAccess.WRITE)
	if f == null:
		return _fail("the note could not be opened for writing")
	f.store_string(text)
	f.close()
	return {"ok": true}


func create(parent_id: String, name: String, is_dir: bool) -> Dictionary:
	_n("create")
	var p := _path(parent_id) + "/" + name
	if is_dir:
		if DirAccess.make_dir_absolute(p) != OK:
			return _fail("could not create %s" % name)
	else:
		var f := FileAccess.open(p, FileAccess.WRITE)
		if f == null:
			return _fail("could not create %s" % name)
		f.close()
	return {"ok": true, "id": "%s/%s" % [parent_id, name]}


func delete(id: String) -> Dictionary:
	_n("delete")
	var p := _path(id)
	if DirAccess.dir_exists_absolute(p):
		return {"ok": true} if OS.move_to_trash(ProjectSettings.globalize_path(p)) == OK else _fail("refused")
	return {"ok": true} if DirAccess.remove_absolute(p) == OK else _fail("the provider refused to delete it")


func rename(id: String, new_name: String) -> Dictionary:
	_n("rename")
	var parent := id.get_base_dir()
	if DirAccess.rename_absolute(_path(id), _path(parent) + "/" + new_name) != OK:
		return _fail("the provider refused to rename it")
	return {"ok": true, "id": "%s/%s" % [parent, new_name]}


func move(id: String, _from_parent_id: String, to_parent_id: String) -> Dictionary:
	_n("move")
	var name := id.get_file()
	if DirAccess.rename_absolute(_path(id), _path(to_parent_id) + "/" + name) != OK:
		return _fail("the provider refused to move it")
	return {"ok": true, "id": "%s/%s" % [to_parent_id, name]}
