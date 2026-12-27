extends RefCounted
class_name DccSettings

## Persisted, user-configurable shell state: the four storage roots
## (`DCC_SHELL_SPEC.md` §2.1's "Storage locations" / "Change locations…") and
## the recent-projects list (§2.1's "Recent worlds" submenu, "last 10
## projects").
##
## Backed by one `ConfigFile` at `user://cartalith_settings.cfg` -- the
## simplest persistence Godot offers, and the first thing in this shell that
## writes to `user://` (grepped for `ConfigFile`/`user://` across
## `godot-project/shell/` before adding this; nothing existed).
##
## Root defaults come from `OS.get_user_data_dir()`, not §2.1's own literal
## `~/Cartalith/Worlds` etc. -- that prose is macOS-flavored (`~` a home
## directory) and doesn't hold on Windows, where `get_user_data_dir()` is
## already the cross-platform-correct answer (`%APPDATA%\Godot\app_userdata\
## Cartalith` or similar). Read as directive intent ("four separate,
## sensible, per-purpose roots"), not as literal paths to reproduce.

## The one `ConfigFile` every setting here lives in. `user://` is per-install
## machine state, so nothing in it is ever written into a world `.zip`.
##
## Test seam (OUTSTANDING "Probes leak persisted settings"): the environment variable
## `CARTALITH_CONFIG_PATH`, when set, replaces the path, so a probe run never reads or writes the
## owner's `[recent] paths` and the rest. Unset (every shipped run) it is the literal below. It is a
## `static var` read once at class load, not a `const`, only because a `const` cannot read the
## environment; nothing assigns it afterwards.
static var CONFIG_PATH: String = _config_path_seam()
static func _config_path_seam() -> String:
	var v := OS.get_environment("CARTALITH_CONFIG_PATH")
	return v if v != "" else "user://cartalith_settings.cfg"
## Section holding the four storage roots (`ROOT_KEYS`), one key each.
const _SEC_ROOTS := "storage_roots"
## Section holding the recent-projects list (`paths`, newest first, capped
## at `MAX_RECENT`).
const _SEC_RECENT := "recent"
## `DCC_SHELL_SPEC.md` §2.5's Performance group -- the four multi-GPU
## settings (`GUI_GAP_REGISTER.md` PR-01/PR-02/PR-04/PR-05). Machine state,
## not world state: it belongs here rather than in a `.zip`, because a device
## key names hardware this machine has and the next one may not.
const _SEC_GPU := "gpu"
## `DCC_SHELL_SPEC.md` §2.5's Performance group -- the Rayon worker-thread
## count (owner ruling, `LARGE_ITEM_RULINGS.md` "CPU worker threads"). Machine
## state for the same reason `_SEC_GPU` above is: how many workers *this
## machine's* pool should span says nothing about the world, and a `.zip`
## carrying it would impose one user's core count on everyone who opens it.
const _SEC_CPU := "cpu"
## `DCC_SHELL_SPEC.md` §2.1's Autosave toggle (`GUI_GAP_REGISTER.md` FI-01).
const _SEC_AUTOSAVE := "autosave"
## Section for the §2.5 Tiles & LOD preferences: `bake_depth` and `auto_on_zoom`.
const _SEC_LOD := "tiles_lod"
## Section for the project-level lighting-rig defaults (`LIGHTING_DEFAULTS`
## keys). A key exists only once the user stored it; see `appearance_defaults()`.
const _SEC_LIGHT := "lighting"
## `DCC_SHELL_SPEC.md` §2.5's Theme radio (`BUILD_ANSWERS.md:98-99`: "Device,
## theme and units persist ... and restore on load"). Machine state for the
## same reason the GPU block is: which palette *this install* boots into says
## nothing about the world, and a `.zip` carrying it would impose one user's
## eyes on everyone who opens the file.
const _SEC_THEME := "theme"
## `DCC_SHELL_SPEC.md` §2.5's Units row (`GUI_GAP_REGISTER.md` §10 / PR-15,
## `OUTSTANDING_WORK.md`). Machine state for the same reason theme is:
## `#calUnitSeg` is display-only in the reference (13711-13713) and stays that
## way here -- see `dcc_units.gd`'s own header.
const _SEC_UNITS := "units"
## §2.5's Graphics group. Today one key -- the project-level relief
## exaggeration a fresh Generate starts from; see `appearance_defaults()`.
const _SEC_GRAPHICS := "graphics"
## §2.6's `Save layout as...` -- the named list, and nothing else: the shell's
## live layout is not mirrored here, only the snapshots a user asked to keep.
const _SEC_LAYOUT := "layout"
## §2.5 Tiles & LOD > Atlas cache > Size cap.
const _SEC_ATLAS := "atlas"
## Section for tool-window sizes, keyed by `DccWidgets.window_key()`; see
## `window_size()`.
const _SEC_WINDOWS := "window_sizes"
## CM-4 (`MAP_CONTEXT_SCOPE.md` §7.1) -- the tablet's dominant-hand preference.
const _SEC_HANDEDNESS := "handedness"
## The stylus INPUT preferences (Ruling EE, 2026-11-02: standard pointer input only; `STYLUS_HAPTICS_RESEARCH.md`
## section 8.1). Per install, never a world's: a `.zip` carrying "pen-only drawing, firm pressure" would reshape
## another person's input. Handedness and Theme above are the model.
const _SEC_STYLUS := "stylus"
## MS-1 S5 (`MOBILE_SHELL_MS1_SPEC.md` §3.6) -- the touch shell's UI scale, per device, never in a world.
const _SEC_UI_SCALE := "ui_scale"
## Owner request 2026-12-07 -- the interface's text size (fonts only, separate from the UI scale), per user, never in a world.
const _SEC_TEXT_SIZE := "text_size"
## 3D-1 (`3D_VIEWPORT_SCOPE.md` §4.2): the 3D capability gate's measured result
## and the user's forced tier. Machine state: it names this device's GPU.
const _SEC_VIEW3D := "view3d"
## The landmark filter and zoom law (owner, 2026-10-19; `ViewportHost`'s
## "landmark filter" block): the master switch, the hidden kinds and the law.
## Viewing preference, so install state like the theme -- never a world's.
const _SEC_LANDMARKS := "landmark_layer"
## The Asset library's favourites and recently used slots (AP-9,
## `ASSET_PACK_TOOLS_PROPOSAL.md` gap 15). Browse conveniences of this
## install, like the recent-projects list, so they persist across a restart
## and never travel in a world or a pack (Ruling F keeps packs as they are).
const _SEC_ASSET_LIBRARY := "asset_library"
## The optional LLM assistant's settings (`LLM_ASSISTANT_SCOPE.md` s.5, milestone
## LLM-2). **Holds no secret, ever**: see `LLM_DEFAULTS` and `set_llm_value()`.
## Machine state like the rest of this file, never a world's: a `.zip` carrying
## "the assistant is on, talking to this URL" would switch the feature on for
## whoever opens the file.
const _SEC_LLM := "llm"
## The assistant PROFILES (`LLM_ASSISTANT_SCOPE.md` s.5g, Ruling DQ): named bundles of provider,
## address, model, context ticks and reply cap, switched as a unit. **Per device and never in a
## world** (a `.zip` carrying "use this profile" would point whoever opens it at an endpoint), and
## **holds no key**: the section has ONE allow-listed key, `data`, whose text `cartalith-llm`'s
## `profiles` module writes and reads, and that type has no field a key could go in. The `[quick_bar]`
## and `[llm]` sections' pattern: written only through `set_llm_profiles_data()`.
const _SEC_LLM_PROFILES := "llm_profiles"
## The most bytes `data` may hold. 16 profiles of at most ~1.2 KB each (a 300-character address, a
## 200-character model, a 40-character name and the ticks) are about 19 KB; 64 KiB is a labelled
## judgement that leaves room and still refuses a runaway write.
const LLM_PROFILES_MAX_BYTES := 65536
## Pop-out windows (`POPOUT_WINDOWS_SCOPE.md` s.4, milestone PW-1, Ruling DK): the switch that
## lets the listed panels open as native OS windows, and where each one was last left.
## **Per device and never in a world** -- a `.zip` carrying "open on monitor 2 at (1920, 40)"
## would place a window on whoever opens the file, on a screen they may not have -- and written
## only through the allow-listed `set_popout_value()`, the `[quick_bar]`/`[llm]` pattern.
const _SEC_POPOUT := "popout"
## The user's pinned commands (`CUSTOM_QUICK_BAR_SCOPE.md` s.3.4, milestone CQ-1,
## Ruling DH): which commands sit in the tool palette bar's quick cluster, under the
## cartwheel, and in a shared sub-ring. **Per device and never in a world** -- a `.zip`
## carrying one user's bar would hand it to whoever opens the file -- and written only
## through the allow-listed `set_quick_bar_value()`, the `[llm]` section's pattern.
const _SEC_QUICK_BAR := "quick_bar"
## How many recently used slots are kept. **A labelled judgement**: one
## phone screen of the two-column slot grid holds about a dozen tiles.
const MAX_RECENT_ASSETS := 12
## How many recent projects are kept (`DCC_SHELL_SPEC.md` §2.1: "last 10
## projects"); `remember_project()` truncates to it.
const MAX_RECENT := 10

## Order matches §2.1's own listing.
const ROOT_KEYS: Array[String] = ["projects", "atlas_cache", "asset_packs", "exports"]
## Display name for each `ROOT_KEYS` entry, as the Storage locations modal and
## the File menu readout label the rows.
const ROOT_LABELS := {
	"projects": "Projects",
	"atlas_cache": "Tile atlas cache",
	"asset_packs": "Asset packs",
	"exports": "Exports",
}

## The loaded `ConfigFile`. Null until `_ensure_loaded()` runs; every public
## reader and writer calls that first, so nothing reads it directly.
static var _cfg: ConfigFile
## Whether `_ensure_loaded()` has already run, so the file is read once per
## session and not on every accessor call.
static var _loaded := false

## Lazy one-time load of `CONFIG_PATH` into `_cfg`. Must be the first line of
## every accessor that touches `_cfg`; never reloads, so an external edit to the
## file is not seen until the next launch.
static func _ensure_loaded() -> void:
	if _loaded:
		return
	_loaded = true
	_cfg = ConfigFile.new()
	## A missing file is the expected first-run state, not an error worth surfacing -- every
	## read below falls back to its default.
	var err := _cfg.load(CONFIG_PATH)
	## Verifier 2026-12-20: Godot's rename on Windows removes the target and then moves, so a crash between the two leaves
	## only `<path>.tmp` (the complete new text) -- without this the next start read "no file" and silently reset to defaults.
	if err == ERR_FILE_NOT_FOUND and _recover_tmp(CONFIG_PATH, _cfg):
		err = OK
	## PC-10 (2026-11-08): a file that EXISTS and does not parse is not a first run. Every read
	## then falls back as before, but the next `_save()` from any setter would write this
	## session's few values over the user's whole file, so the unreadable bytes are copied aside
	## first (`UNREADABLE_BACKUP_PATH`) and `load_problem` says so for a surface to show (the
	## Context panel does, `DccApp._context_panel_notice()`). Never deletes or repairs the file.
	if err != OK and err != ERR_FILE_NOT_FOUND and FileAccess.file_exists(CONFIG_PATH):
		_cfg = ConfigFile.new()
		load_problem = "Your settings file (%s) could not be read (error %d), so the defaults are in use. It was copied to %s before anything was written over it." % [
			ProjectSettings.globalize_path(CONFIG_PATH), err,
			ProjectSettings.globalize_path(UNREADABLE_BACKUP_PATH)]
		if not _copy_file(CONFIG_PATH, UNREADABLE_BACKUP_PATH):
			load_problem = "Your settings file (%s) could not be read (error %d), so the defaults are in use, and it could not be copied aside: change nothing in Preferences if you mean to repair it by hand." % [
				ProjectSettings.globalize_path(CONFIG_PATH), err]

## PC-10. Where `_ensure_loaded()` copies a settings file that exists and does not parse, before
## any write can replace it. One fixed name: a second unreadable file in a later session replaces
## the copy, which is a labelled judgement (the copy is of the newest bytes the user had).
const UNREADABLE_BACKUP_PATH := "user://cartalith_settings.unreadable.bak.cfg"

## PC-10. A sentence for the user when `CONFIG_PATH` existed and could not be parsed this session,
## else "". Written only by `_ensure_loaded()`.
static var load_problem := ""

## PC-10. Copies the bytes of `from` to `to` (both `user://` paths). False when `from` cannot be
## read or `to` cannot be written; never touches `from`.
static func _copy_file(from: String, to: String) -> bool:
	var src := FileAccess.get_file_as_bytes(from)
	if src.is_empty() and FileAccess.get_open_error() != OK:
		return false
	var f := FileAccess.open(to, FileAccess.WRITE)
	if f == null:
		return false
	f.store_buffer(src)
	f.close()
	return true

## F40. Where `reset_to_defaults()` copies the settings file before replacing it: the "undo" of a reset. One fixed
## name, so a second reset replaces the first backup (a labelled judgement: the backup is of the newest settings).
const RESET_BACKUP_PATH := "user://cartalith_settings.before_reset.bak.cfg"

## F40. Sections a reset leaves alone, each because it points at data the owner said a reset must never touch
## (worlds, vault, asset library) or carries the assistant's key names: storage locations, the recent-worlds list,
## the asset library's own record, the vault's per-note folders and the assistant's saved profiles (they hold the
## credential-store entry names, so dropping them would orphan stored keys); and the answers given to the
## older-world offer (Ruling HN: a reset must not make a world ask again).
const RESET_KEEP_SECTIONS := ["storage_roots", "recent", "asset_library", "vault_note_folders", "llm_profiles", "bank_sites_offer"]

## F40. Keys kept inside the `llm` section: where the assistant's API key comes from. The key itself is in the OS
## credential store, never in this file; these are only the pointers to it.
const RESET_KEEP_LLM_KEYS := ["key_source", "env_var", "key_account"]

## F40. Preferences ▸ Reset to default settings: copies the settings file to `RESET_BACKUP_PATH`, then rewrites it holding
## only what `RESET_KEEP_SECTIONS` / `RESET_KEEP_LLM_KEYS` name, so every other setting reads its default. Returns
## `{ok, backup, error}`. Nothing is changed if the backup cannot be written. Never touches a world, the vault or the
## asset library: those are not in this file, only their locations are, and those stay.
static func reset_to_defaults() -> Dictionary:
	_ensure_loaded()
	var fresh := ConfigFile.new()
	for sec in _cfg.get_sections():
		if sec in RESET_KEEP_SECTIONS:
			for k in _cfg.get_section_keys(sec):
				fresh.set_value(sec, k, _cfg.get_value(sec, k))
		elif sec == _SEC_LLM:
			for k in RESET_KEEP_LLM_KEYS:
				if _cfg.has_section_key(sec, k):
					fresh.set_value(sec, k, _cfg.get_value(sec, k))
	## Nothing to reset (a second press, or a file already at defaults): do not copy, or the backup of the real settings
	## would be overwritten by a copy of the already-reset file.
	if fresh.encode_to_text() == _cfg.encode_to_text():
		return {"ok": true, "backup": ProjectSettings.globalize_path(RESET_BACKUP_PATH) if FileAccess.file_exists(RESET_BACKUP_PATH) else "", "error": ""}
	var had_file := FileAccess.file_exists(CONFIG_PATH)
	if had_file and not _copy_file(CONFIG_PATH, RESET_BACKUP_PATH):
		return {"ok": false, "backup": "", "error": "the old settings file could not be copied aside, so nothing was changed"}
	_cfg = fresh
	if not write_text_atomic(CONFIG_PATH, fresh.encode_to_text()):
		return {"ok": false, "backup": ProjectSettings.globalize_path(RESET_BACKUP_PATH), "error": "the new settings file could not be written"}
	return {"ok": true, "backup": ProjectSettings.globalize_path(RESET_BACKUP_PATH) if had_file else "", "error": ""}

## The load-side half of `write_text_atomic`'s gap: when `path` is missing and `<path>.tmp` exists and parses, the
## temporary is the whole new file, so it is promoted to `path` (renamed), its sections are copied into `into` and true is
## returned. Never touches a `path` that exists (then a leftover temporary is the half of a write that never finished) and never
## deletes a temporary it cannot parse. The temporary is parsed into a **scratch** `ConfigFile` first: Godot keeps whatever it
## parsed before a syntax error, so loading a truncated temporary straight into `into` left partial values that the next
## `_save` persisted (verifier of `5068848d`, 2026-12-20).
static func _recover_tmp(path: String, into: ConfigFile) -> bool:
	var tmp := path + ".tmp"
	if FileAccess.file_exists(path) or not FileAccess.file_exists(tmp):
		return false
	var scratch := ConfigFile.new()
	if scratch.load(tmp) != OK:
		return false
	for section in scratch.get_sections():
		for key in scratch.get_section_keys(section):
			into.set_value(section, key, scratch.get_value(section, key))
	DirAccess.rename_absolute(ProjectSettings.globalize_path(tmp), ProjectSettings.globalize_path(path))
	return true

## `_recover_tmp`'s rule for a JSON file written by `write_text_atomic` (the vault's link store, backlink index and
## preferences): `path` missing and `<path>.tmp` valid JSON means the temporary is the whole new file, so it is promoted to
## `path` and true is returned. Never touches an existing `path`, never deletes a temporary that does not parse. The caller
## then reads `path` as usual, so the text still travels verbatim (`VaultStore`'s rule).
static func recover_json_tmp(path: String) -> bool:
	var tmp := path + ".tmp"
	if FileAccess.file_exists(path) or not FileAccess.file_exists(tmp):
		return false
	if JSON.new().parse(FileAccess.get_file_as_string(tmp)) != OK:
		return false
	return DirAccess.rename_absolute(ProjectSettings.globalize_path(tmp), ProjectSettings.globalize_path(path)) == OK

## Sections the shell's own small flag stores live in, reached only through `shell_flag()` / `set_shell_flag()` (the
## `[llm]` pattern: an allow-list, so no caller invents a section). `timeline`: the Chronos layer toggles
## (`DccShell._tl_save_layers`); `coach_marks`: the one-time hints already shown (`DccShell._set_coach_mark_seen`).
## Both used a second `ConfigFile` on this path before 2026-12-20, which wrote non-atomically and from a copy that
## missed whatever the cached `_cfg` had set since (verifier of `4c5357cd`).
const SHELL_FLAG_SECTIONS := ["timeline", "coach_marks"]

## One value of a `SHELL_FLAG_SECTIONS` section, or `dflt` when never stored (or the section is not allow-listed).
static func shell_flag(section: String, key: String, dflt):
	_ensure_loaded()
	if section not in SHELL_FLAG_SECTIONS:
		return dflt
	return _cfg.get_value(section, key, dflt)

## Stores `value` in the cached config and saves atomically with every other key. False for a section not in
## `SHELL_FLAG_SECTIONS`.
static func set_shell_flag(section: String, key: String, value) -> bool:
	_ensure_loaded()
	if section not in SHELL_FLAG_SECTIONS:
		return false
	if _cfg.has_section_key(section, key) and _cfg.get_value(section, key) == value:
		return true
	_cfg.set_value(section, key, value)
	_save()
	return true

## Writes `_cfg` back to `CONFIG_PATH`. Callers must have run
## `_ensure_loaded()` first (`_cfg` is null otherwise). The save result is not
## checked, so an unwritable `user://` fails silently (intent unverified).
static func _save() -> void:
	write_text_atomic(CONFIG_PATH, _cfg.encode_to_text())

