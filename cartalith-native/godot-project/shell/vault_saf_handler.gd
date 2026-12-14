extends RefCounted
## The Android Storage Access Framework half of the vault, as the `_saf_dispatch` handler
## `crates/cartalith-godot/src/vault_saf.rs` specifies (`{op, args} -> {ok, ...}`), kept free of any
## Android call so everything here runs on a desktop against a fake driver.
##
## **Why a driver.** SAF names files by document id, not by path, and only a device can answer the
## Java questions. This script owns the part that is plain logic and so can be tested anywhere: walking a
## vault-relative path through folder listings, creating missing folders, the write with a read-back
## check, and (VE-6's Android half, `VAULT_EDITOR_PROPOSAL.md` s.6) the `move` op with its fallback
## ladder. `vault_saf_android.gd` is the driver that talks to `DocumentsContract`; the probe
## `_vesaf_probe.gd` is a second driver that is a dictionary in memory.
##
## **Driver contract** (every method answers a Dictionary `{ok, error, ...}`; ids are SAF document ids):
##   available() -> {ok, value:bool}                     is the grant reachable now
##   root_id() -> {ok, id}                               the tree's root document id
##   capabilities() -> {ok, create:bool, delete:bool}    what the root allows; gates `can_move`
##   children(id) -> {ok, items:[{id, name, is_dir, flags:int}]}
##   stat(id) -> {ok, modified:int (Unix s, 0 unknown), len:int, flags:int}
##   read_text(id) -> {ok, text}
##   read_bytes(id) -> {ok, bytes:PackedByteArray}        a picture (VE-7); `stat` is asked first for its length
##   write_text(id, text) -> {ok}                         replaces the whole file
##   writable() -> {ok, value:bool}                      OPTIONAL: false when Android granted this folder read-only; a driver without it is taken as writable
##   create(parent_id, name, is_dir) -> {ok, id}          the id of what now exists with exactly that name
##   delete(id) -> {ok}
##   rename(id, new_name) -> {ok, id}                     only called when flags say FLAG_SUPPORTS_RENAME
##   move(id, from_parent_id, to_parent_id) -> {ok, id}   only called when flags say FLAG_SUPPORTS_MOVE
##
## **What it must never do.** Overwrite a destination on `move`; report success for a copy whose
## original it could not delete (two copies of a note are not a rename); or invent a modified time.

## `DocumentsContract.Document.FLAG_SUPPORTS_RENAME` and `FLAG_SUPPORTS_MOVE`, the Android SDK values.
const FLAG_SUPPORTS_RENAME := 64
const FLAG_SUPPORTS_MOVE := 256

var driver

## **The listing cache** (2026-12-13, the large-vault freeze on the Pad 3: `cartalith-native/docs/evidence/
## device-pad-2026-12-12/README.md`, "Third pass", finding 1). Every op used to walk its path from the root through
## fresh `children` listings, and `list` walked the whole tree, so one vault action that reads or stats each of N notes
## asked Android's storage provider for O(N x depth) folder listings; on the owner's 203-note vault that held the
## screen 1 to 2.5 minutes while the provider ran at 60-69 % CPU. Now each folder is listed once and kept here,
## folder id -> its `children` items, until something says it may have changed:
##   * this handler's own writes and moves (`_mutate`): they list fresh, then drop every folder they listed;
##   * a name not found in a kept listing: that folder is listed again before "missing" is answered, so a note made
##     outside Cartalith is found by the first op that asks for it. Once per folder until `forget` (`_relisted`): link
##     and embed resolution ask `exists` of many paths that are not there, and each must not cost a listing;
##   * a kept id the provider no longer answers for (a note deleted or moved outside Cartalith): the op drops the
##     whole cache and runs once more on fresh listings (`_retry_fresh`), so "missing" is never answered from a stale
##     listing;
##   * `forget()`: the app coming back to the front, the vault window's Refresh index, and a new connect (a new handler).
## What it must never cache: a note's text or its modified time. `read` and `meta` always reach the provider, so the
## external-edit conflict banner and the deleted-note banner fire exactly as before.
## ponytail: a note added by a sync client while Cartalith stays in front is listed (in `list`) only after the next
## return to the front or Refresh index; a per-folder modified-time check in `_op_list` is the upgrade if that bites.
var _kids := {}
## True while a write or move runs: every listing goes to the provider and is not kept, as before the cache.
var _fresh := false
## Folder ids a write or move listed, dropped from `_kids` when it ends (`_mutate`).
var _touched := {}
## Folder ids re-listed after a name was not found, since the last `forget`; each is re-listed at most once.
var _relisted := {}
## `can_move`'s answer without the read-only part (the driver's `capabilities` lists the root), kept until `forget`.
## Null = not asked yet.
var _can_move = null
## Bumped whenever the vault may have changed under a cached answer: each write or move through this handler, and each
## `forget`. `engine_bridge.gd::vault_file_mentions` keys its memo on it (with this handler's instance id), so a
## whole-vault answer is computed once per vault state instead of on every rebuild.
var generation := 0
## How many `children` listings reached the driver. Read by `_vsafcache_probe.gd` and the IO-count drive only.
var listings := 0


