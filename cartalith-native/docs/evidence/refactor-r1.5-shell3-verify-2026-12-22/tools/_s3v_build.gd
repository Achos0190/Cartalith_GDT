extends RefCounted
## Taken from the earlier verifier's `_v08_probe.gd` (build_all and its helpers): one of every kind of user data, on a world the SHELL made.
const SEED := 24601
const KM := 800.0

func _step(what: String, ok: bool, got: Variant = null) -> bool:
	if not ok:
		print("  build step failed: ", what, " ", str(got).left(160))
	return ok


## A land cell near `(x, y)`, away from every settlement, for a hand-placed town.
func _free_land(g: WorldGen, x: int, y: int) -> Vector2i:
	for r in range(6, 60):
		for a in range(0, 360, 15):
			var c := Vector2i(x + int(r * cos(deg_to_rad(a))), y + int(r * sin(deg_to_rad(a))))
			if c.x < 4 or c.y < 4 or c.x >= 252 or c.y >= 124:
				continue
			var s: Dictionary = g.sample_cell(c.x, c.y)
			if float(s.get("elevation_m", -1.0)) < 20.0 or String(s.get("water", "land")) != "land":
				continue
			var near := false
			for t in g.get_settlements():
				near = near or Vector2(t["x"], t["y"]).distance_to(Vector2(c)) < 5.0
			if not near:
				return c
	return Vector2i(-1, -1)


