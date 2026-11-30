# Ruling IN item 4 and the phone-scaling leftovers, 2026-11-30

What is here, and the command that made it (STATUS.md, "Ruling IN item 4 and the phone-scaling leftovers", says what it means).

- `frames/`: the town plan's title with the Label tool (default place; moved and resized, desktop; resized, the 450 x 975 phone
  window; moved, the 1080 x 2340 at 2.8125 host), the vault window's pins status after the migration, the read-only note's Save on the
  phone before (mutant, amber) and after (grey), and the tool fan opened with a real press and slide on the 6T-class host.
- `runs/town_title_*`: `tools/town_title_drive.gd` per form, edit phase then reopen phase (every ok/FAIL line).
  `python -I cartalith-native/tools/town_title_mutants.py GODOT DLL ROOT OUT desktop|tablet|phone clean`; the 1080 x 2340 runs:
  `python -I cartalith-native/tools/vp_drive.py GODOT ROOT res://tools/town_title_drive.gd OUT edit,reopen`.
- `runs/vault_pins_*`: `tools/vault_pins_drive.gd` (scratch vaults under `user://` only): the folder migration, the both-folders
  case, the suggested path, the read-only Save's pixels with a positive control.
- `runs/phone_nav_*`: `tools/phone_nav_drive.gd` on the 6T-class host and the 450 x 975 window; `before_reseat` is the failing run
  that named the cause (the nav's bottom edge and the gesture inset past the screen at the `full` detent with the timeline row up).

Mutants (each turns the named check red; control green first): `tools/town_title_mutants.py` (pick, move, size, hide, layout keys,
camera zoom), `tools/phscale_mutants.py` (`hud_scale`, `search_close_font`, `ladder_font`, `ladder_search_font`, `ladder_doc_font`,
`strip_close_font`, `sheet_subtitle_clip`), and the literal mutants run by hand against `phone_nav_drive.gd` (`_reseat_phone_sheet`
unwired; its tween guard restored; `ToolFan._Overlay._fs` returning its argument) and `vault_pins_drive.gd` (`VaultPinsStatus`
not drawn; `phone_pill`'s disabled box put back). The Rust mutants (`connect` not migrating, the both-folders arm, the re-point
guard, the folder constant) are in `cartalith-vault`'s tests.