## Drops every kept listing, so the next op lists afresh. Never touches the vault itself.
func forget() -> void:
	generation += 1
	_kids.clear()
	_relisted.clear()
	_can_move = null


## Folder `id`'s items, from the cache unless `refetch` or a write is running. A failed listing is passed through and
## never kept (an empty list means an empty folder, so a failure must not become one).
func _children(id: String, refetch: bool = false) -> Dictionary:
	if not _fresh and not refetch and _kids.has(id):
		return {"ok": true, "items": _kids[id], "cached": true}
	listings += 1
	var k: Dictionary = driver.children(id)
	if bool(k.get("ok", false)):
		if _fresh:
			_touched[id] = true
		else:
			_kids[id] = k["items"]
	return k


## Runs a write or move with the cache off, then drops every folder it listed (each may have gained, lost or renamed an
## entry). `everything` (a folder move) drops the whole cache: the moved subtree's kept ids would otherwise outlive it.
func _mutate(op: Callable, everything: bool = false) -> Dictionary:
	_fresh = true
	_touched.clear()
	var r: Dictionary = op.call()
	_fresh = false
	for id in _touched:
		_kids.erase(id)
	_touched.clear()
	_can_move = null
	generation += 1
	if everything:
		forget()
	return r


## Runs a read-side op; when it fails with kept listings in play, drops them and runs it once more on fresh listings,
## so a stale id (a note deleted, moved or recreated outside Cartalith) reads as what the vault holds now. A `missing`
## answer is NOT retried: `_resolve` has already re-listed the folder that lacked the name, so it is the provider's own
## answer, and retrying it would empty the cache on every probe for a path that does not exist (link and embed
## resolution ask `exists` of many such paths).
func _retry_fresh(op: Callable) -> Dictionary:
	var r: Dictionary = op.call()
	if bool(r.get("ok", false)) or bool(r.get("missing", false)) or _kids.is_empty():
		return r
	forget()
	return op.call()


## Takes the driver (the Android one, or a probe's fake). With none, every op fails with a reason, so a build with no
## driver is loud and not empty.
func _init(p_driver = null) -> void:
	driver = p_driver


## Running totals of what the provider cost, for `LagLog`: every dispatched op, and the microseconds the main thread spent in
## it. On the Pad (2026-12-14) the vault window answered 3 s late and nobody could say whether storage was the 3 s; this
## says it in the device log. Static, so a probe's second handler adds to the same counters (they are never reset).
static var stat_calls := 0
static var stat_usec := 0


func _saf_dispatch(op: String, args: Array) -> Dictionary:
	var t0 := Time.get_ticks_usec()
	var r := _saf_dispatch_op(op, args)
	stat_calls += 1
	stat_usec += Time.get_ticks_usec() - t0
	return r


