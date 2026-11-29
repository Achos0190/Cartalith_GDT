extends SceneTree
## Glyph-coverage guard: fails if any user-visible string in the shell uses a codepoint that would draw as nothing (or tofu)
## on Android. HEADLESS-SAFE, no window, no framebuffer, no engine DLL:
##   godot --headless --path <godot-project> --script res://_glyphcover_probe.gd      (exit 0 held, 1 a glyph is uncovered)
##   add `-- --self-test` to prove the guard bites: it injects U+FF0B into the scan and must then exit 1.
##
## WHY (owner, 2026-11-29: "the tablet quick bar's + does not show on Android"): `quick_bar.gd` built its chip from U+FF0B
## FULLWIDTH PLUS. None of the bundled faces carry it and no non-CJK Android system font does either, so on Android the chip
## drew empty; Windows hid it by falling back to Segoe UI Symbol. A frame taken on Windows cannot show that, a cmap can.
##
## THE RULE, per non-ASCII codepoint found in a string literal of `shell/**/*.gd` or a root `*.gd` that is not a `_probe`:
##   1. carried by BOTH bundled text faces (`FiraSans-Regular` = the theme's default font, `IBMPlexMono-Regular` = every
##      `DccTheme.mono()` label/chip) -> fine whichever face the string lands in; or
##   2. listed in `SYSTEM_FALLBACK_OK` -> carried by only one face (or none) but present in a NON-CJK Android system font, so
##      Godot's Android font fallback reaches it. That list is MEASURED, not recalled: `/system/fonts` and `/product/fonts` of the
##      OnePlus 6T (A6013, LineageOS, Android 15) were pulled with adb on 2026-11-29 and every cmap read
##      (`cartalith-native/tools/font_coverage.py`). Noto Sans CJK is excluded on purpose: it carries U+FF0B, yet the same 6T drew
##      that codepoint as tofu, because Godot's Android fallback does not reach it (`dcc_theme.gd`, `mono()`'s comment).
##      An entry is added ONLY after `font_coverage.py` run against the target device's fonts reports it present.
## Anything else is a failure naming the codepoint, the file and line.
##
## What this does NOT see: a string built at run time from a codepoint (`char(0x25B8)`), text in a `.tscn`, and which face a
## given label really uses. Rule 1 asks for both faces, so the last gap costs nothing but leniency on rule 2.
## `print`/`push_*` lines are skipped (a log is not user-visible).

## Codepoints missing from at least one bundled face, present in a non-CJK font of the 6T (see the header).
## The U+202F narrow no-break space is appended as an escape because an editor may eat it from the literal.
const SYSTEM_FALLBACK_OK := "ΔΣβκσ↩↶↷↺⇧⇪≡⋮⋯⌀⌂⌃⌄⌈⌉⌖⌗⌥⌧⌫⏸ⓘ─━┃├┤▎▢▤▦▪▬▭▮▲▴▶▸▼▾◀◂◆◇◉○◍●◐◷◼★☆☐☑☰⚙⚠⚡⛔✋✎✓✔✕✖✦❝➔⟳⧉⬣📌🔒 "
## The measurement came from this many distinct codepoints; a shrinking list means the allowlist was edited, not re-measured.
const SYSTEM_FALLBACK_COUNT := 81
## Positive control: this many uses of non-ASCII in string literals exist today; a scan that finds few has lost its way
## (a silent-empty golden is this project's recurring mistake). Deliberately low: it only has to catch "found nothing".
const MIN_NONASCII_USES := 1000

