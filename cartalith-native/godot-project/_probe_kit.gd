extends RefCounted
## Helpers the GUI probes share (`REFACTOR_PLAN.md` FX-12, 2026-12-21). Preload it (`const Kit := preload("res://_probe_kit.gd")`)
## and call its static functions; it holds no state. Two jobs, each of which had gone wrong in a probe's own copy:
##   * `strip_zip_entries`: copy a project archive without some of its entries, every other byte untouched;
##   * `unsettled` / `settle`: wait until the shell has stopped changing the picture, so a frame does not depend on when it was taken.
## It must never write a setting, press a control or judge a result: a caller turns what it returns into its own check line.

## The native OS windows. Godot 4.8 on Windows lists `INVALID_WINDOW_ID` (-1) beside the main window from boot, with no
## window of the app open (an empty project does too), so the raw list is one long; a probe counts and walks real ids only.
static func native_windows() -> Array:
	return Array(DisplayServer.get_window_list()).filter(func(id: int) -> bool: return id != DisplayServer.INVALID_WINDOW_ID)


## How many frames in a row `unsettled` must stay silent before `settle` believes it: a labelled judgement. More than one because a
## camera change queues its tiles a frame or two later, so one quiet frame can be the gap before the work starts.
const CALM_FRAMES := 5


## Copy `src` to `dst` without every entry whose name starts with `prefix`;
## returns how many entries were dropped (-1 if the archive cannot be parsed).
## Copies each kept entry's bytes RAW, local header and data untouched: a format-3
## project stores its rasters as Zstandard (method 93), which Godot's `ZIPReader`
## cannot decode (`SAVEFILE_COMPAT.md` section 3.3), so the earlier read-and-repack
## wrote every other raster back as nothing and no stripped project could open
## (29 of 54 checks, 2026-11-23). No ZIP64, no data descriptors: the app writes neither.
static func strip_zip_entries(src: String, dst: String, prefix: String) -> int:
	var b := FileAccess.get_file_as_bytes(src)
	var n := b.size()
	var eocd := -1
	for i in range(n - 22, maxi(n - 70000, -1), -1):
		if b.decode_u32(i) == 0x06054b50:
			eocd = i
			break
	if eocd < 0:
		return -1
	var count := b.decode_u16(eocd + 10)
	var pos := b.decode_u32(eocd + 16)
	var body := PackedByteArray()
	var cd := PackedByteArray()
	var kept := 0
	var dropped := 0
	for _e in count:
		if b.decode_u32(pos) != 0x02014b50:
			return -1
		var nlen := b.decode_u16(pos + 28)
		var rec := 46 + nlen + b.decode_u16(pos + 30) + b.decode_u16(pos + 32)
		var name := b.slice(pos + 46, pos + 46 + nlen).get_string_from_utf8()
		if name.begins_with(prefix):
			dropped += 1
		else:
			var off := b.decode_u32(pos + 42)
			var lh := 30 + b.decode_u16(off + 26) + b.decode_u16(off + 28)
			var entry := b.slice(pos, pos + rec)
			entry.encode_u32(42, body.size())
			cd.append_array(entry)
			body.append_array(b.slice(off, off + lh + b.decode_u32(pos + 20)))
			kept += 1
		pos += rec
	var end := PackedByteArray()
	end.resize(22)
	end.encode_u32(0, 0x06054b50)
	end.encode_u16(8, kept)
	end.encode_u16(10, kept)
	end.encode_u32(12, cd.size())
	end.encode_u32(16, body.size())
	var f := FileAccess.open(dst, FileAccess.WRITE)
	if f == null:
		return -1
	f.store_buffer(body)
	f.store_buffer(cd)
	f.store_buffer(end)
	f.close()
	return dropped


## Why a frame taken now would differ from one taken a little later, or "" when nothing on screen is still arriving. `app` is the
## running shell (`shell/app.gd`). Four sources, three measured by the FX-12 triage (README rows f3, f7, g3) and the overlay's found
## while repairing them:
##   * the busy overlay: visible while it blocks and through its closing fade (`busy_overlay.gd`, `FINISH_S`), a dark scrim whose
##     alpha depends on the frame;
##   * the map's tile pyramid: chunks wanted and not yet drawn (`viewport_host.gd::lod_pending`, public for exactly this);
##   * the overlay's marker, name and line layers: a zoom rebuilds them in the background while the old ones stay on screen
##     (`map_overlay.gd::pending_builds`). `declutter` desktop's `circles_fit` differed by 16 833 px between two runs until this was
##     waited for;
##   * a phone toast or coach tip (`dcc_shell.gd::_show_phone_toast`: a child of `_phone_root` at `z_index` 50), which fades in and
##     out over the map. Desktop and tablet have no `_phone_root`, so this source is silent there.
static func unsettled(app: Node) -> String:
	if app.busy_overlay != null and app.busy_overlay.visible:
		return "the busy overlay is still visible"
	var pending: int = app.viewport.lod_pending()
	if pending > 0:
		return "%d map tiles are pending" % pending
	var builds: int = app.viewport.overlay.pending_builds()
	if builds > 0:
		return "%d overlay layers are being rebuilt" % builds
	if app._phone_root != null:
		for c in app._phone_root.get_children():
			if c is PanelContainer and c.z_index == 50 and c.visible and not c.is_queued_for_deletion():
				return "a phone toast is on screen"
	return ""


## Waits until `unsettled(app)` has been "" for `CALM_FRAMES` frames in a row. Returns "" then, or the reason it still was not
## after `bound_ms` of wall clock. The caller MUST print a FAIL for a non-empty answer: a wait that times out in silence hands the
## next check a picture that is still changing (`MISTAKES.md`, "write a wait in a probe that can time out"). A `bound_ms` of 0
## returns the state as it is, which is the mutant that shows a wait is needed.
static func settle(app: Node, bound_ms: int) -> String:
	var t0 := Time.get_ticks_msec()
	var calm := 0
	while calm < CALM_FRAMES:
		var why := unsettled(app)
		if why == "":
			calm += 1
		elif Time.get_ticks_msec() - t0 >= bound_ms:
			return why
		else:
			calm = 0
		await app.get_tree().process_frame
	return ""