## The dispatcher entry point Rust calls (through `_saf_dispatch`, which only times it). Any op the handler does not know answers `ok: false`, so an
## older Rust build talking to this one, or the reverse, fails loudly instead of reading as "no such file".
func _saf_dispatch_op(op: String, args: Array) -> Dictionary:
	if driver == null:
		return _fail("no Android storage driver is connected")
	match op:
		"available":
			var a: Dictionary = driver.available()
			return {"ok": true, "value": bool(a.get("ok", false)) and bool(a.get("value", false))}
		"list":
			return _retry_fresh(_op_list.bind(int(args[0]) if args.size() > 0 else 0))
		"read":
			return _retry_fresh(_op_read.bind(String(args[0])))
		"list_attachments":
			return _retry_fresh(_op_list.bind(int(args[0]) if args.size() > 0 else 0, false))
		"read_bytes":
			return _retry_fresh(_op_read_bytes.bind(String(args[0]), int(args[1]) if args.size() > 1 else 0))
		"meta":
			return _retry_fresh(_op_meta.bind(String(args[0])))
		"exists":
			return {"ok": true, "value": bool(_retry_fresh(_op_exists.bind(String(args[0]))).get("ok", false))}
		"write":
			return _read_only_refusal() if _is_read_only() else _mutate(_op_write.bind(String(args[0]), String(args[1])))
		"can_move":
			if _can_move == null:
				var c: Dictionary = driver.capabilities()
				_can_move = bool(c.get("ok", false)) and bool(c.get("create", false)) and bool(c.get("delete", false))
			return {"ok": true, "value": bool(_can_move) and not _is_read_only()}
		"move":
			return _read_only_refusal() if _is_read_only() else _mutate(_op_move.bind(String(args[0]), String(args[1])))
		"move_dir":
			return _read_only_refusal() if _is_read_only() else _mutate(_op_move_dir.bind(String(args[0]), String(args[1])), true)
	return _fail("unknown op: %s" % op)


## True when the driver says Android granted this folder read-only. A driver with no `writable()`, or one that
## cannot tell (`ok: false`), is taken as writable: refusing every write on a guess would be worse than the
## provider's own refusal, which `_op_write` reports in full. Asked on every write, not cached, because the grant
## can be revoked or downgraded while the app runs.
func _is_read_only() -> bool:
	if not driver.has_method("writable"):
		return false
	var w: Dictionary = driver.writable()
	return bool(w.get("ok", false)) and not bool(w.get("value", true))


## The one refusal text for a write, move or folder move on a read-only grant. Nothing has been touched.
static func _read_only_refusal() -> Dictionary:
	return _fail("this folder was shared with Cartalith read-only, so nothing was changed. Connect it again and allow changes.")


static func _fail(msg: String) -> Dictionary:
	return {"ok": false, "error": msg}


## `rel` split into non-empty segments. The Rust side has already refused `..` and absolute paths
## (`is_safe_relative_path`); a stray empty segment is dropped rather than treated as a name.
static func _segments(rel: String) -> PackedStringArray:
	var out := PackedStringArray()
	for s in rel.split("/", false):
		out.append(s)
	return out


## Walks `rel` from the root. `{ok, id, parent_id, is_dir, flags}`; `ok: false` with `missing: true`
## when a segment is not there (so a caller can tell absent from unreachable).
func _resolve(rel: String) -> Dictionary:
	var segs := _segments(rel)
	var root: Dictionary = driver.root_id()
	if not bool(root.get("ok", false)):
		return root
	var cur := String(root["id"])
	var parent := ""
	var is_dir := true
	var flags := 0
	for seg in segs:
		var kids := _children(cur)
		var hit := _named(kids, seg)
		if hit.is_empty() and bool(kids.get("cached", false)) and not _relisted.has(cur):
			_relisted[cur] = true
			kids = _children(cur, true)   ## not in the kept listing: ask the provider before saying "missing"
			hit = _named(kids, seg)
		if not bool(kids.get("ok", false)):
			return kids
		if hit.is_empty():
			return {"ok": false, "missing": true, "error": "not found: %s" % rel}
		parent = cur
		cur = String(hit["id"])
		is_dir = bool(hit["is_dir"])
		flags = int(hit.get("flags", 0))
	return {"ok": true, "id": cur, "parent_id": parent, "is_dir": is_dir, "flags": flags}


## The item of listing `kids` named `name`, or `{}` (also for a failed listing).
static func _named(kids: Dictionary, name: String) -> Dictionary:
	if bool(kids.get("ok", false)):
		for it in kids["items"]:
			if String(it["name"]) == name:
				return it
	return {}


