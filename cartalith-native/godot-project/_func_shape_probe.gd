extends Node

## **GT-func: the `#[func]` return-shape dump** (refactor R2-0 step G0-e2, `REFACTOR_PLAN.md` §2 and §3.1).
##
## What it protects: R2 moves most of `cartalith-godot`'s bodies into other crates (T4-T6) and deletes 14 unreferenced
## `#[func]`s (X1, Q-6). The shell reads what these functions return by key; a move that renames a key, drops one or
## changes a type breaks the shell silently while `cargo test` stays green (`MISTAKES.md`: `cargo test` cannot see a
## broken shell). This probe prints, for every side-effect-free `#[func]`, the TYPE and KEYS of what it returns --
## never the values -- once with no world and once with the G0-d populated world opened, one line per call. GT-func
## compares that output with its record (G0-k).
##
## Which functions: `_func_shape_list.txt` beside this file classifies **every** `#[func]` of `cartalith-godot`
## (`call` or `exclude`, with the reason). It was made by reading the source: every function that takes arguments or
## `&mut self` is excluded by rule (no fixed argument table at G0-e2), and every no-argument `&self`/static one was
## read and excluded when its body starts work, touches a file, the GPU driver, an LLM or an export, or clears state.
## Before any call the probe checks that list against `ClassDB` for each class: a registered method the list does not
## name, or a listed one `ClassDB` does not have, is a `FAIL` -- so a new `#[func]` cannot go unclassified.
##
## Shape rules (`_shape`): Dictionary with String keys -> `{key:shape,...}` sorted; a Dictionary keyed by data (non-
## String keys, or more than 40 keys) -> `Dictionary<keytype:valueshapes>`; Array -> `Array[<sorted unique element
## shapes>]`, `Array[]` when empty; Object -> its class; anything else -> its Variant type name. Depth is capped at 4.
## Lengths, numbers, strings and paths are never printed, so a timing or a count cannot make the line unstable.
##
## It must never: call an excluded function, save, write anywhere but `--out`, or treat a call that printed an error
## as a pass silently (Godot's own error line stays in the log beside the `CALL` line that preceded it).
##
## Run (windowed, in a project copy, scratch APPDATA, the window lock held by the runner):
##   Godot_v4.8-stable_win64_console.exe --path <project copy> --resolution 1600x900 _func_shape_probe.tscn -- \
##       --out <file> --world <abs path to cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl>
## Output: `<Class>.<name><TAB>noworld|world<TAB><shape>` lines in `--out` (and `CALL <Class>.<name>` lines in the log
## before each call, so a crash names its function). Exit: 0 held, 1 a check failed, 2 bad arguments.

## Classes whose `#[func]`s the list classifies (every `#[derive(GodotClass)]` in `cartalith-godot/src`).
const CLASSES := ["WorldGen", "WalkingSkeleton", "LlmBridge", "LlmModels", "LlmStream", "LodSweepMetrics",
	"GenerationProgress", "Trace"]
## The committed classification of every `#[func]` (`call`/`exclude` and why), read at start and checked against `ClassDB`.
const LIST := "res://_func_shape_list.txt"
## Dictionaries with more String keys than this are treated as keyed by data (a table), not as a record.
const MAX_RECORD_KEYS := 40
## How deep `_shape` descends before printing a bare `Dictionary`/`Array`: a judgement that keeps lines readable. It is
## reached in 3 lines of the R2-0 dump (keys `force_ladder` and `legend`), whose deeper keys go unchecked.
const MAX_DEPTH := 4

## Failed checks so far; the exit code is 1 when it is not zero.
var _fails := 0
## The `--out` file the shape lines go to (one per call); the log carries only the `CALL` lines and failures.
var _out: FileAccess

## Reads the arguments and the list, dumps every listed function with no world and then with the `--world` archive
## opened, and quits with 0 (held), 1 (a check failed) or 2 (bad arguments). Must never save or call an excluded function.
func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	var out_path := _arg(args, "--out")
	var world := _arg(args, "--world")
	if out_path == "" or world == "":
		print("usage: -- --out <file> --world <populated fixture>")
		get_tree().quit(2)
		return
	_out = FileAccess.open(out_path, FileAccess.WRITE)
	var calls := _read_list()
	if calls.is_empty():
		_fail("the classification list %s gave no function to call" % LIST)
	else:
		var g: WorldGen = WorldGen.new()
		_dump(g, calls, "noworld")
		var opened: Dictionary = g.project_open(world)
		if not bool(opened.get("ok", false)):
			_fail("project_open(%s): %s" % [world, opened.get("error", "")])
		else:
			_dump(g, calls, "world")
	_out.close()
	print("func_shape probe: ", "PASS" if _fails == 0 else "%d FAILURE(S)" % _fails)
	get_tree().quit(1 if _fails > 0 else 0)