func _init() -> void:
	var self_test := OS.get_cmdline_user_args().has("--self-test")
	var sans := FontFile.new()
	var mono := FontFile.new()
	## Raw load of the .ttf bytes: no `.import` is needed (a fresh worktree has none; `MISTAKES.md`).
	if sans.load_dynamic_font("res://fonts/FiraSans-Regular.ttf") != OK or mono.load_dynamic_font("res://fonts/IBMPlexMono-Regular.ttf") != OK:
		printerr("glyphcover: cannot load the bundled faces")
		quit(2)
		return
	## `has_char` on a FontFile asks that file's cmap alone; system fonts only join in at draw time.
	var files: Array[String] = []
	_collect("res://shell", files)
	var d := DirAccess.open("res://")
	for f in d.get_files():
		if f.ends_with(".gd") and not f.begins_with("_"):
			files.append("res://" + f)
	var uses := 0
	var bad := {}   ## codepoint -> "file:line" of first use
	var found := {} ## every non-ASCII codepoint seen
	for path in files:
		for hit in _strings(FileAccess.get_file_as_string(path)):
			for ch in hit[1]:
				var cp: int = ch.unicode_at(0)
				if cp < 0x80:
					continue
				uses += 1
				found[cp] = true
				if not _covered(cp, sans, mono) and not bad.has(cp):
					bad[cp] = "%s:%d" % [path.trim_prefix("res://"), hit[0]]
	if self_test:
		## The mutant, in-process: the string the bug shipped.
		var cp: int = 0xFF0B
		if not _covered(cp, sans, mono):
			bad[cp] = "self-test injection"
	var fails := 0
	if SYSTEM_FALLBACK_OK.length() != SYSTEM_FALLBACK_COUNT:
		print("FAIL  SYSTEM_FALLBACK_OK has %d codepoints, the measurement had %d" % [SYSTEM_FALLBACK_OK.length(), SYSTEM_FALLBACK_COUNT])
		fails += 1
	if uses < MIN_NONASCII_USES or not found.has(0x25B8):
		print("FAIL  the scan looks empty: %d non-ASCII uses over %d files, U+25B8 seen: %s" % [uses, files.size(), str(found.has(0x25B8))])
		fails += 1
	var keys := bad.keys()
	keys.sort()
	for cp: int in keys:
		print("FAIL  U+%04X %s  no bundled face carries it and no non-CJK Android font was measured with it -- first used at %s" % [cp, char(cp), bad[cp]])
		fails += 1
	print("glyphcover: %d files, %d non-ASCII uses, %d distinct codepoints, %d uncovered" % [files.size(), uses, found.size(), bad.size()])
	print("RESULT: %s" % ("PASS" if fails == 0 else "FAIL"))
	quit(0 if fails == 0 else 1)


func _covered(cp: int, sans: FontFile, mono: FontFile) -> bool:
	return (sans.has_char(cp) and mono.has_char(cp)) or SYSTEM_FALLBACK_OK.contains(char(cp))


func _collect(dir: String, out: Array[String]) -> void:
	var d := DirAccess.open(dir)
	for f in d.get_files():
		if f.ends_with(".gd"):
			out.append(dir + "/" + f)
	for sub in d.get_directories():
		_collect(dir + "/" + sub, out)


## Every string literal of `src` outside comments, as [line, text]. Handles "..", '..', """..""" and \uXXXX / \UXXXXXX.
## Skips whole lines that start a print/push call.
func _strings(src: String) -> Array:
	var out := []
	var i := 0
	var n := src.length()
	var line := 1
	var skip_line := false
	var at_line_start := true
	while i < n:
		var c := src[i]
		if c == "\n":
			line += 1
			i += 1
			skip_line = false
			at_line_start = true
			continue
		if at_line_start and c != "\t" and c != " ":
			at_line_start = false
			var rest := src.substr(i, 14)
			skip_line = rest.begins_with("print(") or rest.begins_with("printerr(") or rest.begins_with("push_error(") or rest.begins_with("push_warning(")
		if c == "#":
			while i < n and src[i] != "\n":
				i += 1
			continue
		if c == "\"" or c == "'":
			var q := c
			var tri := src.substr(i, 3) == c.repeat(3)
			if tri:
				q = c.repeat(3)
			var j := i + q.length()
			var buf := ""
			var start := line
			while j < n:
				var e := src[j]
				if e == "\\" and j + 1 < n:
					var k := src[j + 1]
					if k == "u" and src.substr(j + 2, 4).is_valid_hex_number():
						buf += char(src.substr(j + 2, 4).hex_to_int())
						j += 6
						continue
					if k == "U" and src.substr(j + 2, 6).is_valid_hex_number():
						buf += char(src.substr(j + 2, 6).hex_to_int())
						j += 8
						continue
					buf += " " if (k == "n" or k == "t") else k
					j += 2
					continue
				if src.substr(j, q.length()) == q:
					break
				if e == "\n":
					line += 1
					if not tri:
						break
				buf += e
				j += 1
			if not skip_line:
				out.append([start, buf])
			i = j + q.length()
			continue
		i += 1
	return out