## Writes `text` to `path` (`user://` or an OS path) so that a crash or a full disk leaves the old file or the whole new
## one, never half: the text goes to `<path>.tmp` beside it, is flushed, and is renamed over `path`. False, with the old
## file untouched and the temporary removed, if any step fails. The program outline's finding of 2026-12-20: a plain
## `FileAccess.WRITE` (and `ConfigFile.save`) truncates the file first. Labelled limit: Godot's `DirAccess.rename_absolute`
## replaces an existing file on Windows by removing it and then moving, so a crash in that instant leaves the complete
## `<path>.tmp` and no `path`: the settings load recovers it (`_recover_tmp`), and a failed move keeps the temporary when the
## target is gone. The temporary's name stays the fixed `<path>.tmp` (one process, one writer; the recovery looks for it),
## unlike the Rust writer's per-process-unique one (`cartalith_io::temp_sibling`). Used for the user's
## settings and the vault's link store; the shell's other small writes are listed in `OUTSTANDING_WORK.md`.
static func write_text_atomic(path: String, text: String) -> bool:
	var tmp := path + ".tmp"
	var tmp_os := ProjectSettings.globalize_path(tmp)
	var f := FileAccess.open(tmp, FileAccess.WRITE)
	if f == null:
		return false
	f.store_string(text)
	f.flush()
	var write_err := f.get_error()
	f.close()
	if write_err != OK:
		DirAccess.remove_absolute(tmp_os)
		return false
	if DirAccess.rename_absolute(tmp_os, ProjectSettings.globalize_path(path)) != OK:
		_drop_tmp_unless_sole_copy(tmp, path)
		return false
	return true

## After a failed rename of `tmp` over `path`: removes `tmp`, unless `path` is gone (Windows' rename deletes the target and
## then moves, so a failed move can leave the temporary as the only copy of the new text; `_recover_tmp` restores it at the next
## load). A directory standing at `path` counts as present: that is a refused target, not a lost one.
static func _drop_tmp_unless_sole_copy(tmp: String, path: String) -> void:
	if FileAccess.file_exists(path) or DirAccess.dir_exists_absolute(ProjectSettings.globalize_path(path)):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(tmp))

## Ruling GT, T4: the timeline ladder's resting level on this device (`[timeline_items] level`, 0 or 1), or `dflt` when
## none was saved. Through this store, not a second `ConfigFile` on the same path: the ladder's own load-and-save was
## overwritten by the next save of `_cfg` from any setter (found 2026-11-29: a desktop session that opened the vault and
## the Context panel lost the saved level, read back "unset").
static func timeline_level(dflt: int) -> int:
	_ensure_loaded()
	return int(_cfg.get_value("timeline_items", "level", dflt))

## Ruling GT, T4: saves the ladder's resting level (the caller clamps it to 0 or 1; L2 is never a rest state).
static func set_timeline_level(level: int) -> void:
	_ensure_loaded()
	_cfg.set_value("timeline_items", "level", level)
	_save()

## Where a storage root points until the user changes it: a fixed
## sub-folder of `OS.get_user_data_dir()` per key, or the bare data dir for an
## unknown key (never an error).
static func _default_root(key: String) -> String:
	var base := OS.get_user_data_dir()
	match key:
		"projects": return base.path_join("Worlds")
		"atlas_cache": return base.path_join("Cache/atlas")
		"asset_packs": return base.path_join("Packs")
		"exports": return base.path_join("Exports")
		_: return base

# -- Storage roots --------------------------------------------------------------

## The path of one storage root (`ROOT_KEYS` entry): the stored value, else
## `_default_root(key)`.
static func storage_root(key: String) -> String:
	_ensure_loaded()
	return String(_cfg.get_value(_SEC_ROOTS, key, _default_root(key)))

## Stores a new path for one storage root and saves at once. Does not create
## the folder or validate `path`.
static func set_storage_root(key: String, path: String) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_ROOTS, key, path)
	_save()

## Every root at once. **No code caller** (checked repo-wide 2026-09-01),
## and kept rather than deleted for one reason: `GUI_GAP_REGISTER.md`
## cites it by name as the evidence that the four storage roots are real.
##
## That citation is already one step off -- both surfaces that show the
## roots (`app.gd`'s Storage locations modal and `menus.gd`'s File-menu
## readout rows) walk `ROOT_KEYS` and call `storage_root(k)` per row,
## because each needs the KEY as well as the path: one to label the row,
## the other to hand `_browse_root()` something to write back. A Dictionary
## of key->path would serve either of them no better, so this is surplus
## rather than the missing link it is cited as. Deleting it is the right
## call the moment that document is corrected; deleting it now would leave
## the document pointing at nothing.
static func all_roots() -> Dictionary:
	var out := {}
	for k in ROOT_KEYS:
		out[k] = storage_root(k)
	return out

# -- Recent projects (§2.1: "last 10 projects", path as secondary text) --------

## The recent-projects list, newest first, as plain Strings (a missing key is
## an empty list). Entries are not checked for existence here.
static func recent_projects() -> Array:
	_ensure_loaded()
	var raw = _cfg.get_value(_SEC_RECENT, "paths", [])
	var out: Array = []
	for p in raw:
		out.append(String(p))
	return out

## Moves an already-present path to the front instead of duplicating it, caps
## at `MAX_RECENT`. Called once per successful `load_save`.
static func remember_project(path: String) -> void:
	_ensure_loaded()
	var list := recent_projects()
	list.erase(path)
	list.push_front(path)
	if list.size() > MAX_RECENT:
		list.resize(MAX_RECENT)
	_cfg.set_value(_SEC_RECENT, "paths", list)
	_save()

## Ruling HN (owner, 2026-11-23): the answer a user gave when an older world was offered towns on the bank
## (`DccApp._offer_bank_sites`), by the engine's key for that world (`WorldGen.bank_sites_offer`: the world, not the
## file, so a renamed copy is not asked again). `"yes"`, `"no"`, or `""` for a world never asked. Kept here and not
## in the save: "no" must not rewrite the file, and must not become the user's rule for the next new world.
const _SEC_BANK_OFFER := "bank_sites_offer"

static func bank_offer_answer(world_key: String) -> String:
	_ensure_loaded()
	return String(_cfg.get_value(_SEC_BANK_OFFER, world_key, ""))

static func set_bank_offer_answer(world_key: String, answer: String) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_BANK_OFFER, world_key, answer)
	_save()

## Drops `path` from the recent list (a world card's delete button removed the file behind it).
static func forget_project(path: String) -> void:
	_ensure_loaded()
	var list := recent_projects()
	if not list.has(path):
		return
	list.erase(path)
	_cfg.set_value(_SEC_RECENT, "paths", list)
	_save()

# -- Multi-GPU (§2.5 Performance) ----------------------------------------------

## Selected device keys, in dispatch order. **Empty is the default and means
## "automatic"** -- not "no device". Keys are `WorldGen.gpu_enumerate_devices`'s
## own stable ids, never array indices: enumeration order is the driver's, and
## adding a GPU renumbers it.
static func gpu_devices() -> PackedStringArray:
	_ensure_loaded()
	var raw = _cfg.get_value(_SEC_GPU, "devices", PackedStringArray())
	var out := PackedStringArray()
	for k in raw:
		out.append(String(k))
	return out

## Stores the selected GPU device keys (see `gpu_devices()`; empty means
## automatic) and saves at once.
static func set_gpu_devices(keys: PackedStringArray) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_GPU, "devices", keys)
	_save()

## The user's explicit GPU on/off choice: `1` on, `0` off, `-1` never chosen.
## Only an explicit toggle (`Preferences > Performance > GPU acceleration`) writes it, so the
## boot default (`EngineBridge.default_gpu_on`, false everywhere since Ruling HP) never
## overrides anyone's choice (owner, 2026-11-23, Ruling HP; it was device-dependent under EY).
static func gpu_enabled() -> int:
	_ensure_loaded()
	var v = _cfg.get_value(_SEC_GPU, "enabled", -1)
	return int(v) if typeof(v) == TYPE_INT and (int(v) == 0 or int(v) == 1) else -1

## Stores the explicit GPU choice (see `gpu_enabled()`) and saves at once.
static func set_gpu_enabled(on: bool) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_GPU, "enabled", 1 if on else 0)
	_save()

## `"single_device"` / `"split_tiles"` / `"alternate_frames"`. Empty string
## means "never set", which the bridge treats as "leave the engine default".
static func gpu_mode() -> String:
	_ensure_loaded()
	return String(_cfg.get_value(_SEC_GPU, "mode", ""))

## Stores the multi-GPU dispatch mode string (see `gpu_mode()`) and saves.
## The value is not validated here.
static func set_gpu_mode(mode: String) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_GPU, "mode", mode)
	_save()

## GB, `0` for no cap (the default -- see the engine's own note on why §2.5's
## "75 % of the smallest active device" is not implementable).
static func gpu_vram_budget_gb() -> float:
	_ensure_loaded()
	return float(_cfg.get_value(_SEC_GPU, "vram_budget_gb", 0.0))

## Stores the GPU VRAM budget in GB (`0` = no cap, see
## `gpu_vram_budget_gb()`) and saves. Not clamped here.
static func set_gpu_vram_budget_gb(gb: float) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_GPU, "vram_budget_gb", gb)
	_save()

## `"cpu_tile_pass"` / `"reduce_working_res"` / `"fail_with_error"`.
static func gpu_fallback() -> String:
	_ensure_loaded()
	return String(_cfg.get_value(_SEC_GPU, "fallback", ""))

## Stores the GPU-failure fallback name (see `gpu_fallback()`) and saves. The
## value is not validated here.
static func set_gpu_fallback(name: String) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_GPU, "fallback", name)
	_save()

# -- CPU worker threads (§2.5 Performance) -------------------------------------

## Rayon global-pool worker count, or `0` for "follow the engine's own
## default" (`WorldGen.cpu_thread_count`'s exact sentinel -- see its own doc
## comment). SS2.5 asks for "an integer from 1 to the logical core count", so
## `0` is never a value a chooser can land on, the same sentinel
## `gpu_vram_budget_gb`'s "no cap" above uses.
##
## **`0` is what an untouched install returns**, and the engine's own default
## at `0` is whatever Rayon would have picked with nobody calling
## `ThreadPoolBuilder` at all -- unset therefore changes nothing for a session
## that has never opened this preference, `appearance_defaults()`'s same rule.
static func cpu_thread_count() -> int:
	_ensure_loaded()
	return maxi(0, int(_cfg.get_value(_SEC_CPU, "threads", 0)))

## Stores the Rayon worker count (see `cpu_thread_count()`), floored at `0`
## (the "engine default" sentinel), and saves. Persistence only: its caller in
## `engine_bridge.gd` also applies the value to the engine, and does that
## separately.
static func set_cpu_thread_count(threads: int) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_CPU, "threads", maxi(0, threads))
	_save()

# -- Autosave (§2.1 File) ------------------------------------------------------

## Machine state, not world state, for the same reason the GPU block above is:
## how often *this install* writes a backup says nothing about the world, and
## a `.zip` carrying it would impose one user's habit on everyone who opens
## the file.
##
## **On by default** (`design/dcc-environment-2026-08-31/spec/03-menu-bar.md`
## §6.1 row 7: *"on = `prefs.autosave` (**default `true`**)"*, and the DCC Shell
## canvas draws the File menu's interval row as `every 5 min · on`). It shipped
## `false` until 2026-09-05, argued as "a background writer that starts without
## being asked is the wrong first impression for a tool that writes hundreds of
## megabytes per save" -- which was an argument against the design rather than a
## reading of it, and it is also not what this writer does:
## `DccApp._autosave_tick()` writes nothing at all until a project has been
## saved once (`current_project_path`), the world is dirty and no generate is in
## flight, and then writes *beside* the project, never over it.
##
## **What the flip changes, deliberately narrowed to one case.** `get_value`
## returns the stored value whenever the key exists, so moving this argument
## moves the **absent key only**: an install whose owner ever touched
## `File ▸ Autosave` or the interval submenu has an explicit `enabled` in
## `user://cartalith_settings.cfg` and keeps it, off included.
## `set_autosave_enabled()` below and `set_autosave_minutes()` are the only two
## writers of this section (grepped across `godot-project/`), and nothing calls
## either on boot -- so no start-up path can freeze the old default into a file
## and disguise it as a choice.
## A tool window's last size, keyed by `DccWidgets.window_key()` (its script
## and the density it was used at). `Vector2i.ZERO` means none stored -- no
## window has a zero size, so it cannot be mistaken for one. Written only by
## `set_window_size()`, from `DccWidgets.phone_window()`'s close hook.
static func window_size(key: String) -> Vector2i:
	_ensure_loaded()
	var v = _cfg.get_value(_SEC_WINDOWS, key, Vector2i.ZERO)
	return v if v is Vector2i else Vector2i.ZERO

## Stores a tool window's size under `key` and saves. Its caller
## (`DccWidgets.phone_window()`'s close hook) must not pass `Vector2i.ZERO`,
## which `window_size()` reads as "none stored".
static func set_window_size(key: String, size: Vector2i) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_WINDOWS, key, size)
	_save()

## Whether autosave is on; true when the key was never written. The rationale
## for that default is the comment block above `window_size()` (it was left
## there when this block was last edited, so it reads as `window_size()`'s).
static func autosave_enabled() -> bool:
	_ensure_loaded()
	return bool(_cfg.get_value(_SEC_AUTOSAVE, "enabled", true))

## Stores the autosave toggle and saves. One of only two writers of this
## section (with `set_autosave_minutes()`), so an absent key always means "the
## user never chose".
static func set_autosave_enabled(on: bool) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_AUTOSAVE, "enabled", on)
	_save()

## Minutes between autosaves. Floored at 1 so a corrupt config cannot ask for
## a save every frame.
##
## **5, the design's own default** (`03-menu-bar.md` §6.1 row 8: *"`off` · `1
## min` · `5 min` · `15 min` -- selected = `prefs.autoInt` (**default `5
## min`**)"*). It was 10 until 2026-09-05, which was not one of the four values
## the interval submenu offers -- so a fresh install opened `File ▸ Autosave
## interval` and found every radio row unchecked, reporting a number no control
## on that menu could have set. `DccMenus.AUTOSAVE_MINUTES` is `[1, 5, 15]` and
## was always right; this argument was the half that disagreed with it.
##
## The same absent-key-only rule `autosave_enabled()` above states: a stored
## `minutes` survives untouched. Only `set_autosave_minutes()` writes it, and
## only from `DccMenus._on_autosave_interval()`, so an existing value can only
## be one the user picked off that submenu -- or a hand-edited one, which the
## unchecked-row path below still reports rather than rounding into a neighbour.
static func autosave_minutes() -> int:
	_ensure_loaded()
	return maxi(1, int(_cfg.get_value(_SEC_AUTOSAVE, "minutes", 5)))

## Stores the autosave interval, floored at 1 minute, and saves. Its only
## caller is `DccMenus._on_autosave_interval()`.
static func set_autosave_minutes(minutes: int) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_AUTOSAVE, "minutes", maxi(1, minutes))
	_save()

# -- §2.5 Tiles & LOD ---------------------------------------------------------

## **How deep `Bake ALL levels & finalize` goes.**
##
## `DCC_SHELL_SPEC.md` §2.5 asks for "levels 0-8" under Preferences ▸ Tiles &
## LOD. The number was already real -- `world_workspace.gd`'s `_bake_depth`,
## which is what `bake_all()` is called with -- but it was a private field with
## no key and no accessor, so a Preferences ladder would have been a SECOND
## copy free to disagree with the dock the user actually bakes from.
## `UNWIRED_FUNCTIONS.md` named that as the blocker; this is the store both
## surfaces now read.
##
## Default 3: the reference's own `bakeAllDepth`, and 85 tiles, the deepest
## bake that finishes in a plausible interactive wait.
##
## Clamped 0..8 to §2.5's own range. The ENGINE's ceiling is higher --
## `lod_bridge::MAX_LEVEL` is 16 since Ruling FG -- so this clamp is the spec's, not a
## capability limit, and raising it needs only this line.
static func bake_depth() -> int:
	_ensure_loaded()
	return clampi(int(_cfg.get_value(_SEC_LOD, "bake_depth", 3)), 0, 8)

## Stores the Bake ALL depth, clamped 0..8 like `bake_depth()`, and saves.
static func set_bake_depth(depth: int) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_LOD, "bake_depth", clampi(depth, 0, 8))
	_save()

## §2.5's "Tiled LOD — `auto on zoom` (default) · `manual`", the reference's
## `state.lodAuto` (which its own save format carries, defaulting true).
## Persisted here rather than on the world because it is a preference about how
## the viewer behaves, not a property of the map -- §2.5 files it under
## Preferences and so does this.
static func lod_auto() -> bool:
	_ensure_loaded()
	return bool(_cfg.get_value(_SEC_LOD, "auto_on_zoom", true))

## Stores the Tiled-LOD auto/manual choice (see `lod_auto()`) and saves.
static func set_lod_auto(on: bool) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_LOD, "auto_on_zoom", on)
	_save()

# -- §2.5 Graphics ▸ Lighting rig defaults ------------------------------------

## §2.5 asks for "Azimuth, elevation, ambient, multidirectional on/off";
## §7's Layer properties LIGHT group draws the same rig per layer at azimuth
## 315°, elevation 45°, strength 0.62, multidirectional 8 lights.
##
## Both describe **one rig**, and the engine already binds every value of it as
## a `render.rs` tunable (`sun_az_deg` 0-360, `sun_alt_deg` 5-85,
## `relief_ambient` 0-1, `relief_lights` 1-12). What was missing was never
## rendering — it was the project-level DEFAULT those per-world values start
## from, which is a settings key.
##
## The four values below are the reference HTML's own rig -- 315° the
## cartographic convention (lighting from the south-east makes ridges read as
## valleys, as `render_workspace.gd`'s own tooltip says), 45° its companion,
## and `relief_lights` 1 its exact single-sun shading.
##
## **They are the ladder's fallback labels, not values this file sends**
## (corrected 2026-09-01). Until then `appearance_defaults()` emitted all four
## unconditionally, so a fresh install overwrote the engine's own tier on every
## Generate: `render.rs`'s `TerrainAppearance::default()` is `sun_alt_deg` 40,
## `relief_ambient` 0.34 and `relief_lights` **6** (10 on Ultra), and this dict
## shipped 45 / 0.35 / **1** over it -- turning the multi-light relief rig off
## on a machine whose owner had never opened this menu, while the comment here
## claimed the opposite ("renders exactly as it did before this key existed").
## `appearance_defaults()` now sends a key only once the user has stored one,
## which is what that sentence always promised.
const LIGHTING_DEFAULTS := {
	"sun_az_deg": 315.0,
	"sun_alt_deg": 45.0,
	"relief_ambient": 0.35,
	"relief_lights": 1.0,
}