## The value after `flag` in the user arguments, or `""` when absent.
func _arg(args: PackedStringArray, flag: String) -> String:
	var i := args.find(flag)
	return args[i + 1] if i >= 0 and i + 1 < args.size() else ""

## Prints and counts one failed check.
func _fail(what: String) -> void:
	print("FAIL: ", what)
	_fails += 1

## Reads `_func_shape_list.txt`, checks it against `ClassDB` class by class, and returns the `[class, name, static]`
## rows to call, in list order. Every disagreement with `ClassDB` is a FAIL line.
func _read_list() -> Array:
	var f := FileAccess.open(LIST, FileAccess.READ)
	if f == null:
		return []
	var listed := {}
	var calls := []
	while not f.eof_reached():
		var line := f.get_line()
		if line.begins_with("#") or line.strip_edges() == "":
			continue
		var c := line.split("\t")
		if c.size() < 6:
			_fail("malformed list line: " + line)
			continue
		listed["%s.%s" % [c[0], c[1]]] = true
		if c[4] == "call":
			calls.append([c[0], c[1], c[2] == "static"])
	for cls in CLASSES:
		if not ClassDB.class_exists(cls):
			_fail("ClassDB has no class %s (is the extension loaded?)" % cls)
			continue
		var registered := {}
		for m in ClassDB.class_get_method_list(cls, true):
			registered["%s.%s" % [cls, m["name"]]] = true
		for key in registered:
			if not listed.has(key):
				_fail("unclassified #[func]: " + key)
		for key in listed:
			if String(key).begins_with(cls + ".") and not registered.has(key):
				_fail("listed but not registered: " + key)
	return calls

## Calls every listed function on `g` (statics through `ClassDB`) and writes one shape line each.
func _dump(g: WorldGen, calls: Array, phase: String) -> void:
	for row in calls:
		var cls: String = row[0]
		var name: String = row[1]
		print("CALL %s.%s (%s)" % [cls, name, phase])
		var v: Variant
		if row[2]:
			v = ClassDB.class_call_static(cls, name)
		elif cls == "WorldGen":
			v = g.call(name)
		else:
			_fail("an instance call on %s.%s: only WorldGen instances are made" % [cls, name])
			continue
		_out.store_line("%s.%s\t%s\t%s" % [cls, name, phase, _shape(v, 0)])

## The shape of `v` by the rules in the header: types and keys, never values.
func _shape(v: Variant, depth: int) -> String:
	match typeof(v):
		TYPE_NIL:
			return "null"
		TYPE_OBJECT:
			return "null-object" if v == null else (v as Object).get_class()
		TYPE_DICTIONARY:
			var d: Dictionary = v
			if depth >= MAX_DEPTH:
				return "Dictionary"
			var keys := d.keys()
			var record := keys.size() <= MAX_RECORD_KEYS and keys.all(func(k): return typeof(k) == TYPE_STRING or typeof(k) == TYPE_STRING_NAME)
			if record:
				var names: Array = keys.map(func(k): return String(k))
				names.sort()
				var parts: Array = names.map(func(k): return "%s:%s" % [k, _shape(d[k], depth + 1)])
				return "{" + ",".join(PackedStringArray(parts)) + "}"
			var kt := {}
			var vt := {}
			for k in keys:
				kt[type_string(typeof(k))] = true
				vt[_shape(d[k], depth + 1)] = true
			return "Dictionary<%s:%s>" % [_union(kt), _union(vt)]
		TYPE_ARRAY:
			var a: Array = v
			if a.is_empty():
				return "Array[]"
			if depth >= MAX_DEPTH:
				return "Array"
			var el := {}
			for e in a:
				el[_shape(e, depth + 1)] = true
			return "Array[%s]" % _union(el)
		_:
			return type_string(typeof(v))

## The sorted keys of `set`, joined with `|`.
func _union(set: Dictionary) -> String:
	var k: Array = set.keys()
	k.sort()
	return "|".join(PackedStringArray(k))
