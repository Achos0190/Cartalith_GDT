# Rename the world (owner, 2026-12-27)

## Where it is

- **Desktop and tablet:** a pencil beside the world's name in the menu bar (`DccShell._add_world_rename`); the name
  itself is also clickable. `File ▸ Rename world…` under "Save as…" (`menus.gd`, `ID_RENAME_WORLD`), disabled with a
  reason with no world or while generating.
- **Phone:** the app bar's world pill carries the pencil and opens the field on a tap; `MENU ▸ File ▸ Rename world…`.
- All routes call `DccApp.rename_world()` (one dialog, `DccWidgets.prompt`), then `WorldGen.set_world_name`.

## What a name is

Control characters removed, then trimmed; empty is refused with a reason; more than 48 characters is refused, not cut
(`cartalith_civ::naming::clean_world_name`). See "After the independent check" for the menu bar and the rest.

- Saved as `world.name`, plus `cartalith.world_name_typed` when typed (additive, `SAVEFILE_COMPAT.md` §13.1;
  `format_version` unchanged). Stored, not derived: a restyled name can come from a library style the world does not
  carry, so comparing with the generated names is not reliable.
- A typed name survives save and reopen (flat and tree), "Rename all", its undo, a same-seed regenerate and
  "new world from selection". A new world gets a generated name.
- No undo row, as for a settlement rename: the world is marked unsaved. The project file is not renamed.

## Checks

| Check | Result |
|---|---|
| `_rename_world_probe.tscn`, real input: desktop 1600x900, tablet 1280x800 (`--force-touch`, no `--density`), phone 1080x2340 at 2.8125 | PASS 73 / 73 / 80 |
| `_worldname_probe.gd` (headless; save, regenerate, name style, region) | PASS |
| `cargo test`: the new `clean_world_name` and save round-trip tests, `cartalith-godot` lib filter `name_style regen_keep`, `gui_text_words`, `godot_it`, `params_it`, `engine --test layering` | PASS |
| `_menuwire_probe.tscn` | `fail=0`, 0 disabled without a reason |

Mutants, each red: Rust `flag not written`, `flag read from the wrong block`, `limit counts bytes`, `no trim`;
shell `_root_meta` `split` for `rsplit` (phone), no `set_status` after the rename (desktop), no label cap (tablet).

A tablet run with `--density 1.0` at 1280x800 is classified as a phone (800 dp short, Ruling EG), so the tablet run
passes no density.

## Found, not changed

- **Red on the base `ab42eee4d` as well** (same values with the base DLL): `regen_keep_gate` (`--ignored`)
  `a_dial_moved_and_put_back_loses_nothing` and `a_save_from_before_the_record_keeps_its_data`, and one step of
  `_regenkeep_probe.gd` ("no false frozen-town warning on open").
- On a phone, `DccWidgets.prompt` leaves focus on its OK button, so the field needs a tap before typing.
- `_worldname_probe.gd`'s pre-name fixture leg could not run (Godot's ZIPReader on a Zstd archive); mended here.

## Lines for `STATUS.md`

> **Rename the world (2026-12-27, owner request):** built. Pencil beside the world's name (menu bar; phone app-bar
> pill) and `File ▸ Rename world…`; `WorldGen.set_world_name`; a typed name is kept through save/reopen, Rename all,
> same-seed regenerate and region extraction (`cartalith.world_name_typed`). Evidence:
> `cartalith-native/docs/evidence/refactor-r1.5-world-name-2026-12-27/`.

Frames: `<form>_1_pencil.png`, `<form>_2_field.png` (the phone's field fills the screen, so its pencil is in frame 1).

## After the independent check (`../refactor-r1.5-merge14-verify-2026-12-27/`), on `r1.5-merge14`

1. **Menu bar** (`DccShell._fit_menu_bar`): the name takes what room is left and is cut with an ellipsis; no fixed
   width. When it would be cut, the blank CPU and GPU cells (nothing writes them) give up their space. When a
   64-unit name still does not fit, the memory figure leaves, then the working resolution, then the CARTALITH
   wordmark. Menus, undo, redo, pencil and theme never leave. Refitted on a name, width or UI scale change.
   On the check's own cases: 1000x700 keeps every readout; 880x560 drops memory; tablet at 200 % (640 units)
   drops the wordmark; tablet at 150 % keeps everything it had.
2. **Chronos document:** `world:` is a YAML double-quoted string (`yaml_quoted`). It is the only user-typed
   value in that front matter. The only reader looks for the marker line, so older documents are still known.
3. **Names:** a line break of any kind (U+2028 and U+2029 among them) becomes a space; a name with nothing
   visible is refused; joiners inside a visible name stay.
4. **Print title:** all 48 characters, set at 10 pt instead of cut at 40. Glyphs outside WinAnsi still print `?`.

"Smallest window": the app sets no minimum; measured down to 880x560 units, the layout's own floor
(`DESKTOP_MIN_UNITS`), and 640 units for the tablet at 200 %. Below that was not measured.

| Check (DLL built from `r1.5-merge14`, 2026-12-27 14:17) | Result |
|---|---|
| `_rename_world_probe.tscn --bar`: 1000x700, 880x560, 1600x900, 880x560 units at 200 %, tablet 1280x800 at 100/150/200 %; no world, five generated names, short, 48 characters, live resize | PASS, 7 of 7 |
| Bar mutants: fixed 320-unit name (1000x700 and tablet 150 %), nothing gives way (tablet 200 %) | each red |
| Rust mutants: unquoted, backslash not escaped, invisible name accepted, U+2028 kept | each red |
| `_rename_world_probe.tscn` routes, three forms; `_worldname_probe.gd` | PASS 73 / 73 / 80; PASS |
| `menuwire` | desktop 0; tablet and phone 1 each, the known `PenLinkChoice` |
| `backnav`, three forms | all passed |

The layering pin of `print_sheet.rs` went from 583 to 603, with its reason beside it.

**Line for `OUTSTANDING_WORK.md`:** Print sheet: a world name in Hebrew, Arabic, emoji or any script outside
WinAnsi prints as `?` (`print_sheet.rs::win_ansi`); embed a subset font.

Frames: `desktop_bar_long.png` (1600x900) and `tablet_bar_long.png` (200 %), 48-character name.

