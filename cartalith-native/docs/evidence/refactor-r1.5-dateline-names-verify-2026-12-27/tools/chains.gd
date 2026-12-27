extends SceneTree
## Verifier probe: `-- seeds...`. Planets 512x256: pieces of one traced chain (`chain`, added to get_rivers for this
## build only) all carry one name, and no name stands on two chains.
func _initialize() -> void:
	for s in OS.get_cmdline_user_args():
		var g := WorldGen.new()
		g.set_params({"world": true})
		if not g.generate_sized(int(s), 40075.0, 512, 256):
			print("seed ", s, " FAIL generate")
			continue
		var by_chain := {}
		var by_name := {}
		for r in g.get_rivers(1):
			if not by_chain.has(r["chain"]):
				by_chain[r["chain"]] = {}
			by_chain[r["chain"]][r["name"]] = true
			if not by_name.has(r["name"]):
				by_name[r["name"]] = {}
			by_name[r["name"]][r["chain"]] = true
		var split_names := by_chain.values().filter(func(v): return v.size() > 1).size()
		var shared := by_name.keys().filter(func(k): return by_name[k].size() > 1 and k != "")
		print("seed %s: chains %d, chains with two names %d, names on two chains %d %s" % [s, by_chain.size(), split_names, shared.size(), shared.slice(0, 4)])
	quit(0)
