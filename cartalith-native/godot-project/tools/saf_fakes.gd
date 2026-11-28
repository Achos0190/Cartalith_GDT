extends RefCounted
## Fakes shaped like Godot 4.7.2's `JavaClassWrapper` Java objects (`ContentResolver`, `DocumentsContract`, `Cursor`,
## streams, the persisted-permission list), moved out of `_vaultpadsaf_probe.gd` so the real shell can use them too:
## `fennara_drive.py` copies `tools/` into its scratch project and leaves every `_*` probe out, so a drive script
## (`tools/vault_refusal_drive.gd`) could not reach them where they were. The probe and the drive both preload this.
## The fake `query` applies the wrapper's own argument rule (a `String` or `String[]` parameter accepts no `null`).

## Stands for "this argument was not passed", so the fake can tell 4 arguments from 5.
const NO_ARG := "<no-arg>"


## A cursor over fixed rows, with the `android.database.Cursor` calls the driver makes.
class FakeCursor:
	extends RefCounted
	var rows: Array
	var at := -1

	func _init(p_rows: Array) -> void:
		rows = p_rows

	func moveToNext() -> bool:
		at += 1
		return at < rows.size()

	func moveToFirst() -> bool:
		at = 0
		return rows.size() > 0

	func getString(i: int):
		return rows[at][i]

	func getInt(i: int) -> int:
		return int(rows[at][i])

	func getLong(i: int) -> int:
		return int(rows[at][i])

	func close() -> void:
		pass


class FakeIn:
	extends RefCounted
	var bytes: PackedByteArray

	func _init(b: PackedByteArray) -> void:
		bytes = b

	func readAllBytes() -> PackedByteArray:
		return bytes

	func close() -> void:
		pass


class FakeOut:
	extends RefCounted
	var store: Dictionary
	var id: String

	func _init(s: Dictionary, p_id: String) -> void:
		store = s
		id = p_id

	func write(b: PackedByteArray) -> void:
		store[id]["text"] = b.get_string_from_utf8()

	func close() -> void:
		pass


## `ContentResolver.getPersistedUriPermissions()`'s answer: a Java `List` of one `UriPermission`. It has `size()` and
## `iterator()` like the real list and no `get(int)` of its own, so `perms.get(i)` lands on Godot's `Object.get`, as a
## real `JavaObject` does first (`JavaObject::callp`), and answers null.
class FakeList:
	extends RefCounted
	var items: Array
	var at := 0

	func _init(p_items: Array) -> void:
		items = p_items

	func size() -> int:
		return items.size()

	func iterator():
		at = 0
		return self

	func hasNext() -> bool:
		return at < items.size()

	func next():
		at += 1
		return items[at - 1]


class FakePerm:
	extends RefCounted
	var uri: String

	func _init(u: String) -> void:
		uri = u

	func getUri():
		return self

	func toString() -> String:
		return uri

	func isReadPermission() -> bool:
		return true

	## Whether Android granted write access too; false is a folder shared read-only.
	var write_ok := true

	func isWritePermission() -> bool:
		return write_ok


