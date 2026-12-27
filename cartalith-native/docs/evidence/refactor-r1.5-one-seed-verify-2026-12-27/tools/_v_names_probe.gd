extends SceneTree
## Independent check of world names: set, read back, the Chronos document's front matter, save and reopen.
## -- --out DIR [--old FILE]. One JSON line per name; `check_names.py` reads the documents as YAML.

func _arg(n: String, d: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func _init() -> void:
	var out := _arg("--out", "")
	DirAccess.make_dir_recursive_absolute(out.path_join("vault"))
	var names := {
		"colon": "Realm: The Second", "hash": "Eldra #2", "hashfirst": "# Eldra", "dq": "The \"Old\" World",
		"sq": "'Eldra'", "backslash": "C:\\new\\temp \\n \\u0041", "trail_bs": "Eldra\\", "brackets": "[[Eldra]]",
		"brace": "{a: b}", "amp": "&anchor *alias", "pipe": "| block", "dashes": "--- ...", "bang": "!tag Eldra",
		"percent": "%TAG", "at": "@Eldra`", "null": "null", "bool": "yes", "num": "0x1F",
		"u2028": "El" + char(0x2028) + "dra", "u2029": "El" + char(0x2029) + "dra", "nel": "El" + char(0x85) + "dra",
		"crlf": "El\r\ndra", "tab": "\tEl\tdra\t", "zwsp": char(0x200B) + char(0x200B), "zwj_only": char(0x200D),
		"bom": char(0xFEFF) + " " + char(0x2060), "braille": char(0x2800) + char(0x3164), "nbsp": char(0xA0) + char(0x2003),
		"rlo": char(0x202E) + char(0xFE0F), "softhyphen": char(0xAD), "cgj": char(0x34F), "tagchar": char(0xE0041),
		"mvs": char(0x180E), "nonchar": "El" + char(0xFFFE) + "dra", "annot": char(0xFFF9) + char(0xFFFB),
		"family": char(0x1F468) + char(0x200D) + char(0x1F469) + char(0x200D) + char(0x1F467),
		"family_in": "Eldra " + char(0x1F3F3) + char(0xFE0F) + char(0x200D) + char(0x1F308),
		"devanagari": char(0x915) + char(0x94D) + char(0x200D) + char(0x937),
		"zwnj_persian": char(0x645) + char(0x6CC) + char(0x200C) + char(0x631),
		"len48": "Abcdefgh Ijklmnop Qrstuvwx Yzabcdef Ghijklmn Opq", "len49": "Abcdefgh Ijklmnop Qrstuvwx Yzabcdef Ghijklmn Opqr",
	}
	var g := WorldGen.new()
	g.generate_sized(24601, 800.0, 128, 96)
	g.vault_connect(out.path_join("vault"), "v")
	for key in names:
		var before := g.get_world_name()
		var r: Dictionary = g.set_world_name(names[key])
		var got := g.get_world_name()
		var line := {"key": key, "typed": names[key], "ok": r.get("ok", false), "got": got, "unchanged": got == before}
		if line["ok"]:
			var d: Dictionary = g.timeline_open_document(got)
			line["doc"] = d.get("ok", false)
			var f := FileAccess.open(out.path_join("%s.md" % key), FileAccess.WRITE)
			f.store_string(String(d.get("text", "")))
			f.close()
			g.project_save_with_documents(out.path_join("n.ctl"), g.project_engine_built_documents())
			var h := WorldGen.new()
			line["reopened"] = h.project_open(out.path_join("n.ctl")).get("ok", false) and h.get_world_name() == got
		print("NAME ", JSON.stringify(line))
	quit(0)
