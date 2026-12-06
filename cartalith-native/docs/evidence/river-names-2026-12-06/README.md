# River names in their culture's style, renamed and hidden with the Label tool (2026-12-06)

The rest of Ruling IT item 2 and Ruling IU item 9, and the owner's request of the same day to give the new generated
names their own name-style sections. `STATUS.md` has the summary; this folder holds what it rests on.

## Real input, desktop and phone (`godot-project/tools/river_names_drive.gd`)

New World with its defaults (2048 x 1311, a random seed per run), CARTO, the Label tool, the view pinched to x16 of the
fit about a river name the line labels place, then a click on its glyphs, a typed rename, Edit > Undo, a second rename,
Hide, Edit > Undo, a drag (which must move nothing), File > Save project; then a second launch reopens the save.

- `drive_desktop_edit.log`, `drive_desktop_reopen.log`: 30 + 10 checks, 0 failures (world 95335).
- `drive_phone_edit.log`, `drive_phone_reopen.log`: 30 + 11 checks, 0 failures (world 665746).
- `CULTURE` lines: how many named rivers change name with `labels_follow_lines` on (desktop 80 of 134, phone 88 of 123;
  an earlier desktop run, world 933829, 108 of 139).
- Frames (opened and looked at): `*_10_x16_river_name.png` (the generated name), `*_12_renamed.png` ("Quillwater" laid
  along the river), `*_14_hidden.png` (no name; the Labels panel lists "Quillwater (hidden)"), `*_20_reopened_x16.png`
  (the rename drawn after the reopen). A renamed name is laid on the straightest stretch that fits its own length, so it
  can stand elsewhere on the river; the drive pans to it before each frame and logs where it stood.

## Switch off: the labels unchanged (`godot-project/tools/line_labels_drive.gd`, seed 4242, 1024 x 640)

`line_labels_*_base_60788c1d.log` against `line_labels_*_change.log`: every `OFF` digest (label rows' text, class, hidden
flag and drawn box, plus the river names placed) is equal at x1, x4 and x16 on desktop and phone. The `ON x16` digests
differ, as they must: the river names placed there are now in their culture's style.

## Mutants (`cartalith-native/tools/river_names_mutants.py`)

Rust, each against its unit test: a tie going to the higher faction id, unheld cells counted, the per-river style
ignored, a rebuild dropping a river's edit, river rows not accepted as an edit's base, an Abbey named from `Temples`, a
battle monument named from `Monuments`: all killed. Shell, each against the drive's edit phase on the desktop: see
`mutants_shell_desktop.txt`.

## Name-style template (`export_template_highland.csv`)

What **Export template…** writes for the built-in `highland` culture (`_namestyles_probe.gd`, which also checks that
the new sections are listed): `[Temples]`, `[Abbeys]`, `[Monasteries]`, `[Pilgrimage sites]`, `[Memorials]` beside the
existing `[Tombs]`, `[Rivers]` and `[Monuments]` (now labelled rock formations and standing stones).