## `ok` when `rel` is a file the provider still answers for. A path found in a kept listing is stat-ed (one document,
## not a listing), so a note deleted outside Cartalith fails here and `_retry_fresh` looks again on fresh listings.
func _op_exists(rel: String) -> Dictionary:
	var r := _resolve(rel)
	if bool(r.get("is_dir", false)) or bool(r.get("missing", false)):
		return {"ok": false, "missing": true, "error": "not a file: %s" % rel}
	if not bool(r.get("ok", false)):
		return r
	return driver.stat(String(r["id"]))


## Makes every folder of `segs` (missing ones created), answering the last folder's id.
func _ensure_dirs(segs: PackedStringArray) -> Dictionary:
	var root: Dictionary = driver.root_id()
	if not bool(root.get("ok", false)):
		return root
	var cur := String(root["id"])
	for seg in segs:
		var kids := _children(cur)
		if not bool(kids.get("ok", false)):
			return kids
		var next := ""
		for it in kids["items"]:
			if String(it["name"]) == seg:
				if not bool(it["is_dir"]):
					return _fail("%s is a file, not a folder" % seg)
				next = String(it["id"])
				break
		if next == "":
			var made: Dictionary = driver.create(cur, seg, true)
			if not bool(made.get("ok", false)):
				return made
			next = String(made["id"])
		cur = next
	return {"ok": true, "id": cur}


## The attachment extensions of `cartalith_vault::notelinks::ATTACHMENT_EXTENSIONS`, which `"list_attachments"` lists.
## Copied, so a change there must be made here: `_vesaf_probe.gd` pins the picture ones.
const ATTACHMENT_EXTS := ["base", "canvas", "avif", "bmp", "gif", "jpeg", "jpg", "png", "svg", "webp", "flac", "m4a",
	"mp3", "ogg", "wav", "webm", "3gp", "mkv", "mov", "mp4", "ogv", "pdf"]


## The vault-relative paths of the Markdown notes (`notes` true, the `"list"` op) or of the attachments (`"list_attachments"`),
## at most `limit` (0 = no cap), sorted, dot-names skipped.
func _op_list(limit: int, notes: bool = true) -> Dictionary:
	var out := PackedStringArray()
	var root: Dictionary = driver.root_id()
	if not bool(root.get("ok", false)):
		return root
	var stack: Array = [[String(root["id"]), ""]]
	while not stack.is_empty():
		var top: Array = stack.pop_back()
		var kids := _children(String(top[0]))
		if not bool(kids.get("ok", false)):
			return kids
		var items: Array = kids["items"].duplicate()
		items.sort_custom(func(x, y): return String(x["name"]) < String(y["name"]))
		for it in items:
			var name := String(it["name"])
			if name.begins_with("."):
				continue
			var rel := (String(top[1]) + "/" + name) if String(top[1]) != "" else name
			if bool(it["is_dir"]):
				stack.append([String(it["id"]), rel])
			elif (name.to_lower().ends_with(".md")) if notes else ATTACHMENT_EXTS.has(name.get_extension().to_lower()):
				out.append(rel)
				if limit > 0 and out.size() >= limit:
					return {"ok": true, "value": out}
	out.sort()
	return {"ok": true, "value": out}


## Reads the note at `rel` as text. A missing or non-file path is `ok: false` (with `missing: true` for a deleted note,
## which the Rust provider maps to NotFound, not to an I/O error); a driver failure is passed through unchanged.
func _op_read(rel: String) -> Dictionary:
	var r := _resolve(rel)
	if not bool(r.get("ok", false)) or bool(r.get("is_dir", false)):
		var gone := _fail(String(r.get("error", "not a file: %s" % rel)))
		if bool(r.get("missing", false)):
			gone["missing"] = true   ## the Rust provider maps this to `NotFound`, so a deleted note is "missing", not "io"
		return gone
	var t: Dictionary = driver.read_text(String(r["id"]))
	if not bool(t.get("ok", false)):
		return t
	return {"ok": true, "value": String(t["text"])}