## **Every project-level appearance default, not only the rig.** `set_appearance
## ()` takes any `render.rs` tunable, and the one caller -- `app.gd`'s
## `_apply_lighting_defaults()` -- hands it whatever this returns, so a second
## dict for the second key would have needed a second call site in a file this
## pass does not own. `exag` joins the four rig values here instead.
##
## **Every key here is one the user actually stored.** `exag` always worked
## that way (see `relief_exaggeration_default()`); since 2026-09-01 the four
## rig keys do too. An untouched install returns `{}`, `app.gd`'s
## `_apply_lighting_defaults()` hands the engine an empty dict, and the active
## quality tier's own rig stands -- which is what an install nobody has
## configured should render with, and what this comment used to claim while
## the loop below did the opposite.
##
## A stored key still wins over the tier, at every value including one equal to
## the tier's: choosing 6 lights explicitly and having the engine happen to
## agree are the same picture but not the same statement, and only the first
## survives a tier change.
static func appearance_defaults() -> Dictionary:
	_ensure_loaded()
	var out: Dictionary = {}
	for k in LIGHTING_DEFAULTS:
		if _cfg.has_section_key(_SEC_LIGHT, String(k)):
			out[k] = float(_cfg.get_value(_SEC_LIGHT, String(k), LIGHTING_DEFAULTS[k]))
	if has_relief_exaggeration_default():
		out["exag"] = relief_exaggeration_default()
	return out

## Whether the user has stored a rung for one rig key, so a menu can tell
## "chosen" from "following the engine" -- the distinction
## `appearance_defaults()` now makes and its return value alone cannot show.
static func has_lighting_default(key: String) -> bool:
	_ensure_loaded()
	return _cfg.has_section_key(_SEC_LIGHT, key)

## The name `app.gd`'s `_apply_lighting_defaults()` and `menus.gd`'s rig ladder
## both call. Kept as a delegate rather than renamed at those two call sites:
## one of them is another pass's file, and a rename that lands in only one of
## the two is worse than a name one word narrower than its answer.
static func lighting_defaults() -> Dictionary:
	return appearance_defaults()

## Stores one lighting-rig default and saves. A key outside
## `LIGHTING_DEFAULTS` is silently ignored, so a typo cannot create a stray
## stored key that `appearance_defaults()` would never send. The value is not
## range-clamped here.
static func set_lighting_default(key: String, value: float) -> void:
	if not LIGHTING_DEFAULTS.has(key):
		return
	_ensure_loaded()
	_cfg.set_value(_SEC_LIGHT, key, value)
	_save()

## Back to sending nothing. Erases the keys rather than writing values over
## them, which since 2026-09-01 is the whole act: with no stored key
## `appearance_defaults()` omits it, so the next Generate leaves the engine's
## own rig alone instead of transcribing one over it.
##
## **It does not un-send.** `set_appearance()` writes into `lib.rs`'s
## `appearance_over`, which only `reset_appearance()` and a preset load clear
## -- so a value an earlier Generate already applied is still overriding the
## tier after this runs. RENDER's `Reset to quality tier` is the control that
## takes those back; `menus.gd`'s row says so.
static func reset_lighting_defaults() -> void:
	_ensure_loaded()
	if _cfg.has_section(_SEC_LIGHT):
		_cfg.erase_section(_SEC_LIGHT)
	_save()

# -- CM-4 tablet dominant-hand preference --------------------------------------
##
## `MAP_CONTEXT_SCOPE.md` §7.1: "The card docks on the side *away from the
## dominant hand* (a preference, default right-handed -> card on the left)".
## Machine state, not world state, for the same reason theme/units below are:
## which hand the person using THIS device favours says nothing about the
## world a `.zip` carries, and belongs with the rest of this file's per-install
## preferences rather than in a save. `context_broker.gd`'s tablet touch-hold
## dock-side choice is the one reader; `menus.gd`'s `Preferences ▸ Handedness`
## (`_build_handedness_submenu`) is the writer -- the CM-4 residual
## `OUTSTANDING_WORK.md` left, closed alongside the touch ring-radius scaling.
## The two accepted dominant-hand values; anything else read back or offered
## to `set_dominant_hand()` is rejected.
const HANDS: Array[String] = ["left", "right"]

## The tablet's dominant hand, `"left"` or `"right"`; unset or corrupt reads
## as `"right"` (`MAP_CONTEXT_SCOPE.md` §7.1's default).
static func dominant_hand() -> String:
	_ensure_loaded()
	var h := String(_cfg.get_value(_SEC_HANDEDNESS, "hand", "right"))
	return h if HANDS.has(h) else "right"

## Which edge the phone's quick (side) drawer and its grip are on, `"left"` or `"right"`: portrait puts it AWAY from
## the dominant hand, landscape AT the hand (owner, 2026-11-13). The ONE answer for both `quick_drawer.gd` (which
## places the grip by it) and `viewport_host.gd` (whose phone scale bar takes the opposite edge, owner 2026-11-29: "put
## it on the opposite side of the side menu on phone"), so the two cannot drift apart. Never a second rule.
static func drawer_side(landscape: bool) -> String:
	var left_hand := dominant_hand() == "left"
	return ("left" if left_hand else "right") if landscape else ("right" if left_hand else "left")

## Callables told after the dominant hand is stored (MS-5: the map's control row mirrors live). Each is called
## with no argument; a freed owner's Callable is skipped rather than called. Never a second store of the hand --
## listeners re-read `dominant_hand()`.
static var _hand_listeners: Array[Callable] = []

## Registers `cb` to run after every `set_dominant_hand()` that stored a value.
static func on_hand_changed(cb: Callable) -> void:
	if not _hand_listeners.has(cb):
		_hand_listeners.append(cb)

## Stores the dominant hand and saves. An unknown value is ignored, not stored.
static func set_dominant_hand(hand: String) -> void:
	if not HANDS.has(hand):
		return
	_ensure_loaded()
	_cfg.set_value(_SEC_HANDEDNESS, "hand", hand)
	_save()
	for cb in _hand_listeners.duplicate():
		if cb.is_valid():
			cb.call()
		else:
			_hand_listeners.erase(cb)

## Whether the tablet's brush edge sliders (radius and strength on the edge nearest the non-dominant hand, while a
## brush is armed; `MAP_CONTEXT_SCOPE.md` s.7.3, fork F5b) are shown. Default TRUE: an unset key reads as on, which is
## "on by default for tablets" (owner, 2026-11-17). Never read on the phone or desktop, which never show them.
static func edge_sliders_enabled() -> bool:
	_ensure_loaded()
	return bool(_cfg.get_value(_SEC_HANDEDNESS, "edge_sliders", true))

## TR-4 (`TOOLING_PLAN.md` M1): the opt-in diagnostic trace's level. `""` is OFF and is the default, so a fresh
## install writes no log; `"info"` writes stage/job timings, `"debug"` adds the finer records the build keeps (the
## compile-time cap in `cartalith-godot`'s `Cargo.toml` decides which exist). Any other stored text reads as off. The
## `[diagnostics]` section is NOT in `RESET_KEEP_SECTIONS`, so Preferences > Reset to default settings clears it.
## Per device; never in a world save or an export.
const TRACE_LEVELS := ["", "info", "debug"]
static func trace_level() -> String:
	_ensure_loaded()
	var v := String(_cfg.get_value("diagnostics", "trace", ""))
	return v if v in TRACE_LEVELS else ""

## Stores the trace level (`""` off, "info", "debug"; anything else is stored as off) and saves.
static func set_trace_level(level: String) -> void:
	_ensure_loaded()
	_cfg.set_value("diagnostics", "trace", level if level in TRACE_LEVELS else "")
	_save()

## Stores the edge-sliders switch and saves. Lives beside the dominant hand because it is a tablet ergonomics choice.
static func set_edge_sliders_enabled(on: bool) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_HANDEDNESS, "edge_sliders", on)
	_save()

# -- SH-3 (and SH-4/5 below it): the stylus input preferences ------------------------------------------------------

## Whether, once a pen has been seen, the finger only navigates and the pen draws (SH-3, Ruling EC,
## `MOBILE_SHELL_PROPOSAL.md` section 4). Default false: the shipped behaviour (a finger draws with a drawing tool)
## is unchanged until the user turns it on. Seen-pen is `ViewportHost`'s runtime latch, not stored: a stored one
## would hide the pan latch on a device the pen has since left.
static func pen_draws_finger_pans() -> bool:
	_ensure_loaded()
	return bool(_cfg.get_value(_SEC_STYLUS, "pen_draws_finger_pans", false))

## Stores the pen-draws-finger-pans preference and saves.
static func set_pen_draws_finger_pans(on: bool) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_STYLUS, "pen_draws_finger_pans", on)
	_save()

## SH-4: the pen pressure response curve, "soft" / "linear" / "firm" (`StylusInput.PRESSURE_CURVES`). An unset or
## unknown value reads as "linear", the identity -- never a guessed curve.
static func pen_pressure_curve() -> String:
	_ensure_loaded()
	var cv := String(_cfg.get_value(_SEC_STYLUS, "pressure_curve", "linear"))
	return cv if StylusInput.PRESSURE_CURVES.has(cv) else "linear"

## Stores the curve and saves; an unknown name is ignored, not stored.
static func set_pen_pressure_curve(curve: String) -> void:
	if not StylusInput.PRESSURE_CURVES.has(curve):
		return
	_ensure_loaded()
	_cfg.set_value(_SEC_STYLUS, "pressure_curve", curve)
	_save()

## SH-4's "comfortable maximum": the raw pressure that reads as full strength, 0.5..1.0, default 1.0 (the identity:
## the pen must reach full pressure for full strength). A pen a user never presses past 0.7 then reaches full
## strength at 0.7. The 0.5 floor keeps light touches from being exploded to full.
static func pen_pressure_max() -> float:
	_ensure_loaded()
	return clampf(float(_cfg.get_value(_SEC_STYLUS, "pressure_max", 1.0)), 0.5, 1.0)

## Stores the comfortable maximum and saves, clamped to 0.5..1.0.
static func set_pen_pressure_max(value: float) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_STYLUS, "pressure_max", clampf(value, 0.5, 1.0))
	_save()

## Ruling EM item 3: the per-tool-kind "Pressure controls" choice, `"strength"`, `"size"` or `"off"`. Per install, never
## a world's. The kinds are the three pressure-aware brush tools. Each lists only the mappings its engine can honour:
## sculpt scales the stamp's strength (`cartalith-terrain` `sculpt.rs`, k = cov x intensity x p; the stamp's radius is
## fixed per stamp, so it has no size mapping), biome paint scales the dab size (a categorical layer has no strength),
## and colour paint scales how much colour goes on at each point (Ruling EQ item 1: a mark stores an optional per-point
## `strength`, `cartalith-spatial` `colour_paint.rs` `ColourMark::strength`; its radius stays one value per stroke, so it
## has no size mapping).
const PRESSURE_KINDS: Array[String] = ["sculpt", "paint", "colour"]

## The choices each kind offers, first = the mapping it can do. "off" is always last.
const PRESSURE_CHOICES := {
	"sculpt": ["strength", "off"],
	"paint": ["size", "off"],
	"colour": ["strength", "off"],
}

## The defaults. Sculpt keeps today's behaviour (strength). Biome & Terrain Paint is OFF by the owner's ruling ("area is from
## the slider"): it used to default to size (`paint_bridge.rs` `StrokeOptions::pressure_size` is still true in the
## engine; the shell now sends the choice on every stroke begin). Colour paint defaults to strength (Ruling EQ item 1,
## the owner: "with strength as the default"); a mouse or finger reports no pressure and paints at full strength by
## control flow, so the default changes nothing without a pen.
const PRESSURE_DEFAULTS := {"sculpt": "strength", "paint": "off", "colour": "strength"}

## Why a mapping is not offered for a kind, for the control's tooltip and the tester. "" when it is offered.
static func pressure_why_not(kind: String, mode: String) -> String:
	if not PRESSURE_CHOICES.has(kind):
		return "unknown tool kind"
	if (PRESSURE_CHOICES[kind] as Array).has(mode):
		return ""
	match kind + ":" + mode:
		"sculpt:size":
			return "a sculpt stamp has one radius for the whole stroke"
		"paint:strength":
			return "Biome & Terrain Paint is categorical and has no strength"
		"colour:size":
			return "a colour mark stores one radius per stroke"
	return "not available for this tool"

## The stored choice for `kind`, always one the kind offers: an unset, unknown or unsupported stored value reads as
## the kind's default, so a hand-edited settings file cannot arm a mapping the engine lacks.
static func pressure_control(kind: String) -> String:
	if not PRESSURE_DEFAULTS.has(kind):
		return "off"
	_ensure_loaded()
	var v := String(_cfg.get_value(_SEC_STYLUS, "pressure_" + kind, PRESSURE_DEFAULTS[kind]))
	return v if (PRESSURE_CHOICES[kind] as Array).has(v) else String(PRESSURE_DEFAULTS[kind])

## Stores the choice and saves. A mode the kind does not offer is refused (returns false), never stored.
static func set_pressure_control(kind: String, mode: String) -> bool:
	if not PRESSURE_CHOICES.has(kind) or not (PRESSURE_CHOICES[kind] as Array).has(mode):
		return false
	_ensure_loaded()
	_cfg.set_value(_SEC_STYLUS, "pressure_" + kind, mode)
	_save()
	return true

## The size multiplier at zero pressure that biome paint's engine applies (`paint_bridge.rs` `DEFAULT_PRESSURE_MIN`);
## mirrored only for the tester's and the ring's readout, as `world_workspace.gd`'s `PAINT_PRESSURE_MIN` is.
const PAINT_SIZE_AT_ZERO := 0.2

## What a pen reading does on `kind` under the stored choice, for the stylus tester: `raw` is the pen's pressure as
## reported, or -1.0 for "no pen pressure" (a mouse, a finger, a hover). Applies the user's curve and maximum first,
## exactly as `world_workspace.gd::_apply_pen_pressure` does. With no pen pressure it says nothing changes: the absent
## case is a control-flow answer, never a computed multiplier.
static func pressure_effect_text(kind: String, raw: float) -> String:
	var m := pressure_control(kind)
	if m == "off":
		return "pressure ignored"
	if raw < 0.0:
		return "no pen pressure: stroke unchanged"
	var p := StylusInput.remap_pressure(raw, float(StylusInput.PRESSURE_CURVES[pen_pressure_curve()]), pen_pressure_max())
	if m == "strength":
		return "strength x %.3f" % p
	return "size x %.3f" % (PAINT_SIZE_AT_ZERO + (1.0 - PAINT_SIZE_AT_ZERO) * p)

## The effective mapping as one line, for Preferences and the stylus tester: the choice, the curve and the maximum.
static func pressure_mapping_text(kind: String) -> String:
	var m := pressure_control(kind)
	if m == "off":
		return "%s: pressure ignored" % kind
	return "%s: pressure sets %s (%s curve, maximum %d %%)" % [kind, m, pen_pressure_curve(), int(round(pen_pressure_max() * 100.0))]

## SH-5: whether a pen's tilt reaches the paint engine. Default false. Today the engine reads no tilt (its brush maps
## only pressure, `paint_bridge.rs` `StrokeOptions`), so the switch changes nothing visible until the Rust
## `tilt_size` option lands as its own parity-gated change; this is the GDScript half Ruling EE keeps.
static func pen_tilt_to_size() -> bool:
	_ensure_loaded()
	return bool(_cfg.get_value(_SEC_STYLUS, "tilt_to_size", false))

## Stores the tilt preference and saves.
static func set_pen_tilt_to_size(on: bool) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_STYLUS, "tilt_to_size", on)
	_save()

# -- SP-4..SP-6 (Ruling EK): the Stylo 2 "Pen link" preferences --------------------------------------------------

## The three tool kinds a pen mapping is chosen for (proposal section 4.1, P8: per KIND, not per tool): the drawing
## tools, the tap-placing tools and Inspect. `PenLink.kind_name()` maps `ViewportHost.TOOL_*` onto these.
const PEN_KINDS: Array[String] = ["drawing", "placing", "none"]

## What a double tap can do (Ruling EK). A pinned quick-bar command is stored as `"pin:<pin_key>"` and is run by the
## quick bar's own `run_pin_on`, never a second implementation.
const PEN_TAP_ACTIONS: Array[String] = ["last_tool", "off", "eraser", "undo"]

## What the side slide can do. Brush size is Ruling EK's default for drawing tools.
const PEN_SLIDE_ACTIONS: Array[String] = ["brush_size", "off", "zoom", "year"]

## Whether the BLE Pen link is on. Default FALSE and stored per install, never in a world (Ruling EK: off by default;
## BLUETOOTH_CONNECT is asked only when this is switched on).
static func pen_link_on() -> bool:
	_ensure_loaded()
	return bool(_cfg.get_value(_SEC_STYLUS, "pen_link_on", false))

## Stores the Pen link switch and saves.
static func set_pen_link_on(on: bool) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_STYLUS, "pen_link_on", on)
	_save()

## True when `a` is a legal double-tap action: a listed one, or `pin:` plus a non-empty command key.
static func pen_tap_action_valid(a: String) -> bool:
	return PEN_TAP_ACTIONS.has(a) or (a.begins_with("pin:") and a.length() > 4)

## The double-tap action for a tool kind. Ruling EK's default is "last_tool" for every kind; an unset, unknown or
## hand-edited value reads as the default, never as a guessed action.
static func pen_double_tap(kind: String) -> String:
	_ensure_loaded()
	if not PEN_KINDS.has(kind):
		return "last_tool"
	var a := String(_cfg.get_value(_SEC_STYLUS, "double_tap_" + kind, "last_tool"))
	return a if pen_tap_action_valid(a) else "last_tool"

## Stores a kind's double-tap action and saves; an unknown kind or action is ignored, not stored.
static func set_pen_double_tap(kind: String, action: String) -> void:
	if not PEN_KINDS.has(kind) or not pen_tap_action_valid(action):
		return
	_ensure_loaded()
	_cfg.set_value(_SEC_STYLUS, "double_tap_" + kind, action)
	_save()

## The slide action for a tool kind. Ruling EK: brush size for drawing tools; placing tools and Inspect have no brush,
## so their default is "off" (a slide that did something there would be a surprise).
static func pen_slide(kind: String) -> String:
	_ensure_loaded()
	if not PEN_KINDS.has(kind):
		return "off"
	var d := "brush_size" if kind == "drawing" else "off"
	var a := String(_cfg.get_value(_SEC_STYLUS, "slide_" + kind, d))
	return a if PEN_SLIDE_ACTIONS.has(a) else d

## Stores a kind's slide action and saves; an unknown kind or action is ignored.
static func set_pen_slide(kind: String, action: String) -> void:
	if not PEN_KINDS.has(kind) or not PEN_SLIDE_ACTIONS.has(action):
		return
	_ensure_loaded()
	_cfg.set_value(_SEC_STYLUS, "slide_" + kind, action)
	_save()

## Whether sliding toward the other end of the strip increases the value. Which end of the strip a given position
## byte is the pen's tip is NOT known (the pack gives no orientation), so this is the user's flip. Default false.
static func pen_slide_invert() -> bool:
	_ensure_loaded()
	return bool(_cfg.get_value(_SEC_STYLUS, "slide_invert", false))

## Stores the slide direction flip and saves.
static func set_pen_slide_invert(on: bool) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_STYLUS, "slide_invert", on)
	_save()

## Whether the low-battery chip (at or below 20 %, once per session) is shown. Default true (P5).
static func pen_low_battery_chip() -> bool:
	_ensure_loaded()
	return bool(_cfg.get_value(_SEC_STYLUS, "low_battery_chip", true))

## Stores the low-battery chip switch and saves.
static func set_pen_low_battery_chip(on: bool) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_STYLUS, "low_battery_chip", on)
	_save()

# -- MS-1 S5: UI scale ----------------------------------------------------------

## The four offered UI scales (spec §3.6: 100 %, 125 %, 150 %, 200 %). Anything else read back or offered to
## `set_ui_scale()` is rejected, so a hand-edited file cannot set a factor no layout was checked at.
const UI_SCALES: Array[float] = [1.0, 1.25, 1.5, 2.0]

