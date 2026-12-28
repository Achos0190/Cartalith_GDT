extends SceneTree

## Prints every version text the app writes: the project save's generator and the five former `env!` sites (channel
## atlas, tile manifest, GeoJSON, atlas zip, baked tile). Run on the parent's library and on the step's (P-3), headless,
## in a scratch project copy with a scratch APPDATA; the two outputs must be equal but for nothing.
## Out: `VER <writer> <text>` lines.

func _init() -> void:
	var wg = ClassDB.instantiate("WorldGen")
	wg.set_params({"tect.plates": 9})
	wg.generate_sized(24601, 640.0, 96, 64)
	wg.recompute_civilisation()
	var root := OS.get_user_data_dir().path_join("_p3")
	DirAccess.make_dir_recursive_absolute(root)
	var doc: Variant = JSON.parse_string(wg.export_geojson())
	print("VER geojson ", _versions(JSON.stringify(doc.get("properties", doc))))
	print("VER channel ", wg.export_channel_atlas(root.path_join("channel")).get("ok"), " ", _dir_versions(root.path_join("channel/atlas")))
	DirAccess.make_dir_recursive_absolute(root.path_join("tiles"))
	var t: Dictionary = wg.export_raster_png(root.path_join("tiles"), 2048, true)
	print("VER tiles ", t.get("ok"), " ", t.get("error", ""), " ", _dir_versions(root.path_join("tiles")))
	wg.atlas_set_root(root.path_join("store"))
	var b: Dictionary = wg.bake_all(1)
	print("VER bake ", b.get("ok"), " ", b.get("error", ""), " baked ", b.get("baked"))
	var z: PackedByteArray = wg.atlas_export_zip(false)
	var f := FileAccess.open(root.path_join("atlas.zip"), FileAccess.WRITE)
	f.store_buffer(z)
	f.close()
	print("VER atlas_zip ", _zip_versions(root.path_join("atlas.zip")))
	print("VER save ", wg.project_save(root.path_join("p.zip")).get("ok"), " ", _zip_versions(root.path_join("p.zip")))
	_walk_versions(root.path_join("store"), "VER store ")
	quit(0)

## Every `"version"` / `"generator"` value in `text`, sorted and without repeats.
func _versions(text: String) -> Array:
	var re := RegEx.create_from_string("\"(?:ver|version|generator|cartalith_version|app_version)\"\\s*:\\s*\"([^\"]*)\"")
	var out := []
	for m in re.search_all(text):
		if not out.has(m.get_string(1)):
			out.append(m.get_string(1))
	out.sort()
	return out

func _dir_versions(dir: String) -> Array:
	var out := []
	for n in DirAccess.get_files_at(dir):
		if n.ends_with(".json"):
			out.append([n, _versions(FileAccess.get_file_as_string(dir.path_join(n)))])
	return out

## The JSON members of a zip (stored or deflated; a member it cannot read is skipped).
func _zip_versions(path: String) -> Array:
	var r := ZIPReader.new()
	if r.open(path) != OK:
		return ["cannot open"]
	var out := []
	for n in r.get_files():
		if n.ends_with(".json"):
			var v := _versions(r.read_file(n).get_string_from_utf8())
			if not v.is_empty():
				out.append([n, v])
	out.sort()
	return out

## Version texts of the JSON files under the user data folder (the bake store).
func _walk_versions(dir: String, tag: String) -> void:
	for n in DirAccess.get_files_at(dir):
		if n.ends_with(".json"):
			var v := _versions(FileAccess.get_file_as_string(dir.path_join(n)))
			if not v.is_empty():
				print(tag, n, " ", v)
	var dirs := DirAccess.get_directories_at(dir)
	for d in dirs:
		_walk_versions(dir.path_join(d), tag)