## The world and one of every kind of user data. A refused step is a `FAIL:` line.
func build_all(g: WorldGen, vault: String, pack: String) -> void:
	var towns: Array = g.get_settlements()
	if not _step("the world has at least ten settlements", towns.size() >= 10, towns.size()):
		return

	# --- The ground: a mountain stroke, a river and a lake, three commits; the lake forced into the water.
	var a := Vector2(float(towns[0]["x"]), float(towns[0]["y"]))
	g.sculpt_set_feature("mountains")
	g.sculpt_begin_stroke()
	for k in range(12):
		g.sculpt_add_point(a.x + 6.0 + k, a.y + 5.0)
	_step("a mountain stroke", g.sculpt_end_stroke() >= 0)
	g.sculpt_commit("probe")
	var r0 := Vector2(float(towns[3]["x"]), float(towns[3]["y"]))
	g.sculpt_set_feature("river")
	g.sculpt_begin_stroke()
	for k in range(12):
		g.sculpt_add_point(r0.x + 4.0 + k, r0.y + 4.0)
	_step("a river stroke", g.sculpt_end_stroke() >= 0)
	_step("the river commit locks its channel", int(g.sculpt_commit("probe").get("cells_locked", 0)) > 0)
	g.sculpt_set_feature("lake")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(a.x - 5.0, a.y - 5.0)
	_step("a lake stamp", g.sculpt_end_stroke() >= 0)
	_step("the lake commit", int(g.sculpt_commit("probe").get("lakes_deposited", 0)) == 1)
	_step("apply_force_lake", bool(g.apply_force_lake().get("ok", false)))
	# A commit that is undone must not come back.
	g.sculpt_begin_stroke()
	g.sculpt_add_point(a.x + 30.0, a.y + 12.0)
	g.sculpt_end_stroke()
	g.sculpt_commit("undone")
	_step("the last commit is undone", String(g.undo_last()) == "Sculpt commit")

	# --- Places: one of every edit the place editor makes, a deletion and a hand-placed town.
	var spot := _free_land(g, int(towns[2]["x"]), int(towns[2]["y"]))
	_step("there is room for a hand-placed town", spot.x >= 0)
	_step("civ_drop_settlement", g.civ_drop_settlement(spot.x, spot.y, "town", 2, "Handmade", false) >= 0)
	_step("rename", g.civ_edit_settlement(0, {"name": "Kingsport", "history": "Founded by exiles", "walls": 1}))
	_step("tier, faction, population", g.civ_edit_settlement(3, {"kind": "city", "faction": 2, "population": 7654}))
	_step("a trait", g.civ_settlement_toggle_trait(4, "fortified"))
	_step("a founding year", g.civ_edit_settlement(5, {"founded": 312}))
	_step("delete a place", g.civ_delete_settlement(6))

	# --- The roster, a custom religion, borders by hand.
	_step("a faction's name", g.civ_set_faction_field(1, "name", "The Concord"))
	_step("a faction's technology", g.civ_set_faction_field(2, "ag_tech", "industrial") or g.civ_set_faction_field(2, "government", "republic"))
	_step("a faction's colour", g.civ_set_faction_color(3, 12, 200, 90))
	_step("a faction added", g.civ_add_faction() > 0)
	var rel: Dictionary = g.civ_add_religion("Way of the Reed", "old_gods", 10, 90, 60, "Marsh folk")
	_step("a custom religion", bool(rel.get("ok", false)), rel)
	_step("a faction holds it", g.civ_set_faction_field(1, "religion", String(rel.get("key", ""))))
	_step("a tariff", g.civ_set_trade_tariff(1, 2, 0.2))
	# The world's own name, and every name nobody typed. Before the recompute, because roads are named after their ends:
	# renaming afterwards would leave the edited world with road names a derivation no longer gives.
	_step("rename all", bool(g.ns_rename_all("desert", false).get("ok", false)))
	_step("recompute", bool(g.recompute_civilisation().get("ok", false)))
	# Once more, then only the roads: the province and landmass names are now the ones Rename all gave, which nothing derives.
	_step("rename all again", bool(g.ns_rename_all("desert", false).get("ok", false)) and bool(g.civ_auto_routes().get("ok", false)))
	_step("a border stroke", g.civ_territory_paint_at(a.x + 10.0, a.y, 3, 6.0, false) and g.civ_territory_commit())

	# --- Time: a recorded year, a conflict on a town.
	g.civ_add_year(100)
	g.civ_add_year(250)
	towns = g.get_settlements()
	var con: Dictionary = g.conflict_add({"name": "Siege of Kingsport", "kind": "siege", "start_year": 90, "sides": [1, 2],
		"points": PackedVector2Array([a]), "anchor_kind": "settlement", "anchor_tid": int(towns[0]["tid"])})
	_step("conflict_add", bool(con.get("ok", false)), con)

	# --- Marks.
	_step("load_asset_pack", g.load_asset_pack(pack))
	_step("an icon", g.icon_arm("feature", 0, 1.0, 0.0, 0.0) and g.icon_place(a.x + 2.0, a.y - 2.0) >= 0)
	_step("a label", g.label_create(a.x, a.y - 4.0, "Fixture Reach") >= 0)
	g.labels_generate({})
	var autos: Array = g.auto_label_list()
	_step("a generated label renamed", autos.size() > 0 and bool(g.auto_label_set(String(autos[0]["key"]), {"text": "My Words"}).get("ok", false)))
	_step("a pin", g.poi_add(a.x + 2.0, a.y + 1.0, "ruin", "Old Watch") >= 0)
	var img := Image.create(8, 8, false, Image.FORMAT_RGBA8)
	img.fill(Color(0.8, 0.2, 0.1, 1.0))
	_step("a custom pin", g.poi_register_custom_pin("custom-fx08_pin-0a1b2c3d", "FX-08 pin", "#cc3311", img.save_png_to_buffer())
		and g.poi_add(a.x + 3.0, a.y + 2.0, "custom-fx08_pin-0a1b2c3d", "Shrine") >= 0)
	for i in range(g.get_settlements().size()):
		if g.town_frozen_count() >= 1 or g.town_freeze(i):
			break
	_step("a frozen town", g.town_frozen_count() >= 1)
	g.paint_set_layer("biome")
	g.paint_set_brush(3, 4.0, 1.0, 0.0, false, true)
	g.paint_stroke_at(spot.x, spot.y)
	g.paint_commit()
	# After the last year jump, which starts the claims from that year's snapshot and drops earlier strokes (Ruling AT).
	_step("a border stroke on the shown year", g.civ_territory_paint_at(spot.x, spot.y, 1, 5.0, false) and g.civ_territory_commit())
	var held := {}
	for row in g.regenerate_kept():
		held[row["kind"]] = row["count"]
	_step("painted biome and border are held", held.has("painted_cells") and held.has("claimed_cells"), held)
	var cp: Dictionary = g.colour_paint_add_mark(JSON.stringify({"shape": {"kind": "line", "points_km": [[100.0, 100.0], [180.0, 140.0]], "radius_km": 6.0},
		"rgb": [200, 120, 40], "opacity": 0.8, "hardness": 0.5, "blend": "colour", "land_only": true}))
	_step("colour paint", bool(cp.get("ok", false)), cp)

	# --- Ways, a bent journey, the marquee.
	var b := Vector2(float(towns[1]["x"]), float(towns[1]["y"]))
	var c := Vector2(float(towns[2]["x"]), float(towns[2]["y"]))
	_step("a drawn way", g.way_begin("track") and g.way_append_point(a.x, a.y) and g.way_append_point(a.x + 9.0, a.y + 2.0) and g.way_commit() >= 0)
	g.route_begin("land")
	for q in [a, c, b]:
		g.route_append_stop(q.x, q.y)
	_step("a journey through a middle stop", g.route_commit() >= 0 and g.journey_save("The long way", "", g.route_count() - 1, 100) >= 0)
	g.region_set(20.0, 20.0, 60.0, 40.0)

	# --- The vault: links to four kinds, a map snapshot, an imported timeline, the user's own range.
	var note := FileAccess.open(vault.path_join("History.md"), FileAccess.WRITE)
	note.store_string("# History\n\n```chronos\n* [120] The road is opened\n- [130~140] The long winter\n```\n")
	note.close()
	_step("vault_connect", bool(g.vault_connect(vault, "FX-08 scratch vault").get("ok", false)))
	for e in [["settlement", int(towns[0]["tid"])], ["province", int(g.get_provinces()[0]["id"])], ["continent", int(g.get_continents()[0]["id"])], ["faction", 1]]:
		var att: Dictionary = g.vault_attach(e[0], e[1], "Linked " + String(e[0]), "History.md", "")
		_step("vault_attach " + String(e[0]), bool(att.get("ok", false)), att)
	var snap: Dictionary = g.vault_snapshot("settlement", int(towns[0]["tid"]), "local", "maps", 64)
	_step("vault_snapshot", bool(snap.get("ok", false)), snap)
	_step("timeline_decide(import)", bool(g.timeline_decide("History.md", "chronos", 0, "import", "world", 0, 0).get("ok", false)))
	g.tl_override_set(true, 90, true, 200)
	g.landmark_run()
	var marks: Array = g.landmark_names()
	_step("a landmark's own name", marks.size() > 0 and g.landmark_set_user_name(String(marks[0]["key"]), "Old Smoky"))

	_step("a faith simulation", bool(g.civ_belief_run(60).get("ok", true)))

	# --- A sculpt stamp left uncommitted.
	g.sculpt_set_feature("hills")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(b.x + 4.0, b.y + 4.0)
	_step("a draft stamp", g.sculpt_end_stroke() >= 0)