## A picture's bytes. The length is asked of `stat` and a file over `max_len` is refused before any byte is read;
## a driver that cannot say a length (`len` 0 with data) is caught by the byte count after the read.
func _op_read_bytes(rel: String, max_len: int) -> Dictionary:
	var r := _resolve(rel)
	if not bool(r.get("ok", false)) or bool(r.get("is_dir", false)):
		return _fail(String(r.get("error", "not a file: %s" % rel)))
	var st: Dictionary = driver.stat(String(r["id"]))
	if bool(st.get("ok", false)) and max_len > 0 and int(st.get("len", 0)) > max_len:
		return _fail("the file is longer than %d bytes" % max_len)
	var t: Dictionary = driver.read_bytes(String(r["id"]))
	if not bool(t.get("ok", false)):
		return t
	var b: PackedByteArray = t["bytes"]
	if max_len > 0 and b.size() > max_len:
		return _fail("the file is longer than %d bytes" % max_len)
	return {"ok": true, "value": b}


## The modified time and length of `rel`, from the driver's stat. A value the provider does not know is 0 (unknown),
## never a made-up time.
func _op_meta(rel: String) -> Dictionary:
	var r := _resolve(rel)
	if not bool(r.get("ok", false)):
		return r
	var s: Dictionary = driver.stat(String(r["id"]))
	if not bool(s.get("ok", false)):
		return s
	return {"ok": true, "modified": int(s.get("modified", 0)), "len": int(s.get("len", 0))}


## The sibling a note is written to first. A dot-name, so every listing here (`_op_list`) and the vault's own
## walk skip it; the extension names what it is, for a person who finds one after a crash.
static func _tmp_name(name: String) -> String:
	return ".%s.cartalith-tmp" % name


static func _bak_name(name: String) -> String:
	return ".%s.cartalith-bak" % name


## Writes, creating folders and the file as needed, then **reads it back**: a provider that ignores the
## truncate flag leaves the tail of a longer old file behind, and "ok" from the framework does not say so.
##
## **Atomicity (VE-4's SAF side).** The framework has no atomic replace, and `"wt"` truncates the note before
## the first new byte lands, so a write cut off half way (the app killed, the grant revoked, the card full) used
## to leave a short or empty note. For a note that already exists the new text is therefore written to a
## temp sibling first and read back; the original is not touched until the whole new text is known good:
##   1. rename the original to a backup, rename the temp to the note's name, delete the backup (the rename
##      is one provider call each, which is the framework's nearest thing to atomic; either rename failing is
##      undone, so the note is never left missing);
##   2. a provider that cannot rename (no `FLAG_SUPPORTS_RENAME`): write the original in place, with the verified
##      temp still beside it for the whole write, and delete the temp only once the original reads back. A write
##      that fails then says the new text is kept in the temp (it is not lost).
## A NEW note has nothing to lose: it is created, written and verified in place, and a failure deletes it.
func _op_write(rel: String, text: String) -> Dictionary:
	var segs := _segments(rel)
	if segs.is_empty():
		return _fail("no file name")
	var name := segs[segs.size() - 1]
	segs.remove_at(segs.size() - 1)
	var dir := _ensure_dirs(segs)
	if not bool(dir.get("ok", false)):
		return dir
	var existing := _resolve(rel)
	if not bool(existing.get("ok", false)):
		if not bool(existing.get("missing", false)):
			return existing   ## unreachable is not absent: never create beside a note we could not look for
		var made: Dictionary = driver.create(String(dir["id"]), name, false)
		if not bool(made.get("ok", false)):
			return made
		var nid := String(made["id"])
		var res := _write_verified(nid, text, rel)
		if not bool(res.get("ok", false)):
			driver.delete(nid)   ## best effort: no empty or half-written note under the real name
		return res
	if bool(existing.get("is_dir", false)):
		return _fail("%s is a folder" % rel)
	var id := String(existing["id"])
	var dir_rel := "/".join(segs)
	var tmp_rel := _tmp_name(name) if dir_rel == "" else "%s/%s" % [dir_rel, _tmp_name(name)]
	var stale := _resolve(tmp_rel)
	if bool(stale.get("ok", false)):
		driver.delete(String(stale["id"]))   ## a temp left by a write that was cut off: its text is older than ours
	var tmp: Dictionary = driver.create(String(dir["id"]), _tmp_name(name), false)
	if not bool(tmp.get("ok", false)):
		return _write_verified(id, text, rel)   ## cannot make a sibling: the older, verified in-place write
	var tmp_id := String(tmp["id"])
	var wt := _write_verified(tmp_id, text, rel)
	if not bool(wt.get("ok", false)):
		driver.delete(tmp_id)
		return wt   ## the original has not been touched
	var tmp_flags := int(_resolve(tmp_rel).get("flags", 0))
	if (int(existing.get("flags", 0)) & FLAG_SUPPORTS_RENAME) != 0 and (tmp_flags & FLAG_SUPPORTS_RENAME) != 0:
		var swapped := _swap(id, tmp_id, rel, name, dir_rel)
		if bool(swapped.get("ok", false)):
			return swapped
		## `_swap` undid itself; fall through to the in-place write with the temp still holding the new text.
	var w := _write_verified(id, text, rel)
	if bool(w.get("ok", false)):
		driver.delete(tmp_id)
		return w
	return _fail("%s Your new text is kept in %s beside the note." % [String(w.get("error", "the write failed")), _tmp_name(name)])