## The stored UI scale; unset or not one of `UI_SCALES` reads as 1.0. Read by `DccShell._ui_scale()`: on touch
## builds always, on the PC only when `has_ui_scale()` (Ruling JJ; otherwise the PC follows Windows' scale). The
## phone's unit ignores it (MQ-3 (a)).
static func ui_scale() -> float:
	_ensure_loaded()
	var v := float(_cfg.get_value(_SEC_UI_SCALE, "scale", 1.0))
	return v if UI_SCALES.has(v) else 1.0

## Ruling JJ: true when the user chose a UI scale (one of `UI_SCALES` is stored). The PC follows Windows' display
## scale while this is false; `ui_scale()`'s 1.0 for "unset" must never be read as a choice of 100 %.
static func has_ui_scale() -> bool:
	_ensure_loaded()
	return UI_SCALES.has(float(_cfg.get_value(_SEC_UI_SCALE, "scale", 0.0)))

## Ruling JJ: Preferences > UI scale > Follow Windows. Erases the stored choice and saves, so `has_ui_scale()` is false.
static func clear_ui_scale() -> void:
	_ensure_loaded()
	if _cfg.has_section_key(_SEC_UI_SCALE, "scale"):
		_cfg.erase_section_key(_SEC_UI_SCALE, "scale")
		_save()

## Stores the UI scale and saves. A value outside `UI_SCALES` is ignored, not stored.
static func set_ui_scale(v: float) -> void:
	if not UI_SCALES.has(v):
		return
	_ensure_loaded()
	_cfg.set_value(_SEC_UI_SCALE, "scale", v)
	_save()

# -- Text size (owner request 2026-12-07) --------------------------------------

## The five offered text sizes, as factors on every font size the shell draws: 90 / 100 / 115 / 130 / 150 %. The list is
## the owner's example (`OUTSTANDING_WORK.md`, "a text size setting"); 150 % is the ceiling because the phone's fixed
## 64/56/28 dp chrome rows grow with their text and `tools/menu_visual_drive.gd` was run clean there. Anything else read
## back or offered to `set_text_size()` is rejected, so a hand-edited file cannot set a factor nothing was checked at.
const TEXT_SIZES: Array[float] = [0.9, 1.0, 1.15, 1.3, 1.5]

## The stored text size; unset or not one of `TEXT_SIZES` reads as 1.0 (`DccTextSize` is then the identity). Applied by
## `DccShell.apply_text_size()`.
static func text_size() -> float:
	_ensure_loaded()
	var v := float(_cfg.get_value(_SEC_TEXT_SIZE, "scale", 1.0))
	for s in TEXT_SIZES:
		if is_equal_approx(s, v):
			return s
	return 1.0

## Stores the text size and saves. A value outside `TEXT_SIZES` is ignored, not stored.
static func set_text_size(v: float) -> void:
	for s in TEXT_SIZES:
		if is_equal_approx(s, v):
			_ensure_loaded()
			_cfg.set_value(_SEC_TEXT_SIZE, "scale", s)
			_save()
			return

# -- §2.5 Application > Theme --------------------------------------------------

## `dark` / `light` / `system`, `Preferences > Theme`'s own three rows.
##
## `system` is stored as the *mode*, not as the palette it resolved to:
## §2.5 calls Follow system a one-shot resolve rather than a live
## subscription, and storing the resolved bit instead would silently demote the
## choice to whichever palette the OS happened to be in the day it was picked.
const THEME_MODES: Array[String] = ["dark", "light", "system"]

## The stored Theme choice, one of `THEME_MODES`; unset or corrupt reads as
## `"dark"`. The mode, not the resolved palette (see `THEME_MODES`).
static func theme_mode() -> String:
	_ensure_loaded()
	var m := String(_cfg.get_value(_SEC_THEME, "mode", "dark"))
	return m if THEME_MODES.has(m) else "dark"

## Stores the Theme mode and saves. An unknown value is ignored. Does not
## re-theme the live shell; that is `DccTheme`'s job.
static func set_theme_mode(mode: String) -> void:
	if not THEME_MODES.has(mode):
		return
	_ensure_loaded()
	_cfg.set_value(_SEC_THEME, "mode", mode)
	_save()

# -- §2.5 Application > Units --------------------------------------------------

## `dcc_units.gd`'s `DccUnits` is the formatter; this is only the persisted
## choice, the same split `theme_mode()`/`DccTheme` above has.
##
## `DCC_SHELL_SPEC.md` §2.5's own table offers two (`km · mi`, `#calUnitSeg`);
## a third is here because the owner's ruling on `OUTSTANDING_WORK.md`'s
## PR-15 (`LARGE_ITEM_RULINGS.md`: "Build, and add nautical miles") asked for
## it outright -- a deviation from the spec's own row, recorded rather than
## made silently (`CLAUDE.md`).
const UNIT_MODES: Array[String] = ["km", "mi", "nmi"]

## The stored distance-unit mode, one of `UNIT_MODES`; unset or corrupt reads
## as `"km"`.
static func units_mode() -> String:
	_ensure_loaded()
	var m := String(_cfg.get_value(_SEC_UNITS, "mode", "km"))
	return m if UNIT_MODES.has(m) else "km"

## Stores the unit mode and saves. An unknown value is ignored. Does not
## re-render any readout; `DccUnits` formats them.
static func set_units_mode(mode: String) -> void:
	if not UNIT_MODES.has(mode):
		return
	_ensure_loaded()
	_cfg.set_value(_SEC_UNITS, "mode", mode)
	_save()

# -- City look (CITY_MAP_LOOK_SCOPE.md CL-1, Ruling EW Q2) ----------------------

## The two town styles. `ink` is the shipped ink-and-parchment plan; `map` is the map-illustration look
## (terrain ground, dark outlined roofs, stone wall and a full citadel). Ruling EW Q2: keep both.
const CITY_LOOKS: Array[String] = ["ink", "map"]

## Ground for `_SEC_CITY_LOOK`: one key, `style`. A per-user preference like the theme, never part of a world
## save (a world drawn by one user must open the same in another's style).
const _SEC_CITY_LOOK := "city_look"

## The stored town look, one of `CITY_LOOKS`. Unset or corrupt reads as `"map"`: Ruling FF item 2 (owner,
## 2026-11-15) made the map look the default. A stored `"ink"` is a user's own choice and is kept (only an
## absent or unknown value falls to the default). Before FF this default was `"ink"` so CL-1 moved no pixel.
static func city_look() -> String:
	_ensure_loaded()
	var v := String(_cfg.get_value(_SEC_CITY_LOOK, "style", "map"))
	return v if CITY_LOOKS.has(v) else "map"

## Stores the town look and saves. An unknown value is ignored, not stored. Does not redraw anything: the
## caller that changed it asks its own canvas to redraw (`UrbanLayoutDraw.look_is_map()` re-reads this on
## every draw, so no cache can go stale).
static func set_city_look(v: String) -> void:
	if not CITY_LOOKS.has(v):
		return
	_ensure_loaded()
	_cfg.set_value(_SEC_CITY_LOOK, "style", v)
	_save()

# -- Marker style (Ruling EW, owner request 2026-11-14: "Can you keep the old circle markers as an option") --------

## The two ways the map's markers are drawn and picked. `pins` is the teardrop of `shell/pin_marker.gd` (CL-2, the
## default); `circles` is the landmark's class ring from before CL-2, restored byte for byte from `d2a8b6a3^`'s
## `map_overlay.gd::_draw_landmark_ring`, with a ring-shaped footprint to match. The card, the Note section, the chips
## and the user-placed points of interest behave identically in both; only the shape and its hit footprint differ.
const MARKER_STYLES: Array[String] = ["pins", "circles", "icons", "painted"]

## The icon set a marker style draws, `{style: set}`: `icons` is the owner's flat two-colour pictogram pins
## (`icons/pins/glyph/`), `painted` the painted miniatures (`icons/pins/painted/`), both owner-supplied 2026-11-15 as
## teardrop options. `pins` and `circles` are the drawn shapes and have no set. Both icon styles draw TEARDROPS (not
## circles), so `markers_are_circles()` is false for them and every pin rule (tilt, hit footprint) applies.
const MARKER_ICON_SETS := {"icons": "glyph", "painted": "painted"}

## Ground for `_SEC_MARKER_STYLE`: one key, `style`. A per-user preference like the town look, never part of a world
## save (a map drawn by one user must open the same in another's style).
const _SEC_MARKER_STYLE := "marker_style"

## The stored marker style, one of `MARKER_STYLES`. Unset or corrupt reads as `"pins"`, the shipped default.
static func marker_style() -> String:
	_ensure_loaded()
	var v := String(_cfg.get_value(_SEC_MARKER_STYLE, "style", "pins"))
	return v if MARKER_STYLES.has(v) else "pins"

## Whether markers are drawn as circles. The one test every draw and every hit test asks, so no consumer reads the
## string itself and the picked footprint can never be the other style's.
static func markers_are_circles() -> bool:
	return marker_style() == "circles"

## The icon set the stored style draws (`"glyph"`, `"painted"`) or `""` for the drawn Pins and Circles. Passed as the
## `icon_set` argument of `PinMarker.draw_styled` / `hit_styled` by every caller, so the drawn and picked shapes read one answer.
static func marker_icon_set() -> String:
	return String(MARKER_ICON_SETS.get(marker_style(), ""))

## Ruling FD (`PIN_PALETTE_SCOPE.md` PP-3): the pin palette's recents row. Per user, never part of a world save (a map drawn by
## one user must open the same for another), so they live here with the other per-user preferences. `section = pin_palette`,
## key `recents` (an array of kind names, newest first).
const _SEC_PIN_PALETTE := "pin_palette"
## How many recents the row keeps (`PIN_PALETTE_SCOPE.md` PP-3: the last 8).
const PIN_RECENTS_MAX := 8

## The stored recents, newest first, at most `PIN_RECENTS_MAX`, strings only. Anything else in the file (a hand edit, an
## older build) is dropped rather than shown, so the row never holds a value the palette cannot draw.
static func pin_recents() -> Array:
	_ensure_loaded()
	var raw = _cfg.get_value(_SEC_PIN_PALETTE, "recents", [])
	var out: Array = []
	if raw is Array:
		for v in raw:
			if v is String and String(v) != "" and not out.has(v) and out.size() < PIN_RECENTS_MAX:
				out.append(String(v))
	return out

## Pushes `kind` to the front of the recents (moving it up when already there), trims to `PIN_RECENTS_MAX` and saves.
## An empty name is ignored.
static func pin_recent_push(kind: String) -> void:
	if kind == "":
		return
	_ensure_loaded()
	var cur := pin_recents()
	cur.erase(kind)
	cur.push_front(kind)
	while cur.size() > PIN_RECENTS_MAX:
		cur.pop_back()
	_cfg.set_value(_SEC_PIN_PALETTE, "recents", cur)
	_save()

## Stores the marker style and saves. An unknown value is ignored, not stored. Does not redraw anything: the caller
## asks its own canvas to redraw (every draw re-reads this, so no cache can go stale).
static func set_marker_style(v: String) -> void:
	if not MARKER_STYLES.has(v):
		return
	_ensure_loaded()
	_cfg.set_value(_SEC_MARKER_STYLE, "style", v)
	_save()

# -- §2.5 Graphics > relief exaggeration default -------------------------------

## The three rungs `Preferences > Graphics` offers. `render.rs`'s own tunable
## range is 0..12; these are the round multipliers the design asks for, not the
## full span -- the per-world slider (`render_workspace.gd`'s `exag`) is where
## a value between them is chosen.
const RELIEF_EXAG_CHOICES: Array[float] = [1.0, 2.0, 4.0]
## `render.rs`'s own `exag` in Natural Vibrant, the look a new world opens in (and in Satellite relief): 2.4 since
## 2026-12-27 (Ruling LC item 65), 3.4 before and still in the Quality tier and Antique looks. It is what an install
## renders with when this key has never been written. **Not one of the rungs**, deliberately: a
## default that silently rounded itself onto the nearest rung would change the
## shipped render the moment this preference existed, which is the opposite of
## what a default is for. Unset therefore reads as "the engine's", and the
## Graphics submenu says so on its own parent row.
const RELIEF_EXAG_ENGINE_DEFAULT := 2.4

## Whether the user has stored a relief-exaggeration default, so "unset" (the
## engine's own value) can be told from a chosen rung.
static func has_relief_exaggeration_default() -> bool:
	_ensure_loaded()
	return _cfg.has_section_key(_SEC_GRAPHICS, "exag")

## The stored relief-exaggeration default, or `RELIEF_EXAG_ENGINE_DEFAULT`
## when none was stored. Check `has_relief_exaggeration_default()` to know
## which of the two this is.
static func relief_exaggeration_default() -> float:
	_ensure_loaded()
	return float(_cfg.get_value(_SEC_GRAPHICS, "exag", RELIEF_EXAG_ENGINE_DEFAULT))

## Stores the relief-exaggeration default, clamped 0..12 (`render.rs`'s
## tunable range, per the comment on `RELIEF_EXAG_CHOICES`), and saves.
static func set_relief_exaggeration_default(v: float) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_GRAPHICS, "exag", clampf(v, 0.0, 12.0))
	_save()

## Erases the key rather than writing the default over it, for `reset_lighting_defaults
## ()`'s reason: a stored copy of a default is a default that cannot move.
static func clear_relief_exaggeration_default() -> void:
	_ensure_loaded()
	if _cfg.has_section_key(_SEC_GRAPHICS, "exag"):
		_cfg.erase_section_key(_SEC_GRAPHICS, "exag")
	_save()

# -- 3D capability gate (3D_VIEWPORT_SCOPE.md §4.2, milestone 3D-1) -------------

## The gate's last measured result (`View3DGate.run()`'s dictionary: the
## identity it was measured against, every control and workload number, and
## the classified tier), or an empty Dictionary when this install never ran
## it. Machine state for `_SEC_GPU`'s reason: it describes this device's GPU
## and driver, never a world, so it never enters a `.zip`.
## Empty means "never tested", and callers must read it that way: an absent
## result is not Off (`View3DGate.disclosure()` words the two differently).
static func view3d_result() -> Dictionary:
	_ensure_loaded()
	var v = _cfg.get_value(_SEC_VIEW3D, "result", {})
	return v if v is Dictionary else {}

## Stores a measured gate result and saves. Only `View3D` writes it, after a
## probe run; nothing writes a hand-made tier here.
static func set_view3d_result(r: Dictionary) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_VIEW3D, "result", r)
	_save()

## The tier the user forced (§4.4, `View3DGate.TIER_*`), or -1 for "use the
## measured tier". Stored separately from the result so a re-test never
## silently clears the user's choice, and a forced tier never overwrites what
## was measured.
static func view3d_forced_tier() -> int:
	_ensure_loaded()
	return int(_cfg.get_value(_SEC_VIEW3D, "forced", -1))

## Stores the forced tier (-1 clears it, back to the measured tier) and saves.
static func set_view3d_forced_tier(tier: int) -> void:
	_ensure_loaded()
	if tier < 0:
		if _cfg.has_section_key(_SEC_VIEW3D, "forced"):
			_cfg.erase_section_key(_SEC_VIEW3D, "forced")
	else:
		_cfg.set_value(_SEC_VIEW3D, "forced", tier)
	_save()

## **3D-2: the 3D view's vertical exaggeration preference**, `Preferences ▸
## Graphics ▸ 3D viewport defaults ▸ relief exaggeration` (`3D_VIEWPORT_SCOPE.md`
## §7 Q4; Ruling EB items 5 and 6): the scale each entry to 3D opens at, `fallback`
## when it was never set (the caller passes Ruling CT's true scale,
## `View3D.VERTICAL_EXAGGERATION_DEFAULT`, so this file restates no figure).
## Clamped to Ruling EB item 6's 1x..4x. Per install, never a world's.
## Written by the 3D card's HEIGHT row (`View3D.set_height()`) as it moves.
static func view3d_exaggeration(fallback: float) -> float:
	_ensure_loaded()
	if not _cfg.has_section_key(_SEC_VIEW3D, "exag"):
		return fallback
	return clampf(float(_cfg.get_value(_SEC_VIEW3D, "exag", fallback)), 1.0, 4.0)

## Stores the 3D view's exaggeration (clamped to 1x..4x) and saves.
static func set_view3d_exaggeration(v: float) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_VIEW3D, "exag", clampf(v, 1.0, 4.0))
	_save()

## Erases it, back to "never set" (`view3d_exaggeration()`'s fallback): for
## the acceptance probe, which declares and clears what it asserts on.
static func clear_view3d_exaggeration() -> void:
	_ensure_loaded()
	if _cfg.has_section_key(_SEC_VIEW3D, "exag"):
		_cfg.erase_section_key(_SEC_VIEW3D, "exag")
	_save()

## **§2.5's 3D detail**, `Preferences ▸ 3D detail` (`DCC_SHELL_SPEC.md` §2.5 "3D viewport defaults ▸ detail"; the
## reference's `#v3dDetail`, Standard / High / Ultra with High selected): 0, 1 or 2, `VIEW3D_DETAIL_DEFAULT` (High, the
## tier's own patch, which is what the 3D view drew before this setting existed) until set. Per install, never a
## world's. Read by `View3D` when it binds the quadtree (`View3DQuadtree.detail_verts`).
const VIEW3D_DETAIL_DEFAULT := 1

static func view3d_detail() -> int:
	_ensure_loaded()
	return clampi(int(_cfg.get_value(_SEC_VIEW3D, "detail", VIEW3D_DETAIL_DEFAULT)), 0, 2)

## Stores the 3D detail (clamped to 0..2) and saves.
static func set_view3d_detail(v: int) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_VIEW3D, "detail", clampi(v, 0, 2))
	_save()

## Erases it, back to the default (for probes, which clear what they assert on).
static func clear_view3d_detail() -> void:
	_ensure_loaded()
	if _cfg.has_section_key(_SEC_VIEW3D, "detail"):
		_cfg.erase_section_key(_SEC_VIEW3D, "detail")
	_save()

## **3D-4: the 3D view's LIGHT azimuth**, `Preferences ▸ Graphics ▸ 3D viewport
## defaults ▸ light` (`DCC_SHELL_SPEC.md` §2.5; the reference's `#v3dLightAz`,
## 0..360 in steps of 5). Stored only once the user moved the LIGHT row; while
## it is not (`has_view3d_light_az()` false), the 3D sun is the map's own and
## the drape is the 2D picture. Per install, never a world's.
static func has_view3d_light_az() -> bool:
	_ensure_loaded()
	return _cfg.has_section_key(_SEC_VIEW3D, "light_az")

## The stored azimuth in degrees (0..360), or `fallback` when none is stored.
static func view3d_light_az(fallback: float) -> float:
	_ensure_loaded()
	if not _cfg.has_section_key(_SEC_VIEW3D, "light_az"):
		return fallback
	return fposmod(float(_cfg.get_value(_SEC_VIEW3D, "light_az", fallback)), 360.0)

## Stores the azimuth (wrapped to 0..360) and saves.
static func set_view3d_light_az(v: float) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_VIEW3D, "light_az", fposmod(v, 360.0))
	_save()

## Erases it: the 3D sun follows the map's again (the LIGHT row's "Map sun").
static func clear_view3d_light_az() -> void:
	_ensure_loaded()
	if _cfg.has_section_key(_SEC_VIEW3D, "light_az"):
		_cfg.erase_section_key(_SEC_VIEW3D, "light_az")
	_save()