## `ContentResolver` and `DocumentsContract` over one dictionary of documents: id -> {name, dir, parent, text}.
## Document uris are "doc|<id>", child-listing uris "kids|<id>". The root is "primary:Scratch", like a tree the
## picker grants on primary storage.
class FakeJava:
	extends RefCounted
	const ROOT := "primary:Scratch"
	var docs := {ROOT: {"name": "Scratch", "dir": true, "parent": "", "text": ""}}
	var query_calls := 0
	## `false` shares the folder read-only (the persisted grant says so).
	var grant_writable := true
	var refused_calls := 0

	func add(path: String, text: String) -> void:
		var cur := ROOT
		var parts := path.split("/")
		for i in parts.size():
			var id := "%s/%s" % [cur, parts[i]]
			if not docs.has(id):
				docs[id] = {"name": parts[i], "dir": i < parts.size() - 1, "parent": cur, "text": ""}
			cur = id
		docs[cur]["text"] = text

	## The wrapper's overload choice for `query`, from `java_class_wrapper.cpp` (4.7.2-stable): 4 arguments reach
	## `(Uri, String[], Bundle, CancellationSignal)`, objects, where null is accepted; 5 reach `(Uri, String[], String,
	## String[], String)`, where null is NOT accepted for a String or String[]. No match answers null, as there.
	func query(uri, cols, a = NO_ARG, b = NO_ARG, c = NO_ARG):
		query_calls += 1
		var four: bool = typeof(c) == TYPE_STRING and c == NO_ARG and not (typeof(a) == TYPE_STRING and a == NO_ARG)
		var five: bool = typeof(a) == TYPE_STRING and a != NO_ARG and typeof(b) == TYPE_PACKED_STRING_ARRAY and typeof(c) == TYPE_STRING and c != NO_ARG
		if four and (a != null or b != null):
			four = false   ## the fake only ever needs the nulls the driver passes
		if not (four or five) or typeof(cols) != TYPE_PACKED_STRING_ARRAY:
			refused_calls += 1
			return null
		var u := String(uri)
		var id := u.substr(u.find("|") + 1)
		var rows: Array = []
		if u.begins_with("kids|"):
			for k in docs:
				if docs[k]["parent"] == id:
					rows.append(_row(k, cols))
		elif docs.has(id):
			rows.append(_row(id, cols))
		return FakeCursor.new(rows)

	func _row(id: String, cols: PackedStringArray) -> Array:
		var d: Dictionary = docs[id]
		var row: Array = []
		for col in cols:
			match col:
				"document_id": row.append(id)
				"_display_name": row.append(d["name"])
				"mime_type": row.append("vnd.android.document/directory" if d["dir"] else "text/markdown")
				"flags": row.append(8 if d["dir"] else 2 | 4 | 64)
				"last_modified": row.append(1700000000000)
				"_size": row.append(String(d["text"]).to_utf8_buffer().size())
				_: row.append(null)
		return row

	func getPersistedUriPermissions():
		var perm := FakePerm.new("content://com.android.externalstorage.documents/tree/primary%3AScratch")
		perm.write_ok = grant_writable
		return FakeList.new([perm])

	func openInputStream(uri):
		var id := String(uri).substr(4)
		return FakeIn.new(String(docs[id]["text"]).to_utf8_buffer()) if docs.has(id) else null

	func openOutputStream(uri, _mode: String):
		var id := String(uri).substr(4)
		return FakeOut.new(docs, id) if docs.has(id) else null

	# -- DocumentsContract (static on the real class) --
	func getTreeDocumentId(_tree):
		return ROOT

	func buildDocumentUriUsingTree(_tree, id: String) -> String:
		return "doc|" + id

	func buildChildDocumentsUriUsingTree(_tree, id: String) -> String:
		return "kids|" + id

	func getDocumentId(uri) -> String:
		return String(uri).substr(4)

	func createDocument(_res, parent_uri, mime: String, name: String):
		var parent := String(parent_uri).substr(4)
		var id := "%s/%s" % [parent, name]
		docs[id] = {"name": name, "dir": mime == "vnd.android.document/directory", "parent": parent, "text": ""}
		return "doc|" + id

	func deleteDocument(_res, uri) -> bool:
		return docs.erase(String(uri).substr(4))

	## Renames in place and answers the same document's uri (a real provider may answer a uri with a new id; the
	## handler reads the id back from the answer, so either shape is honoured). Refuses a name already taken in
	## the same folder, as `DocumentsFileUtils.renameTo` does, by answering null like a refused wrapped call.
	func renameDocument(_res, uri, name: String):
		var id := String(uri).substr(4)
		if not docs.has(id):
			return null
		for k in docs:
			if k != id and docs[k]["parent"] == docs[id]["parent"] and docs[k]["name"] == name:
				return null
		docs[id]["name"] = name
		return uri


const AndroidDriver := preload("res://shell/vault_saf_android.gd")


## The real driver, its Java replaced by `java`; `prepare()` skips the Android-only lookups.
class MockDriver:
	extends AndroidDriver
	var java

	func _init(p_uri: String, p_java) -> void:
		super(p_uri)
		java = p_java

	func prepare() -> Dictionary:
		_resolver = java
		_dc = java
		_tree = "tree"
		return {"ok": true}

	func persist_grant() -> Dictionary:
		return {"ok": true}


## Every query refused, as a provider that has revoked the grant answers: `null`, silently.
class RefusingJava:
	extends FakeJava

	func query(_uri, _cols, _a = null, _b = null, _c = null):
		return null