## Writes `text` into document `id` and reads it back; `{ok}` only when it reads back identically.
func _write_verified(id: String, text: String, rel: String) -> Dictionary:
	var w: Dictionary = driver.write_text(id, text)
	if not bool(w.get("ok", false)):
		return w
	var back: Dictionary = driver.read_text(id)
	if not bool(back.get("ok", false)) or String(back.get("text", "")) != text:
		return _fail("the written note does not read back identically (%s); the provider may not truncate" % rel)
	return {"ok": true}


## Step 1 of the atomic write: original -> backup, temp -> the note's name, backup deleted. Any failed rename is
## undone (the backup is renamed back, the temp is left for the caller), so on `ok: false` the note is exactly
## as it was. A backup that could not be deleted is not a failure: the note is already the new text, and the
## dot-named leftover is hidden from every listing and replaced by the next write.
func _swap(id: String, tmp_id: String, rel: String, name: String, dir_rel: String) -> Dictionary:
	var bak: Dictionary = driver.rename(id, _bak_name(name))
	if not bool(bak.get("ok", false)):
		return bak
	var fin: Dictionary = driver.rename(tmp_id, name)
	var landed := bool(fin.get("ok", false)) and bool(_resolve(rel).get("ok", false))
	if not landed:
		var back: Dictionary = driver.rename(String(bak.get("id", id)), name)   ## put the original back
		if not bool(back.get("ok", false)):
			return _fail("the note %s was moved aside to %s and could not be put back; the new text is in %s" % [rel, _bak_name(name), _tmp_name(name)])
		return _fail("the provider would not rename the new text into place")
	driver.delete(String(bak.get("id", id)))
	return {"ok": true}


## VE-6's Android half. The ladder, best first, each step reported in `method`:
##   "rename"      same folder and the provider says it can rename (one call, atomic on the provider's side)
##   "move"        same file name, different folder, and the provider says it can move
##   "copy_delete" everything else: create the destination, copy the text, read it back, delete the original
## A provider call that fails drops to the next rung rather than failing the rename. The one state that is
## not a clean success is a copy whose original could not be deleted: that answers `ok: false` naming both
## paths, so a person is told two copies exist instead of seeing "renamed".
func _op_move(from: String, to: String) -> Dictionary:
	var src := _resolve(from)
	if not bool(src.get("ok", false)):
		return _fail("cannot move %s: %s" % [from, String(src.get("error", "not found"))])
	if bool(src.get("is_dir", false)):
		return _fail("moving a folder is not supported here (%s)" % from)
	if bool(_resolve(to).get("ok", false)):
		return _fail("%s already exists; a move never overwrites" % to)
	var from_segs := _segments(from)
	var to_segs := _segments(to)
	var to_name := to_segs[to_segs.size() - 1]
	var from_dir := "/".join(from_segs.slice(0, from_segs.size() - 1))
	var to_dir_segs := to_segs.slice(0, to_segs.size() - 1)
	var same_folder := from_dir == "/".join(to_dir_segs)
	var flags := int(src.get("flags", 0))
	var id := String(src["id"])
	if same_folder and (flags & FLAG_SUPPORTS_RENAME) != 0:
		var rn: Dictionary = driver.rename(id, to_name)
		if bool(rn.get("ok", false)) and bool(_resolve(to).get("ok", false)) and not bool(_resolve(from).get("ok", false)):
			return {"ok": true, "method": "rename"}
	var dir := _ensure_dirs(to_dir_segs)
	if not bool(dir.get("ok", false)):
		return _fail("cannot create the destination folder for %s: %s" % [to, String(dir.get("error", ""))])
	if not same_folder and (flags & FLAG_SUPPORTS_MOVE) != 0 and to_name == String(from_segs[from_segs.size() - 1]):
		var mv: Dictionary = driver.move(id, String(src["parent_id"]), String(dir["id"]))
		if bool(mv.get("ok", false)) and bool(_resolve(to).get("ok", false)) and not bool(_resolve(from).get("ok", false)):
			return {"ok": true, "method": "move"}
	return _copy_delete(from, to, to_name, id, String(dir["id"]))