# -- The landmark filter and zoom law (owner, 2026-10-19) ----------------------
#
# Each value is stored only once the user changed it; `has_*` says whether it
# was, so a reader that finds nothing keeps the overlay's own default instead of
# a default restated here (the overlay is the one place those live).

## Whether the user has ever set the master Landmarks switch.
static func has_landmarks_visible() -> bool:
	_ensure_loaded()
	return _cfg.has_section_key(_SEC_LANDMARKS, "visible")

## The stored master switch. Only meaningful when `has_landmarks_visible()`.
static func landmarks_visible() -> bool:
	_ensure_loaded()
	return bool(_cfg.get_value(_SEC_LANDMARKS, "visible", true))

## Stores the master switch and saves.
static func set_landmarks_visible(on: bool) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_LANDMARKS, "visible", on)
	_save()

## The hidden landmark kinds (engine kind keys and `map_overlay.gd::LANDMARK_MANUAL_POI`).
## Empty when none is hidden or nothing was ever stored -- the same answer, since
## an empty hidden set IS the default. A malformed value reads as empty.
static func hidden_landmark_kinds() -> PackedStringArray:
	_ensure_loaded()
	var v = _cfg.get_value(_SEC_LANDMARKS, "hidden_kinds", PackedStringArray())
	if v is PackedStringArray:
		return v
	if v is Array:
		return PackedStringArray(v)
	return PackedStringArray()

## Stores the hidden set and saves. An empty set erases the key rather than
## storing `[]`, so "never changed" and "changed back" leave the file alike.
static func set_hidden_landmark_kinds(kinds: PackedStringArray) -> void:
	_ensure_loaded()
	if kinds.is_empty():
		if _cfg.has_section_key(_SEC_LANDMARKS, "hidden_kinds"):
			_cfg.erase_section_key(_SEC_LANDMARKS, "hidden_kinds")
	else:
		_cfg.set_value(_SEC_LANDMARKS, "hidden_kinds", kinds)
	_save()

## Whether the user has ever set the landmark zoom law switch.
static func has_landmark_zoom_law() -> bool:
	_ensure_loaded()
	return _cfg.has_section_key(_SEC_LANDMARKS, "zoom_law")

## The stored zoom law switch. Only meaningful when `has_landmark_zoom_law()`.
static func landmark_zoom_law() -> bool:
	_ensure_loaded()
	return bool(_cfg.get_value(_SEC_LANDMARKS, "zoom_law", true))

## Stores the zoom law switch and saves.
static func set_landmark_zoom_law(on: bool) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_LANDMARKS, "zoom_law", on)
	_save()

# -- §2.5 Tiles & LOD > Atlas cache > Size cap ---------------------------------

## GB, `0` for no cap -- the default, and what the atlas did before a cap
## existed. A ladder rather than a spinner for `GPU_VRAM_CHOICES`' reason: the
## number only ever gates whole baked chunks, so a free-form field would offer
## a precision the decision does not have.
const ATLAS_CAP_CHOICES: Array[float] = [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0]

## The tile-atlas cache size cap in GB; `0` (the default) means no cap.
static func atlas_cap_gb() -> float:
	_ensure_loaded()
	return maxf(0.0, float(_cfg.get_value(_SEC_ATLAS, "cap_gb", 0.0)))

## Stores the atlas cache cap in GB (negative floored to `0`) and saves.
static func set_atlas_cap_gb(gb: float) -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_ATLAS, "cap_gb", maxf(0.0, gb))
	_save()

# -- §2.6 Window > Save layout as... -------------------------------------------

## Named layout snapshots: `name -> {regions, domain, mode, rail_expanded,
## detent}`, exactly the dictionary `menus.gd` collects off the live shell.
##
## Machine state again, and more obviously so than the rest of this file: a
## layout is which docks *this screen* has room for. The built-in entry is not
## stored here at all -- `Reset layout` is code (`DccApp.toggle_region`'s
## `ID_WIN_RESET` branch), and a saved copy of it could go stale against the
## shell it resets.
static func layouts() -> Dictionary:
	_ensure_loaded()
	var raw = _cfg.get_value(_SEC_LAYOUT, "named", {})
	return raw if raw is Dictionary else {}

## Sorted, so menu order does not depend on save order -- a list that
## reshuffles itself as it grows cannot be used by muscle memory.
static func layout_names() -> Array:
	var names: Array = layouts().keys()
	names.sort()
	return names

## One saved layout by name, or an empty Dictionary if absent or not a
## Dictionary.
static func layout(name: String) -> Dictionary:
	var d = layouts().get(name, {})
	return d if d is Dictionary else {}

## Overwrites a same-named entry rather than duplicating it, the way
## `remember_project()` moves a repeat instead of appending one.
static func save_layout(name: String, data: Dictionary) -> void:
	var trimmed := name.strip_edges()
	if trimmed == "":
		return
	_ensure_loaded()
	var all := layouts()
	all[trimmed] = data
	_cfg.set_value(_SEC_LAYOUT, "named", all)
	_save()

## Deletes a saved layout by name and saves. An unknown name does nothing
## and does not save.
static func forget_layout(name: String) -> void:
	_ensure_loaded()
	var all := layouts()
	if not all.has(name):
		return
	all.erase(name)
	_cfg.set_value(_SEC_LAYOUT, "named", all)
	_save()

## Has the first-run seeding of `DccMenus.SEED_LAYOUTS` already happened on this
## install? One boolean beside `named`, in the same section, written once.
##
## **The flag exists because "is the list empty" is the wrong question.** An
## empty list is a state the user can reach deliberately -- forget all four
## seeds and it is empty again -- and a seeder that keyed on emptiness would
## put them straight back on the next launch, which is a delete that does not
## stick. It would also mean a user who keeps exactly one layout of their own
## never gets re-seeded while the user who keeps none is re-seeded forever:
## two different behaviours from one predicate that was never about seeding.
##
## So the recorded fact is *"seeding ran"*, not *"seeds are present"*. The two
## diverge the moment a user touches the list, and only the first one is what
## "seed once" means.
static func layouts_seeded() -> bool:
	_ensure_loaded()
	return bool(_cfg.get_value(_SEC_LAYOUT, "seeded", false))

## Records that first-run layout seeding ran (see `layouts_seeded()`) and saves.
## Nothing un-sets it, which is the point.
static func mark_layouts_seeded() -> void:
	_ensure_loaded()
	_cfg.set_value(_SEC_LAYOUT, "seeded", true)
	_save()

# -- §2.5 Application > Keyboard shortcuts -------------------------------------

## Rebindable menu accelerators. `DCC_SHELL_SPEC.md` §2.5: "Keyboard
## shortcuts… | Editable table, per-context." `GUI_GAP_REGISTER.md` PR-16/
## HE-02, owner-ruled build: *"A binding table in DccSettings, applied over
## the menu accelerators at build time. Per-context, not flat -- the same key
## means different things with a tool armed."*
##
## **Per-context means one `ConfigFile` section per context**, not one flat
## section keyed only by action -- so two contexts can use the same
## accelerator for different actions without this store ever having to tell
## them apart, which is the entire reason a flat table was ruled out.
## `SHORTCUT_CONTEXT_MENU` is the only context this pass populates:
## `menus.gd`'s seven Program menus, read and reapplied through the one
## function (`_bind_accelerator`) every accelerator in that file already
## passes through, so no second mechanism grows beside it.
##
## The shell has other real keyboard contexts -- `app.gd`'s armed-tool
## Escape/Backspace/Delete dispatch, the per-domain tool buttons' own
## `Shortcut`s (`dcc_widgets.gd`'s `_tools_row`, e.g. Freehand's bare `F`),
## the Layers popover's `1`-`8` -- named because `menus.gd`'s own header
## points at them, not guessed. **None of them read this store.** Rebinding
## them needs a pass that owns those files; this section is keyed by context
## rather than assumed to be the only one that will ever exist, so that pass
## adds its own section instead of reshaping this one.
const _SEC_SHORTCUTS_PREFIX := "shortcuts_"
## The context id for the Program-menu accelerators (the only populated
## context; see the block above).
const SHORTCUT_CONTEXT_MENU := "menu"

## The `ConfigFile` section name for one shortcut context
## (`_SEC_SHORTCUTS_PREFIX` + context), so contexts never share keys.
static func _shortcuts_section(context: String) -> String:
	return _SEC_SHORTCUTS_PREFIX + context

## `default_accel` back if the user never rebound `action_id` in `context`;
## the stored override otherwise. `action_id` is the menu system's own item
## id (`menus.gd`'s `ID_*` constants) -- already a stable, collision-checked
## namespace (see that file's own header on picking a free one), so this does
## not mint a second one just to have a config key.
static func shortcut_binding(context: String, action_id: int, default_accel: int) -> int:
	_ensure_loaded()
	var stored := int(_cfg.get_value(_shortcuts_section(context), str(action_id), default_accel))
	## F13 (owner findings 2026-11-21, "Left Control brings up the Vault menu"): an accelerator whose key is a
	## bare modifier (Ctrl, Shift, Alt, Meta held with no letter) matches the press of that modifier itself, so a
	## stored one (the capture dialog accepted them before its 2026-09-06 guard, and a settings file keeps them)
	## fires its row on every Ctrl tap and eats Ctrl+S and Ctrl+Z's lead-in. Never applied: the shipped default is.
	if (stored & KEY_CODE_MASK) in [KEY_CTRL, KEY_SHIFT, KEY_ALT, KEY_META]:
		return default_accel
	return stored

## Whether the user has stored a rebind for this action, so a caller can show
## "not the shipped key" and a way back -- the same distinction
## `has_lighting_default()` makes and `shortcut_binding()`'s return value
## alone cannot show.
static func has_shortcut_override(context: String, action_id: int) -> bool:
	_ensure_loaded()
	return _cfg.has_section_key(_shortcuts_section(context), str(action_id))

## Stores a rebound accelerator for `action_id` in `context` and saves. `accel`
## is the menu system's accelerator int and must not be `0` (the dialog's own
## "no shortcut" spelling; see `shortcuts_dialog.gd`'s capture guard). Duplicate
## bindings are not rejected here; the dialog reports them and never blocks.
static func set_shortcut_binding(context: String, action_id: int, accel: int) -> void:
	_ensure_loaded()
	_cfg.set_value(_shortcuts_section(context), str(action_id), accel)
	_save()

## Back to the shipped default for one action -- erases the key rather than
## writing the default value over it, `clear_relief_exaggeration_default()`'s
## reason: a stored copy of a default cannot follow the default if it moves.
static func clear_shortcut_binding(context: String, action_id: int) -> void:
	_ensure_loaded()
	var section := _shortcuts_section(context)
	if _cfg.has_section_key(section, str(action_id)):
		_cfg.erase_section_key(section, str(action_id))
		_save()

## `Preferences ▸ Keyboard shortcuts… ▸ Restore all to defaults`, one context
## at a time -- never every context in the file, so resetting the menu table
## can never reach into a different context's store once one exists.
static func reset_shortcuts(context: String) -> void:
	_ensure_loaded()
	var section := _shortcuts_section(context)
	if _cfg.has_section(section):
		_cfg.erase_section(section)
		_save()

# -- The optional LLM assistant (LLM_ASSISTANT_SCOPE.md s.5, milestone LLM-2) --------

## Every `[llm]` key that may exist, with its shipped default. **This table is the
## whole allow-list**: `set_llm_value()` refuses any other key, so no code path can
## write an API key (or anything else) into `cartalith_settings.cfg` by typing a new
## key name. A test (`_llmset_probe.gd`) reads the file back and greps it for the key
## it just entered. The key's own home is `WorldGen.llm_key_save` (OS credential store)
## or an environment variable the user set; neither is this file.
##
## **Defaults are the scope's s.5 table: everything off, nothing chosen.** An empty
## `preset_id`, `base_url` or `model` is "not set" and the gate refuses it; there is no
## default provider, address or model name.
const LLM_DEFAULTS := {
	"enabled": false,          ## master switch; off means zero sockets
	"net_hint_seen": false,    ## Android: the one-time "check Wi-Fi data usage" note was shown (display-only; not in any profile)
	"prose": false,            ## Prose and Vault assist (LLM-3)
	"commands": false,         ## view / layer / parameter commands (LLM-5, LLM-6)
	"edit": false,             ## sculpt / paint edit actions (LLM-5, LLM-7); its own switch
	"conv_save": false,        ## PC-6 (PQ5, Ruling DY): save the assistant conversation inside the world file; OFF until answered
	"conv_save_asked": false,  ## PC-6: the first-use card (or the settings switch) has been answered, so the card is not shown again
	"regen_on_apply": true,    ## Ruling DS: Apply on a setting proposal also rebuilds the world (owner wants ON); global, not per profile
	"local_allowed": false,    ## localhost and LAN endpoints
	"remote_allowed": false,   ## hosted endpoints
	"preset_id": "",           ## a `WorldGen.llm_presets()` id, or ""
	"base_url": "",
	"model": "",               ## free text, never a list
	"key_source": "env",       ## "env" or "store"; never a file
	"env_var": "CART_LLM_KEY", ## the variable NAME, not a key
	"token_counter": true,     ## visible by default; no cap is enforced (Ruling DD Q8)
	"token_cap": 0,            ## OPTIONAL opt-in cap on reported tokens this session; 0 = OFF (the default)
	"gpu_override": "automatic", ## Ruling DF: automatic / always / never
	"ctx_entity": false,       ## context source: current entity
	"ctx_selection": false,    ## context source: selection
	"ctx_notes": false,        ## context source: named Vault notes
	"ctx_params": false,       ## context source: generation parameters (LLM-6a/6b; Ruling DI P3: its own box, off until ticked)
	## LLM-7 (scope s.5c): the painted region's shape and measured heights, for an edit request. Its own box,
	## off until ticked. Carried by profiles as the SEVENTH "Send" tick since Ruling FW item 3 (owner,
	## 2026-11-17, answering E12), which DELIBERATELY REVERSED the earlier omission: it is off in both
	## built-in profiles and every new or duplicated one, and a profile stored before it existed loads it
	## off. Switching to a profile that has it ticked therefore turns region sending on, which the consent
	## card lists. An edit request is local-only whatever the profile (owner question E3's default).
	"ctx_region": false,
	## RK-5/RK-6 (Rulings DM and DN): the knowledge base is two SEPARATE context sources, both off until
	## ticked (K1), and each is searched only for the words of a request. A hosted endpoint additionally
	## needs the per-endpoint opt-in below (K2).
	"ctx_rag_world": false,    ## context source: world data found by search
	"ctx_rag_vault": false,    ## context source: Vault notes found by search
	"rag_pre": "auto",         ## search before the model call: "auto" (on for a local endpoint), "on" or "off" (K6)
	"rag_tools": true,         ## offer the model the three search tools (K6); only matters when a source is ticked
	## AC-4 (`ASSISTANT_ACTIONS_PROPOSAL.md` s.3.4, AQ4): before the first turn of a Commands request the app
	## searches the action catalogue for the user's words and puts the top five hits, already described, in
	## the message. ON by default (2026-11-08, `tests/ac4_live.rs` on a local qwen3-14b: on the 20 AC-0 tasks the
	## catalogue can answer, the Commands pack alone scored 11 and 12 of 20 in two runs and pack plus
	## pre-retrieval 16 and 17; `ASSISTANT_ACTIONS_PROPOSAL.md`'s AC-4 notes and `STATUS.md` carry the table).
	## It sends catalogue text only, never the world, and a person can turn it off in Assistant settings.
	## Not a profile key: a profile switch never changes it.
	"actions_pre": true,
	## The model's context window in tokens, for the request-size guard (`action_tools::check_budget`): 0 means
	## "not set", and Rust then assumes the 12 288 design window (Ruling FX; the preset's context), never "unlimited". There is no control for
	## it yet; a profile that runs smaller sets it here (`_ac4_probe.gd` does, to exercise the guard).
	"context_tokens": 0,
	## Ruling DQ (profiles): the live values a profile writes. They are ordinary settings, so every
	## existing reader keeps working; the active profile mirrors them (`LlmProfiles`).
	"thinking": "default",     ## "default" sends nothing extra; "none" asks a reasoning model not to think (the preset's known field only)
	"max_tokens": 0,           ## a pinned reply cap in tokens; 0 = not pinned (each task's own cap)
	"retry_limit": 1,          ## automatic retries after a transient failure: 0 or 1 (never more, scope s.4 rule 7)
	"key_account": "",         ## the credential-store ENTRY NAME the key is read from and saved under ("" = the provider id, as before profiles). A name, never a key
}

## The `[llm]` keys a profile carries (`cartalith_llm::profiles::Profile::live`). Writing one of these
## writes it THROUGH to the active profile (`profile_hook`), so the profile always equals what the
## settings window shows. `key_account` is deliberately not here: a profile owns its account, the
## window never edits it.
const LLM_PROFILE_KEYS := ["preset_id", "base_url", "model", "thinking", "max_tokens", "retry_limit", "gpu_override",
	"ctx_entity", "ctx_selection", "ctx_notes", "ctx_params", "ctx_rag_world", "ctx_rag_vault", "ctx_region"]

## Set by `LlmProfiles.install`: called (no arguments) after a profile-carried `[llm]` key was written
## outside a profile switch, so the active profile follows. Unset in a build or probe without profiles.
static var profile_hook := Callable()
## True while `LlmProfiles` is applying a whole profile: the hook must not write the half-applied
## state back into the profile it is reading from.
static var profile_applying := false

## The conditional Assistant chip's change notice (`CUSTOM_QUICK_BAR_SCOPE.md` s.5, milestone CQ-7,
## Ruling DH Q6). `DccSettings` is static and has no signals of its own, so the chip's two homes (the
## quick cluster and, on the next arm, the ring dock) need one place to hear "an input of the Assistant
## chip's state changed". Every writer of those inputs -- `set_llm_value`, `llm_add_consent`,
## `llm_withdraw_consent`, `set_quick_bar_value("assistant_button")` and, from the settings window,
## `notify_assistant_state()` after a key is saved or forgotten -- emits it synchronously, so the chip
## follows the setting in the same call, well inside the scope's one-process-frame bar. It carries no
## data: a listener re-reads the state (`AssistantChip.state_for_app`). It never reads a secret.
class AssistantHub extends RefCounted:
	signal changed

static var assistant_hub := AssistantHub.new()

## Announces that an input of the Assistant chip's state may have changed (a key saved or forgotten
## in the OS credential store is the one input that is not stored in `cartalith_settings.cfg`).
static func notify_assistant_state() -> void:
	assistant_hub.changed.emit()

## The stored value of one `[llm]` key, else its `LLM_DEFAULTS` entry. An unknown
## key is a bug in the caller and returns `null` so it cannot be mistaken for a
## value. A stored value of the wrong type reads as the default (a hand-edited file
## can make the feature more closed, never more open: every boolean defaults off
## except the display-only `token_counter`).
static func llm_value(key: String):
	if not LLM_DEFAULTS.has(key):
		return null
	_ensure_loaded()
	var dflt = LLM_DEFAULTS[key]
	var v = _cfg.get_value(_SEC_LLM, key, dflt)
	return v if typeof(v) == typeof(dflt) else dflt

