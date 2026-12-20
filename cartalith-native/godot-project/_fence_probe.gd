extends Node
## Preview draws a note's code and Chronos blocks by the crate's one fence rule (`cartalith_vault::chronos::fences`,
## through `vault_note_fences`), not by a rule of its own. Closes the `OUTSTANDING_WORK.md` row "Note editor draws
## Chronos fences by its own rule" (verifier 2026-12-20 on `3a86e83c`).
##
##   Godot_v4.8-stable_win64_console.exe --path . _fence_probe.tscn -- --vp 1600x1000 [--shots DIR] [--mutate KIND]
##   ... -- --vp 1080x2340 --force-touch --density 2.8125     (the phone leg)
##
## **Windowed**, under a scratch APPDATA, on a synthetic vault under `--root` (default C:/cw/fe_vault); the owner's vault
## is never read. Exit 0 = every check held, 1 = a check failed, 2 = could not run.
##
## Every note below is opened in the real vault window and drawn in Preview; the check reads the RichTextLabel's parsed
## text (what the frame shows) and a frame is saved per note for the eye. Each shape is one the verifier named, plus the
## owner's own block, which must draw exactly as before:
##   owner     plain ```chronos, lowercase                  -> a timeline of 2 entries (the control)
##   tilde     ~~~chronos                                   -> a timeline (was prose)
##   four      ````chronos holding an inner ``` line        -> ONE timeline of 2 entries, the ``` listed as a skipped line
##   info      ```chronos title=x                           -> a timeline (was drawn as code)
##   caps      ```Chronos                                   -> code, no timeline (the scan skips it)
##   callout   > [!note] then > ```chronos ... > ```        -> a timeline inside the callout (was prose)
##   example   ````md holding a ```chronos block            -> code showing the example, NO timeline
##   unclosed  ```chronos with no closer                    -> a timeline to the end of the note
##   code      ```rust ... ``` and ~~~ ... ~~~              -> code, indentation kept, no timeline
##   indent    ````chronos holding an INDENTED inner ``` line -> ONE timeline of 2 entries (verifier F1, 5603c363: the
##                                                             re-fence counted runs only at column 0, so the indented
##                                                             line closed it and the later event was dropped)
##   indtab    the same with a TAB before the inner ```       -> the same
##   bom       a BOM before the first-line fence            -> a timeline (drawn from `to_bbcode` directly, with the
##                                                             real hooks: the vault's read may drop the BOM itself)
## **The Write tab** colours fences by the same spans (`markdown_highlighter.gd` `fence_source`), so each note's line kinds
## (`N` normal, `M` front matter, `F` fence line, `C` inside a fence) are read from the editor's own highlighter and
## compared with a string written here by hand; the `example` note, where the old plain rule and the crate's differ, is
## also read with no hook (the labelled fallback), and the hook is counted: one crate call per text version.
## Each note also has a line of prose after the block (`tail-<name>`), which must still be drawn: a block that swallowed
## its tail, or left its closer on screen, fails.
##
## `--mutate KIND` damages the shell on purpose and the probe must go red (a probe that passes its mutant is a decoration):
##   nohook    the editor is given no fence hook (the old plain rule)
##   nochron   the editor has no chronos hook, so every block is drawn as code
##   hlhook    only the Write highlighter loses its fence hook (the old plain rule): the line-kind checks go red
## Python mutants on the scripts themselves (exact literal, occurs-once, restored): `markdown_editor.gd` re-fence run
## counted on the raw line (the F1 rule) and the highlighter's per-version cache removed (the hook is then called per
## line). Two more mutants edit `markdown_editor.gd` in a scratch copy (Python, exact literal, restored): `_fence_bbcode` ignoring
## `f["chronos"]`, and `skip_to` ending one line early (the closer drawn). The Rust rules are mutation-tested in
## `cartalith-vault` (`fence_spans_agree_with_parse_on_every_shape`).

const Ed := preload("res://shell/markdown_editor.gd")
const Highlighter := preload("res://shell/markdown_highlighter.gd")