## The last rung of a move for a note: copies the text to a new document, reads it back and checks it equals the source,
## and only then deletes the original. A copy that does not verify is deleted and the move fails with the original
## untouched; an original that cannot be deleted is reported as a failure naming both places, never as a clean success.
func _copy_delete(from: String, to: String, to_name: String, src_id: String, dst_dir_id: String) -> Dictionary:
	var rd: Dictionary = driver.read_text(src_id)
	if not bool(rd.get("ok", false)):
		return _fail("cannot read %s to copy it: %s" % [from, String(rd.get("error", ""))])
	var text := String(rd["text"])
	var made: Dictionary = driver.create(dst_dir_id, to_name, false)
	if not bool(made.get("ok", false)):
		return _fail("cannot create %s: %s" % [to, String(made.get("error", ""))])
	var new_id := String(made["id"])
	var w: Dictionary = driver.write_text(new_id, text)
	var back: Dictionary = driver.read_text(new_id) if bool(w.get("ok", false)) else {}
	if not bool(back.get("ok", false)) or String(back.get("text", "")) != text:
		driver.delete(new_id)   ## best effort: a half-written copy must not be left beside the original
		return _fail("the copy of %s did not verify; the original is untouched" % from)
	var del: Dictionary = driver.delete(src_id)
	if not bool(del.get("ok", false)):
		return _fail("%s was copied to %s but the original could not be deleted (%s); both now exist" % [from, to, String(del.get("error", "the provider refused"))])
	return {"ok": true, "method": "copy_delete"}


## The folder form of `_op_move`: renames or moves the folder `from` and everything in it to `to`. The same
## ladder, best first, each step reported in `method`:
##   "rename"      same parent and the provider says it can rename the folder
##   "move"        same folder name, different parent, and the provider says it can move
##   "copy_delete" everything else: copy every note into a new folder tree, read each back, delete the original
## A rung that fails drops to the next, as for a note. The copy rung can only carry text, so a folder holding
## anything that is not a `.md` note is refused BEFORE a byte is copied (a rename or move rung has no such limit).
## `to` existing is refused, a folder is never merged. The one state that is not a clean success is a copy whose
## original folder could not be deleted: `ok: false` naming both places, so a person is told two copies exist.
func _op_move_dir(from: String, to: String) -> Dictionary:
	var src := _resolve(from)
	if not bool(src.get("ok", false)):
		return _fail("cannot move %s: %s" % [from, String(src.get("error", "not found"))])
	if not bool(src.get("is_dir", false)):
		return _fail("%s is not a folder" % from)
	if bool(_resolve(to).get("ok", false)):
		return _fail("%s already exists; a folder move never merges" % to)
	var from_segs := _segments(from)
	var to_segs := _segments(to)
	var to_name := to_segs[to_segs.size() - 1]
	var to_parent_segs := to_segs.slice(0, to_segs.size() - 1)
	var same_parent := "/".join(from_segs.slice(0, from_segs.size() - 1)) == "/".join(to_parent_segs)
	var flags := int(src.get("flags", 0))
	var id := String(src["id"])
	if same_parent and (flags & FLAG_SUPPORTS_RENAME) != 0:
		var rn: Dictionary = driver.rename(id, to_name)
		if bool(rn.get("ok", false)) and bool(_resolve(to).get("ok", false)) and not bool(_resolve(from).get("ok", false)):
			return {"ok": true, "method": "rename"}
	var parent := _ensure_dirs(to_parent_segs)
	if not bool(parent.get("ok", false)):
		return _fail("cannot create the destination folder for %s: %s" % [to, String(parent.get("error", ""))])
	if not same_parent and (flags & FLAG_SUPPORTS_MOVE) != 0 and to_name == String(from_segs[from_segs.size() - 1]):
		var mv: Dictionary = driver.move(id, String(src["parent_id"]), String(parent["id"]))
		if bool(mv.get("ok", false)) and bool(_resolve(to).get("ok", false)) and not bool(_resolve(from).get("ok", false)):
			return {"ok": true, "method": "move"}
	return _copy_delete_dir(from, to, id, String(parent["id"]), to_name)