## Stores one `[llm]` key and saves. **Refuses a key not in `LLM_DEFAULTS` or a value
## of the wrong type** (returns false, writes nothing): that refusal is what keeps a
## secret out of the file. Text is stored trimmed.
static func set_llm_value(key: String, value) -> bool:
	if not LLM_DEFAULTS.has(key) or typeof(value) != typeof(LLM_DEFAULTS[key]):
		return false
	_ensure_loaded()
	_cfg.set_value(_SEC_LLM, key, String(value).strip_edges() if value is String else value)
	_save()
	## Write-through to the active profile (Ruling DQ), after the value is stored so the hook reads it.
	if not profile_applying and profile_hook.is_valid() and LLM_PROFILE_KEYS.has(key):
		profile_hook.call()
	notify_assistant_state()
	return true

## Stores several `[llm]` keys in one save and one notice (a profile switch writes fifteen).
## **All or nothing**: if any key is outside `LLM_DEFAULTS` or of the wrong type, nothing is written
## and false is returned. Does NOT call the profile hook (the caller is the profile logic).
static func set_llm_values(values: Dictionary) -> bool:
	for k in values:
		if not LLM_DEFAULTS.has(k) or typeof(values[k]) != typeof(LLM_DEFAULTS[k]):
			return false
	_ensure_loaded()
	for k in values:
		var v = values[k]
		_cfg.set_value(_SEC_LLM, k, String(v).strip_edges() if v is String else v)
	_save()
	notify_assistant_state()
	return true

## The stored profile text (`cartalith_llm::profiles`), or "" when none was ever stored. Not secret.
static func llm_profiles_data() -> String:
	_ensure_loaded()
	var v = _cfg.get_value(_SEC_LLM_PROFILES, "data", "")
	return v if v is String else ""

## Stores the profile text. **Refuses (false, nothing written)** anything that is not a String or is
## over `LLM_PROFILES_MAX_BYTES`. Does not validate the content: `cartalith-llm` parses it tolerantly
## on every read, and no code path can put a key here because the type that writes it has no key field.
static func set_llm_profiles_data(text) -> bool:
	if typeof(text) != TYPE_STRING or String(text).to_utf8_buffer().size() > LLM_PROFILES_MAX_BYTES:
		return false
	_ensure_loaded()
	_cfg.set_value(_SEC_LLM_PROFILES, "data", text)
	_save()
	notify_assistant_state()
	return true

## The account the key is saved under and read from for the CURRENT settings: the active profile's own
## entry, else the provider id (where keys lived before profiles). Mirrors `llm_bridge.rs::account_for`.
static func llm_key_account() -> String:
	var own := String(llm_value("key_account"))
	return own if own != "" else String(llm_value("preset_id"))

## The dictionary `WorldGen.llm_authorize` reads: only the gate-relevant keys.
static func llm_gate_dict() -> Dictionary:
	var d := {}
	for k in ["enabled", "prose", "commands", "edit", "local_allowed", "remote_allowed",
			"preset_id", "base_url", "model", "key_source", "env_var", "token_cap", "ctx_params", "ctx_region", "thinking", "key_account",
			"ctx_rag_world", "ctx_rag_vault", "rag_pre", "rag_tools", "ctx_selection", "actions_pre"]:
		d[k] = llm_value(k)
	## The hosted endpoints the user allowed knowledge search for (K2); Rust compares the endpoint's
	## origin with this list and uses no source for a hosted endpoint that is not in it.
	d["rag_hosted_origins"] = llm_rag_hosted_origins()
	return d

## The hosted origins the user opted in to knowledge search for (K2). Not secret.
static func llm_rag_hosted_origins() -> PackedStringArray:
	_ensure_loaded()
	return _string_list(_cfg.get_value(_SEC_LLM, "rag_hosted_origins", PackedStringArray()))

## Allows or forbids knowledge search for `origin` (a hosted endpoint). An empty origin is ignored.
static func llm_set_rag_hosted(origin: String, allowed: bool) -> void:
	if origin == "":
		return
	var list := llm_rag_hosted_origins()
	if allowed and not list.has(origin):
		list.append(origin)
	elif not allowed and list.has(origin):
		list.remove_at(list.find(origin))
	else:
		return
	_ensure_loaded()
	if list.is_empty():
		if _cfg.has_section_key(_SEC_LLM, "rag_hosted_origins"):
			_cfg.erase_section_key(_SEC_LLM, "rag_hosted_origins")
	else:
		_cfg.set_value(_SEC_LLM, "rag_hosted_origins", list)
	_save()
	notify_assistant_state()

## The origins the user has consented to (`scheme://host[:port]`, from
## `WorldGen.llm_endpoint_info`). Consent is per endpoint (scope LLM-2: "appears before
## the first call to each new endpoint"). Not secret.
static func llm_consented_origins() -> PackedStringArray:
	_ensure_loaded()
	return _string_list(_cfg.get_value(_SEC_LLM, "consented_origins", PackedStringArray()))

## Records consent for `origin` (never duplicating it) and saves. An empty origin is
## ignored: consent with nothing named is not consent.
static func llm_add_consent(origin: String) -> void:
	if origin == "":
		return
	var list := llm_consented_origins()
	if list.has(origin):
		return
	list.append(origin)
	_ensure_loaded()
	_cfg.set_value(_SEC_LLM, "consented_origins", list)
	_save()
	notify_assistant_state()

## Withdraws consent for `origin`, or for every endpoint when `origin` is `""`. The
## next request to a withdrawn endpoint asks again.
static func llm_withdraw_consent(origin: String = "") -> void:
	_ensure_loaded()
	## Withdrawing consent for an endpoint also withdraws its knowledge-search opt-in (K2): the card
	## that named what is sent is no longer agreed to.
	if origin == "":
		for o in llm_rag_hosted_origins():
			llm_set_rag_hosted(o, false)
	else:
		llm_set_rag_hosted(origin, false)
	var list := llm_consented_origins()
	if origin == "":
		list = PackedStringArray()
	elif list.has(origin):
		list.remove_at(list.find(origin))
	else:
		return
	if list.is_empty():
		if _cfg.has_section_key(_SEC_LLM, "consented_origins"):
			_cfg.erase_section_key(_SEC_LLM, "consented_origins")
	else:
		_cfg.set_value(_SEC_LLM, "consented_origins", list)
	_save()
	notify_assistant_state()

# -- The custom quick bar (CUSTOM_QUICK_BAR_SCOPE.md s.3.4, milestone CQ-1, Ruling DH) ----

## The schema version this build writes. A stored `version` above it (a newer build's
## file) or of the wrong type is read as an EMPTY section, and is not rewritten until
## the user next edits -- a downgrade must never destroy a newer build's pins.
const QUICK_BAR_VERSION := 1
## Pin caps, Ruling DH Q5: 24 in the bar and 4 in the ring dock are labelled judgements;
## 9 per shared sub-ring is the geometric ceiling `radial_ring.gd` documents (a sub-ring
## of n slots clears its neighbours only up to n = 9). Enforced on READ as well as write,
## so a hand-edited file cannot overfill a surface.
const QUICK_BAR_MAX_BAR := 24
const QUICK_BAR_MAX_DOCK := 4
const QUICK_BAR_MAX_SHARE := 9
## The domains a `bar` or `dock` pin may be limited to (CQ-8, Ruling EH item 3, scope Q1): the shell's own
## domain ids, in the order the window lists them. A pin with NO `d` key is shown in all of them -- which is
## exactly what every pin stored before CQ-8 meant, so there is nothing to migrate and no value invented:
## `d` is OMITTED while a pin is unrestricted (`MISTAKES.md`, "Return, marshal or default a value that can
## be absent") and is stored only as a non-empty proper subset. Schema version stays 1: `d` is additive, and
## a build without CQ-8 reads the pin as unrestricted (it drops `d` on its next write; the pin itself is kept).
const QUICK_BAR_DOMAINS := ["world", "civilization", "cartography"]
## Every `[quick_bar]` key that may exist, with its shipped default. **This table is the
## whole allow-list**, as `LLM_DEFAULTS` is for `[llm]`: `quick_bar_value()` answers only
## these and `set_quick_bar_value()` writes only the four user-settable ones (`version` is
## the format's, not the user's). The shipped bar is EMPTY (Ruling DH Q4): there is no
## seeded list, so no default pin can go stale against the menus.
const QUICK_BAR_DEFAULTS := {
	"version": 1,
	"bar": [],                 ## ordered {k, t} pins, <= QUICK_BAR_MAX_BAR
	"dock": [],                ## ordered {k, t} pins under the cartwheel, <= QUICK_BAR_MAX_DOCK
	"share": {},               ## "<domain>.<DIR>" -> ordered {k, t} pins appended to that sub-ring
	"replace": {},             ## "<domain>.<DIR>" -> ONE {k, t} pin that REPLACES that diagonal's built-in slot (Ruling FL item 2b)
	"assistant_button": true,  ## the user's switch for the conditional Assistant chip (CQ-7)
}
## The user-settable keys and the Variant type each must carry.
const _QUICK_BAR_WRITABLE := {
	"bar": TYPE_ARRAY,
	"dock": TYPE_ARRAY,
	"share": TYPE_DICTIONARY,
	"replace": TYPE_DICTIONARY,
	"assistant_button": TYPE_BOOL,
}

## Whether `[quick_bar]` can be read at all: an absent `version` (a file from before the
## feature, or a section without one) is fine; a present one must be an int no newer
## than `QUICK_BAR_VERSION`.
static func _quick_bar_readable() -> bool:
	_ensure_loaded()
	if not _cfg.has_section_key(_SEC_QUICK_BAR, "version"):
		return true
	var v = _cfg.get_value(_SEC_QUICK_BAR, "version")
	return typeof(v) == TYPE_INT and int(v) >= 1 and int(v) <= QUICK_BAR_VERSION

## Ruling IK, IA-0 (`MENU_REORGANISATION_PROPOSAL.md`, "Migration rule" (iii)): stored pin key -> the key the same
## command has now, applied on every read of a `[quick_bar]` list (`_scan_pins`), so a pin survives a change of key.
## One hop: a later move edits the earlier entry's target rather than chaining. **Empty at IA-0, measured, not
## assumed:** IA-0 gave every row that runs nothing an id from `DccMenus.ID_NO_COMMAND_FIRST` up and moved Export
## atlas from 82 to 89; neither changed a pinnable row's key (the 106 pinnable keys before it are all present, unchanged,
## after it; `tools/x18_pin_drive.gd`'s KEY lines, 2026-11-29), and no row uses the `menu:<group>/<id>` form
## (`CommandIndex._disambiguate_pin_keys` renamed 0). A key with no row is not an entry here: it stays and renders
## greyed with its stored title (rule (iv)). Must never map a key to one that names a different command.
## **IA-3's three entries**, each a door removed while its command lives on under another key: `menu:17` (File ▸
## Change locations…) opens the dialog `menu:56` (Preferences ▸ Storage locations…) opens; `menu:727` (Story ▸ Draw a
## conflict) armed the tool `tool:conflict` arms; `dock:civilization.generation_rules` (IA-2's declared row) runs the
## window Records ▸ RULES ▸ Generation rules… (`menu:740`) opens. Moved rows keep their ids, so no other key moved;
## the dropped unbuilt rows (Print sheet, the GPU radios, the Sources & validation gaps) map nowhere: rule (iv).
const PIN_KEY_MOVES := {
	"menu:17": "menu:56",
	"menu:727": "tool:conflict",
	"dock:civilization.generation_rules": "menu:740",
}

## `key` after `PIN_KEY_MOVES` (or `moves`, the seam `_pinmoves_probe.gd` tests the rule through); unchanged when no
## entry names it.
static func moved_pin_key(key: String, moves: Dictionary = PIN_KEY_MOVES) -> String:
	return String(moves.get(key, key))

## `raw` as a clean pin list: only well-formed `{k: non-empty String, t: String}` entries,
## a repeated `k` dropped after its first occurrence, cut to `cap`. A malformed entry is
## DROPPED, never repaired into a plausible one (`MISTAKES.md`: never encode "no value" as
## a plausible value); a pin whose command no longer exists is NOT malformed and is kept --
## the chip then shows "not in this build" and the user's pin survives a build that lacks
## the menu row. A missing or non-string `t` reads as "" (no title recorded).
## `with_domains` keeps a pin's valid `d` (CQ-8); the `share` map passes false (its diagonal already names
## its domain). The dropped and the repaired are COUNTED by `_scan_pins`, never silent (`quick_bar_notices`).
static func _clean_pins(raw, cap: int, with_domains: bool = true) -> Array:
	return _scan_pins(raw, cap, with_domains)["pins"]

## True when `d` is a usable per-domain list: a non-empty Array of distinct ids from `QUICK_BAR_DOMAINS`.
## A list naming all three is valid on read and is stored as no `d` at all (`_scan_pins`).
static func _domains_valid(d) -> bool:
	if typeof(d) != TYPE_ARRAY or (d as Array).is_empty():
		return false
	var seen := {}
	for x in d:
		if typeof(x) != TYPE_STRING or not QUICK_BAR_DOMAINS.has(String(x)) or seen.has(String(x)):
			return false
		seen[String(x)] = true
	return true

## `d` in `QUICK_BAR_DOMAINS` order (so equal sets compare equal).
static func _domains_sorted(d: Array) -> Array:
	var out: Array = []
	for dom in QUICK_BAR_DOMAINS:
		if d.has(dom):
			out.append(dom)
	return out

## The body of `_clean_pins`, also reporting what it had to do: `{pins, dropped, bad_domains}` where `dropped`
## is how many entries were unusable and left out (not a dictionary, no key, a repeated key) and
## `bad_domains` the titles (else keys) of pins whose `d` was present but unreadable (wrong type, empty,
## an unknown or repeated id) and so were kept as UNRESTRICTED pins -- the choice that can show a pin too
## widely but never hide the user's pin from every domain. A `d` naming all three domains is normalised to no `d`.
static func _scan_pins(raw, cap: int, with_domains: bool = true, moves: Dictionary = PIN_KEY_MOVES) -> Dictionary:
	var out: Array = []
	var dropped := 0
	var bad: Array = []
	if typeof(raw) != TYPE_ARRAY:
		return {"pins": out, "dropped": 0, "bad_domains": bad}
	var seen := {}
	for e in raw:
		if out.size() >= cap:
			break
		if typeof(e) != TYPE_DICTIONARY:
			dropped += 1
			continue
		var k = (e as Dictionary).get("k")
		if typeof(k) != TYPE_STRING or String(k) == "" or seen.has(String(k)):
			dropped += 1
			continue
		k = moved_pin_key(String(k), moves)
		if seen.has(String(k)):
			dropped += 1   ## an old key and its new key both stored: one pin, kept where it first stood
			continue
		var t = (e as Dictionary).get("t", "")
		seen[String(k)] = true
		var pin := {"k": String(k), "t": String(t) if typeof(t) == TYPE_STRING else ""}
		if with_domains and (e as Dictionary).has("d"):
			var d = (e as Dictionary)["d"]
			if not _domains_valid(d):
				bad.append(String(pin["t"]) if String(pin["t"]) != "" else String(pin["k"]))
			elif (d as Array).size() < QUICK_BAR_DOMAINS.size():
				pin["d"] = _domains_sorted(d)
		out.append(pin)
	return {"pins": out, "dropped": dropped, "bad_domains": bad}

## True when `key` is a `share` key: `<domain>.<DIR>` with a lowercase domain id and one of
## the four diagonals (the cardinals are global and fixed, scope s.4.2).
static func _is_share_key(key) -> bool:
	if typeof(key) != TYPE_STRING:
		return false
	var parts := String(key).split(".")
	if parts.size() != 2 or parts[0] == "" or parts[0] != parts[0].to_lower():
		return false
	return ["NW", "NE", "SE", "SW"].has(parts[1])

## `raw` as a clean share map (see `_is_share_key`, `_clean_pins`, `QUICK_BAR_MAX_SHARE`);
## a diagonal left with no pins is omitted.
static func _clean_share(raw) -> Dictionary:
	var out := {}
	if typeof(raw) != TYPE_DICTIONARY:
		return out
	for k in raw:
		if not _is_share_key(k):
			continue
		var pins := _clean_pins(raw[k], QUICK_BAR_MAX_SHARE, false)
		if not pins.is_empty():
			out[String(k)] = pins
	return out

## `raw` as a clean replacement map (Ruling FL item 2b): `"<domain>.<DIR>"` -> one `{k, t}` pin, for a
## diagonal of one of the three domains. A malformed entry or an unknown diagonal is DROPPED, never repaired
## into a plausible one (`MISTAKES.md`); a pin whose command no longer exists is kept (the slot then says "No
## longer available" and the user can put the built-in back).
static func _clean_replace(raw) -> Dictionary:
	var out := {}
	if typeof(raw) != TYPE_DICTIONARY:
		return out
	for k in raw:
		if not _is_share_key(k) or not QUICK_BAR_DOMAINS.has(String(k).split(".")[0]):
			continue
		var pins := _clean_pins([raw[k]], 1, false)
		if pins.size() == 1:
			out[String(k)] = pins[0]
	return out

## The stored value of one `[quick_bar]` key, else its default; `null` for a key outside
## `QUICK_BAR_DEFAULTS` (a caller bug, never confusable with a value). A value of the wrong
## type, a section with an unreadable `version`, or an over-cap list reads as empty or cut,
## never as an error. Always a copy: mutating it changes nothing stored.
static func quick_bar_value(key: String):
	if not QUICK_BAR_DEFAULTS.has(key):
		return null
	_ensure_loaded()
	var dflt = QUICK_BAR_DEFAULTS[key]
	if key == "version":
		return QUICK_BAR_VERSION if _quick_bar_readable() else 0
	if not _quick_bar_readable() or not _cfg.has_section_key(_SEC_QUICK_BAR, key):
		return dflt.duplicate(true) if typeof(dflt) in [TYPE_ARRAY, TYPE_DICTIONARY] else dflt
	var v = _cfg.get_value(_SEC_QUICK_BAR, key)
	match key:
		"bar":
			return _clean_pins(v, QUICK_BAR_MAX_BAR)
		"dock":
			return _clean_pins(v, QUICK_BAR_MAX_DOCK)
		"share":
			return _clean_share(v)
		"replace":
			return _clean_replace(v)
	return v if typeof(v) == typeof(dflt) else dflt

## Whether the user has ever stored `key` in a readable section. The Customise window can
## then say "never configured" for a missing list and "empty" for a stored `[]`
## (`MISTAKES.md`: omit rather than default a value that can be absent).
static func has_quick_bar_value(key: String) -> bool:
	if not QUICK_BAR_DEFAULTS.has(key):
		return false
	_ensure_loaded()
	return _quick_bar_readable() and _cfg.has_section_key(_SEC_QUICK_BAR, key)

## Stores one `[quick_bar]` key and saves. **Refuses -- returns false and writes nothing --
## a key outside the four user-settable ones, a value of the wrong type, a malformed or
## repeated pin, or a list over its cap.** The first user edit after an unreadable
## (newer-version) section replaces that section; reading it never did. Writing an EMPTY
## list is a real write: clearing the last pin must persist, or the old list reappears on
## the next launch (`MISTAKES.md`, "Gate a write on is there anything to save").
static func set_quick_bar_value(key: String, value) -> bool:
	if not _QUICK_BAR_WRITABLE.has(key) or typeof(value) != int(_QUICK_BAR_WRITABLE[key]):
		return false
	match key:
		"bar", "dock":
			var cap := QUICK_BAR_MAX_BAR if key == "bar" else QUICK_BAR_MAX_DOCK
			if not _pins_valid(value, cap):
				return false
			value = _clean_pins(value, cap)
		"share":
			for k in value:
				if not _is_share_key(k) or typeof(value[k]) != TYPE_ARRAY \
						or not _pins_valid(value[k], QUICK_BAR_MAX_SHARE):
					return false
			value = _clean_share(value)
		"replace":
			if not _replace_valid(value):
				return false
			value = _clean_replace(value)
	_ensure_loaded()
	if not _quick_bar_readable():
		_cfg.erase_section(_SEC_QUICK_BAR)
	_cfg.set_value(_SEC_QUICK_BAR, "version", QUICK_BAR_VERSION)
	_cfg.set_value(_SEC_QUICK_BAR, key, value)
	_save()
	if key == "assistant_button":
		notify_assistant_state()
	return true

