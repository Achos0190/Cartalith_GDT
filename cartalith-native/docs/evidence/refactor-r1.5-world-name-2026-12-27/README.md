# Rename the world (owner, 2026-12-27)

## Where it is

- **Desktop and tablet:** a pencil beside the world's name in the menu bar (`DccShell._add_world_rename`); the name
  itself is also clickable. `File ▸ Rename world…` under "Save as…" (`menus.gd`, `ID_RENAME_WORLD`), disabled with a
  reason with no world or while generating.
- **Phone:** the app bar's world pill carries the pencil and opens the field on a tap; `MENU ▸ File ▸ Rename world…`.
- All routes call `DccApp.rename_world()` (one dialog, `DccWidgets.prompt`), then `WorldGen.set_world_name`.

## What a name is

Control characters removed, then trimmed; empty is refused with a reason; more than 48 characters is refused, not cut
(`cartalith_civ::naming::clean_world_name`). The menu bar draws at most 320 units of it, then an ellipsis
(`WORLD_NAME_BAR_W`); the tooltip holds the whole name.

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