## Every file under the folder `dir_id` as `[relative path, id]` pairs, or `{ok: false}` when a listing fails.
## `rel` is the path from the folder being copied. Folders are returned as `[rel, id, true]`, parents first.
func _walk_dir(dir_id: String, rel: String, out: Array) -> Dictionary:
	var kids := _children(dir_id)
	if not bool(kids.get("ok", false)):
		return kids
	for it in kids["items"]:
		var r := (rel + "/" + String(it["name"])) if rel != "" else String(it["name"])
		out.append([r, String(it["id"]), bool(it["is_dir"])])
		if bool(it["is_dir"]):
			var sub := _walk_dir(String(it["id"]), r, out)
			if not bool(sub.get("ok", true)):
				return sub
	return {"ok": true}


## The folder form of `_copy_delete`: lists the tree, refuses before copying a byte when it holds anything that is not a
## `.md` note (this storage can only copy text), then copies every note into a new tree, verifies each and deletes the
## originals.
func _copy_delete_dir(from: String, to: String, src_id: String, dst_parent_id: String, to_name: String) -> Dictionary:
	var entries: Array = []
	var walked := _walk_dir(src_id, "", entries)
	if not bool(walked.get("ok", false)):
		return _fail("cannot list %s to copy it: %s" % [from, String(walked.get("error", ""))])
	var others := 0
	for e in entries:
		if not bool(e[2]) and not String(e[0]).to_lower().ends_with(".md"):
			others += 1
	if others > 0:
		return _fail("%s holds %d file%s that are not notes, and this storage can only copy notes, so the folder was not moved (nothing was changed)" % [from, others, "" if others == 1 else "s"])
	var made: Dictionary = driver.create(dst_parent_id, to_name, true)
	if not bool(made.get("ok", false)):
		return _fail("cannot create %s: %s" % [to, String(made.get("error", ""))])
	var new_root := String(made["id"])
	var ids := {"": new_root}   ## relative folder path -> its id in the copy
	for e in entries:
		var rel := String(e[0])
		var parent_rel := "/".join(PackedStringArray(rel.split("/").slice(0, -1)))
		var name := rel.get_file()
		if bool(e[2]):
			var d: Dictionary = driver.create(String(ids[parent_rel]), name, true)
			if not bool(d.get("ok", false)):
				driver.delete(new_root)   ## best effort: a half copy must not be left beside the original
				return _fail("cannot create the folder %s in the copy: %s; the original is untouched" % [rel, String(d.get("error", ""))])
			ids[rel] = String(d["id"])
			continue
		var rd: Dictionary = driver.read_text(String(e[1]))
		var f: Dictionary = driver.create(String(ids[parent_rel]), name, false) if bool(rd.get("ok", false)) else {}
		var w: Dictionary = driver.write_text(String(f["id"]), String(rd["text"])) if bool(f.get("ok", false)) else {}
		var back: Dictionary = driver.read_text(String(f["id"])) if bool(w.get("ok", false)) else {}
		if not bool(back.get("ok", false)) or String(back.get("text", "")) != String(rd.get("text", "")):
			driver.delete(new_root)
			return _fail("the copy of %s did not verify; the original folder is untouched" % rel)
	var del: Dictionary = driver.delete(src_id)
	if not bool(del.get("ok", false)):
		return _fail("%s was copied to %s but the original folder could not be deleted (%s); both now exist" % [from, to, String(del.get("error", "the provider refused"))])
	return {"ok": true, "method": "copy_delete"}