## The write-side strictness of `replace`: every key a diagonal of a known domain and every value one
## well-formed `{k, t}` pin (the lenient read side is `_clean_replace`).
static func _replace_valid(raw) -> bool:
	if typeof(raw) != TYPE_DICTIONARY:
		return false
	for k in raw:
		if not _is_share_key(k) or not QUICK_BAR_DOMAINS.has(String(k).split(".")[0]):
			return false
		if typeof(raw[k]) != TYPE_DICTIONARY or not _pins_valid([raw[k]], 1):
			return false
	return true

## True when `raw` is an Array of at most `cap` well-formed pins with no repeated `k` --
## the WRITE-side strictness; `_clean_pins` is the lenient read side.
static func _pins_valid(raw, cap: int) -> bool:
	if typeof(raw) != TYPE_ARRAY or (raw as Array).size() > cap:
		return false
	var seen := {}
	for e in raw:
		if typeof(e) != TYPE_DICTIONARY:
			return false
		var k = (e as Dictionary).get("k")
		var t = (e as Dictionary).get("t")
		if typeof(k) != TYPE_STRING or String(k) == "" or typeof(t) != TYPE_STRING or seen.has(String(k)):
			return false
		## CQ-8: a `d` that is present must be usable (all three is accepted and written as no `d`).
		if (e as Dictionary).has("d") and not _domains_valid(e["d"]):
			return false
		seen[String(k)] = true
	return true

## Appends a pin to the `"bar"` or `"dock"` list. Answers "" on success, else the reason it
## was refused (shown to the user verbatim, scope s.3.5: "refused with the reason, not
## silently dropped"). `title` is the command's title at pin time, the display fallback for
## a pin whose command is gone.
static func quick_bar_add(list: String, pin_key: String, title: String, domains: Array = []) -> String:
	if list != "bar" and list != "dock":
		return "Unknown list '%s'." % list
	if not domains.is_empty() and not _domains_valid(domains):
		return "A pin can be shown only in the World, Civilization and Cartography domains, at least one."
	if pin_key == "":
		return "Nothing to pin."
	var cur: Array = quick_bar_value(list)
	for e in cur:
		if String(e["k"]) == pin_key:
			return "Already pinned."
	var cap := QUICK_BAR_MAX_BAR if list == "bar" else QUICK_BAR_MAX_DOCK
	if cur.size() >= cap:
		return "The %s holds at most %d pins; remove one first." % ["quick bar" if list == "bar" else "ring dock", cap]
	var pin := {"k": pin_key, "t": title}
	if not domains.is_empty() and domains.size() < QUICK_BAR_DOMAINS.size():
		pin["d"] = _domains_sorted(domains)
	cur.append(pin)
	return "" if set_quick_bar_value(list, cur) else "Could not store the pin."

## Removes `pin_key` from `list` and saves (the empty list included). False when it was not there.
static func quick_bar_remove(list: String, pin_key: String) -> bool:
	if list != "bar" and list != "dock":
		return false
	var cur: Array = quick_bar_value(list)
	for i in cur.size():
		if String(cur[i]["k"]) == pin_key:
			cur.remove_at(i)
			return set_quick_bar_value(list, cur)
	return false

## Moves `pin_key` by `delta` places within `list` (clamped to the ends) and saves. False
## when it is not pinned or would not move.
static func quick_bar_move(list: String, pin_key: String, delta: int) -> bool:
	if list != "bar" and list != "dock":
		return false
	var cur: Array = quick_bar_value(list)
	for i in cur.size():
		if String(cur[i]["k"]) == pin_key:
			var j := clampi(i + delta, 0, cur.size() - 1)
			if j == i:
				return false
			var e = cur[i]
			cur.remove_at(i)
			cur.insert(j, e)
			return set_quick_bar_value(list, cur)
	return false

# -- Per-domain visibility (CQ-8, Ruling EH item 3, scope Q1) ----------------------------------
#
# There is still ONE global pin list per surface; each pin may be limited to chosen domains. A pin with no
# `d` shows everywhere (see `QUICK_BAR_DOMAINS`).

## The domains `pin` (one entry of a cleaned `bar`/`dock` list) is shown in: its `d`, else all of them.
static func quick_bar_pin_domains(pin: Dictionary) -> Array:
	if pin.has("d") and _domains_valid(pin["d"]):
		return _domains_sorted(pin["d"])
	return QUICK_BAR_DOMAINS.duplicate()

## The pins of `list` (`"bar"` or `"dock"`) shown in `domain`, in list order. An unknown `domain` (a stub app
## with no active domain, `""`) answers every pin: with nothing to filter by, hiding pins would be the
## harm, showing them the safe reading.
static func quick_bar_pins_for(list: String, domain: String) -> Array:
	var all: Array = quick_bar_value(list)
	if not QUICK_BAR_DOMAINS.has(domain):
		return all
	var out: Array = []
	for p in all:
		if quick_bar_pin_domains(p).has(domain):
			out.append(p)
	return out

## Limits `pin_key` of `list` to `domains` (all three clears the restriction) and saves. Answers "" on success,
## else the sentence to show: an empty or unknown selection is REFUSED -- a pin shown in no domain is a pin
## the user cannot see, so the way to hide a pin everywhere is Remove.
static func quick_bar_set_domains(list: String, pin_key: String, domains: Array) -> String:
	if list != "bar" and list != "dock":
		return "Unknown list '%s'." % list
	if not _domains_valid(domains):
		return "A pin must be shown in at least one domain (World, Civilization or Cartography). To hide it everywhere, remove it."
	var cur: Array = quick_bar_value(list)
	for i in cur.size():
		if String(cur[i]["k"]) == pin_key:
			if domains.size() >= QUICK_BAR_DOMAINS.size():
				(cur[i] as Dictionary).erase("d")
			else:
				cur[i]["d"] = _domains_sorted(domains)
			return "" if set_quick_bar_value(list, cur) else "Could not store the change."
	return "That command is not pinned."

## Moves `pin_key` one step among the pins visible in `domain` (`delta` -1 or +1): it takes the place of the
## next VISIBLE neighbour in that direction, so a chip moves on screen even when hidden pins sit between.
## False when it has no visible neighbour that way. An unknown `domain` moves among all pins.
static func quick_bar_move_visible(list: String, pin_key: String, delta: int, domain: String) -> bool:
	if list != "bar" and list != "dock":
		return false
	var cur: Array = quick_bar_value(list)
	var at := -1
	for i in cur.size():
		if String(cur[i]["k"]) == pin_key:
			at = i
	if at < 0 or delta == 0:
		return false
	var step := 1 if delta > 0 else -1
	var j := at + step
	while j >= 0 and j < cur.size():
		if not QUICK_BAR_DOMAINS.has(domain) or quick_bar_pin_domains(cur[j]).has(domain):
			var e = cur[at]
			cur.remove_at(at)
			cur.insert(j, e)
			return set_quick_bar_value(list, cur)
		j += step
	return false

## Moves `pin_key` so it takes INDEX `to` among the pins visible in `domain` (CQ-6's touch drop: the finger names a place, not a
## step). It is `quick_bar_move_visible` repeated, so hidden pins keep their order and the result is the same one a run of the
## Customise window's Up or Down presses would reach. False when the pin is not in the visible list, `to` is out of range, or
## `to` is where the pin already is (nothing is written). An unknown `domain` moves among all pins.
static func quick_bar_move_visible_to(list: String, pin_key: String, to: int, domain: String) -> bool:
	var vis: Array = quick_bar_pins_for(list, domain)
	var at := -1
	for i in vis.size():
		if String(vis[i]["k"]) == pin_key:
			at = i
	if at < 0 or to < 0 or to >= vis.size() or to == at:
		return false
	var step := 1 if to > at else -1
	for _i in absi(to - at):
		if not quick_bar_move_visible(list, pin_key, step, domain):
			return false
	return true

## What the user must be told about the stored quick bar, as sentences (empty when all is well). Computed
## from the file on every call, so it holds no state to go stale. **Nothing the user pinned is lost without
## a line here** (CQ-8: "a corrupt entry falls back with a notice, never crashes or silently drops"):
##  * a newer build's section is read as empty and is not rewritten (the file keeps their pins);
##  * entries that could not be read at all are skipped, counted;
##  * a pin whose `d` was unreadable is kept and shown in every domain, named.
static func quick_bar_notices() -> Array:
	_ensure_loaded()
	var out: Array = []
	if not _cfg.has_section(_SEC_QUICK_BAR):
		return out
	if not _quick_bar_readable():
		out.append("The saved quick bar was written by a newer version of the app, so it is not shown. Your pins stay in the file until you change the bar here.")
		return out
	for list in ["bar", "dock"]:
		if not _cfg.has_section_key(_SEC_QUICK_BAR, list):
			continue
		var cap := QUICK_BAR_MAX_BAR if list == "bar" else QUICK_BAR_MAX_DOCK
		var rep := _scan_pins(_cfg.get_value(_SEC_QUICK_BAR, list), cap)
		var where := "quick bar" if list == "bar" else "ring dock"
		var n := int(rep["dropped"])
		if n > 0:
			out.append("%d unreadable entr%s in the %s %s skipped." % [n, "y" if n == 1 else "ies", where, "was" if n == 1 else "were"])
		var bad: Array = rep["bad_domains"]
		if not bad.is_empty():
			out.append("The %s pin%s with an unreadable domain setting %s kept and shown in every domain: %s." % [
				where, "" if bad.size() == 1 else "s", "was" if bad.size() == 1 else "were", ", ".join(PackedStringArray(bad))])
	return out

# -- Pins appended to a shared sub-ring (CQ-4, scope s.4.3) -------------------------------
#
# The `share` map is "<domain>.<DIR>" -> ordered pins, stored and capped by the CQ-1 accessors above.
# These helpers add the one rule the store cannot know: a diagonal's BUILT-IN children share its
# nine slots, so how many pins may be appended depends on how many built-ins that diagonal has
# right now. The caller (the Customise window) reads that count from the live `ring_slots()` and
# passes it; the ring applies the same arithmetic again on read (`QuickBarRing.allowance`), so a
# stale number here can never overfill a sub-ring.

## How many pins a sub-ring with `builtin_count` built-in children may carry: nine less the built-ins.
static func quick_bar_share_allowance(builtin_count: int) -> int:
	return clampi(QUICK_BAR_MAX_SHARE - builtin_count, 0, QUICK_BAR_MAX_SHARE)

## The stored pins for one diagonal (`"cartography.NE"`), in order; `[]` for none or a bad key.
static func quick_bar_share_pins(share_key: String) -> Array:
	if not _is_share_key(share_key):
		return []
	var share: Dictionary = quick_bar_value("share")
	return share.get(share_key, []).duplicate(true)

## Stores `pins` as the list for `share_key`, leaving every other diagonal as it was. An empty list
## removes the diagonal's entry; the write itself still happens (clearing the last pin must persist).
static func _quick_bar_share_set(share_key: String, pins: Array) -> bool:
	var share: Dictionary = quick_bar_value("share")
	if pins.is_empty():
		share.erase(share_key)
	else:
		share[share_key] = pins
	return set_quick_bar_value("share", share)

## Appends a pin to a diagonal's sub-ring. Answers "" on success, else the sentence to show.
## `builtin_count` is the number of built-in children the diagonal has now; a leaf diagonal (no
## sub-ring) is `-1` and is refused, because converting a one-flick tool into a two-step one is
## declined (scope s.4.3).
static func quick_bar_share_add(share_key: String, pin_key: String, title: String, builtin_count: int) -> String:
	if not _is_share_key(share_key):
		return "That is not a ring diagonal."
	if pin_key == "":
		return "Nothing to pin."
	if builtin_count < 0:
		return "That slot is a single tool with no sub-ring, so it cannot share one."
	var cur: Array = quick_bar_share_pins(share_key)
	for e in cur:
		if String(e["k"]) == pin_key:
			return "Already pinned there."
	var room := quick_bar_share_allowance(builtin_count)
	if cur.size() >= room:
		if room == 0:
			return "That sub-ring already holds %d built-in items, the most a ring can place (%d); nothing can be added." % [builtin_count, QUICK_BAR_MAX_SHARE]
		return "That sub-ring has %d built-in items, so at most %d more fit (a ring places %d); remove one first." % [builtin_count, room, QUICK_BAR_MAX_SHARE]
	cur.append({"k": pin_key, "t": title})
	return "" if _quick_bar_share_set(share_key, cur) else "Could not store the pin."

## Removes `pin_key` from a diagonal and saves. False when it was not there.
static func quick_bar_share_remove(share_key: String, pin_key: String) -> bool:
	var cur: Array = quick_bar_share_pins(share_key)
	for i in cur.size():
		if String(cur[i]["k"]) == pin_key:
			cur.remove_at(i)
			return _quick_bar_share_set(share_key, cur)
	return false

## Moves `pin_key` by `delta` places within a diagonal and saves. False when it would not move.
static func quick_bar_share_move(share_key: String, pin_key: String, delta: int) -> bool:
	var cur: Array = quick_bar_share_pins(share_key)
	for i in cur.size():
		if String(cur[i]["k"]) == pin_key:
			var j := clampi(i + delta, 0, cur.size() - 1)
			if j == i:
				return false
			var e = cur[i]
			cur.remove_at(i)
			cur.insert(j, e)
			return _quick_bar_share_set(share_key, cur)
	return false

## Clears one diagonal's pins (a real write of the map without that key).
static func quick_bar_share_clear(share_key: String) -> bool:
	if not _is_share_key(share_key):
		return false
	return _quick_bar_share_set(share_key, [])

# -- Replacing a ring diagonal's built-in slot (Ruling FL item 2b) ----------------------------
#
# `CUSTOM_QUICK_BAR_SCOPE.md` section 4.4 declined this for v1 for three reasons it named: the user needs a way
# to restore the built-in, the displaced family needs a decision, and every combination needs a probe. Ruling FL
# item 2 asks for it, so: the stored `replace` map holds at most ONE pin per diagonal; removing it is the way
# back to the built-in (`quick_bar_replace_clear`, and `quick_bar_replace_reset` for all of them); the displaced
# family is not deleted, only not drawn while the pin stands (its commands stay in the menus and the palette);
# and a diagonal's shared pins (`share`) are kept in the store but not drawn while it is replaced, so putting the
# built-in back brings them back too. The four cardinals are never replaceable. Nothing is stored by default, so
# the shipped ring is unchanged.

## The pin that replaces `share_key`'s built-in slot, `{k, t}`, or `{}` for none or a bad key.
static func quick_bar_replace_pin(share_key: String) -> Dictionary:
	if not _is_share_key(share_key):
		return {}
	var m: Dictionary = quick_bar_value("replace")
	return (m[share_key] as Dictionary).duplicate(true) if m.has(share_key) else {}

## Makes `pin_key` replace the built-in slot at `share_key` (`"cartography.NW"`), replacing any pin already there.
## Answers "" on success, else the sentence to show.
static func quick_bar_replace_set(share_key: String, pin_key: String, title: String) -> String:
	if not _is_share_key(share_key) or not QUICK_BAR_DOMAINS.has(share_key.split(".")[0]):
		return "That is not a ring diagonal."
	if pin_key == "":
		return "Nothing to pin."
	var m: Dictionary = quick_bar_value("replace")
	m[share_key] = {"k": pin_key, "t": title}
	return "" if set_quick_bar_value("replace", m) else "Could not store the pin."

## Puts the built-in slot back at `share_key`. False when it was not replaced. A real write of the map without the key.
static func quick_bar_replace_clear(share_key: String) -> bool:
	var m: Dictionary = quick_bar_value("replace")
	if not m.has(share_key):
		return false
	m.erase(share_key)
	return set_quick_bar_value("replace", m)

## Puts every built-in slot back. False when none was replaced.
static func quick_bar_replace_reset() -> bool:
	if (quick_bar_value("replace") as Dictionary).is_empty():
		return false
	return set_quick_bar_value("replace", {})

# -- Exporting and importing the layout (Ruling FL item 2a) -----------------------------------
#
# The layout is the user's `[quick_bar]` settings and nothing else: the bar, the ring dock, the shared and
# replaced diagonals and the Assistant chip's switch. It is USER SETTINGS, never a world: nothing here reads a
# project, and a file carries no world data. The file is JSON so a person can read it. Importing validates the
# WHOLE file first and writes nothing unless every part is valid (all or nothing), and an invalid file is refused
# with the first reason found. Opening and saving the file is the Customise window's (the in-shell browser, the
# Android document picker and share sheet); this is the format.

## The marker a layout file carries so any other JSON file is refused rather than read as an empty layout.
const QUICK_BAR_FILE_FORMAT := "cartalith-quick-bar"
## The only top-level keys a layout file may carry; any other is refused by name (a typo must not vanish silently).
const _QUICK_BAR_FILE_KEYS := ["format", "version", "bar", "dock", "share", "replace", "assistant_button"]

## The layout as the text of a layout file (tab-indented JSON): the READ view of the store, so a malformed or
## newer-version section exports as the empty layout rather than as bytes this build cannot vouch for.
static func quick_bar_export_text() -> String:
	return JSON.stringify({
		"format": QUICK_BAR_FILE_FORMAT,
		"version": QUICK_BAR_VERSION,
		"bar": quick_bar_value("bar"),
		"dock": quick_bar_value("dock"),
		"share": quick_bar_value("share"),
		"replace": quick_bar_value("replace"),
		"assistant_button": quick_bar_value("assistant_button"),
	}, "\t")

