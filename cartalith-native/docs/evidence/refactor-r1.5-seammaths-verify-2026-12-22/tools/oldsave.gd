extends SceneTree
## Old save (rules 30, one frozen town) opened in this build: what the open report says, whether the frozen town is laid out anew, and what a second save holds.
func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var g = ClassDB.instantiate("WorldGen")
	var r: Dictionary = g.project_open(a[0])
	print("OPEN ok=", r.get("ok"), " warnings:")
	for w in r.get("warnings", []):
		print("  WARN ", w)
	print("FROZEN count ", g.town_frozen_count())
	for i in range(400):
		var d: Dictionary = g.town_state(i, true)
		if d.is_empty():
			print("SETTLEMENTS ", i)
			break
		var lay = g.urban_layouts(PackedInt32Array([i]))
		if d.get("frozen", false):
			print("TOWN ", i, " ", d)
			print("  CHECK ", g.town_check(i))
		print("LAYOUT ", i, " frozen=", d.get("frozen"), " ", var_to_str(lay).md5_text())
	print("FROZEN count after drawing all ", g.town_frozen_count())
	var owned = g.project_engine_owned_slots()
	var docs := {}
	var carried: Dictionary = r.get("documents", {})
	for slot in carried:
		if not owned.has(slot): docs[slot] = carried[slot]
	docs.merge(g.project_engine_built_documents(), true)
	print("SAVE ", g.project_save_with_documents(a[1], docs).get("ok"))
	quit(0)