var _vp: SubViewport
var app: Node
var _bridge
var vw
var ed
var _root := ""
var _shots := ""
var _touch := false
var _phone := false
var _mutate := ""
var _hook_wired := false
var _n := 0
var _fails: Array = []


func _ok(label: String, cond: bool, detail: String = "") -> void:
	_n += 1
	if cond:
		print("FENCE  ok  %s" % label)
	else:
		_fails.append(label)
		print("FENCE  !!  %s   %s" % [label, detail])


func _arg(name: String, dflt: String) -> String:
	var args := OS.get_cmdline_user_args()
	var i := args.find(name)
	if i >= 0 and i + 1 < args.size():
		return String(args[i + 1])
	return dflt


func _frames(n: int) -> void:
	for _i in n:
		await get_tree().process_frame


func _write(path: String, text: String) -> void:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_string(text)
	f.close()


func _finish() -> void:
	print("FENCE RESULT %d checks, %d failed%s" % [_n, _fails.size(), "" if _fails.is_empty() else " :: " + str(_fails)])
	get_tree().quit(0 if _fails.is_empty() else 1)


func _shot(name: String) -> void:
	if _shots == "":
		return
	DirAccess.make_dir_recursive_absolute(_shots)
	await _frames(4)
	_vp.get_texture().get_image().save_png(_shots + "/fence_%s_%s.png" % [("phone" if _phone else ("touch" if _touch else "desk")), name])


## Opens `Name.md` in the vault window, in Preview, and returns what Preview shows as plain text.
func _drawn(name: String) -> String:
	if _phone:
		vw._set_side(false)
	vw._link_back.clear()
	vw._enter_note(name + ".md")
	await _frames(6)
	ed = vw._editor
	if ed.mode() != "preview":
		ed.buttons["preview"].pressed.emit()
		await _frames(4)
	## The vault window gives every opened note a fresh editor with the hooks wired, so a mutant has to be applied to
	## each one after it opens, and Preview redrawn under it.
	_hook_wired = ed.fence_source.is_valid()
	if _mutate == "nohook":
		ed.fence_source = Callable()
	elif _mutate == "nochron":
		ed.chronos_source = Callable()
	elif _mutate == "hlhook":
		ed._hl.fence_source = Callable()
		ed._hl.invalidate()
	if _mutate != "":
		ed._render_preview()
	await _frames(6)
	return ed.preview.get_parsed_text()


## The Write highlighter's line kinds of the open note as one letter per line (`N` normal, `M` front matter,
## `F` fence line, `C` inside a fence), in the text editor's own line order.
func _kinds() -> String:
	var out := ""
	for i in ed.text_edit.get_line_count():
		out += "NMFC"[int(ed._hl.kind_at(i))]
	return out


## The colours the `TextEdit` serves for every line through its own highlighter (the cache the painter reads).
func _served(te: TextEdit) -> Array:
	var out := []
	for i in te.get_line_count():
		out.append(te.syntax_highlighter.get_line_syntax_highlighting(i))
	return out


## The same text read by a brand-new highlighter with the editor's hooks on a scratch `TextEdit`: no cache to be stale.
## (The dark palette, which the scratch APPDATA boots: ink is the brightest pixel, ground the darkest.)
## The brightest pixel of the drawn frame over the first columns of line `line` of `te`: what the screen shows for that
## line's ink (the cache can read fresh while the screen is stale, as it did: `drop_drawn_colours`). Windowed only.
func _ink(te: TextEdit, line: int) -> Color:
	await RenderingServer.frame_post_draw
	var img := _vp.get_texture().get_image()
	var r := te.get_rect_at_line_column(line, 0)
	var o: Vector2 = Vector2(vw.position) + (te.get_global_rect().position + Vector2(r.position)) * vw.content_scale_factor
	var best := Color.BLACK
	for x in range(int(o.x), int(o.x) + 30):
		for y in range(int(o.y), int(o.y) + int(r.size.y * vw.content_scale_factor)):
			var c := img.get_pixel(x, y)
			if c.r + c.g + c.b > best.r + best.g + best.b:
				best = c
	return best