## Reads `text` as a layout file WITHOUT storing anything. `{ok: true, layout: {bar, dock, share, replace,
## assistant_button}, counts: String}` or `{ok: false, why: String}` with a sentence for the user. A key the file
## leaves out is the shipped default (empty, switch on), so a file always fully defines the layout it installs.
static func quick_bar_parse_layout(text: String) -> Dictionary:
	var json := JSON.new()
	if json.parse(text) != OK:
		return {"ok": false, "why": "That file is not valid JSON (line %d: %s)." % [json.get_error_line(), json.get_error_message()]}
	var d = json.data
	if typeof(d) != TYPE_DICTIONARY or String((d as Dictionary).get("format", "")) != QUICK_BAR_FILE_FORMAT:
		return {"ok": false, "why": "That is not a Cartalith quick bar file."}
	var ver = d.get("version")
	if typeof(ver) not in [TYPE_INT, TYPE_FLOAT] or float(ver) != floorf(float(ver)) or float(ver) < 1.0:
		return {"ok": false, "why": "The file's version is missing or not a whole number."}
	if int(ver) > QUICK_BAR_VERSION:
		return {"ok": false, "why": "The file was made by a newer version of Cartalith (layout version %d); this version reads up to %d." % [int(ver), QUICK_BAR_VERSION]}
	for k in d:
		if not _QUICK_BAR_FILE_KEYS.has(String(k)):
			return {"ok": false, "why": "The file has an unknown entry \"%s\"." % String(k)}
	var layout := {"bar": [], "dock": [], "share": {}, "replace": {}, "assistant_button": true}
	if d.has("bar"):
		if not _pins_valid(d["bar"], QUICK_BAR_MAX_BAR):
			return {"ok": false, "why": "The bar list is not a list of at most %d pins, each with a command and a title." % QUICK_BAR_MAX_BAR}
		layout["bar"] = _clean_pins(d["bar"], QUICK_BAR_MAX_BAR)
	if d.has("dock"):
		if not _pins_valid(d["dock"], QUICK_BAR_MAX_DOCK):
			return {"ok": false, "why": "The ring dock list is not a list of at most %d pins, each with a command and a title." % QUICK_BAR_MAX_DOCK}
		layout["dock"] = _clean_pins(d["dock"], QUICK_BAR_MAX_DOCK)
	if d.has("share"):
		if typeof(d["share"]) != TYPE_DICTIONARY:
			return {"ok": false, "why": "The shared diagonals entry is not a table of diagonals."}
		for k in d["share"]:
			if not _is_share_key(k) or typeof(d["share"][k]) != TYPE_ARRAY or not _pins_valid(d["share"][k], QUICK_BAR_MAX_SHARE):
				return {"ok": false, "why": "The shared pins for \"%s\" are not a diagonal's list of at most %d pins." % [String(k), QUICK_BAR_MAX_SHARE]}
		layout["share"] = _clean_share(d["share"])
	if d.has("replace"):
		if not _replace_valid(d["replace"]):
			return {"ok": false, "why": "The replaced diagonals entry does not name known diagonals with one pin each."}
		layout["replace"] = _clean_replace(d["replace"])
	if d.has("assistant_button"):
		if typeof(d["assistant_button"]) != TYPE_BOOL:
			return {"ok": false, "why": "The Assistant chip switch is not true or false."}
		layout["assistant_button"] = bool(d["assistant_button"])
	var shared := 0
	for k in layout["share"]:
		shared += (layout["share"][k] as Array).size()
	return {"ok": true, "layout": layout, "counts": "%d on the bar, %d on the ring dock, %d on shared diagonals, %d replaced slots" % [
		(layout["bar"] as Array).size(), (layout["dock"] as Array).size(), shared, (layout["replace"] as Dictionary).size()]}

## Installs the layout in `text`, replacing the current one. Answers "" on success, else the reason it was
## refused (nothing is written then). Parsed in full before the first write.
static func quick_bar_import_text(text: String) -> String:
	var r := quick_bar_parse_layout(text)
	if not bool(r["ok"]):
		return String(r["why"])
	var layout: Dictionary = r["layout"]
	for key in ["bar", "dock", "share", "replace", "assistant_button"]:
		if not set_quick_bar_value(key, layout[key]):
			return "Could not store the %s." % key
	return ""

# -- Asset library favourites and recent (AP-9) ---------------------------------

## The favourite slot uids, in the order they were starred (a missing or
## malformed value is an empty list). A uid is kept even when this session's
## library does not hold that slot (a custom slot from a pack not open now);
## the library window shows only the ones that resolve and counts the rest.
static func asset_favourites() -> PackedStringArray:
	_ensure_loaded()
	return _string_list(_cfg.get_value(_SEC_ASSET_LIBRARY, "favourites", PackedStringArray()))

## Stars or unstars `uid` and saves at once. Answers the new state.
static func toggle_asset_favourite(uid: String) -> bool:
	_ensure_loaded()
	var list := asset_favourites()
	var on := not list.has(uid)
	if on:
		list.append(uid)
	else:
		list.remove_at(list.find(uid))
	_cfg.set_value(_SEC_ASSET_LIBRARY, "favourites", list)
	_save()
	return on

## The recently used slot uids, newest first, at most `MAX_RECENT_ASSETS`.
static func asset_recent() -> PackedStringArray:
	_ensure_loaded()
	return _string_list(_cfg.get_value(_SEC_ASSET_LIBRARY, "recent", PackedStringArray()))

## Moves `uid` to the front of the recent list (never duplicating it), caps
## the list at `MAX_RECENT_ASSETS` and saves. An empty uid is ignored.
static func remember_asset(uid: String) -> void:
	if uid == "":
		return
	_ensure_loaded()
	var list := asset_recent()
	var at := list.find(uid)
	if at == 0:
		return
	if at > 0:
		list.remove_at(at)
	list.insert(0, uid)
	if list.size() > MAX_RECENT_ASSETS:
		list.resize(MAX_RECENT_ASSETS)
	_cfg.set_value(_SEC_ASSET_LIBRARY, "recent", list)
	_save()

## A stored list as a `PackedStringArray`, whichever array type `ConfigFile`
## read it back as; anything else is an empty list.
static func _string_list(v) -> PackedStringArray:
	if v is PackedStringArray:
		return v
	if v is Array:
		var out := PackedStringArray()
		for x in v:
			out.append(String(x))
		return out
	return PackedStringArray()

# -- Pop-out windows (POPOUT_WINDOWS_SCOPE.md s.4, milestone PW-1, Ruling DK) ----

## The schema version this build writes. A stored `version` above it (a newer build's file) or of
## the wrong type reads as the shipped defaults and is not rewritten until the user next edits.
const POPOUT_VERSION := 1
## How many windows' geometry is kept. **A labelled judgement**: the v1 roster is about seven
## windows (`POPOUT_WINDOWS_SCOPE.md` s.4); 32 leaves room for the planner and later windows while
## stopping a hand-edited file from growing without bound. Enforced on READ and on write.
const POPOUT_MAX_WINDOWS := 32
## Every `[popout]` key that may exist, with its shipped default. **This table is the whole
## allow-list.** `enabled` is OFF by default (Ruling DK Q1): off means every window is built and
## shown exactly as before, with zero native windows. `geometry` maps a window key
## (`PopoutHost.key_for()`) to its last rectangle and the screen rectangle it was on, see
## `popout_geometry()`.
const POPOUT_DEFAULTS := {
	"version": 1,
	"enabled": false,
	"geometry": {},
}
## The user-settable keys and the Variant type each must carry (`version` is the format's).
const _POPOUT_WRITABLE := {
	"enabled": TYPE_BOOL,
	"geometry": TYPE_DICTIONARY,
}
## The eight integers one stored geometry entry carries: the window's own client rectangle
## (`x y w h`) and the FULL rectangle of the screen it was on (`sx sy sw sh`), so a restore can
## tell "the same monitor" from "a different monitor now at that index".
const POPOUT_GEOMETRY_KEYS: Array[String] = ["x", "y", "w", "h", "sx", "sy", "sw", "sh"]

## Whether `[popout]` can be read at all: an absent `version` is fine; a present one must be an
## int no newer than `POPOUT_VERSION`.
static func _popout_readable() -> bool:
	_ensure_loaded()
	if not _cfg.has_section_key(_SEC_POPOUT, "version"):
		return true
	var v = _cfg.get_value(_SEC_POPOUT, "version")
	return typeof(v) == TYPE_INT and int(v) >= 1 and int(v) <= POPOUT_VERSION

## `raw` as one clean geometry entry, or `{}` when it is not one: a Dictionary holding all eight
## `POPOUT_GEOMETRY_KEYS` as ints with positive `w h sw sh`. A malformed entry is DROPPED, never
## repaired into a plausible rectangle (`MISTAKES.md`: never encode "no value" as a value).
static func _clean_geometry_entry(raw) -> Dictionary:
	if typeof(raw) != TYPE_DICTIONARY:
		return {}
	var out := {}
	for k in POPOUT_GEOMETRY_KEYS:
		if not (raw as Dictionary).has(k) or typeof(raw[k]) != TYPE_INT:
			return {}
		out[k] = int(raw[k])
	if int(out["w"]) <= 0 or int(out["h"]) <= 0 or int(out["sw"]) <= 0 or int(out["sh"]) <= 0:
		return {}
	return out

## `raw` as a clean geometry map: only non-empty String window keys with a clean entry, cut to
## `POPOUT_MAX_WINDOWS` in key order. Lenient (read side); `set_popout_value` is strict.
static func _clean_geometry(raw) -> Dictionary:
	var out := {}
	if typeof(raw) != TYPE_DICTIONARY:
		return out
	var keys: Array = (raw as Dictionary).keys()
	keys.sort()
	for k in keys:
		if out.size() >= POPOUT_MAX_WINDOWS:
			break
		if typeof(k) != TYPE_STRING or String(k) == "":
			continue
		var e := _clean_geometry_entry(raw[k])
		if not e.is_empty():
			out[String(k)] = e
	return out

## The stored value of one `[popout]` key, else its default; `null` for a key outside
## `POPOUT_DEFAULTS` (a caller bug, never confusable with a value). A value of the wrong type
## reads as its default.
static func popout_value(key: String):
	if not POPOUT_DEFAULTS.has(key):
		return null
	_ensure_loaded()
	var dflt = POPOUT_DEFAULTS[key]
	if key == "version":
		return POPOUT_VERSION if _popout_readable() else 0
	if not _popout_readable() or not _cfg.has_section_key(_SEC_POPOUT, key):
		return dflt.duplicate(true) if typeof(dflt) == TYPE_DICTIONARY else dflt
	var v = _cfg.get_value(_SEC_POPOUT, key)
	if key == "geometry":
		return _clean_geometry(v)
	return v if typeof(v) == typeof(dflt) else dflt

## Whether the user ever stored `key` (distinct from "stored the default").
static func has_popout_value(key: String) -> bool:
	if not POPOUT_DEFAULTS.has(key):
		return false
	_ensure_loaded()
	return _popout_readable() and _cfg.has_section_key(_SEC_POPOUT, key)

## Stores one `[popout]` key and saves. **Refuses -- returns false and writes nothing -- a key
## outside the two user-settable ones, a value of the wrong type, or a geometry map with a
## malformed entry, an empty window key, or more than `POPOUT_MAX_WINDOWS` windows.**
static func set_popout_value(key: String, value) -> bool:
	if not _POPOUT_WRITABLE.has(key) or typeof(value) != int(_POPOUT_WRITABLE[key]):
		return false
	if key == "geometry":
		if (value as Dictionary).size() > POPOUT_MAX_WINDOWS:
			return false
		for k in value:
			if typeof(k) != TYPE_STRING or String(k) == "" or _clean_geometry_entry(value[k]).is_empty():
				return false
		value = _clean_geometry(value)
	_ensure_loaded()
	if not _popout_readable():
		_cfg.erase_section(_SEC_POPOUT)
	_cfg.set_value(_SEC_POPOUT, "version", POPOUT_VERSION)
	_cfg.set_value(_SEC_POPOUT, key, value)
	_save()
	return true

## `Preferences > Windows > Open panels in their own window`. False until the user turns it on.
static func popout_enabled() -> bool:
	return bool(popout_value("enabled"))

## Stores the switch. Returns false only if the write was refused (it never is for a bool).
static func set_popout_enabled(on: bool) -> bool:
	return set_popout_value("enabled", on)

## One window's remembered geometry (`POPOUT_GEOMETRY_KEYS`), or `{}` when none is stored.
## **Absence is the empty Dictionary, not a zero rectangle**: callers test `.is_empty()`.
static func popout_geometry(window_key: String) -> Dictionary:
	var g: Dictionary = popout_value("geometry")
	return (g[window_key] as Dictionary).duplicate() if g.has(window_key) else {}

## Remembers one window's geometry (merged into the stored map, other windows kept). Returns
## false, writing nothing, for an empty key, a malformed entry, or a new key beyond the cap.
static func set_popout_geometry(window_key: String, geo: Dictionary) -> bool:
	if window_key == "" or _clean_geometry_entry(geo).is_empty():
		return false
	var g: Dictionary = popout_value("geometry")
	g[window_key] = _clean_geometry_entry(geo)
	return set_popout_value("geometry", g)

# -- The Context panel's arrangement (PC_SHELL_PROPOSAL.md s.3.3, milestone PC-10, Ruling DY) ----

## The `[context_panel]` section: which tabs the user keeps in the Context panel, in strip order
## (Ruling DY, PQ1: "Tabs you arrange", "saved with your settings, not in the world file").
## **Per user and never in a world**: it is how this person likes the panel, not a fact about
## the world, so no project save reads or writes it. Written only through
## `set_context_panel_tabs()`, the `[quick_bar]` pattern (`_SEC_QUICK_BAR`).
const _SEC_CONTEXT_PANEL := "context_panel"
## The schema version this build writes. A stored `version` above it (a newer build's file) is
## read as "not usable here" and is NOT rewritten until the user next arranges the panel, so a
## downgrade does not destroy a newer build's arrangement unasked.
const CONTEXT_PANEL_VERSION := 1
## The most tab keys the section may hold. Three core tabs and ten modules are 13 today; 32 is a
## labelled judgement that leaves room for modules a later build adds, and still refuses a
## runaway hand edit.
const CONTEXT_PANEL_MAX_TABS := 32
## Where the settings file is copied when its `[context_panel]` section cannot be used (a newer
## version, or a value of the wrong shape), before the defaults are shown, so the user's
## arrangement is never lost silently. One fixed name, rewritten by the next such fallback.
const CONTEXT_PANEL_BACKUP_PATH := "user://cartalith_settings.context_panel.bak.cfg"

## The stored arrangement, as `{"tabs": PackedStringArray, "stored": bool, "problem": String,
## "backup": String}`.
## - `stored` false and `problem` "" : nothing stored (a first run, or a file from before PC-10);
##   the caller shows its defaults. Not an error and not reported.
## - `problem` non-empty: something was stored and this build cannot use it (`"newer"`: a version
##   above `CONTEXT_PANEL_VERSION`; `"malformed"`: a version or a `tabs` value of the wrong shape,
##   an empty or repeated key, or too many keys; `"unreadable"`: the whole settings file did not
##   parse, `load_problem`). `tabs` is then EMPTY, never a repaired guess (`MISTAKES.md`: never
##   encode "no value" as a plausible value), and `backup` names where the file was copied.
## - otherwise `tabs` is the stored list exactly, keys this build does not know included (a
##   newer build's module, or a core tab not built yet), so the caller decides what to draw.
static func context_panel_read() -> Dictionary:
	_ensure_loaded()
	var out := {"tabs": PackedStringArray(), "stored": false, "problem": "", "backup": ""}
	## Once the user arranges the panel this session the section exists in `_cfg` again, and is read.
	if load_problem != "" and not _cfg.has_section(_SEC_CONTEXT_PANEL):
		out["problem"] = "unreadable"
		out["backup"] = ProjectSettings.globalize_path(UNREADABLE_BACKUP_PATH)
		return out
	if not _cfg.has_section(_SEC_CONTEXT_PANEL):
		return out
	out["stored"] = true
	var problem := ""
	if _cfg.has_section_key(_SEC_CONTEXT_PANEL, "version"):
		var v = _cfg.get_value(_SEC_CONTEXT_PANEL, "version")
		if typeof(v) != TYPE_INT or int(v) < 1:
			problem = "malformed"
		elif int(v) > CONTEXT_PANEL_VERSION:
			problem = "newer"
	var tabs := PackedStringArray()
	if problem == "":
		var raw = _cfg.get_value(_SEC_CONTEXT_PANEL, "tabs", null)
		if not _context_tabs_valid(raw):
			problem = "malformed"
		else:
			for k in raw:
				tabs.append(String(k))
	if problem != "":
		out["problem"] = problem
		if _copy_file(CONFIG_PATH, CONTEXT_PANEL_BACKUP_PATH):
			out["backup"] = ProjectSettings.globalize_path(CONTEXT_PANEL_BACKUP_PATH)
		return out
	out["tabs"] = tabs
	return out

## True when `raw` is an Array (or PackedStringArray) of 1..`CONTEXT_PANEL_MAX_TABS` non-empty
## Strings with no key repeated. The read side and the write side share it, so a list this build
## writes is always one it reads back.
static func _context_tabs_valid(raw) -> bool:
	if typeof(raw) != TYPE_ARRAY and typeof(raw) != TYPE_PACKED_STRING_ARRAY:
		return false
	var n: int = raw.size()
	if n < 1 or n > CONTEXT_PANEL_MAX_TABS:
		return false
	var seen := {}
	for k in raw:
		if typeof(k) != TYPE_STRING or String(k) == "" or seen.has(String(k)):
			return false
		seen[String(k)] = true
	return true

## Stores the arrangement and saves. Refuses (false, nothing written) a list
## `_context_tabs_valid()` rejects. A section this build could not use is replaced whole: the
## user has arranged the panel here, and `context_panel_read()` already copied the old file
## aside. Never called on a read.
static func set_context_panel_tabs(tabs: PackedStringArray) -> bool:
	if not _context_tabs_valid(tabs):
		return false
	_ensure_loaded()
	if _cfg.has_section(_SEC_CONTEXT_PANEL):
		_cfg.erase_section(_SEC_CONTEXT_PANEL)
	_cfg.set_value(_SEC_CONTEXT_PANEL, "version", CONTEXT_PANEL_VERSION)
	_cfg.set_value(_SEC_CONTEXT_PANEL, "tabs", Array(tabs))
	_save()
	return true


# -- The folder a kind of note was last put in (owner, 2026-11-13) -------------

## `[vault_note_folders]`: entity kind -> the vault folder (relative, `/`-separated, "" = the vault root) the
## user last created that kind's note in. Per user and per machine, never in a world save. It is a hint, not a
## fact about any vault: the same file serves whichever vault is connected, so `VaultFolderPick` offers the
## remembered folder only when the connected vault has it.
const _SEC_NOTE_FOLDERS := "vault_note_folders"

## The remembered folder for `kind`, or **null when nothing was ever remembered**. Not "": the empty string is a
## real answer (the vault root), so absence must be a different value (`MISTAKES.md`: never encode "no value" as
## a plausible value).
static func vault_note_folder(kind: String):
	if kind == "":
		return null
	_ensure_loaded()
	if not _cfg.has_section_key(_SEC_NOTE_FOLDERS, kind):
		return null
	var v = _cfg.get_value(_SEC_NOTE_FOLDERS, kind)
	return v if typeof(v) == TYPE_STRING else null

## A vault folder was renamed or moved from `old` to `new_rel`: every remembered note folder that is `old` or
## inside it follows (`Lore/Coast` under a renamed `Lore`). Other folders, and kinds with nothing remembered, are
## left alone; the empty folder (the vault root) is never matched by a prefix. Returns how many were updated.
static func vault_note_folders_follow(old: String, new_rel: String) -> int:
	if old == "":
		return 0
	_ensure_loaded()
	if not _cfg.has_section(_SEC_NOTE_FOLDERS):
		return 0
	var n := 0
	for kind in _cfg.get_section_keys(_SEC_NOTE_FOLDERS):
		var v = _cfg.get_value(_SEC_NOTE_FOLDERS, kind)
		if typeof(v) != TYPE_STRING:
			continue
		var f := String(v)
		var to := ""
		if f == old:
			to = new_rel
		elif f.begins_with(old + "/"):
			to = new_rel + f.substr(old.length())
		else:
			continue
		_cfg.set_value(_SEC_NOTE_FOLDERS, kind, to)
		n += 1
	if n > 0:
		_save()
	return n


## Remembers `folder` for `kind` (an empty `kind` is refused, since it would be one key shared by every kind).
## Returns whether it was written.
static func set_vault_note_folder(kind: String, folder: String) -> bool:
	if kind == "":
		return false
	_ensure_loaded()
	_cfg.set_value(_SEC_NOTE_FOLDERS, kind, folder)
	_save()
	return true
