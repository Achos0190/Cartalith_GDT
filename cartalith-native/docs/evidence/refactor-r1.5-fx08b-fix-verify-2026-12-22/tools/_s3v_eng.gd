extends SceneTree
## Engine-level facts for `refactor-r1.5-shell3-verify-2026-12-22`: a note on a landmass and on a province over a dial moved
## and put back. usage: --headless --script _s3v_eng.gd -- <out dir>. Prints facts only.
var out := ""
func _init() -> void:
	out = OS.get_cmdline_user_args()[0]
	for c in [[256, 164, {}, {"peak_m": 0.98}], [256, 128, {"world": true}, {"peak_m": 0.98}], [256, 164, {}, {"climate.ocean": 0.9}], [256, 164, {}, {"sea_level": 1.01}]]:
		_one(c[0], c[1], c[2], c[3])
	quit(0)

func _one(gw: int, gh: int, base: Dictionary, dial: Dictionary) -> void:
	var g := WorldGen.new()
	g.set_params({"tect.plates": 9})
	g.set_params(base)
	g.generate_sized(24601, 800.0, gw, gh)
	var v := out.path_join("vault")
	DirAccess.make_dir_recursive_absolute(v)
	var f := FileAccess.open(v.path_join("N.md"), FileAccess.WRITE)
	f.store_string("# N\n")
	f.close()
	g.vault_connect(v, "s3v")
	for l in g.get_continents():
		g.vault_attach("continent", int(l["id"]), "land " + String(l["name"]), "N.md", "")
	for p in g.get_provinces():
		g.vault_attach("province", int(p["id"]), "prov " + String(p["name"]), "N.md", "")
	print("== ", gw, "x", gh, " ", base, " dial ", dial)
	_say(g, "before")
	var k: String = dial.keys()[0]
	var was = g.get_params()[k]
	g.set_params({k: float(was) * float(dial[k])})
	print("  ", k, " ", was, " -> ", g.get_params()[k], " kept ", g.regenerate_sized(24601, 800.0, gw, gh))
	_say(g, "after the dial")
	for l in g.get_continents():
		if g.vault_links_for("continent", int(l["id"])).is_empty():
			print("  attached again: ", g.vault_attach("continent", int(l["id"]), "land " + String(l["name"]), "N.md", "").get("ok"))
	_say(g, "after attaching again")
	g.set_params({k: was})
	print("  put back, kept ", g.regenerate_sized(24601, 800.0, gw, gh))
	_say(g, "put back")

func _say(g, tag: String) -> void:
	var ids := {"continent": g.get_continents().map(func(q): return int(q["id"])), "province": g.get_provinces().map(func(q): return int(q["id"]))}
	var open := {"continent": 0, "province": 0}
	var n := {"continent": 0, "province": 0}
	for l in g.vault_all_links():
		n[l["entity_kind"]] += 1
		open[l["entity_kind"]] += 1 if ids[l["entity_kind"]].has(int(l["entity_id"])) else 0
	print("  ", tag, ": landmass notes that open ", open["continent"], " of ", n["continent"], ", province notes ", open["province"], " of ", n["province"], "; lands ", g.get_continents().map(func(q): return [q["id"], q["name"], q.get("cells")]).slice(0, 4), "; listed ", g.regenerate_unfitted().map(func(r): return String(r.get("name", "")) + ": " + String(r["reason"])))
