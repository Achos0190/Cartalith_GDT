# Major mountain range names (Ruling JI, 2026-12-07)

`STATUS.md` ("Major mountain ranges have generated names") has the summary; this folder holds what it rests on.

## Real input, desktop and phone (`godot-project/tools/range_names_drive.gd`)

New World with its defaults (2048 x 1311, 800 km, a random seed per run), CIVIL's landmark pass, the labelling pass,
CARTO and the Label tool. A RANGES line (every range row: name, anchor, line length), a CENSUS line per zoom (x1, x4,
x16, each about a range name laid at that zoom where one is), then the Label tool over a laid range name: click on its
glyphs, rename, Edit > Undo, rename again, Hide, Edit > Undo, File > Save project into a scratch home; a second launch
reopens the save.

- `drive_desktop_edit.log`, `drive_desktop_reopen.log`: 41 + 9 checks, 0 failures (world 819252, one range,
  "The Anweilamiraovaford Range").
- `drive_phone_edit.log`, `drive_phone_reopen.log`: 41 + 10 checks, 0 failures (world 316324, two ranges).
  `drive_phone_reopen_first.log` is the first reopen run: G1/G2 failed because the reopened world's labelling pass had
  not run yet when the check read it (328 generated rows, no follow lines); the drive now waits for the lines (they came
  10.1 s after the reopen) and logs what the reopened world holds (`REOPENED`).
- An earlier desktop run (world 406682, three ranges) failed F3 once (undo's row not found laid while the frame shows it
  laid), as the lake drive's F3 did once on 2026-12-06; the next run passed.
- At the fit (x1) no range name is laid along its spine on any run (its glyphs land on the mountain pins along it), so it
  is placed at its point; at x4 and x16 it is laid on desktop, at x16 on the phone. Worst glyph turn 23.90 degrees.

Frames (opened and looked at): `frames_*/*_31_x1_range.png` (point label at the fit), `*_34_x4_range.png` (the desktop
name along the snowy crest), `*_316_x16_range.png`, `*_51_renamed.png` ("Thornspine" on the line),
`*_51b_rename_undone.png`, `*_52_hidden.png`, `*_53_hide_undone.png`, `*_60_reopened_*.png`. The names read faintly:
the Landmark class's 11 px ink over snow.

**Two fixes the drive found.** (1) The engine's point-box cull suppressed every range row at its anchor (first desktop
run: 3 qualifying ranges by a temporary diagnostic, 0 range rows), so `LabelBridge::place` keeps them past it; the
shell's live pass checks the laid glyphs instead. (2) The plain centre line of a broad highland ran down its middle,
away from the snowy crest along its edge (first desktop x4 frame), so the spine weights each cell by its height above the
range floor (`follow::axis_line`).

## Switch off; cost (`godot-project/tools/range_off_drive.gd`, seed 819252, 2048 x 1311, 800 km)

`line_labels_drive.gd` with each arm re-running the labelling pass after writing the switch, run on `origin/main`'s dll
(`b253aa42`, `*_before.log`) and on this change's (`*_after.log`), same shell. The world has one range with the switch
on (`RANGES ON 1` after, 0 before). Every OFF digest is equal before and after: desktop ca92b3572fb53915 /
03bdae651c4b2474 / d06ac409f8444c9a, phone dd2fe300f1f4a4ce / afa61e70bd6020ef / 03dfa984e97296de at x1 / x4 / x16.

Cost, medians of five (range), this machine with another lane's Godot running:

| | before | after |
|---|---|---|
| engine labelling pass `labels_generate`, switch on | 5 ms (5..6) | 19 ms (18..20) |
| live label pass ON x1 desktop / phone | 3.8 / 3.8 ms | 3.3 / 3.4 ms |
| live label pass ON x4 desktop / phone | 5.8 / 6.0 ms | 6.5 / 6.6 ms |
| live label pass ON x16 desktop / phone | 6.0 / 6.0 ms | 6.7 / 6.7 ms |

The 14 ms is `range_features`' flood over the 2.7 M cells, paid on each labelling run (a world change, a panel slider's
release), not per frame.

## Mutants

`mutants_rust.txt`: thirteen Rust mutants of `tools/range_names_mutants.py`, all killed (one first read BUILD_ERROR for
an untyped literal and was re-run typed).
