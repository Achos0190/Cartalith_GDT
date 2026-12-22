## FX-06 evidence (not a shipped probe): calls `WorldGen.export_print_sheet` with a wrong-typed `page`, `landscape` and
## `date`, and with a valid request, and prints each answer. `Variant::to` panics on a wrong type, so on the tree before
## FX-06 each wrong-typed call panics inside the `#[func]` (gdext 0.5.6 catches it, and the calling GDScript function is
## cut off: no `ANSWER` line). Must never write anywhere but the paths given on the command
## line. Usage: --headless --path <project copy> --script <this> -- <saved world .ctl> <existing .jpg> <out .pdf>
extends SceneTree

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var w: Object = ClassDB.instantiate("WorldGen")
	print("open ok=", w.project_open(a[0]).get("ok"))
	for c in [["page int", {"page": 4, "landscape": true, "date": "2026-12-21"}],
			["page null", {"page": null, "landscape": true, "date": "2026-12-21"}],
			["landscape string", {"page": "a4", "landscape": "yes", "date": "2026-12-21"}],
			["date int", {"page": "a4", "landscape": true, "date": 20261221}],
			["page absent", {"landscape": true}],
			["valid", {"page": "a4", "landscape": true, "date": "2026-12-21", "margin_px": 0}]]:
		_case(w, a, c[0], c[1])
	print("valid pdf sha256 ", FileAccess.get_sha256(a[2]))
	print("END still running")
	quit()

## One request. A function of its own, because a panic in the engine call ends the GDScript function that made it.
func _case(w: Object, a: PackedStringArray, what: String, opts: Dictionary) -> void:
	print("CALL ", what)
	var r: Variant = w.export_print_sheet(a[1], a[2], opts)
	if r is Dictionary and r.has("path"):
		r["path"] = "<out>"
	print("ANSWER ", what, " -> ", r)
