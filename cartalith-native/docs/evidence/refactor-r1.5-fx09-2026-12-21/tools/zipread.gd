extends SceneTree
## FX-09a: reads every non-Zstandard member of the archives given (`-- <file>...`) with Godot's own ZIPReader, the reader the shell uses.
## Prints name, length and md5 per archive member; a member it lists but cannot read prints EMPTY. Writes nothing.
func _init() -> void:
	for p in OS.get_cmdline_user_args():
		var z := ZIPReader.new()
		var e := z.open(p)
		print("ARCHIVE ", p.get_file(), " open=", e, " files=", z.get_files().size() if e == OK else -1)
		if e != OK: continue
		for f in z.get_files():
			if f.begins_with("rasters/") or f.begins_with("history/"): continue
			var b := z.read_file(f)
			var h := HashingContext.new(); h.start(HashingContext.HASH_MD5)
			if b.size() > 0: h.update(b)
			print("  ", f, " ", b.size() if b.size() > 0 else "EMPTY", " ", h.finish().hex_encode())
		z.close()
	quit(0)