func _fresh(te: TextEdit) -> Array:
	var scratch := TextEdit.new()
	add_child(scratch)
	scratch.text = te.text
	var h = Highlighter.new()
	h.fence_source = te.syntax_highlighter.fence_source
	h.link_source = te.syntax_highlighter.link_source
	h.match_source = te.syntax_highlighter.match_source
	scratch.syntax_highlighter = h
	var out := _served(scratch)
	scratch.queue_free()
	return out


func _ready() -> void:
	var known := ["--vp", "--touch", "--shots", "--force-touch", "--density", "--mutate", "--root"]
	for a in OS.get_cmdline_user_args():
		var s := String(a)
		if s.begins_with("--") and not (s in known):
			print("FENCE ABORT unknown flag %s" % s)
			get_tree().quit(2)
			return
	if DisplayServer.get_name() == "headless":
		print("FENCE REFUSED: run windowed")
		get_tree().quit(2)
		return
	var wd := Timer.new()
	wd.wait_time = 240.0
	wd.one_shot = true
	add_child(wd)
	wd.timeout.connect(func():
		print("FENCE WATCHDOG TIMEOUT")
		get_tree().quit(3))
	wd.start()
	var parts: PackedStringArray = _arg("--vp", "1600x1000").split("x")
	_shots = _arg("--shots", "")
	var mutate := _arg("--mutate", "")
	_mutate = mutate
	_touch = "--touch" in OS.get_cmdline_user_args() or "--force-touch" in OS.get_cmdline_user_args()
	_root = _arg("--root", "C:/cw/fe_vault") + "/" + ("phone" if _touch else "desk")
	if FileAccess.file_exists(VaultStore.PATH):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(VaultStore.PATH))
	_vp = SubViewport.new()
	_vp.size = Vector2i(int(parts[0]), int(parts[1]))
	_vp.transparent_bg = false
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.4).timeout
	if app.get("open_project_dialog") != null:
		app.open_project_dialog.hide()
	await _frames(4)
	_vp.notification(Node.NOTIFICATION_VP_MOUSE_ENTER)
	_bridge = app.bridge

	# == The synthetic vault ====================================================
	var ev := "- [100] Founding | the first stone\n- [250] Siege\n"
	var notes := {
		"owner": "# Owner\n\n```chronos\n" + ev + "```\n\ntail-owner\n",
		"tilde": "# Tilde\n\n~~~chronos\n" + ev + "~~~\n\ntail-tilde\n",
		"four": "# Four\n\n````chronos\n- [100] Founding\n```\n- [250] Siege\n````\n\ntail-four\n",
		"info": "# Info\n\n```chronos title=x\n" + ev + "```\n\ntail-info\n",
		"caps": "# Caps\n\n```Chronos\n" + ev + "```\n\ntail-caps\n",
		"callout": "# Callout\n\n> [!note] History\n> ```chronos\n> - [100] Founding\n> - [250] Siege\n> ```\n\ntail-callout\n",
		"example": "# Example\n\n````md\n```chronos\n- [100] Founding\n- [250] Siege\n```\n````\n\ntail-example\n",
		"unclosed": "# Unclosed\n\n```chronos\n" + ev,
		"indent": "# Indent\n\n````chronos\n- [100] A\n  ```\n- [250] B\n````\n\ntail-indent\n",
		"indtab": "# Indtab\n\n````chronos\n- [100] A\n\t```\n- [250] B\n````\n\ntail-indtab\n",
		## Front matter (verifier 2026-12-20 on `0a25ca17`): a `...` closer, a closer with trailing whitespace, and the
		## note whose closing `---` the Write-cache check below deletes and retypes.
		"dots": "---\na: 1\n...\n# Dots\n\ntail-dots\n",
		"trail": "---  \na: 1\n---\t\n# Trail\n\ntail-trail\n",
		"fmcache": "---\na: 1\nb: 2\n---\n# Fm\n\ntail-fm\n",
		"code": "# Code\n\n```rust\nfn main() {\n    let x = 1;\n}\n```\n\n~~~\ntilde code line\n~~~\n\ntail-code\n",
	}
	for k in notes:
		_write(_root + "/" + String(k).capitalize() + ".md", notes[k])
	var conn: Dictionary = _bridge.vault_connect(_root, "Fences")
	_ok("CONTROL: the synthetic vault binds", bool(conn.get("ok", false)), str(conn))
	app.open_vault_browse()
	await _frames(4)
	vw = app.vault_window
	await _drawn("Owner")
	_phone = ed._phone
	_ok("CONTROL: the crate's fence hook is wired into the editor the vault window builds", _hook_wired)
	print("FENCE info: viewport %s, phone=%s, touch=%s, mutate=%s" % [_vp.size, _phone, _touch, mutate])

	# == the notes ==============================================================
	var t := await _drawn("Owner")
	await _shot("owner")
	_ok("owner: a plain lowercase block draws a timeline of 2 entries, exactly as before", t.contains("Timeline") and t.contains("2 entries") and t.contains("Founding") and t.contains("Siege"), t)
	_ok("owner: the block's fences are not on screen and the tail is", not t.contains("```") and t.contains("tail-owner"), t)

	t = await _drawn("Tilde")
	await _shot("tilde")
	_ok("tilde: ~~~chronos draws a timeline of 2 entries", t.contains("Timeline") and t.contains("2 entries"), t)
	_ok("tilde: no ~~~ on screen, tail drawn", not t.contains("~~~") and t.contains("tail-tilde"), t)

	t = await _drawn("Four")
	await _shot("four")
	_ok("four: a 4-backtick block with an inner ``` line is ONE timeline of 2 entries", t.contains("2 entries") and t.count("Timeline") == 1, t)
	_ok("four: the inner ``` is listed as a line the block could not read, no ```` on screen, tail drawn",
		t.contains("````") == false and t.contains("tail-four"), t)

	t = await _drawn("Indent")
	await _shot("indent")
	_ok("indent: an indented inner ``` does not close the 4-backtick block: ONE timeline of 2 entries (F1)", t.contains("2 entries") and t.count("Timeline") == 1, t)
	_ok("indent: the later event B is drawn and the tail is", t.contains("B") and t.contains("tail-indent"), t)
	t = await _drawn("Indtab")
	_ok("indtab: a TAB-indented inner ``` the same: ONE timeline of 2 entries", t.contains("2 entries") and t.count("Timeline") == 1 and t.contains("tail-indtab"), t)

	t = await _drawn("Info")
	await _shot("info")
	_ok("info: ```chronos title=x draws a timeline of 2 entries (not code)", t.contains("Timeline") and t.contains("2 entries") and not t.contains("title=x"), t)
	_ok("info: tail drawn", t.contains("tail-info"), t)

	t = await _drawn("Caps")
	await _shot("caps")
	_ok("caps: ```Chronos is code, no timeline (the scan skips it)", not t.contains("Timeline") and t.contains("Founding") and t.contains("tail-caps"), t)

	t = await _drawn("Callout")
	await _shot("callout")
	_ok("callout: a ```chronos block inside a callout draws a timeline of 2 entries", t.contains("Timeline") and t.contains("2 entries") and t.contains("History"), t)
	_ok("callout: no fence marker on screen, tail drawn", not t.contains("```") and t.contains("tail-callout"), t)

	t = await _drawn("Example")
	await _shot("example")
	_ok("example: a ```chronos inside a ````md example is the example's text, NOT a timeline", not t.contains("Timeline") and t.contains("```chronos") and t.contains("Founding"), t)
	_ok("example: tail drawn", t.contains("tail-example"), t)

	t = await _drawn("Unclosed")
	await _shot("unclosed")
	_ok("unclosed: a block with no closer runs to the end of the note and draws a timeline of 2 entries", t.contains("Timeline") and t.contains("2 entries"), t)

	t = await _drawn("Code")
	await _shot("code")
	_ok("code: ```rust and ~~~ blocks are code (indent kept), no timeline", not t.contains("Timeline") and t.contains("    let x = 1;") and t.contains("tilde code line") and not t.contains("~~~") and not t.contains("```"), t)
	_ok("code: tail drawn", t.contains("tail-code"), t)

	# == Write: the highlighter's line kinds are the crate's spans ======================
	## Each string is written by hand from the note's lines (see each note above), not read out of the code.
	await _drawn("Owner")
	_ok("write owner: a plain block colours as it always did", _kinds() == "NNFCCFNNN", _kinds())
	await _drawn("Tilde")
	_ok("write tilde: ~~~chronos is a block", _kinds() == "NNFCCFNNN", _kinds())
	await _drawn("Four")
	_ok("write four: the inner ``` is code inside the 4-backtick block", _kinds() == "NNFCCCFNNN", _kinds())
	await _drawn("Indent")
	_ok("write indent: the indented inner ``` is code inside the block", _kinds() == "NNFCCCFNNN", _kinds())
	await _drawn("Callout")
	_ok("write callout: a block behind > markers is a block (the plain rule saw none)", _kinds() == "NNNFCCFNNN", _kinds())
	await _drawn("Unclosed")
	_ok("write unclosed: an unclosed block covers its content lines and no more", _kinds() == "NNFCCN", _kinds())
	await _drawn("Example")
	var ex := _kinds()
	_ok("write example: the ``` lines inside a ````md example are code, as Preview draws them", ex == "NNFCCCCFNNN", ex)
	## The fallback: with no hook the labelled plain rule is what colours, and it is what this note used to get.
	var ex_lines := PackedStringArray(ed.text_edit.text.split("\n"))
	var plain_kinds := ""
	for k in Highlighter.line_kinds(ex_lines):
		plain_kinds += "NMFC"[int(k)]
	_ok("write fallback: with no hook the plain rule reads the example as it always did (the labelled fallback)", plain_kinds == "NNFFNNFFNNN", plain_kinds)
	## One crate call per text version, not per painted line.
	if _mutate == "":
		var calls := [0]
		var real: Callable = ed.fence_source
		ed.fence_source = func(tx: String) -> Variant:
			calls[0] += 1
			return real.call(tx)
		for rep_i in 3:
			for i in ed.text_edit.get_line_count():
				ed._hl.kind_at(i)
				ed._hl._get_line_syntax_highlighting(i)
		_ok("write cache: painting every line three times asks the crate once", calls[0] == 1, str(calls[0]))
		ed.text_edit.insert_text("x", 9, 0)
		await _frames(2)
		for i in ed.text_edit.get_line_count():
			ed._hl.kind_at(i)
		_ok("write cache: one edit asks it once more", calls[0] == 2, str(calls[0]))
		ed.fence_source = real

	# == Front matter: Write and Preview read ONE rule (verifier 2026-12-20, follow-up 2) =====
	## Pure: literals written by hand (the rule is `Highlighter.body_start`, source in its doc comment).
	var sf := Ed.strip_frontmatter
	_ok("fm rule: a --- closer", sf.call("---\na: 1\n---\n# H\n") == "# H\n")
	_ok("fm rule: a ... closer (the crate's `frontmatter_end` accepts it; Preview used to keep the block)", sf.call("---\na: 1\n...\n# H\n") == "# H\n")
	_ok("fm rule: trailing whitespace and CR on the delimiters", sf.call("---  \r\na: 1\r\n---\t\r\n# H\r\n") == "# H\r\n")
	_ok("fm rule: a LEADING-space --- is not a closer (Preview used to strip both sides)", sf.call("---\na: 1\n  ---\n# H\n") == "---\na: 1\n  ---\n# H\n")
	_ok("fm rule: a leading-space opener is not front matter", sf.call("  ---\na: 1\n---\n# H\n") == "  ---\na: 1\n---\n# H\n")
	_ok("fm rule: an unclosed opener is no front matter", sf.call("---\na: 1\n# H\n") == "---\na: 1\n# H\n")
	_ok("fm rule: the vault window's excerpt reader is the same function", vw._strip_frontmatter("---\na: 1\n...\n# H\n") == "# H\n")
	## Non-ASCII and control trailing characters on a delimiter (verifier 2026-12-20 on `cd0d7d05`): Write/Preview must read
	## `---` + c exactly as the crate's `frontmatter_end` (`str::trim_end`, Unicode White_Space) does. Compared LIVE with the
	## crate through the host's `word_counter` (`vault_word_count`, frontmatter excluded): the body below has 3 words, and
	## if the crate took the block for front matter it counts 3, else 5 (alpha, beta and the body). The literals in
	## `crate_fm` are what that count gave when this was written (NBSP, NEL, U+3000 and U+2003 are White_Space; U+0001 and
	## U+200B are not), kept so a probe run without a live counter still checks a rule, not nothing.
	var crate_fm := {0xA0: true, 0x85: true, 0x3000: true, 0x2003: true, 0x01: false, 0x200B: false}
	_ok("fm rule: the host's live crate counter is wired (else the live half below would pass vacuously)", ed != null and ed.word_counter.is_valid())
	for cp in crate_fm:
		var c := String.chr(cp)
		for where in ["opener", "closer"]:
			var doc: String = ("---" + c + "\nalpha beta\n---\ngamma delta epsilon") if where == "opener" else ("---\nalpha beta\n---" + c + "\ngamma delta epsilon")
			var mine: bool = sf.call(doc) == "gamma delta epsilon"
			var tag := "fm rule: U+%04X on the %s" % [cp, where]
			_ok(tag + " is read as the crate's literal says (%s)" % crate_fm[cp], mine == crate_fm[cp], sf.call(doc))
			if ed != null and ed.word_counter.is_valid():
				var live: bool = int(ed.word_counter.call(doc)) == 3
				_ok(tag + " is read as the live crate reads it", mine == live, "live front matter=%s" % live)
	## In the real editor: Write's line kinds and Preview's text agree on both notes.
	await _drawn("Dots")
	## Preview draws the front matter as ONE dim `[code]` block holding the block as written (`to_bbcode`), so a closer
	## Preview did not know (`...`) left `---` drawn as a rule and `a: 1` as prose.
	var bb_dots: String = Ed.to_bbcode(ed.text_edit.text, "", "", Callable(), ed._render_hooks())
	_ok("fm dots: Preview draws the block, through the ... closer, as one dim code block", bb_dots.contains("[code]---\na: 1\n...[/code]") and bb_dots.contains("tail-dots"), bb_dots)
	_ok("fm dots: Write reads it as front matter to the ... line", _kinds() == "MMMNNNN", _kinds())
	await _drawn("Trail")
	var bb_trail: String = Ed.to_bbcode(ed.text_edit.text, "", "", Callable(), ed._render_hooks())
	_ok("fm trail: Preview draws the block as one dim code block", bb_trail.contains("[code]---  \na: 1\n---[/code]") and bb_trail.contains("tail-trail"), bb_trail)
	_ok("fm trail: Write reads it as front matter", _kinds() == "MMMNNNN", _kinds())

	# == Write: colours above an edit that moves the front matter (follow-up 1) ==============
	## The TextEdit drops cached colours from one line above the edited line DOWN only (measured on 4.8: an edit at
	## line 2 recomputes lines 1.. and keeps line 0). Delete the closing --- (line index 3) and `a: 1` (index 1, two above
	## the edit) stops being front matter; retype it and it is front matter again. The colours the TextEdit serves for
	## EVERY line must equal a fresh highlighter's over the same text, after each step.
	await _drawn("Fmcache")
	ed.set_mode("write")
	await _frames(3)
	var te: TextEdit = ed.text_edit
	var primed := _served(te) # fills the TextEdit's colour cache for every line, as painting would
	_ok("fm cache CONTROL: before any edit the served colours equal a fresh highlighter's", str(primed) == str(_fresh(te)), str(primed))
	await _frames(3) # drawn once, so the TextEdit holds its own copy of every line's colours too
	var ink1_pre: Color = await _ink(te, 1)
	var ink2_pre: Color = await _ink(te, 2)
	_ok("fm cache CONTROL: drawn, lines 1 and 2 (both front matter) show the same ink, the front-matter role's", absf(ink1_pre.r - ink2_pre.r) < 0.06 and absf(ink1_pre.r - ed._hl.color_of(Highlighter.FRONT).r) < 0.06, "%s %s" % [ink1_pre, ink2_pre])
	te.grab_focus()
	te.set_caret_line(3)
	te.set_caret_column(3)
	for _i in 3:
		te.backspace()
	await _frames(3)
	_ok("fm cache CONTROL: the edit happened and removed the closer", te.get_line(3) == "" and te.get_line_count() == 8, te.text)
	var after_del := _served(te)
	var fresh_del := _fresh(te)
	_ok("fm cache CONTROL: the edit moved line 1's colour (so the check below can fail)", str(fresh_del[1]) != str(primed[1]), str(primed[1]))
	var bad := []
	for i in te.get_line_count():
		if str(after_del[i]) != str(fresh_del[i]):
			bad.append(i)
	_ok("fm cache: after deleting the closing ---, every line's served colour equals a fresh highlighter's", bad.is_empty(), "stale lines %s" % [bad])
	## The drawn frame, which is what the owner sees: line 1 is two lines above the edit (the TextEdit re-asks from line 2),
	## line 2 is redrawn by the engine, so after the edit they must show the same ink, now the body's, not the dim one.
	var ink1_del: Color = await _ink(te, 1)
	var ink2_del: Color = await _ink(te, 2)
	_ok("fm cache CONTROL: the edit changed line 2's drawn ink (dim to body)", absf(ink2_del.r - ink2_pre.r) > 0.1, "%s -> %s" % [ink2_pre, ink2_del])
	_ok("fm cache: after deleting the closing ---, line 1 is DRAWN in the same ink as line 2 (the screen, not the cache)", absf(ink1_del.r - ink2_del.r) < 0.06, "line 1 %s line 2 %s" % [ink1_del, ink2_del])
	te.set_caret_line(3)
	te.set_caret_column(0)
	te.insert_text_at_caret("---")
	await _frames(3)
	var after_ret := _served(te)
	var fresh_ret := _fresh(te)
	bad = []
	for i in te.get_line_count():
		if str(after_ret[i]) != str(fresh_ret[i]):
			bad.append(i)
	_ok("fm cache: after retyping it, every line's served colour equals a fresh highlighter's", bad.is_empty(), "stale lines %s" % [bad])
	_ok("fm cache: and line 1 is front matter colour again", str(after_ret[1]) == str(primed[1]), str(after_ret[1]))
	var ink1_ret: Color = await _ink(te, 1)
	var ink2_ret: Color = await _ink(te, 2)
	_ok("fm cache: after retyping it, line 1 is DRAWN dim again, as line 2 is", absf(ink1_ret.r - ink2_ret.r) < 0.06 and absf(ink1_ret.r - ink1_pre.r) < 0.06, "line 1 %s line 2 %s, before %s" % [ink1_ret, ink2_ret, ink1_pre])
	await _shot("fmcache_write")

	# == BOM: the vault's read may drop it, so draw the text directly with the real hooks ==
	var bom := "\ufeff```chronos\n" + ev + "```\n\ntail-bom\n"
	var hooks := {"chronos": ed.chronos_source, "fences": ed.fence_source}
	if mutate == "nohook":
		hooks.erase("fences")
	if mutate == "nochron":
		hooks.erase("chronos")
	var bb := Ed.to_bbcode(bom, "", "", Callable(), hooks)
	_ok("bom: a BOM before the first-line fence still draws a timeline of 2 entries", bb.contains("Timeline") and bb.contains("2 entries") and bb.contains("tail-bom"), bb)

	_finish()
